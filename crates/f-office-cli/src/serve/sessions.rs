//! Durable hashed per-browser session storage (`browser_sessions.json`).
//!
//! Each `#bootstrap=<token>` exchange mints a unique 256-bit random browser cookie. Only the
//! SHA-256 hash of that cookie is persisted in `$XDG_STATE_HOME/f-office/sessions/<name>/`
//! (`0600` owner-only permissions), so:
//! - Restarting `foffice serve` or rebooting the machine keeps authorized browsers signed in.
//! - Even reading the state file yields zero raw cookies or reusable credentials.
//! - Individual browsers can sign out (`POST /api/auth/logout`) and all sessions can be revoked
//!   with `foffice serve --reset-sessions`.
//! - Passing `--ephemeral` (or running tests) keeps sessions strictly in memory.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::discovery::write_private_bytes_atomic;
use super::security::{ct_eq, random_hex_token};
use crate::http::sha256_hex;
use crate::unix_now_secs;

/// Schema version of `browser_sessions.json`.
const SESSION_FILE_VERSION: u32 = 1;

/// Default lifetime of one durable browser session cookie (30 days).
pub(crate) const BROWSER_SESSION_TTL_SECS: u64 = 30 * 24 * 60 * 60;

/// Maximum concurrent persisted browser sessions per named server session.
const MAX_BROWSER_SESSIONS: usize = 64;

/// Minimum interval between `last_seen_at` disk flushes for the same browser session (1 hour).
const LAST_SEEN_FLUSH_SECS: u64 = 3_600;

/// Filename inside the durable session state directory.
pub(crate) const BROWSER_SESSIONS_FILENAME: &str = "browser_sessions.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SessionFile {
    version: u32,
    sessions: Vec<BrowserSessionRecord>,
}

/// One persisted browser session entry (stores only the SHA-256 hash of the cookie).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BrowserSessionRecord {
    /// Short non-secret identifier (16 hex chars) for diagnostics/revocation.
    pub(crate) id: String,
    /// 64-char hex SHA-256 digest of the raw 256-bit cookie token.
    pub(crate) token_hash: String,
    /// Unix epoch seconds when the session was issued.
    pub(crate) created_at: u64,
    /// Unix epoch seconds when the session expires.
    pub(crate) expires_at: u64,
    /// Unix epoch seconds when the session was last verified.
    pub(crate) last_seen_at: u64,
    /// Optional sanitized client hint derived from `User-Agent`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) label: Option<String>,
}

struct StoreInner {
    sessions: Vec<BrowserSessionRecord>,
}

/// Thread-safe store of active browser session hashes, optionally persisted to a `0600` JSON file.
pub(crate) struct BrowserSessionStore {
    path: Option<PathBuf>,
    ttl_secs: u64,
    inner: Mutex<StoreInner>,
}

impl BrowserSessionStore {
    /// Creates an in-memory-only store (used by `--ephemeral` and unit tests).
    #[must_use]
    pub(crate) fn ephemeral() -> Self {
        Self {
            path: None,
            ttl_secs: BROWSER_SESSION_TTL_SECS,
            inner: Mutex::new(StoreInner {
                sessions: Vec::new(),
            }),
        }
    }

    /// Opens a durable store backed by `path` (or ephemeral when `path` is `None`).
    ///
    /// When `reset` is `true`, any existing persisted sessions are wiped immediately.
    ///
    /// # Errors
    ///
    /// Returns an error if resetting or writing the backing file fails.
    pub(crate) fn open(path: Option<PathBuf>, reset: bool) -> Result<Self, String> {
        let Some(path) = path else {
            return Ok(Self::ephemeral());
        };
        let now = unix_now_secs();
        let mut sessions = if reset {
            Vec::new()
        } else {
            load_sessions(&path)
        };
        let before = sessions.len();
        sessions.retain(|rec| rec.expires_at > now);
        let pruned = sessions.len() != before;
        let store = Self {
            path: Some(path),
            ttl_secs: BROWSER_SESSION_TTL_SECS,
            inner: Mutex::new(StoreInner { sessions }),
        };
        if reset || pruned {
            let guard = store
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            store.persist_locked(&guard.sessions)?;
        }
        Ok(store)
    }

    /// Returns the cookie `Max-Age` in seconds (or `None` for ephemeral session cookies).
    #[must_use]
    pub(crate) fn cookie_max_age(&self) -> Option<u64> {
        self.path.as_ref().map(|_| self.ttl_secs)
    }

    /// Mints a fresh 256-bit random browser cookie, stores only its SHA-256 hash, and returns
    /// the raw cookie value once for `Set-Cookie`.
    ///
    /// # Errors
    ///
    /// Returns an error if OS CSPRNG or durable persistence fails.
    pub(crate) fn issue(&self, user_agent: Option<&str>) -> Result<String, String> {
        self.issue_at(user_agent, unix_now_secs())
    }

    fn issue_at(&self, user_agent: Option<&str>, now: u64) -> Result<String, String> {
        let raw_cookie = random_hex_token()?;
        let id_raw = random_hex_token()?;
        let record = BrowserSessionRecord {
            id: id_raw.chars().take(16).collect(),
            token_hash: sha256_hex(raw_cookie.as_bytes()),
            created_at: now,
            expires_at: now.saturating_add(self.ttl_secs),
            last_seen_at: now,
            label: user_agent.and_then(summarize_user_agent),
        };
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.sessions.retain(|rec| rec.expires_at > now);
        while guard.sessions.len() >= MAX_BROWSER_SESSIONS {
            if let Some((oldest_idx, _)) = guard
                .sessions
                .iter()
                .enumerate()
                .min_by_key(|(_, rec)| rec.last_seen_at)
            {
                guard.sessions.remove(oldest_idx);
            } else {
                break;
            }
        }
        guard.sessions.push(record);
        self.persist_locked(&guard.sessions)?;
        Ok(raw_cookie)
    }

    /// Checks whether `raw_cookie` matches an unexpired stored SHA-256 hash.
    #[must_use]
    pub(crate) fn verify(&self, raw_cookie: &str) -> bool {
        self.verify_at(raw_cookie, unix_now_secs())
    }

    fn verify_at(&self, raw_cookie: &str, now: u64) -> bool {
        let trimmed = raw_cookie.trim();
        if trimmed.len() < 32 {
            return false;
        }
        let candidate_hash = sha256_hex(trimmed.as_bytes());
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut matched_idx = None;
        for (idx, rec) in guard.sessions.iter().enumerate() {
            if rec.expires_at > now && ct_eq(&rec.token_hash, &candidate_hash) {
                matched_idx = Some(idx);
            }
        }
        let Some(idx) = matched_idx else {
            return false;
        };
        if let Some(rec) = guard.sessions.get_mut(idx)
            && now.saturating_sub(rec.last_seen_at) >= LAST_SEEN_FLUSH_SECS
        {
            rec.last_seen_at = now;
            let _ = self.persist_locked(&guard.sessions);
        }
        true
    }

    /// Revokes the single browser session matching `raw_cookie` (used by `POST /api/auth/logout`).
    pub(crate) fn revoke_cookie(&self, raw_cookie: &str) -> bool {
        let trimmed = raw_cookie.trim();
        if trimmed.len() < 32 {
            return false;
        }
        let candidate_hash = sha256_hex(trimmed.as_bytes());
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let before = guard.sessions.len();
        guard
            .sessions
            .retain(|rec| !ct_eq(&rec.token_hash, &candidate_hash));
        let removed = guard.sessions.len() != before;
        if removed {
            let _ = self.persist_locked(&guard.sessions);
        }
        removed
    }

    fn persist_locked(&self, sessions: &[BrowserSessionRecord]) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let payload = SessionFile {
            version: SESSION_FILE_VERSION,
            sessions: sessions.to_vec(),
        };
        let json = serde_json::to_vec_pretty(&payload)
            .map_err(|err| format!("cannot serialize browser sessions: {err}"))?;
        write_private_bytes_atomic(path, &json).map_err(|err| err.to_string())
    }
}

fn load_sessions(path: &PathBuf) -> Vec<BrowserSessionRecord> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    let Ok(file) = serde_json::from_slice::<SessionFile>(&bytes) else {
        return Vec::new();
    };
    if file.version != SESSION_FILE_VERSION {
        return Vec::new();
    }
    file.sessions
}

/// Extracts a concise, non-sensitive browser/OS hint from `User-Agent`.
fn summarize_user_agent(ua: &str) -> Option<String> {
    const BROWSERS: &[(&str, &str)] = &[
        ("Edg/", "Edge"),
        ("Firefox/", "Firefox"),
        ("Chrome/", "Chrome"),
        ("Chromium/", "Chrome"),
        ("Safari/", "Safari"),
    ];
    const OSES: &[(&str, &str)] = &[
        ("Macintosh", "macOS"),
        ("Mac OS X", "macOS"),
        ("iPhone", "iOS"),
        ("iPad", "iOS"),
        ("Windows", "Windows"),
        ("Android", "Android"),
        ("Linux", "Linux"),
    ];
    let ua = ua.trim();
    if ua.is_empty() {
        return None;
    }
    let browser = BROWSERS
        .iter()
        .find_map(|(needle, label)| ua.contains(needle).then_some(*label))
        .unwrap_or("Browser");
    match OSES
        .iter()
        .find_map(|(needle, label)| ua.contains(needle).then_some(*label))
    {
        Some(os) => Some(format!("{browser} on {os}")),
        None => Some(browser.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_hashed_sessions_across_restarts_without_storing_raw_tokens() {
        let tmp = tempfile::tempdir().expect("tmp");
        let path = tmp.path().join(BROWSER_SESSIONS_FILENAME);

        let store1 = BrowserSessionStore::open(Some(path.clone()), false).expect("open 1");
        let cookie_a = store1
            .issue(Some(
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Chrome/131.0",
            ))
            .expect("issue a");
        let cookie_b = store1
            .issue(Some("Mozilla/5.0 (X11; Linux x86_64) Firefox/133.0"))
            .expect("issue b");
        assert_ne!(cookie_a, cookie_b);

        // Raw cookie tokens must NEVER appear on disk; only SHA-256 hashes are stored.
        let disk = fs::read_to_string(&path).expect("read file");
        assert!(!disk.contains(&cookie_a) && !disk.contains(&cookie_b));
        assert!(disk.contains(&sha256_hex(cookie_a.as_bytes())));
        assert!(disk.contains("Chrome on macOS") && disk.contains("Firefox on Linux"));

        // Simulated restart reloads both sessions seamlessly.
        let store2 = BrowserSessionStore::open(Some(path), false).expect("open 2");
        assert!(store2.verify(&cookie_a) && store2.verify(&cookie_b));
    }

    #[test]
    fn revokes_single_browser_or_resets_all_persisted_sessions() {
        let tmp = tempfile::tempdir().expect("tmp");
        let path = tmp.path().join(BROWSER_SESSIONS_FILENAME);

        let store1 = BrowserSessionStore::open(Some(path.clone()), false).expect("open 1");
        let cookie_a = store1.issue(None).expect("issue a");
        let cookie_b = store1.issue(None).expect("issue b");

        assert!(store1.revoke_cookie(&cookie_a));
        let store2 = BrowserSessionStore::open(Some(path.clone()), false).expect("open 2");
        assert!(!store2.verify(&cookie_a) && store2.verify(&cookie_b));

        // `--reset-sessions` wipes all persisted sessions cleanly.
        let store3 = BrowserSessionStore::open(Some(path), true).expect("open reset");
        assert!(!store3.verify(&cookie_b));
    }

    #[test]
    fn prunes_expired_sessions_and_recovers_from_corrupt_file() {
        let tmp = tempfile::tempdir().expect("tmp");
        let path = tmp.path().join(BROWSER_SESSIONS_FILENAME);

        // Corrupt JSON recovers safely as an empty store.
        fs::write(&path, b"{not valid json").expect("write corrupt");
        let store = BrowserSessionStore::open(Some(path.clone()), false).expect("recover");
        let cookie = store.issue_at(None, 1_000).expect("issue");
        assert!(store.verify_at(&cookie, 1_000 + BROWSER_SESSION_TTL_SECS - 1));
        assert!(!store.verify_at(&cookie, 1_000 + BROWSER_SESSION_TTL_SECS));

        // Reloading with current real clock prunes the ancient timestamped session.
        let reloaded = BrowserSessionStore::open(Some(path), false).expect("reload");
        assert!(!reloaded.verify(&cookie));
    }
}
