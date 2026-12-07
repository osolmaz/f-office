//! Server-owned `AppState`, checked RFC 6902 patch history ring, and SSE broadcast hub.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, RwLock};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast;

use super::patch::{PatchOp, diff_values};

/// Maximum number of recent JSON patches retained for `Last-Event-ID` replay.
const MAX_PATCH_HISTORY: usize = 512;

/// Capacity of the live SSE broadcast channel.
const BROADCAST_CAPACITY: usize = 256;

/// Complete server-owned workspace state synchronized to browsers via RFC 6902 JSON Patch.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct AppState {
    /// Static metadata about the running server process.
    pub(crate) server: ServerMeta,
    /// Tab ordering, active tab, and recent file list.
    pub(crate) workspace: WorkspaceState,
    /// Open documents keyed by opaque `doc_id`.
    pub(crate) docs: BTreeMap<String, DocState>,
    /// Mounted folders keyed by opaque `folder_id`.
    pub(crate) folders: BTreeMap<String, FolderState>,
    /// Connected MCP agent sessions keyed by `agent_id`.
    pub(crate) agents: BTreeMap<String, AgentState>,
}

/// Server metadata exposed inside `AppState`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct ServerMeta {
    /// CLI version string (e.g. `"0.4.2"`).
    pub(crate) version: String,
    /// Integer client/server wire protocol version.
    pub(crate) protocol_version: u32,
    /// Named session (default `"default"`).
    pub(crate) session: String,
    /// OS process ID of the running server.
    pub(crate) pid: u32,
    /// Base HTTP URL of the workspace (e.g. `"http://127.0.0.1:4190"`).
    pub(crate) base_url: String,
    /// Streamable HTTP MCP endpoint URL (e.g. `"http://127.0.0.1:4190/mcp"`).
    pub(crate) mcp_url: String,
    /// Human-readable location of `server.json` (never includes the bearer token).
    pub(crate) discovery_label: String,
    /// Network bind tier (`"localhost"`, `"tailscale"`, or `"lan"`).
    pub(crate) network_mode: String,
    /// Configured allowed directory roots (empty on localhost means any user `.docx`).
    pub(crate) allowed_roots: Vec<String>,
}

/// Active tab, ordering, and recent files list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct WorkspaceState {
    /// Open document IDs in tab bar order.
    pub(crate) tab_order: Vec<String>,
    /// Currently focused document tab, if any.
    pub(crate) active_doc_id: Option<String>,
    /// Recently opened `.docx` files.
    pub(crate) recent: Vec<RecentEntry>,
}

/// One entry in the recent-files list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct RecentEntry {
    /// Opaque document ID.
    pub(crate) doc_id: String,
    /// Display filename.
    pub(crate) name: String,
    /// Short parent folder label.
    pub(crate) dir_label: String,
    /// Last opened UTC timestamp (RFC 3339).
    pub(crate) last_opened_at: String,
}

/// State of one open document tab.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct DocState {
    /// Opaque document ID.
    pub(crate) doc_id: String,
    /// Display filename.
    pub(crate) name: String,
    /// Short parent folder label for disambiguation.
    pub(crate) dir_label: String,
    /// SHA-256 hex digest of the current `.docx` bytes.
    pub(crate) rev: String,
    /// File size in bytes.
    pub(crate) size_bytes: u64,
    /// Last modified UTC timestamp (RFC 3339).
    pub(crate) modified_at: String,
    /// Total laid-out page count.
    pub(crate) page_count: usize,
    /// Page dimensions in typographic points.
    pub(crate) pages: Vec<PageSizePt>,
    /// `"loading"`, `"ready"`, or `"error"`.
    pub(crate) status: String,
    /// Non-null error message when layout or disk read failed.
    pub(crate) error: Option<String>,
    /// Compact fidelity summary for the top-bar badge.
    pub(crate) fidelity: FidelitySummary,
    /// Available undo revisions (newest first, up to 20).
    pub(crate) undo: Vec<RevisionEntry>,
    /// Available redo revisions (newest first, up to 20).
    pub(crate) redo: Vec<RevisionEntry>,
    /// Metadata about the most recent change to this document.
    pub(crate) last_change: Option<LastChange>,
    /// True when updated while not the active tab.
    pub(crate) unread_update: bool,
    /// Human's current viewport/selection reported by the browser.
    pub(crate) selection: Option<SelectionState>,
    /// Ephemeral session-only review annotations keyed by annotation ID.
    pub(crate) annotations: BTreeMap<String, Annotation>,
    /// Pinned revision from the undo ring for before/after split comparison.
    pub(crate) pinned: Option<PinnedRevision>,
}

/// One entry in a document's undo or redo history list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct RevisionEntry {
    /// SHA-256 hex digest of the stored `.docx` snapshot.
    pub(crate) rev: String,
    /// UTC timestamp (RFC 3339) when this revision was captured.
    pub(crate) at: String,
    /// Change origin (`"agent"`, `"cli"`, `"undo"`, `"restore"`, or `"disk"`).
    pub(crate) source: String,
    /// Optional agent client name (e.g. `"Claude Code"`).
    pub(crate) client_name: Option<String>,
    /// Short human-readable summary.
    pub(crate) summary: String,
}

/// Metadata for a pinned earlier revision used by the before/after split comparison view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct PinnedRevision {
    /// SHA-256 hex digest of the pinned `.docx` snapshot.
    pub(crate) rev: String,
    /// UTC timestamp (RFC 3339).
    pub(crate) at: String,
    /// Short human-readable summary.
    pub(crate) summary: String,
    /// Number of laid-out pages in the pinned revision.
    pub(crate) page_count: usize,
    /// Page dimensions in typographic points for the pinned revision.
    pub(crate) pages: Vec<PageSizePt>,
}

/// Page width and height in typographic points (1/72 inch).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct PageSizePt {
    /// Page width in points.
    pub(crate) width_pt: f64,
    /// Page height in points.
    pub(crate) height_pt: f64,
}

/// Compact fidelity summary stored in `DocState`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct FidelitySummary {
    /// `"exact"`, `"approximate"`, or `"degraded"`.
    pub(crate) level: String,
    /// Total count of non-native fonts, missing glyphs, and omissions.
    pub(crate) warning_count: usize,
}

/// Summary of the most recent edit or disk reload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct LastChange {
    /// `"agent"`, `"cli"`, `"undo"`, `"restore"`, or `"disk"`.
    pub(crate) source: String,
    /// Optional agent client name.
    pub(crate) client_name: Option<String>,
    /// UTC timestamp (RFC 3339).
    pub(crate) at: String,
    /// 1-based page numbers affected.
    pub(crate) changed_pages: Vec<usize>,
    /// Affected `foffice` element addresses (e.g. `"p12"`).
    pub(crate) changed_addresses: Vec<String>,
    /// Short human-readable summary.
    pub(crate) summary: String,
}

/// Human viewport and selection reported from the browser.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct SelectionState {
    /// 1-based page currently in view.
    pub(crate) page: usize,
    /// Selected element addresses (e.g. `["p12"]`).
    pub(crate) addresses: Vec<String>,
    /// Short text preview of the selection.
    pub(crate) text_preview: Option<String>,
    /// UTC timestamp (RFC 3339).
    pub(crate) updated_at: String,
}

/// Ephemeral session-only annotation attached to element addresses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct Annotation {
    /// Annotation identifier.
    pub(crate) id: String,
    /// Target element addresses (e.g. `["p12"]`).
    pub(crate) addresses: Vec<String>,
    /// User's note text.
    pub(crate) note: String,
    /// Creation UTC timestamp (RFC 3339).
    pub(crate) created_at: String,
}

/// One mounted workspace folder and its `.docx` entries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct FolderState {
    /// Opaque folder ID.
    pub(crate) folder_id: String,
    /// Folder display name.
    pub(crate) name: String,
    /// Short human-readable path label.
    pub(crate) path_label: String,
    /// `"ready"` or `"missing"`.
    pub(crate) status: String,
    /// True when the scan hit its entry cap.
    pub(crate) truncated: bool,
    /// `.docx` files keyed by `doc_id`.
    pub(crate) files: BTreeMap<String, FolderFile>,
}

/// One `.docx` file inside a mounted folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct FolderFile {
    /// Opaque document ID.
    pub(crate) doc_id: String,
    /// Filename.
    pub(crate) name: String,
    /// Path relative to the mounted folder.
    pub(crate) rel_path: String,
    /// Last modified UTC timestamp (RFC 3339).
    pub(crate) modified_at: String,
    /// File size in bytes.
    pub(crate) size_bytes: u64,
}

/// Live activity of one connected MCP agent session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub(crate) struct AgentState {
    /// Session identifier.
    pub(crate) agent_id: String,
    /// Client display name.
    pub(crate) client_name: String,
    /// `"idle"`, `"reading"`, or `"editing"`.
    pub(crate) state: String,
    /// Document currently targeted, if any.
    pub(crate) doc_id: Option<String>,
    /// Short label of the running tool action.
    pub(crate) action: Option<String>,
    /// Last activity UTC timestamp (RFC 3339).
    pub(crate) updated_at: String,
}

/// Transient one-shot UI signal pushed over SSE (never persisted in `AppState`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub(crate) enum Signal {
    /// Requests the browser to switch tabs and scroll to a page/address.
    Focus {
        /// Target document ID.
        doc_id: String,
        /// Optional 1-based page number.
        page: Option<usize>,
        /// Optional element address (e.g. `"p12"`).
        address: Option<String>,
        /// Origin of the focus request (`"cli"` or `"agent"`).
        source: String,
        /// Optional client display name.
        client_name: Option<String>,
    },
    /// Requests a brief highlight pulse over changed element addresses.
    Highlight {
        /// Target document ID.
        doc_id: String,
        /// Document revision the addresses apply to.
        rev: String,
        /// Element addresses to highlight.
        addresses: Vec<String>,
        /// Highlight duration in milliseconds.
        duration_ms: u64,
    },
    /// Requests a non-blocking status toast.
    Toast {
        /// `"info"`, `"warning"`, or `"error"`.
        level: String,
        /// Toast message text.
        message: String,
        /// Optional associated document ID.
        doc_id: Option<String>,
    },
}

/// One sequenced RFC 6902 patch stored in the replay ring.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct SequencedPatch {
    /// Monotonic sequence number.
    pub(crate) seq: u64,
    /// RFC 6902 operations transforming `seq - 1` into `seq`.
    pub(crate) ops: Vec<PatchOp>,
}

/// Message fanned out over the internal SSE broadcast channel.
#[derive(Clone, Debug)]
pub(crate) enum BroadcastMessage {
    /// Durable state patch.
    Patch(SequencedPatch),
    /// Transient one-shot UI signal.
    Signal(Signal),
}

/// Result of querying patch history after a client's `Last-Event-ID`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HistoryError {
    /// Requested sequence fell off the ring buffer; caller must send a fresh `snapshot`.
    Lost,
}

struct StoreInner {
    state: AppState,
    cached_json: Value,
    seq: u64,
    history: VecDeque<SequencedPatch>,
}

/// Thread-safe owner of `AppState`, patch replay ring, and SSE broadcast fan-out.
#[derive(Clone)]
pub(crate) struct StateStore {
    inner: Arc<RwLock<StoreInner>>,
    tx: broadcast::Sender<BroadcastMessage>,
}

impl StateStore {
    /// Creates a new state store seeded with `initial` state at sequence `0`.
    #[must_use]
    pub(crate) fn new(initial: AppState) -> Self {
        // `null` stands for a state that no browser has yet: when `initial` does not serialize,
        // the first update that serializes sends the whole state as one patch.
        let cached_json = serde_json::to_value(&initial).unwrap_or(Value::Null);
        let (tx, _) = broadcast::channel(BROADCAST_CAPACITY);
        Self {
            inner: Arc::new(RwLock::new(StoreInner {
                state: initial,
                cached_json,
                seq: 0,
                history: VecDeque::with_capacity(MAX_PATCH_HISTORY),
            })),
            tx,
        }
    }

    /// Reads `AppState` under the read lock, without a copy of it.
    pub(crate) fn read<R>(&self, read: impl FnOnce(&AppState) -> R) -> R {
        let guard = self
            .inner
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        read(&guard.state)
    }

    /// The sequence number and the JSON of `AppState` at it, read under one lock: the `snapshot`
    /// event of a browser that has no patches to replay. When the state does not serialize, the
    /// JSON is that of the last state that did, which the patches after the sequence number
    /// build on.
    #[must_use]
    pub(crate) fn snapshot_json(&self) -> (u64, String) {
        let guard = self
            .inner
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let json =
            serde_json::to_string(&guard.state).unwrap_or_else(|_| guard.cached_json.to_string());
        (guard.seq, json)
    }

    /// Mutates `AppState`, computes an RFC 6902 diff, appends to the ring buffer, and broadcasts.
    pub(crate) fn update<F, R>(&self, mutate: F) -> R
    where
        F: FnOnce(&mut AppState) -> R,
    {
        let mut guard = self
            .inner
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let result = mutate(&mut guard.state);
        let next_json = match serde_json::to_value(&guard.state) {
            Ok(json) => json,
            Err(error) => {
                // No patch goes out: the browsers keep the last state that serialized, and the
                // next update that serializes sends the whole change from it.
                self.emit_signal(Signal::Toast {
                    level: "error".to_owned(),
                    message: format!("the workspace state cannot be sent to the browser: {error}"),
                    doc_id: None,
                });
                return result;
            }
        };
        let ops = diff_values(&guard.cached_json, &next_json);
        if !ops.is_empty() {
            guard.seq = guard.seq.saturating_add(1);
            guard.cached_json = next_json;
            let patch = SequencedPatch {
                seq: guard.seq,
                ops,
            };
            if guard.history.len() >= MAX_PATCH_HISTORY {
                guard.history.pop_front();
            }
            guard.history.push_back(patch.clone());
            let _ = self.tx.send(BroadcastMessage::Patch(patch));
        }
        result
    }

    /// Broadcasts a transient one-shot signal without altering `AppState` or `seq`.
    pub(crate) fn emit_signal(&self, signal: Signal) {
        let _ = self.tx.send(BroadcastMessage::Signal(signal));
    }

    /// Subscribes to live patches and signals.
    #[must_use]
    pub(crate) fn subscribe(&self) -> broadcast::Receiver<BroadcastMessage> {
        self.tx.subscribe()
    }

    /// Returns patches strictly newer than `last_seq`, or `HistoryError::Lost` when evicted.
    pub(crate) fn patches_after(&self, last_seq: u64) -> Result<Vec<SequencedPatch>, HistoryError> {
        let guard = self
            .inner
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if last_seq > guard.seq {
            return Err(HistoryError::Lost);
        }
        if last_seq == guard.seq {
            return Ok(Vec::new());
        }
        if let Some(first) = guard.history.front()
            && last_seq < first.seq.saturating_sub(1)
        {
            return Err(HistoryError::Lost);
        }
        Ok(guard
            .history
            .iter()
            .filter(|entry| entry.seq > last_seq)
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noop_mutation_preserves_seq() {
        let store = StateStore::new(AppState::default());
        assert_eq!(store.snapshot_json().0, 0);
        store.update(|_| {});
        assert_eq!(store.snapshot_json().0, 0);
    }

    #[test]
    fn checked_ring_replays_recent_patches_and_flags_lost_history() {
        let store = StateStore::new(AppState::default());
        for i in 1..=(MAX_PATCH_HISTORY as u64 + 5) {
            store.update(|s| {
                s.workspace.active_doc_id = Some(format!("doc-{i}"));
            });
        }
        let latest = store.snapshot_json().0;
        assert_eq!(latest, MAX_PATCH_HISTORY as u64 + 5);
        assert_eq!(store.patches_after(0).unwrap_err(), HistoryError::Lost);
        let tail = store.patches_after(latest - 2).expect("tail");
        assert_eq!(tail.len(), 2);
        assert_eq!(tail.last().map(|p| p.seq), Some(latest));
        assert_eq!(store.patches_after(latest).expect("empty").len(), 0);
        assert_eq!(
            store.patches_after(latest + 1).unwrap_err(),
            HistoryError::Lost
        );
    }
}
