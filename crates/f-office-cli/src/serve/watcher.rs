//! Pure-`std`/`tokio` adaptive filesystem watcher (zero `CC0-1.0` dependencies).
//!
//! Polls open `.docx` tabs every 500ms via cheap `metadata()` (`mtime`/`size`) before hashing
//! bytes, and rescans mounted folders every 1.5s to pick up newly created or removed `.docx` files.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use tokio_util::sync::CancellationToken;

use super::docs_pool::DocPool;

/// Poll interval for open document tabs.
const DOC_POLL_INTERVAL: Duration = Duration::from_millis(500);

/// Number of doc-poll ticks between mounted folder rescans (3 * 500ms = 1.5s).
const FOLDER_SCAN_STRIDE: u64 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: Option<SystemTime>,
}

/// Runs the background watcher loop until `shutdown` is cancelled.
pub(crate) async fn run_watcher(pool: DocPool, shutdown: CancellationToken) {
    let mut stamps: HashMap<String, FileStamp> = HashMap::new();
    let mut tick_count: u64 = 0;
    let mut interval = tokio::time::interval(DOC_POLL_INTERVAL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            () = shutdown.cancelled() => break,
            _ = interval.tick() => {
                tick_count = tick_count.wrapping_add(1);
                poll_open_docs(&pool, &mut stamps).await;
                if tick_count.is_multiple_of(FOLDER_SCAN_STRIDE) {
                    poll_mounted_folders(&pool);
                }
            }
        }
    }
}

async fn poll_open_docs(pool: &DocPool, stamps: &mut HashMap<String, FileStamp>) {
    let docs = pool.tracked_open_docs();
    stamps.retain(|id, _| docs.iter().any(|(d, _, _)| d == id));

    for (doc_id, path, write_lock) in docs {
        let Some(current) = read_stamp(&path) else {
            continue;
        };
        let changed = if let Some(prev) = stamps.get(&doc_id) {
            *prev != current
        } else {
            stamps.insert(doc_id.clone(), current);
            false
        };
        if changed {
            stamps.insert(doc_id.clone(), current);
            // An undo, a redo, a restore and an agent's edit write the file and reload it while
            // they hold the document's write lock. Waiting for the lock lets their own reload
            // take the new bytes first, so the file watcher finds no change instead of
            // recording their write as an edit on disk, which would also clear the redo history.
            let _guard = write_lock.lock().await;
            let _ = pool
                .reload_from_disk(&doc_id, "disk", "Updated on disk", Vec::new())
                .await;
        }
    }
}

fn poll_mounted_folders(pool: &DocPool) {
    for (folder_id, path) in pool.tracked_folders() {
        pool.refresh_folder(&folder_id, &path);
    }
}

fn read_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    Some(FileStamp {
        len: meta.len(),
        modified: meta.modified().ok(),
    })
}
