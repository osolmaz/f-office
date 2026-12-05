//! Non-blocking background auto-update scheduler for standalone `foffice` release builds.
//!
//! Checks at most once every 12 hours (1 hour backoff after errors), writes nothing to stdout or
//! stderr, and runs inside a detached child process (`foffice update --background`) so foreground
//! commands experience zero added network latency.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::{origin, swap};
use crate::args;

/// Minimum interval between successful background update checks (12 hours).
const SUCCESS_TTL_SECS: u64 = 12 * 60 * 60;

/// Retry interval after a failed background update check (1 hour).
const FAILURE_BACKOFF_SECS: u64 = 60 * 60;

/// State file stored inside the `foffice` cache folder.
const STATE_FILENAME: &str = "update-state.json";

/// Persisted background update check state.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct UpdateState {
    /// Unix timestamp of the last check attempt or completion.
    pub(crate) last_checked_unix: Option<u64>,
    /// Unix timestamp of the last failed check (cleared on success).
    pub(crate) last_error_unix: Option<u64>,
    /// Most recently observed remote release version.
    pub(crate) last_seen_version: Option<String>,
    /// Set to `true` after a swap so the next startup sweeps `.old-*` leftovers.
    #[serde(default)]
    pub(crate) needs_cleanup: bool,
}

/// Triggers a detached background update check when all safety gates and TTL checks pass.
///
/// Always fails open silently: never prints to stdout or stderr and never interrupts the caller.
pub(crate) fn maybe_trigger_background_update(command: &args::Command) {
    if !command_allows_auto_update(command)
        || !is_auto_update_enabled()
        || !stdio_safe_for_background_spawn()
    {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if !origin::detect_package_manager(&exe).is_standalone() {
        return;
    }
    let Some(dir) = cache_dir() else {
        return;
    };
    let mut state = load_state(&dir);
    if state.needs_cleanup {
        swap::sweep_leftovers(&exe);
        state.needs_cleanup = false;
        let _ = save_state(&dir, &state);
    }
    let now = unix_now();
    if !is_check_due(&state, now) {
        return;
    }
    state.last_checked_unix = Some(now);
    let _ = save_state(&dir, &state);
    spawn_detached_update(&exe);
}

/// Records the outcome of a manual or background update check in `update-state.json`.
pub(crate) fn record_outcome(succeeded: bool, version: Option<&str>, updated: bool) {
    let Some(dir) = cache_dir() else {
        return;
    };
    let now = unix_now();
    let mut state = load_state(&dir);
    state.last_checked_unix = Some(now);
    state.last_error_unix = if succeeded { None } else { Some(now) };
    if let Some(ver) = version {
        state.last_seen_version = Some(ver.to_owned());
    }
    if updated {
        state.needs_cleanup = true;
    }
    let _ = save_state(&dir, &state);
}

fn command_allows_auto_update(command: &args::Command) -> bool {
    match command {
        args::Command::Update(_) => false,
        #[cfg(feature = "mcp")]
        args::Command::Mcp => false,
        _ => true,
    }
}

/// Returns whether background auto-updates are enabled in the current build and environment.
#[must_use]
pub(crate) fn is_auto_update_enabled() -> bool {
    if is_truthy_env("FOFFICE_NO_AUTO_UPDATE") || is_truthy_env("CI") {
        return false;
    }
    option_env!("FOFFICE_RELEASE_BUILD").is_some()
        || std::env::var_os("FOFFICE_RELEASES_URL").is_some_and(|v| !v.is_empty())
}

fn is_truthy_env(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| is_truthy_value(&value))
}

fn is_truthy_value(value: &OsStr) -> bool {
    let Some(text) = value.to_str() else {
        return !value.is_empty();
    };
    let trimmed = text.trim();
    !trimmed.is_empty()
        && !trimmed.eq_ignore_ascii_case("0")
        && !trimmed.eq_ignore_ascii_case("false")
}

/// Returns whether enough time has passed since the last check or failure.
#[must_use]
pub(crate) const fn is_check_due(state: &UpdateState, now: u64) -> bool {
    if let Some(err_at) = state.last_error_unix {
        return now.saturating_sub(err_at) >= FAILURE_BACKOFF_SECS;
    }
    match state.last_checked_unix {
        Some(checked_at) => now.saturating_sub(checked_at) >= SUCCESS_TTL_SECS,
        None => true,
    }
}

/// Resolves the `foffice` cache folder (`FOFFICE_CACHE_DIR`, XDG/HOME on Unix, `LOCALAPPDATA` on
/// Windows).
#[must_use]
pub(crate) fn cache_dir() -> Option<PathBuf> {
    if let Some(override_dir) = origin::env_path("FOFFICE_CACHE_DIR") {
        return Some(override_dir);
    }
    #[cfg(windows)]
    {
        origin::env_path("LOCALAPPDATA").map(|dir| dir.join("foffice"))
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = origin::env_path("XDG_CACHE_HOME") {
            return Some(xdg.join("foffice"));
        }
        origin::env_path("HOME").map(|home| home.join(".cache").join("foffice"))
    }
}

pub(crate) fn load_state(dir: &Path) -> UpdateState {
    let path = dir.join(STATE_FILENAME);
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub(crate) fn save_state(dir: &Path, state: &UpdateState) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let bytes = serde_json::to_vec(state).map_err(std::io::Error::other)?;
    let tmp = dir.join(format!(".{STATE_FILENAME}.{}.tmp", swap::unique_tag()));
    fs::write(&tmp, bytes)?;
    let dest = dir.join(STATE_FILENAME);
    if let Err(error) = fs::rename(&tmp, &dest) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// On Windows, stable safe Rust's `Command::spawn` passes `bInheritHandles = TRUE` until
/// `CommandExt::inherit_handles` stabilizes (rust-lang/rust#146407). When a caller pipes stdout or
/// stderr (e.g. an AI agent or `Command::output()`), a detached child would inherit those pipe
/// write-ends and hold the caller open until the background download ends. Interactive Windows
/// terminals have no pipes and trigger background updates normally.
#[cfg(windows)]
fn stdio_safe_for_background_spawn() -> bool {
    use std::io::IsTerminal as _;
    std::io::stdout().is_terminal() && std::io::stderr().is_terminal()
}

#[cfg(not(windows))]
const fn stdio_safe_for_background_spawn() -> bool {
    true
}

fn spawn_detached_update(exe: &Path) {
    let mut cmd = Command::new(exe);
    cmd.args(["update", "--background"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    configure_detached(&mut cmd);
    let _ = cmd.spawn();
}

#[cfg(unix)]
fn configure_detached(cmd: &mut Command) {
    use std::os::unix::process::CommandExt as _;
    cmd.process_group(0);
}

#[cfg(windows)]
fn configure_detached(cmd: &mut Command) {
    use std::os::windows::process::CommandExt as _;
    // CREATE_NO_WINDOW (0x0800_0000) | CREATE_NEW_PROCESS_GROUP (0x0000_0200).
    cmd.creation_flags(0x0800_0200);
}

#[cfg(not(any(unix, windows)))]
fn configure_detached(_cmd: &mut Command) {}
