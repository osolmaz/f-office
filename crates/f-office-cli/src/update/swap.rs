//! Cross-platform locked, pre-verified, transactional binary replacement for `foffice`.
//!
//! Every update follows the same sequence:
//! 1. Acquire the sibling lockfile (`.foffice-update.lock`).
//! 2. Sweep stale tagged `.old-*` / `.new-*` / `.failed-*` files from earlier runs.
//! 3. Write the new binary to a sibling temp path keeping the executable extension (`.exe` on
//!    Windows) and mark it executable on Unix.
//! 4. Run `<staged> --version` and require exit code 0 plus `foffice <expected_version>`.
//! 5. Swap atomically on Unix, or rename-aside + swap + rollback with 5s lock retries on Windows.

use std::fs::{self, File, OpenOptions, TryLockError};
#[cfg(any(windows, test))]
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::failure::{ErrorKind, Failure};

/// Sibling lockfile name used to serialize concurrent manual and background updates.
pub(crate) const LOCK_FILENAME: &str = ".foffice-update.lock";

/// Maximum wait time for a blocking lock acquisition in manual `foffice update`.
const LOCK_WAIT_TIMEOUT: Duration = Duration::from_secs(10);

/// Polling interval while waiting for the sibling update lock.
const LOCK_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Maximum retry duration for transient Windows file locks (antivirus or indexer).
#[cfg(any(windows, test))]
const RENAME_RETRY_TIMEOUT: Duration = Duration::from_secs(5);

/// Polling interval between transient rename retries.
#[cfg(any(windows, test))]
const RENAME_RETRY_INTERVAL: Duration = Duration::from_millis(100);

/// Result of attempting [`swap_in`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SwapOutcome {
    /// The binary was verified and atomically swapped into place.
    Swapped,
    /// Another updater already held the sibling lockfile (non-blocking background mode).
    LockBusy,
}

/// Held exclusive lock on `.foffice-update.lock`; released automatically on drop.
pub(crate) struct UpdateLock {
    _file: File,
}

/// Generates a process-and-call-unique tag `<pid>-<16-hex>` for temporary and backup files.
#[must_use]
pub(crate) fn unique_tag() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| {
        u64::try_from(d.as_nanos() & u128::from(u64::MAX)).unwrap_or(0)
    });
    let mixed = nanos ^ seq.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    format!("{}-{mixed:016x}", std::process::id())
}

/// Acquires the exclusive sibling lockfile in `dir`.
///
/// When `blocking` is `false`, returns `Ok(None)` immediately if another process holds the lock.
pub(crate) fn acquire_lock(dir: &Path, blocking: bool) -> Result<Option<UpdateLock>, Failure> {
    let lock_path = dir.join(LOCK_FILENAME);
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|error| {
            Failure::new(
                ErrorKind::OutputUnwritable,
                format!("{}: cannot open update lock: {error}", lock_path.display()),
            )
        })?;
    try_acquire_file_lock(file, &lock_path, blocking)
}

fn try_acquire_file_lock(
    file: File,
    lock_path: &Path,
    blocking: bool,
) -> Result<Option<UpdateLock>, Failure> {
    let deadline = Instant::now() + LOCK_WAIT_TIMEOUT;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(UpdateLock { _file: file })),
            Err(TryLockError::WouldBlock) if !blocking => return Ok(None),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(LOCK_POLL_INTERVAL);
            }
            Err(TryLockError::WouldBlock) => {
                return Err(Failure::new(
                    ErrorKind::OutputUnwritable,
                    format!(
                        "{}: another foffice update is already running",
                        lock_path.display()
                    ),
                ));
            }
            Err(TryLockError::Error(error)) => {
                return Err(Failure::new(
                    ErrorKind::OutputUnwritable,
                    format!("{}: cannot lock update file: {error}", lock_path.display()),
                ));
            }
        }
    }
}

/// Removes leftover tagged `.old-*`, `.new-*`, and `.failed-*` files beside `dest`.
///
/// Files still held open by a running Windows process are silently skipped for the next run.
pub(crate) fn sweep_leftovers(dest: &Path) {
    let Some(parent) = dest.parent() else {
        return;
    };
    let Some(exe_name) = dest.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if let Some(name_str) = name.to_str()
            && is_our_leftover(name_str, exe_name)
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Returns whether `candidate` matches a temporary or backup filename created by this updater.
#[must_use]
pub(crate) fn is_our_leftover(candidate: &str, exe_name: &str) -> bool {
    let lower = candidate.to_ascii_lowercase();
    let exe_lower = exe_name.to_ascii_lowercase();
    if lower == format!("{exe_lower}.old") {
        return true;
    }
    if let Some(rest) = lower.strip_prefix(".foffice-new-") {
        let stripped = rest.strip_suffix(".exe").unwrap_or(rest);
        return is_valid_tag(stripped);
    }
    for kind in [".old-", ".failed-"] {
        if let Some(rest) = lower
            .strip_prefix(&exe_lower)
            .and_then(|s| s.strip_prefix(kind))
        {
            return is_valid_tag(rest);
        }
    }
    false
}

fn is_valid_tag(text: &str) -> bool {
    let Some((pid, hex)) = text.split_once('-') else {
        return false;
    };
    !pid.is_empty()
        && pid.bytes().all(|b| b.is_ascii_digit())
        && hex.len() == 16
        && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Builds the sibling staged binary path, preserving `.exe` on Windows so it can be executed.
#[must_use]
pub(crate) fn staged_path(parent: &Path, dest: &Path, tag: &str) -> PathBuf {
    let has_exe = dest
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
    if has_exe {
        parent.join(format!(".foffice-new-{tag}.exe"))
    } else {
        parent.join(format!(".foffice-new-{tag}"))
    }
}

/// Builds a tagged backup/aside path beside `dest`.
#[cfg(any(windows, test))]
#[must_use]
pub(crate) fn aside_path(dest: &Path, kind: &str, tag: &str) -> PathBuf {
    let mut name = dest.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{kind}-{tag}"));
    dest.with_file_name(name)
}

/// Executes `staged --version` and verifies exit code 0 plus `foffice <expected_version>`.
pub(crate) fn verify_staged_binary(staged: &Path, expected_version: &str) -> Result<(), Failure> {
    let output = Command::new(staged)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| {
            Failure::new(
                ErrorKind::Network,
                format!(
                    "downloaded foffice binary failed pre-swap check ({error}); keeping current installation"
                ),
            )
        })?;
    if !output.status.success() {
        return Err(Failure::new(
            ErrorKind::Network,
            format!(
                "downloaded foffice binary exited with {} during pre-swap check; keeping current installation",
                output.status
            ),
        ));
    }
    let got = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let expected = format!("foffice {expected_version}");
    if got != expected {
        return Err(Failure::new(
            ErrorKind::Network,
            format!(
                "downloaded binary reported `{got}` instead of `{expected}`; keeping current installation"
            ),
        ));
    }
    Ok(())
}

/// Locks, sweeps leftovers, stages, runs `--version` pre-swap check, and swaps `binary` into `dest`.
pub(crate) fn swap_in(
    dest: &Path,
    binary: &[u8],
    expected_version: &str,
    blocking_lock: bool,
) -> Result<SwapOutcome, Failure> {
    let parent = dest.parent().ok_or_else(|| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: executable has no parent folder", dest.display()),
        )
    })?;
    let Some(_lock) = acquire_lock(parent, blocking_lock)? else {
        return Ok(SwapOutcome::LockBusy);
    };
    sweep_leftovers(dest);

    let tag = unique_tag();
    let staged = staged_path(parent, dest, &tag);
    write_staged_binary(&staged, binary)?;

    if let Err(error) = verify_staged_binary(&staged, expected_version) {
        let _ = fs::remove_file(&staged);
        return Err(error);
    }

    swap_verified(&staged, dest, &tag)?;
    Ok(SwapOutcome::Swapped)
}

fn write_staged_binary(staged: &Path, binary: &[u8]) -> Result<(), Failure> {
    fs::write(staged, binary).map_err(|error| {
        let _ = fs::remove_file(staged);
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: cannot write updated binary: {error}", staged.display()),
        )
    })?;
    set_executable_mode(staged)
}

#[cfg(unix)]
fn set_executable_mode(path: &Path) -> Result<(), Failure> {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).map_err(|error| {
        let _ = fs::remove_file(path);
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: cannot mark executable: {error}", path.display()),
        )
    })
}

#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the version of Unix, which can fail"
)]
fn set_executable_mode(_path: &Path) -> Result<(), Failure> {
    Ok(())
}

fn swap_verified(staged: &Path, dest: &Path, tag: &str) -> Result<(), Failure> {
    #[cfg(windows)]
    {
        swap_with_backup(staged, dest, tag, retry_rename)
    }
    #[cfg(not(windows))]
    {
        let _ = tag;
        fs::rename(staged, dest).map_err(|error| {
            let _ = fs::remove_file(staged);
            Failure::new(
                ErrorKind::OutputUnwritable,
                format!("{}: cannot replace binary: {error}", dest.display()),
            )
        })
    }
}

/// Two-step move-aside + replace + rollback swap (used in production on Windows and tested across
/// all platforms).
#[cfg(any(windows, test))]
pub(crate) fn swap_with_backup(
    staged: &Path,
    dest: &Path,
    tag: &str,
    mut rename_fn: impl FnMut(&Path, &Path) -> io::Result<()>,
) -> Result<(), Failure> {
    let old = dest.exists().then(|| aside_path(dest, "old", tag));
    if let Some(old_path) = &old
        && let Err(error) = rename_fn(dest, old_path)
    {
        let _ = fs::remove_file(staged);
        return Err(Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: cannot move existing binary: {error}", dest.display()),
        ));
    }
    if let Err(error) = rename_fn(staged, dest) {
        let _ = fs::remove_file(staged);
        return Err(rollback_old(dest, old.as_deref(), &mut rename_fn, &error));
    }
    Ok(())
}

#[cfg(any(windows, test))]
fn rollback_old(
    dest: &Path,
    old: Option<&Path>,
    rename_fn: &mut impl FnMut(&Path, &Path) -> io::Result<()>,
    swap_error: &io::Error,
) -> Failure {
    if let Some(old_path) = old
        && let Err(restore_error) = rename_fn(old_path, dest)
    {
        return Failure::new(
            ErrorKind::OutputUnwritable,
            format!(
                "{}: cannot replace binary ({swap_error}); rollback from {} also failed ({restore_error})",
                dest.display(),
                old_path.display()
            ),
        );
    }
    Failure::new(
        ErrorKind::OutputUnwritable,
        format!(
            "{}: cannot replace binary ({swap_error}); previous installation restored",
            dest.display()
        ),
    )
}

#[cfg(any(windows, test))]
pub(crate) fn retry_rename(from: &Path, to: &Path) -> io::Result<()> {
    let deadline = Instant::now() + RENAME_RETRY_TIMEOUT;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(error) if Instant::now() < deadline && is_transient_rename_error(&error) => {
                std::thread::sleep(RENAME_RETRY_INTERVAL);
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(any(windows, test))]
fn is_transient_rename_error(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock
    ) || matches!(error.raw_os_error(), Some(5 | 32 | 33))
}
