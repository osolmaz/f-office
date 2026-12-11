//! Document coordinator (`DocPool`): per-document write locking, bounded native layout and PNG
//! rasterization caches, panic containment, atomic undo ring, and mounted-folder scanning.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use f_office::Document;
use f_office_raster::Rasterizer;
use tokio::sync::{Mutex as AsyncMutex, Semaphore};

use crate::context::Context;
use crate::document;
use crate::files::{self, FileAccess};
use crate::http::sha256_hex;
use crate::output::Notes;
use crate::paths::Folders;

struct SilentNotes;
impl Notes for SilentNotes {
    fn warning(&mut self, _kind: &str, _text: &dyn std::fmt::Display, _count: u32) {}
}

use super::discovery::now_rfc3339;
use super::error::ServeError;
use super::inspect::{
    DocMetaReply, HighlightItemJson, PageWordsReply, SearchHit, build_meta, extract_page_words,
    fidelity_summary, page_sizes_pt, resolve_path_highlights, search_document,
};
use super::lru_cache::LruCache;
use super::security::{RevisionId, SecurityContext, has_docx_extension, opaque_id_of};
use super::state::{
    Annotation, DocState, FolderFile, FolderState, LastChange, PinnedRevision, RecentEntry,
    RevisionEntry, SelectionState, Signal, StateStore,
};
use crate::format_unix_rfc3339;

/// Maximum number of full `Document` layouts held warm in RAM (3-MRU).
const MAX_WARM_LAYOUTS: usize = 3;

/// Maximum byte budget for the rendered PNG LRU cache (64 MiB).
const MAX_PNG_CACHE_BYTES: usize = 64 * 1024 * 1024;

/// Maximum undo snapshots retained per document.
const MAX_UNDO_PER_DOC: usize = 20;

/// Maximum total undo snapshot bytes retained per document (50 MiB).
const MAX_UNDO_BYTES_PER_DOC: u64 = 50 * 1024 * 1024;

/// Maximum recent-file entries kept in `AppState`.
const MAX_RECENT_ENTRIES: usize = 20;

/// Maximum rendered DPI allowed via the HTTP API.
const MAX_HTTP_DPI: u32 = 300;

/// Per-document runtime entry tracked by [`DocPool`].
struct DocEntry {
    path: PathBuf,
    write_lock: Arc<AsyncMutex<()>>,
    generation: AtomicU64,
    undo_stack: Mutex<VecDeque<UndoSnapshot>>,
    redo_stack: Mutex<VecDeque<UndoSnapshot>>,
}

/// One undo/redo snapshot stored on disk under `<undo_root>/<doc_id>/<rev>.docx`.
#[derive(Clone, Debug)]
struct UndoSnapshot {
    entry: RevisionEntry,
    path: PathBuf,
    size_bytes: u64,
}

/// The laid-out documents used last, by `(doc_id, rev)`: at most [`MAX_WARM_LAYOUTS`].
type WarmLayouts = LruCache<(String, String), Arc<Document>>;

/// The PNG images of the pages drawn last: at most [`MAX_PNG_CACHE_BYTES`] together.
type PngCache = LruCache<PngCacheKey, Vec<u8>>;

/// The key of a PNG image of a page.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct PngCacheKey {
    doc_id: String,
    rev: String,
    page: usize,
    dpi: u32,
}

/// A warm layout counts as one against [`MAX_WARM_LAYOUTS`].
const fn one_layout(_: &Arc<Document>) -> usize {
    1
}

/// Central document coordinator shared by HTTP routes, the file watcher, and the MCP bridge.
#[derive(Clone)]
pub(crate) struct DocPool {
    context: Arc<Context>,
    security: SecurityContext,
    store: StateStore,
    undo_root: PathBuf,
    render_slots: Arc<Semaphore>,
    entries: Arc<Mutex<HashMap<String, Arc<DocEntry>>>>,
    folders: Arc<Mutex<HashMap<String, PathBuf>>>,
    warm_layouts: Arc<Mutex<WarmLayouts>>,
    png_cache: Arc<Mutex<PngCache>>,
}

impl DocPool {
    /// Creates a new document coordinator bound to `context`, `security`, `store`, and `undo_root`.
    #[must_use]
    pub(crate) fn new(
        context: Arc<Context>,
        security: SecurityContext,
        store: StateStore,
        undo_root: PathBuf,
    ) -> Self {
        let max_workers = std::thread::available_parallelism()
            .map_or(2, std::num::NonZeroUsize::get)
            .clamp(1, 4);
        Self {
            context,
            security,
            store,
            undo_root,
            render_slots: Arc::new(Semaphore::new(max_workers)),
            entries: Arc::new(Mutex::new(HashMap::new())),
            folders: Arc::new(Mutex::new(HashMap::new())),
            warm_layouts: Arc::new(Mutex::new(LruCache::new(MAX_WARM_LAYOUTS, one_layout))),
            png_cache: Arc::new(Mutex::new(LruCache::new(MAX_PNG_CACHE_BYTES, Vec::len))),
        }
    }

    /// Returns the shared command context.
    #[must_use]
    pub(crate) fn context(&self) -> &Arc<Context> {
        &self.context
    }

    /// Returns the shared state store.
    #[must_use]
    pub(crate) fn store(&self) -> &StateStore {
        &self.store
    }

    /// Returns the per-document write lock for coordinating MCP edits and Undo.
    pub(crate) fn write_lock_for(&self, canonical: &Path) -> Arc<AsyncMutex<()>> {
        let doc_id = opaque_id_of(canonical);
        self.ensure_entry(&doc_id, canonical).write_lock.clone()
    }

    /// Returns the `doc_id` if `path` matches a currently open document.
    #[must_use]
    pub(crate) fn doc_id_for_open_path(&self, path: &Path) -> Option<String> {
        let canonical = fs::canonicalize(path).ok()?;
        let doc_id = opaque_id_of(&canonical);
        self.store
            .read(|state| state.docs.contains_key(&doc_id))
            .then_some(doc_id)
    }

    /// Updates live agent activity in `AppState` (drives the top-bar agent pill).
    pub(crate) fn set_agent_status(
        &self,
        agent_id: &str,
        client_name: &str,
        status: &str,
        doc_id: Option<String>,
        action: Option<String>,
    ) {
        self.store.update(|state| {
            state.agents.insert(
                agent_id.to_owned(),
                super::state::AgentState {
                    agent_id: agent_id.to_owned(),
                    client_name: client_name.to_owned(),
                    state: status.to_owned(),
                    doc_id,
                    action,
                    updated_at: now_rfc3339(),
                },
            );
        });
    }

    /// Emits a transient `focus` signal asking browsers to jump to a document/page/address.
    pub(crate) fn emit_focus(
        &self,
        doc_id: &str,
        page: Option<usize>,
        address: Option<String>,
        source: &str,
        client_name: Option<String>,
    ) {
        self.store.emit_signal(Signal::Focus {
            doc_id: doc_id.to_owned(),
            page,
            address,
            source: source.to_owned(),
            client_name,
        });
    }

    /// Opens a `.docx` file on disk (validating extension, ZIP magic, and `--allow`), lays it out,
    /// and registers it in `AppState`.
    ///
    /// # Errors
    ///
    /// Returns a [`ServeError`] on invalid path, disallowed file, or unreadable archive.
    pub(crate) async fn open_path(&self, path: &Path, focus: bool) -> Result<String, ServeError> {
        let canonical = self.security.validate_existing_docx(path)?;
        let doc_id = opaque_id_of(&canonical);
        let entry = self.ensure_entry(&doc_id, &canonical);

        let already_open = self.store.read(|state| state.docs.contains_key(&doc_id));
        if already_open {
            if focus {
                let _ = self.set_active(&doc_id);
            }
            return Ok(doc_id);
        }

        let permit = self
            .render_slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ServeError::Unavailable("server shutting down".to_owned()))?;
        let ctx = self.context.clone();
        let id_owned = doc_id.clone();
        let canon_owned = canonical.clone();
        let (doc_state, loaded_doc, raw_bytes) = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            load_doc_state_sync(&id_owned, &canon_owned, &ctx, Vec::new(), Vec::new(), None)
        })
        .await
        .map_err(|err| ServeError::Internal(format!("layout task failed: {err}")))?;
        let rev = doc_state.rev.clone();
        if let Some(bytes) = raw_bytes {
            self.write_snapshot_file(&doc_id, &rev, &bytes);
        }
        if let Some(doc) = loaded_doc {
            self.cache_warm(&doc_id, &rev, doc);
        }
        entry.generation.fetch_add(1, Ordering::SeqCst);

        let recent_entry = RecentEntry {
            doc_id: doc_id.clone(),
            name: doc_state.name.clone(),
            dir_label: doc_state.dir_label.clone(),
            last_opened_at: now_rfc3339(),
        };
        self.store.update(|state| {
            state.docs.insert(doc_id.clone(), doc_state);
            if !state.workspace.tab_order.contains(&doc_id) {
                state.workspace.tab_order.push(doc_id.clone());
            }
            if focus || state.workspace.active_doc_id.is_none() {
                state.workspace.active_doc_id = Some(doc_id.clone());
            }
            push_recent(&mut state.workspace.recent, recent_entry);
        });
        Ok(doc_id)
    }

    /// Closes an open tab and updates `active_doc_id` if needed.
    pub(crate) fn close_doc(&self, doc_id: &str) -> bool {
        let removed = self.store.update(|state| {
            let existed = state.docs.remove(doc_id).is_some();
            state.workspace.tab_order.retain(|id| id != doc_id);
            if state.workspace.active_doc_id.as_deref() == Some(doc_id) {
                state.workspace.active_doc_id = state.workspace.tab_order.last().cloned();
            }
            existed
        });
        if removed {
            lock_or_recover(&self.warm_layouts).retain(|(id, _)| id != doc_id);
        }
        removed
    }

    /// Reorders open tabs (preserving any unknown or omitted open IDs safely).
    pub(crate) fn reorder_tabs(&self, requested: &[String]) {
        self.store.update(|state| {
            let mut next = Vec::with_capacity(state.workspace.tab_order.len());
            for id in requested {
                if state.docs.contains_key(id) && !next.contains(id) {
                    next.push(id.clone());
                }
            }
            for id in &state.workspace.tab_order {
                if state.docs.contains_key(id) && !next.contains(id) {
                    next.push(id.clone());
                }
            }
            state.workspace.tab_order = next;
        });
    }

    /// Removes one entry from the recent files list.
    pub(crate) fn remove_recent(&self, doc_id: &str) -> bool {
        self.store.update(|state| {
            let before = state.workspace.recent.len();
            state.workspace.recent.retain(|r| r.doc_id != doc_id);
            state.workspace.recent.len() < before
        })
    }

    /// Focuses an open document tab and clears its `unread_update` badge.
    ///
    /// # Errors
    ///
    /// Returns `404` when `doc_id` is not open.
    pub(crate) fn set_active(&self, doc_id: &str) -> Result<(), ServeError> {
        let found = self.store.update(|state| {
            let Some(doc) = state.docs.get_mut(doc_id) else {
                return false;
            };
            doc.unread_update = false;
            state.workspace.active_doc_id = Some(doc_id.to_owned());
            true
        });
        if found {
            Ok(())
        } else {
            Err(ServeError::NotFound(format!(
                "document {doc_id} is not open"
            )))
        }
    }

    /// Mounts a folder into the workspace rail and scans its `.docx` files.
    ///
    /// # Errors
    ///
    /// Returns an error if the directory does not exist or violates `--allow`.
    pub(crate) fn mount_folder(&self, path: &Path) -> Result<String, ServeError> {
        let canonical = self.security.validate_directory(path)?;
        let folder_id = opaque_id_of(&canonical);
        lock_or_recover(&self.folders).insert(folder_id.clone(), canonical.clone());
        let folder_state = scan_folder_state(&folder_id, &canonical);
        self.store.update(|state| {
            state.folders.insert(folder_id.clone(), folder_state);
        });
        Ok(folder_id)
    }

    /// Unmounts a workspace folder.
    pub(crate) fn unmount_folder(&self, folder_id: &str) -> bool {
        lock_or_recover(&self.folders).remove(folder_id);
        self.store
            .update(|state| state.folders.remove(folder_id).is_some())
    }

    /// Rescans a mounted folder and updates `AppState` only if its `.docx` listing changed.
    pub(crate) fn refresh_folder(&self, folder_id: &str, canonical: &Path) {
        let updated = scan_folder_state(folder_id, canonical);
        self.store.update(|state| {
            if let Some(slot) = state.folders.get_mut(folder_id) {
                *slot = updated;
            }
        });
    }

    /// Resolves a `doc_id` (from an open tab, recent entry, or mounted folder) to its canonical path.
    #[must_use]
    pub(crate) fn canonical_path_of(&self, doc_id: &str) -> Option<PathBuf> {
        if let Some(entry) = lock_or_recover(&self.entries).get(doc_id) {
            return Some(entry.path.clone());
        }
        // Check mounted folders in case the user clicked an unopened file in the rail.
        let folders: Vec<(String, PathBuf)> = lock_or_recover(&self.folders)
            .iter()
            .map(|(id, p)| (id.clone(), p.clone()))
            .collect();
        // The files are checked after the read, so that no file read holds the state's lock.
        let candidates: Vec<PathBuf> = self.store.read(|state| {
            folders
                .iter()
                .filter_map(|(folder_id, root)| {
                    let file = state.folders.get(folder_id)?.files.get(doc_id)?;
                    Some(root.join(&file.rel_path))
                })
                .collect()
        });
        candidates
            .iter()
            .find_map(|candidate| self.security.validate_existing_docx(candidate).ok())
    }

    /// Returns `(doc_id, canonical_path, write_lock)` for every currently open document, with
    /// the write lock that an undo, a redo, a restore and an agent's edit hold while they write
    /// the document's file and reload it.
    #[must_use]
    pub(crate) fn tracked_open_docs(&self) -> Vec<(String, PathBuf, Arc<AsyncMutex<()>>)> {
        // The state's lock is free before the entries are locked, so the two are never held
        // together.
        let ids: Vec<String> = self
            .store
            .read(|state| state.docs.keys().cloned().collect());
        let entries = lock_or_recover(&self.entries);
        ids.into_iter()
            .filter_map(|id| {
                entries
                    .get(&id)
                    .map(|e| (id, e.path.clone(), e.write_lock.clone()))
            })
            .collect()
    }

    /// Returns `(folder_id, canonical_path)` for every mounted folder.
    #[must_use]
    pub(crate) fn tracked_folders(&self) -> Vec<(String, PathBuf)> {
        lock_or_recover(&self.folders)
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Returns the snapshot path `<undo_root>/<doc_id>/<rev>.docx` for a validated revision ID.
    fn snapshot_path(&self, doc_id: &str, rev: &RevisionId) -> PathBuf {
        self.undo_root
            .join(doc_id)
            .join(format!("{}.docx", rev.as_str()))
    }

    /// Writes `bytes` to `<undo_root>/<doc_id>/<rev>.docx` if not already present.
    fn write_snapshot_file(&self, doc_id: &str, rev: &str, bytes: &[u8]) -> Option<PathBuf> {
        let rev_id = RevisionId::parse(rev).ok()?;
        let doc_dir = self.undo_root.join(doc_id);
        fs::create_dir_all(&doc_dir).ok()?;
        let snap_path = self.snapshot_path(doc_id, &rev_id);
        if !snap_path.exists() {
            fs::write(&snap_path, bytes).ok()?;
        }
        Some(snap_path)
    }

    /// Pushes an existing snapshot revision onto the document's undo stack.
    pub(crate) fn push_undo_rev(
        &self,
        doc_id: &str,
        rev: &str,
        source: &str,
        summary: &str,
        clear_redo: bool,
    ) {
        let Some(entry) = lock_or_recover(&self.entries).get(doc_id).cloned() else {
            return;
        };
        let Ok(rev_id) = RevisionId::parse(rev) else {
            return;
        };
        let snap_path = self.snapshot_path(doc_id, &rev_id);
        let Ok(meta) = fs::metadata(&snap_path) else {
            return;
        };
        let mut stack = lock_or_recover(&entry.undo_stack);
        if stack.back().is_some_and(|s| s.entry.rev == rev) {
            return;
        }
        stack.push_back(UndoSnapshot {
            entry: RevisionEntry {
                rev: rev.to_owned(),
                at: now_rfc3339(),
                source: source.to_owned(),
                client_name: None,
                summary: summary.to_owned(),
            },
            path: snap_path,
            size_bytes: meta.len(),
        });
        prune_undo_stack(&mut stack);
        drop(stack);
        if clear_redo {
            lock_or_recover(&entry.redo_stack).clear();
        }
    }

    /// Reloads an open document from disk if its SHA-256 `rev` changed, updating `AppState` and
    /// emitting `highlight` / `toast` signals.
    ///
    /// # Errors
    ///
    /// Returns `404` when `doc_id` is not registered.
    pub(crate) async fn reload_from_disk(
        &self,
        doc_id: &str,
        source: &str,
        summary: &str,
        changed_addresses: Vec<String>,
    ) -> Result<bool, ServeError> {
        let entry = lock_or_recover(&self.entries)
            .get(doc_id)
            .cloned()
            .ok_or_else(|| ServeError::NotFound(format!("unknown document {doc_id}")))?;
        let prev_rev = self.current_rev(doc_id);

        let bytes = match fs::read(&entry.path) {
            Ok(b) => b,
            Err(err) => {
                self.mark_doc_missing(doc_id, &err.to_string());
                return Ok(false);
            }
        };
        let next_rev = sha256_hex(&bytes);
        if next_rev == prev_rev {
            return Ok(false);
        }

        if source != "undo" && source != "redo" && !prev_rev.is_empty() {
            self.push_undo_rev(doc_id, &prev_rev, source, summary, true);
        }
        self.write_snapshot_file(doc_id, &next_rev, &bytes);

        let prev_doc = self.get_warm(doc_id, &prev_rev);
        let undo_list = snapshot_entries_newest_first(&entry.undo_stack);
        let redo_list = snapshot_entries_newest_first(&entry.redo_stack);
        let ctx = self.context.clone();
        let id_owned = doc_id.to_owned();
        let path_owned = entry.path.clone();
        let permit = self
            .render_slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ServeError::Unavailable("server shutting down".to_owned()))?;
        let (mut next_state, next_doc, _) = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            load_doc_state_sync(&id_owned, &path_owned, &ctx, undo_list, redo_list, None)
        })
        .await
        .map_err(|err| ServeError::Internal(format!("layout task failed: {err}")))?;

        let changed_pages = compute_changed_pages(prev_doc.as_deref(), next_doc.as_deref());
        if let Some(doc) = next_doc {
            self.cache_warm(doc_id, &next_state.rev, doc);
        }
        entry.generation.fetch_add(1, Ordering::SeqCst);

        next_state.last_change = Some(LastChange {
            source: source.to_owned(),
            client_name: None,
            at: now_rfc3339(),
            changed_pages: changed_pages.clone(),
            changed_addresses: changed_addresses.clone(),
            summary: summary.to_owned(),
        });

        let rev_for_signal = next_state.rev.clone();
        let name_for_toast = next_state.name.clone();
        self.store.update(|state| {
            let is_active = state.workspace.active_doc_id.as_deref() == Some(doc_id);
            if let Some(existing) = state.docs.get(doc_id) {
                next_state.selection.clone_from(&existing.selection);
                next_state.annotations.clone_from(&existing.annotations);
                next_state.pinned.clone_from(&existing.pinned);
                next_state.unread_update = !is_active;
            }
            state.docs.insert(doc_id.to_owned(), next_state);
        });

        if !changed_addresses.is_empty() {
            self.store.emit_signal(Signal::Highlight {
                doc_id: doc_id.to_owned(),
                rev: rev_for_signal,
                addresses: changed_addresses,
                duration_ms: 4_000,
            });
        }
        self.store.emit_signal(Signal::Toast {
            level: "info".to_owned(),
            message: format!("{name_for_toast}: {summary}"),
            doc_id: Some(doc_id.to_owned()),
        });
        Ok(true)
    }

    fn mark_doc_missing(&self, doc_id: &str, message: &str) {
        self.store.update(|state| {
            if let Some(doc) = state.docs.get_mut(doc_id) {
                "missing".clone_into(&mut doc.status);
                doc.error = Some(message.to_owned());
            }
        });
    }

    /// Forces a fresh layout reload of `doc_id` (e.g. after fixing a file error).
    pub(crate) async fn force_reload(&self, doc_id: &str) -> Result<(), ServeError> {
        let entry = lock_or_recover(&self.entries)
            .get(doc_id)
            .cloned()
            .ok_or_else(|| ServeError::NotFound(format!("unknown document {doc_id}")))?;
        let undo_list = snapshot_entries_newest_first(&entry.undo_stack);
        let redo_list = snapshot_entries_newest_first(&entry.redo_stack);
        let ctx = self.context.clone();
        let id_owned = doc_id.to_owned();
        let path_owned = entry.path.clone();
        let permit = self
            .render_slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ServeError::Unavailable("server shutting down".to_owned()))?;
        let (mut next_state, next_doc, raw) = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            load_doc_state_sync(&id_owned, &path_owned, &ctx, undo_list, redo_list, None)
        })
        .await
        .map_err(|err| ServeError::Internal(format!("layout task failed: {err}")))?;
        if let Some(bytes) = raw {
            self.write_snapshot_file(doc_id, &next_state.rev, &bytes);
        }
        if let Some(doc) = next_doc {
            self.cache_warm(doc_id, &next_state.rev, doc);
        }
        self.store.update(|state| {
            if let Some(existing) = state.docs.get(doc_id) {
                next_state.selection.clone_from(&existing.selection);
                next_state.annotations.clone_from(&existing.annotations);
                next_state.pinned.clone_from(&existing.pinned);
            }
            state.docs.insert(doc_id.to_owned(), next_state);
        });
        Ok(())
    }

    /// Restores the most recent snapshot from the per-document undo ring atomically, pushing the
    /// current revision onto the redo stack.
    ///
    /// # Errors
    ///
    /// Returns `409 Conflict` if the undo ring is empty or `404` if the doc is unknown.
    pub(crate) async fn undo_doc(&self, doc_id: &str) -> Result<String, ServeError> {
        self.swap_history_step(doc_id, true).await
    }

    /// Re-applies the most recent undone revision atomically.
    ///
    /// # Errors
    ///
    /// Returns `409 Conflict` if the redo stack is empty or `404` if the doc is unknown.
    pub(crate) async fn redo_doc(&self, doc_id: &str) -> Result<String, ServeError> {
        self.swap_history_step(doc_id, false).await
    }

    async fn swap_history_step(&self, doc_id: &str, is_undo: bool) -> Result<String, ServeError> {
        let entry = lock_or_recover(&self.entries)
            .get(doc_id)
            .cloned()
            .ok_or_else(|| ServeError::NotFound(format!("unknown document {doc_id}")))?;
        let _guard = entry.write_lock.lock().await;
        let current_rev = self.current_rev(doc_id);
        let (pop_stack, push_stack, label, source) = if is_undo {
            (
                &entry.undo_stack,
                &entry.redo_stack,
                "Undid last change",
                "undo",
            )
        } else {
            (&entry.redo_stack, &entry.undo_stack, "Redid change", "redo")
        };
        let snapshot = lock_or_recover(pop_stack).pop_back().ok_or_else(|| {
            ServeError::Conflict(format!("no {source} snapshot available for this document"))
        })?;
        let restored_bytes = fs::read(&snapshot.path)
            .map_err(|err| ServeError::Internal(format!("cannot read snapshot: {err}")))?;
        if let Ok(cur_bytes) = fs::read(&entry.path)
            && !current_rev.is_empty()
            && let Some(cur_path) = self.write_snapshot_file(doc_id, &current_rev, &cur_bytes)
        {
            let mut dest = lock_or_recover(push_stack);
            dest.push_back(UndoSnapshot {
                entry: RevisionEntry {
                    rev: current_rev,
                    at: now_rfc3339(),
                    source: source.to_owned(),
                    client_name: None,
                    summary: label.to_owned(),
                },
                path: cur_path,
                size_bytes: u64::try_from(cur_bytes.len()).unwrap_or(0),
            });
            prune_undo_stack(&mut dest);
        }
        atomic_write_docx(&entry.path, &restored_bytes)?;
        let _ = self
            .reload_from_disk(doc_id, source, label, Vec::new())
            .await?;
        let undo_list = snapshot_entries_newest_first(&entry.undo_stack);
        let redo_list = snapshot_entries_newest_first(&entry.redo_stack);
        self.store.update(|state| {
            if let Some(doc) = state.docs.get_mut(doc_id) {
                doc.undo = undo_list;
                doc.redo = redo_list;
            }
        });
        Ok(snapshot.entry.rev)
    }

    /// Restores any stored revision `target_rev` as a new edit (preserving undo history).
    pub(crate) async fn restore_rev(
        &self,
        doc_id: &str,
        target_rev: &str,
    ) -> Result<String, ServeError> {
        let rev_id = RevisionId::parse(target_rev)?;
        let entry = lock_or_recover(&self.entries)
            .get(doc_id)
            .cloned()
            .ok_or_else(|| ServeError::NotFound(format!("unknown document {doc_id}")))?;
        let _guard = entry.write_lock.lock().await;
        let snap_path = self.snapshot_path(doc_id, &rev_id);
        let bytes = fs::read(&snap_path).map_err(|_| {
            ServeError::NotFound(format!("revision {} is not available", rev_id.as_str()))
        })?;
        atomic_write_docx(&entry.path, &bytes)?;
        let _ = self
            .reload_from_disk(doc_id, "restore", "Restored pinned revision", Vec::new())
            .await?;
        Ok(rev_id.as_str().to_owned())
    }

    /// Sets or clears the pinned revision used by the before/after split comparison mode.
    ///
    /// # Errors
    ///
    /// Returns `400` when `rev` is malformed, or `404` when `doc_id` is unknown or the requested
    /// revision is unavailable.
    pub(crate) async fn pin_rev(
        &self,
        doc_id: &str,
        rev: Option<String>,
    ) -> Result<(), ServeError> {
        let parsed_rev = rev.as_deref().map(RevisionId::parse).transpose()?;
        let entry = lock_or_recover(&self.entries)
            .get(doc_id)
            .cloned()
            .ok_or_else(|| ServeError::NotFound(format!("unknown document {doc_id}")))?;
        let pinned = match parsed_rev {
            None => None,
            Some(rev_id) => {
                let target_rev = rev_id.as_str().to_owned();
                let snap_path = self.snapshot_path(doc_id, &rev_id);
                if !snap_path.exists() {
                    let cur_rev = self.current_rev(doc_id);
                    if cur_rev == target_rev
                        && let Ok(bytes) = fs::read(&entry.path)
                    {
                        self.write_snapshot_file(doc_id, &target_rev, &bytes);
                    }
                }
                let (_, doc) = self.load_document(doc_id, Some(&target_rev)).await?;
                Some(PinnedRevision {
                    rev: target_rev,
                    at: now_rfc3339(),
                    summary: "Pinned revision".to_owned(),
                    page_count: doc.page_count(),
                    pages: page_sizes_pt(&doc),
                })
            }
        };
        self.store.update(|state| {
            if let Some(doc) = state.docs.get_mut(doc_id) {
                doc.pinned = pinned;
            }
        });
        Ok(())
    }

    /// Updates human selection/viewport context reported by the browser.
    pub(crate) fn update_selection(
        &self,
        doc_id: &str,
        page: usize,
        addresses: Vec<String>,
        text_preview: Option<String>,
    ) -> Result<(), ServeError> {
        let found = self.store.update(|state| {
            let Some(doc) = state.docs.get_mut(doc_id) else {
                return false;
            };
            doc.selection = Some(SelectionState {
                page,
                addresses,
                text_preview,
                updated_at: now_rfc3339(),
            });
            true
        });
        if found {
            Ok(())
        } else {
            Err(ServeError::NotFound(format!(
                "document {doc_id} is not open"
            )))
        }
    }

    /// Adds an ephemeral session-only annotation to `doc_id`.
    pub(crate) fn add_annotation(
        &self,
        doc_id: &str,
        addresses: Vec<String>,
        note: String,
    ) -> Result<Annotation, ServeError> {
        let id = format!(
            "ann-{}",
            super::security::random_hex_token()
                .map_or_else(|_| "0".to_owned(), |tok| tok.chars().take(12).collect())
        );
        let ann = Annotation {
            id: id.clone(),
            addresses,
            note,
            created_at: now_rfc3339(),
        };
        let found = self.store.update(|state| {
            let Some(doc) = state.docs.get_mut(doc_id) else {
                return false;
            };
            doc.annotations.insert(id, ann.clone());
            true
        });
        if found {
            Ok(ann)
        } else {
            Err(ServeError::NotFound(format!(
                "document {doc_id} is not open"
            )))
        }
    }

    /// Exports `doc_id` as `"pdf"`, `"txt"`, or `"md"`.
    pub(crate) async fn export_doc(
        &self,
        doc_id: &str,
        format: &str,
    ) -> Result<(&'static str, String, Vec<u8>), ServeError> {
        let (_, doc) = self.load_document(doc_id, None).await?;
        let stem = self.store.read(|state| {
            state.docs.get(doc_id).map_or_else(
                || "document".to_owned(),
                |d| {
                    d.name
                        .strip_suffix(".docx")
                        .or_else(|| d.name.strip_suffix(".DOCX"))
                        .unwrap_or(&d.name)
                        .to_owned()
                },
            )
        });
        match format {
            "pdf" => {
                let pdf = tokio::task::spawn_blocking(move || doc.write_pdf())
                    .await
                    .map_err(|err| ServeError::Internal(format!("export failed: {err}")))?
                    .map_err(|err| ServeError::Internal(format!("PDF export failed: {err}")))?;
                Ok(("application/pdf", format!("{stem}.pdf"), pdf.value))
            }
            "txt" | "md" => {
                let (text, mime) = if format == "md" {
                    (doc.to_markdown(), "text/markdown; charset=utf-8")
                } else {
                    (doc.to_plain_text(), "text/plain; charset=utf-8")
                };
                Ok((mime, format!("{stem}.{format}"), text.into_bytes()))
            }
            _ => Err(ServeError::BadRequest(
                "format must be pdf, txt, or md".to_owned(),
            )),
        }
    }

    /// Deletes an ephemeral annotation from `doc_id`.
    pub(crate) fn delete_annotation(&self, doc_id: &str, ann_id: &str) -> Result<(), ServeError> {
        let removed = self.store.update(|state| {
            state
                .docs
                .get_mut(doc_id)
                .is_some_and(|doc| doc.annotations.remove(ann_id).is_some())
        });
        if removed {
            Ok(())
        } else {
            Err(ServeError::NotFound("annotation not found".to_owned()))
        }
    }

    /// Renders `page_1based` of `doc_id` (optionally at a pinned `rev_override`) to RGBA PNG bytes.
    pub(crate) async fn render_page_png(
        &self,
        doc_id: &str,
        page_1based: usize,
        dpi: u32,
        rev_override: Option<&str>,
    ) -> Result<(String, Vec<u8>), ServeError> {
        if page_1based == 0 {
            return Err(ServeError::BadRequest("page numbers start at 1".to_owned()));
        }
        let clamped_dpi = dpi.clamp(48, MAX_HTTP_DPI);
        let (rev, doc) = self.load_document(doc_id, rev_override).await?;
        let key = PngCacheKey {
            doc_id: doc_id.to_owned(),
            rev: rev.clone(),
            page: page_1based,
            dpi: clamped_dpi,
        };
        if let Some(cached) = lock_or_recover(&self.png_cache).get(&key) {
            return Ok((rev, cached));
        }
        let permit = self
            .render_slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ServeError::Unavailable("server shutting down".to_owned()))?;
        let png_bytes = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            render_page_guarded(&doc, page_1based - 1, clamped_dpi)
        })
        .await
        .map_err(|err| ServeError::Internal(format!("render worker failed: {err}")))??;
        lock_or_recover(&self.png_cache).insert(key, png_bytes.clone());
        Ok((rev, png_bytes))
    }

    /// Returns full metadata (outline, page dimensions, fidelity) for `doc_id`.
    pub(crate) async fn doc_meta(&self, doc_id: &str) -> Result<DocMetaReply, ServeError> {
        let (rev, doc) = self.load_document(doc_id, None).await?;
        Ok(build_meta(doc_id, &rev, &doc))
    }

    /// Returns positioned text lines and `foffice` addresses for `page_1based`.
    pub(crate) async fn page_words(
        &self,
        doc_id: &str,
        page_1based: usize,
    ) -> Result<PageWordsReply, ServeError> {
        if page_1based == 0 {
            return Err(ServeError::BadRequest("page numbers start at 1".to_owned()));
        }
        let (_, doc) = self.load_document(doc_id, None).await?;
        extract_page_words(&doc, page_1based - 1)
            .ok_or_else(|| ServeError::NotFound(format!("page {page_1based} is out of range")))
    }

    /// Resolves element addresses (`p12`, `t1/r2`) into highlight rects.
    pub(crate) async fn resolve_highlights(
        &self,
        doc_id: &str,
        paths: &[String],
        kind: Option<&str>,
    ) -> Result<Vec<HighlightItemJson>, ServeError> {
        let (_, doc) = self.load_document(doc_id, None).await?;
        Ok(resolve_path_highlights(&doc, paths, kind))
    }

    /// Searches all pages of `doc_id` for `query`.
    pub(crate) async fn search_doc(
        &self,
        doc_id: &str,
        query: &str,
    ) -> Result<Vec<SearchHit>, ServeError> {
        let (_, doc) = self.load_document(doc_id, None).await?;
        Ok(search_document(&doc, query, SEARCH_HIT_LIMIT))
    }

    /// Reads the raw `.docx` bytes and filename for download.
    pub(crate) fn download_bytes(&self, doc_id: &str) -> Result<(String, Vec<u8>), ServeError> {
        let path = self
            .canonical_path_of(doc_id)
            .ok_or_else(|| ServeError::NotFound(format!("unknown document {doc_id}")))?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("document.docx")
            .to_owned();
        let bytes = fs::read(&path)
            .map_err(|err| ServeError::Internal(format!("cannot read file: {err}")))?;
        Ok((name, bytes))
    }

    async fn load_document(
        &self,
        doc_id: &str,
        rev_override: Option<&str>,
    ) -> Result<(String, Arc<Document>), ServeError> {
        let parsed_override = rev_override.map(RevisionId::parse).transpose()?;
        let entry = lock_or_recover(&self.entries)
            .get(doc_id)
            .cloned()
            .ok_or_else(|| ServeError::NotFound(format!("document {doc_id} is not open")))?;
        let current_rev = self.current_rev(doc_id);
        let target_rev = parsed_override
            .as_ref()
            .map_or(current_rev.as_str(), RevisionId::as_str)
            .to_owned();
        if let Some(warm) = self.get_warm(doc_id, &target_rev) {
            return Ok((target_rev, warm));
        }

        let source_path = match &parsed_override {
            Some(rev_id) if rev_id.as_str() != current_rev => self.snapshot_path(doc_id, rev_id),
            _ => entry.path.clone(),
        };
        if !source_path.exists() {
            return Err(ServeError::NotFound(format!(
                "revision {target_rev} is not available"
            )));
        }

        let ctx = self.context.clone();
        let permit = self
            .render_slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ServeError::Unavailable("server shutting down".to_owned()))?;
        let doc = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            lay_out_guarded(&source_path, &ctx)
        })
        .await
        .map_err(|err| ServeError::Internal(format!("layout task failed: {err}")))??;
        let arc = Arc::new(doc);
        self.cache_warm(doc_id, &target_rev, arc.clone());
        Ok((target_rev, arc))
    }

    fn ensure_entry(&self, doc_id: &str, canonical: &Path) -> Arc<DocEntry> {
        let mut map = lock_or_recover(&self.entries);
        map.entry(doc_id.to_owned())
            .or_insert_with(|| {
                Arc::new(DocEntry {
                    path: canonical.to_path_buf(),
                    write_lock: Arc::new(AsyncMutex::new(())),
                    generation: AtomicU64::new(0),
                    undo_stack: Mutex::new(VecDeque::new()),
                    redo_stack: Mutex::new(VecDeque::new()),
                })
            })
            .clone()
    }

    /// The revision of the open document `doc_id`, or an empty text when it is not open.
    fn current_rev(&self, doc_id: &str) -> String {
        self.store
            .read(|state| state.docs.get(doc_id).map_or_default(|d| d.rev.clone()))
    }

    fn get_warm(&self, doc_id: &str, rev: &str) -> Option<Arc<Document>> {
        lock_or_recover(&self.warm_layouts).get(&(doc_id.to_owned(), rev.to_owned()))
    }

    fn cache_warm(&self, doc_id: &str, rev: &str, doc: Arc<Document>) {
        lock_or_recover(&self.warm_layouts).insert((doc_id.to_owned(), rev.to_owned()), doc);
    }
}

/// Writes `bytes` to `target` with the atomic write of [`files::write_atomic`], with an HTTP
/// error when it fails.
pub(crate) fn atomic_write_docx(target: &Path, bytes: &[u8]) -> Result<(), ServeError> {
    files::write_atomic(target, bytes, FileAccess::Default)
        .map_err(|err| ServeError::Internal(format!("write failed: {err}")))
}

fn load_doc_state_sync(
    doc_id: &str,
    canonical: &Path,
    context: &Context,
    undo: Vec<RevisionEntry>,
    redo: Vec<RevisionEntry>,
    last_change: Option<LastChange>,
) -> (DocState, Option<Arc<Document>>, Option<Vec<u8>>) {
    let (name, dir_label) = display_labels(canonical);
    let (size_bytes, modified_at) = file_metadata_info(canonical);
    let raw_bytes = fs::read(canonical).ok();
    let rev = raw_bytes.as_deref().map_or_default(sha256_hex);

    match lay_out_guarded(canonical, context) {
        Ok(doc) => {
            let pages = page_sizes_pt(&doc);
            let fidelity = fidelity_summary(doc.fidelity());
            let state = DocState {
                doc_id: doc_id.to_owned(),
                name,
                dir_label,
                rev,
                size_bytes,
                modified_at,
                page_count: doc.page_count(),
                pages,
                status: "ready".to_owned(),
                error: None,
                fidelity,
                undo,
                redo,
                last_change,
                unread_update: false,
                selection: None,
                annotations: BTreeMap::new(),
                pinned: None,
            };
            (state, Some(Arc::new(doc)), raw_bytes)
        }
        Err(error) => {
            let state = DocState {
                doc_id: doc_id.to_owned(),
                name,
                dir_label,
                rev,
                size_bytes,
                modified_at,
                page_count: 0,
                pages: Vec::new(),
                status: "error".to_owned(),
                error: Some(error.into_message()),
                fidelity: super::state::FidelitySummary::default(),
                undo,
                redo,
                last_change,
                unread_update: false,
                selection: None,
                annotations: BTreeMap::new(),
                pinned: None,
            };
            (state, None, raw_bytes)
        }
    }
}

/// The most hits that one answer of `GET /api/docs/{id}/search` holds.
const SEARCH_HIT_LIMIT: usize = 200;

fn snapshot_entries_newest_first(stack: &Mutex<VecDeque<UndoSnapshot>>) -> Vec<RevisionEntry> {
    lock_or_recover(stack)
        .iter()
        .rev()
        .map(|s| s.entry.clone())
        .collect()
}

fn lay_out_guarded(path: &Path, context: &Context) -> Result<Document, ServeError> {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut discard = SilentNotes;
        document::open(path, context, &mut discard)
    }));
    match result {
        Ok(Ok(doc)) => Ok(doc),
        Ok(Err(failure)) => Err(ServeError::Unprocessable(failure.to_string())),
        Err(_) => Err(ServeError::Internal(
            "layout engine panicked on this document".to_owned(),
        )),
    }
}

fn render_page_guarded(doc: &Document, page_idx: usize, dpi: u32) -> Result<Vec<u8>, ServeError> {
    let page = doc
        .page(page_idx)
        .ok_or_else(|| ServeError::NotFound(format!("page {} does not exist", page_idx + 1)))?;
    let fonts = doc.fonts();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut rasterizer = Rasterizer::new();
        let drawn = rasterizer
            .render_page(page, fonts, dpi)
            .map_err(|err| ServeError::Internal(format!("render error: {err}")))?;
        files::png(&drawn.value, page_idx + 1).map_err(|err| ServeError::Internal(err.to_string()))
    }));
    match result {
        Ok(inner) => inner,
        Err(_) => Err(ServeError::Internal(
            "rasterizer panicked on this page".to_owned(),
        )),
    }
}

fn compute_changed_pages(before: Option<&Document>, after: Option<&Document>) -> Vec<usize> {
    let (Some(old), Some(new)) = (before, after) else {
        return Vec::new();
    };
    let changes = crate::pages::PageChanges::between(old.pages(), new.pages());
    let mut pages = changes.changed;
    pages.extend(changes.added);
    pages.sort_unstable();
    pages.dedup();
    pages
}

fn scan_folder_state(folder_id: &str, root: &Path) -> FolderState {
    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("folder")
        .to_owned();
    let exists = root.is_dir();
    let mut files = BTreeMap::new();
    let mut truncated = false;
    if exists {
        collect_docx_files(root, root, 0, &mut files, &mut truncated);
    }
    FolderState {
        folder_id: folder_id.to_owned(),
        name,
        path_label: short_path_label(root),
        status: if exists { "ready" } else { "missing" }.to_owned(),
        truncated,
        files,
    }
}

fn collect_docx_files(
    root: &Path,
    dir: &Path,
    depth: usize,
    out: &mut BTreeMap<String, FolderFile>,
    truncated: &mut bool,
) {
    if depth > 4 {
        return;
    }
    if out.len() >= 5_000 {
        *truncated = true;
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            if !is_hidden_name(&path) {
                collect_docx_files(root, &path, depth + 1, out, truncated);
            }
            continue;
        }
        if !file_type.is_file() || !has_docx_extension(&path) || is_hidden_name(&path) {
            continue;
        }
        let Ok(canonical) = fs::canonicalize(&path) else {
            continue;
        };
        let doc_id = opaque_id_of(&canonical);
        let rel_path = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("document.docx")
            .to_owned();
        let (size_bytes, modified_at) = file_metadata_info(&canonical);
        out.insert(
            doc_id.clone(),
            FolderFile {
                doc_id,
                name,
                rel_path,
                modified_at,
                size_bytes,
            },
        );
    }
}

fn is_hidden_name(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with('.') || n.starts_with("~$"))
}

fn display_labels(canonical: &Path) -> (String, String) {
    let name = canonical
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document.docx")
        .to_owned();
    let dir_label = canonical
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_owned();
    (name, dir_label)
}

fn short_path_label(path: &Path) -> String {
    if let Some(home) = Folders::of_process().home()
        && let Ok(rel) = path.strip_prefix(&home)
    {
        return format!("~/{}", rel.to_string_lossy().replace('\\', "/"));
    }
    path.to_string_lossy().replace('\\', "/")
}

fn file_metadata_info(path: &Path) -> (u64, String) {
    let Ok(meta) = fs::metadata(path) else {
        return (0, now_rfc3339());
    };
    let secs = meta
        .modified()
        .ok()
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    (meta.len(), format_unix_rfc3339(secs))
}

fn push_recent(recent: &mut Vec<RecentEntry>, entry: RecentEntry) {
    recent.retain(|r| r.doc_id != entry.doc_id);
    recent.insert(0, entry);
    recent.truncate(MAX_RECENT_ENTRIES);
}

fn prune_undo_stack(stack: &mut VecDeque<UndoSnapshot>) {
    let mut total: u64 = stack.iter().map(|s| s.size_bytes).sum();
    while stack.len() > MAX_UNDO_PER_DOC || (total > MAX_UNDO_BYTES_PER_DOC && stack.len() > 1) {
        if let Some(oldest) = stack.pop_front() {
            total = total.saturating_sub(oldest.size_bytes);
            let _ = fs::remove_file(&oldest.path);
        }
    }
}

fn lock_or_recover<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
