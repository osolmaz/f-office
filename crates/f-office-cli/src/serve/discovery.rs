//! Named session discovery (`server.json` + `server.lock`), liveness probes, and launcher helpers.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::detach::{self, DetachError};
use crate::failure::{ErrorKind, Failure};
use crate::files::{self, FileAccess};
use crate::paths::{CACHE_DIR_ENV, Folders, RUNTIME_DIR_ENV, STATE_DIR_ENV};

/// Integer protocol version checked between `foffice open` / `foffice mcp` and `foffice serve`.
pub(crate) const PROTOCOL_VERSION: u32 = 1;

/// Default session name when neither `--session` nor `FOFFICE_SESSION` is set.
pub(crate) const DEFAULT_SESSION: &str = "default";

/// Default localhost port for `foffice serve`.
pub(crate) const DEFAULT_PORT: u16 = 4190;

/// The `--idle-exit` of a server that `foffice open` starts: it ends after 30 minutes without use.
const SPAWNED_IDLE_EXIT: &str = "30m";

/// Environment variable overriding the default session name.
pub(crate) const SESSION_ENV: &str = "FOFFICE_SESSION";

/// Discovery metadata persisted atomically to `<runtime_dir>/server.json` with `0600` permissions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ServerRecord {
    /// Server protocol version.
    pub(crate) protocol_version: u32,
    /// Running server CLI version.
    pub(crate) version: String,
    /// Named session identifier.
    pub(crate) session: String,
    /// Server OS process ID.
    pub(crate) pid: u32,
    /// Base HTTP URL (e.g. `http://127.0.0.1:4190`).
    pub(crate) url: String,
    /// Streamable HTTP MCP endpoint URL (e.g. `http://127.0.0.1:4190/mcp`).
    pub(crate) mcp_url: String,
    /// Bearer token for MCP and CLI control endpoints (never sent to browsers).
    pub(crate) token: String,
    /// Startup UTC timestamp (RFC 3339).
    pub(crate) started_at: String,
}

/// Public response returned by `GET /api/health`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct HealthReply {
    /// Always `true` while serving.
    pub(crate) ok: bool,
    /// Server CLI version.
    pub(crate) version: String,
    /// Server wire protocol version.
    pub(crate) protocol_version: u32,
    /// Named session.
    pub(crate) session: String,
    /// Server OS process ID.
    pub(crate) pid: u32,
}

/// Outcome of probing an existing session's `server.json`.
#[derive(Debug)]
pub(crate) enum ProbeResult {
    /// No running server found for this session (stale `server.json` cleaned up if present).
    NotRunning,
    /// A compatible live server is listening and verified.
    Running(ServerRecord),
    /// A live server is listening, but its `protocol_version` differs from ours.
    ProtocolMismatch {
        /// Running server version string.
        running_version: String,
        /// Running server protocol version.
        running_protocol: u32,
        /// Running server PID.
        pid: u32,
    },
}

/// Exclusive lock and `server.json` guard owned by a running `foffice serve` instance.
pub(crate) struct SessionGuard {
    _lock: File,
    record_path: PathBuf,
}

impl SessionGuard {
    /// Acquires `server.lock` and atomically publishes `server.json` (`0600` on Unix).
    ///
    /// # Errors
    ///
    /// Returns a failure when another server holds `server.lock` or the directory cannot be written.
    pub(crate) fn acquire(session_dir: &Path, record: &ServerRecord) -> Result<Self, Failure> {
        ensure_private_dir(session_dir)?;
        let lock_path = session_dir.join("server.lock");
        let lock = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|err| io_failure(&lock_path, &err))?;
        lock.try_lock().map_err(|err| {
            Failure::new(
                ErrorKind::Usage,
                format!(
                    "another foffice serve instance already owns session '{}': {err}",
                    record.session
                ),
            )
        })?;
        let record_path = session_dir.join("server.json");
        write_record_atomic(&record_path, record)?;
        Ok(Self {
            _lock: lock,
            record_path,
        })
    }
}

impl Drop for SessionGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.record_path);
    }
}

/// Resolves and validates the session name from `--session`, `FOFFICE_SESSION`, or `"default"`.
///
/// # Errors
///
/// Returns [`ErrorKind::Usage`] when the name is empty or contains disallowed characters.
pub(crate) fn resolve_session_name(explicit: Option<&str>) -> Result<String, Failure> {
    let raw = explicit
        .map(str::to_owned)
        .or_else(|| std::env::var(SESSION_ENV).ok().filter(|v| !v.is_empty()))
        .unwrap_or_else(|| DEFAULT_SESSION.to_owned());
    validate_session_name(&raw)?;
    Ok(raw)
}

/// Checks that `name` contains only `[A-Za-z0-9._-]` and is not `.` or `..`.
pub(crate) fn validate_session_name(name: &str) -> Result<(), Failure> {
    let valid = !name.is_empty()
        && name.len() <= 64
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    if valid {
        return Ok(());
    }
    Err(Failure::new(
        ErrorKind::Usage,
        format!(
            "invalid session name '{name}': use 1..=64 characters from A-Z, a-z, 0-9, '.', '_', '-'"
        ),
    ))
}

/// Returns `<runtime_root>/sessions/<session>`.
///
/// # Errors
///
/// Returns an error if no user runtime or home directory can be determined.
pub(crate) fn session_dir(session: &str) -> Result<PathBuf, Failure> {
    validate_session_name(session)?;
    Ok(runtime_root()?.join("sessions").join(session))
}

/// Returns `<state_root>/sessions/<session>` for durable per-session state (survives reboots).
///
/// # Errors
///
/// Returns an error if no user state or home directory can be determined.
pub(crate) fn session_state_dir(session: &str) -> Result<PathBuf, Failure> {
    validate_session_name(session)?;
    Ok(state_root()?.join("sessions").join(session))
}

fn state_root() -> Result<PathBuf, Failure> {
    Folders::of_process().state().ok_or_else(|| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot determine state directory: set HOME or {STATE_DIR_ENV}"),
        )
    })
}

/// Returns the undo snapshot root directory `<cache_root>/undo`.
///
/// # Errors
///
/// Returns an error if no cache directory can be determined.
pub(crate) fn undo_cache_root() -> Result<PathBuf, Failure> {
    let cache = Folders::of_process().cache().ok_or_else(|| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot determine cache directory: set HOME or {CACHE_DIR_ENV}"),
        )
    })?;
    Ok(cache.join("undo"))
}

fn runtime_root() -> Result<PathBuf, Failure> {
    Folders::of_process().runtime().ok_or_else(|| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot determine runtime directory: set HOME or {RUNTIME_DIR_ENV}"),
        )
    })
}

/// Reads `server.json` for `session` and verifies liveness via `GET /api/health`.
pub(crate) fn probe_session(session: &str) -> Result<ProbeResult, Failure> {
    let dir = session_dir(session)?;
    let record_path = dir.join("server.json");
    let Ok(bytes) = fs::read(&record_path) else {
        return Ok(ProbeResult::NotRunning);
    };
    let Ok(record) = serde_json::from_slice::<ServerRecord>(&bytes) else {
        let _ = fs::remove_file(&record_path);
        return Ok(ProbeResult::NotRunning);
    };
    match check_health(&record.url) {
        Some(health) if health.protocol_version == PROTOCOL_VERSION => {
            Ok(ProbeResult::Running(record))
        }
        Some(health) => Ok(ProbeResult::ProtocolMismatch {
            running_version: health.version,
            running_protocol: health.protocol_version,
            pid: health.pid,
        }),
        None => {
            let _ = fs::remove_file(&record_path);
            Ok(ProbeResult::NotRunning)
        }
    }
}

/// Probes `GET <base_url>/api/health` with a short timeout.
pub(crate) fn check_health(base_url: &str) -> Option<HealthReply> {
    let url = format!("{}/api/health", base_url.trim_end_matches('/'));
    let agent = short_http_agent(Duration::from_millis(800));
    let mut response = agent.get(&url).call().ok()?;
    response.body_mut().read_json::<HealthReply>().ok()
}

/// Calls a JSON POST endpoint on a running `foffice serve` using its bearer token.
///
/// # Errors
///
/// Returns [`ErrorKind::Network`] if the localhost request fails or returns a non-2xx status.
pub(crate) fn post_json<Req: Serialize, Resp: for<'de> Deserialize<'de>>(
    record: &ServerRecord,
    path: &str,
    body: &Req,
) -> Result<Resp, Failure> {
    let url = format!("{}{}", record.url.trim_end_matches('/'), path);
    let agent = short_http_agent(Duration::from_secs(10));
    let mut response = agent
        .post(&url)
        .header("Authorization", &format!("Bearer {}", record.token))
        .send_json(body)
        .map_err(|err| {
            Failure::new(
                ErrorKind::Network,
                format!("request to local foffice server failed ({path}): {err}"),
            )
        })?;
    response.body_mut().read_json::<Resp>().map_err(|err| {
        Failure::new(
            ErrorKind::Network,
            format!("invalid JSON reply from local foffice server ({path}): {err}"),
        )
    })
}

fn short_http_agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into()
}

/// Waits until a freshly spawned `foffice serve` publishes a live `server.json`, up to `timeout`.
///
/// # Errors
///
/// Returns [`ErrorKind::Network`] if the server does not become ready in time.
pub(crate) fn wait_for_server(session: &str, timeout: Duration) -> Result<ServerRecord, Failure> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        match probe_session(session)? {
            ProbeResult::Running(record) => return Ok(record),
            ProbeResult::ProtocolMismatch {
                running_version,
                running_protocol,
                pid,
            } => {
                return Err(Failure::new(
                    ErrorKind::Usage,
                    format!(
                        "running foffice serve (pid {pid}, v{running_version}, protocol \
                         {running_protocol}) is incompatible with this binary (protocol \
                         {PROTOCOL_VERSION}): stop it or use another --session"
                    ),
                ));
            }
            ProbeResult::NotRunning => std::thread::sleep(Duration::from_millis(60)),
        }
    }
    Err(Failure::new(
        ErrorKind::Network,
        format!("timed out waiting for foffice serve (session '{session}') to start"),
    ))
}

/// Spawns a detached `foffice serve --no-open --idle-exit 30m` background process through
/// [`detach::spawn_detached`].
///
/// # Errors
///
/// Returns an error if the current executable cannot be resolved or spawned, and on Windows when
/// the output of this process goes to a pipe, which the server would hold open.
pub(crate) fn spawn_detached_serve(
    session: &str,
    port: Option<u16>,
    allow: &[PathBuf],
    fonts: &[PathBuf],
    no_system_fonts: bool,
) -> Result<(), Failure> {
    let exe = std::env::current_exe().map_err(|err| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot resolve current foffice binary path: {err}"),
        )
    })?;
    let mut args: Vec<OsString> = ["serve", "--session", session, "--no-open"]
        .into_iter()
        .map(OsString::from)
        .collect();
    args.extend(["--idle-exit".into(), SPAWNED_IDLE_EXIT.into()]);
    if let Some(p) = port {
        args.extend(["--port".into(), p.to_string().into()]);
    }
    for dir in allow {
        args.extend(["--allow".into(), dir.into()]);
    }
    for dir in fonts {
        args.extend(["--fonts".into(), dir.into()]);
    }
    if no_system_fonts {
        args.push("--no-system-fonts".into());
    }
    detach::spawn_detached(&exe, &args).map_err(|error| spawn_failure(session, &error))
}

/// The failure of `foffice open` when it cannot start the server of `session`.
fn spawn_failure(session: &str, error: &DetachError) -> Failure {
    match error {
        DetachError::HoldsCallerPipe => Failure::new(
            ErrorKind::Usage,
            format!(
                "foffice open cannot start the server of session '{session}' on Windows while \
                 its output goes to a pipe, because the server would hold the pipe open until it \
                 ends ({SPAWNED_IDLE_EXIT} without use): run `foffice serve --session {session}` \
                 in a terminal of its own, then run foffice open again"
            ),
        ),
        DetachError::Spawn(err) => Failure::new(
            ErrorKind::OutputUnwritable,
            format!("failed to start background foffice serve: {err}"),
        ),
    }
}

/// Opens `url` in the user's default system browser without blocking.
pub(crate) fn open_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    #[cfg(windows)]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/c", "start", "", url]);
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    return Err("opening a browser is not supported on this platform".to_owned());

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("could not launch browser: {err}"))
}

/// Returns the current UTC timestamp formatted as RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`).
#[must_use]
pub(crate) fn now_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format_unix_rfc3339(secs)
}

/// Formats Unix epoch seconds as an RFC 3339 UTC timestamp using civil calendar math.
#[must_use]
pub(crate) fn format_unix_rfc3339(secs: u64) -> String {
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01 -> `(year, month, day)`).
fn civil_from_days(days: u64) -> (i64, u32, u32) {
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = u64::try_from(z.rem_euclid(146_097)).unwrap_or(0);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = i64::try_from(yoe).unwrap_or(0) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (
        year,
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

pub(crate) fn ensure_private_dir(dir: &Path) -> Result<(), Failure> {
    fs::create_dir_all(dir).map_err(|err| io_failure(dir, &err))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

fn write_record_atomic(path: &Path, record: &ServerRecord) -> Result<(), Failure> {
    let json = serde_json::to_vec_pretty(record).map_err(|err| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot serialize server.json: {err}"),
        )
    })?;
    write_private_bytes_atomic(path, &json)
}

/// Atomically writes `bytes` to `path` with `0600` owner-only permissions on Unix.
pub(crate) fn write_private_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)?;
    }
    files::write_atomic(path, bytes, FileAccess::OwnerOnly).map_err(|err| io_failure(path, &err))
}

fn io_failure(path: &Path, err: &std::io::Error) -> Failure {
    Failure::new(
        ErrorKind::OutputUnwritable,
        format!("cannot access {}: {err}", path.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_session_names() {
        assert!(validate_session_name("default").is_ok());
        assert!(validate_session_name("work-2.0_test").is_ok());
        assert!(validate_session_name("").is_err());
        assert!(validate_session_name("..").is_err());
        assert!(validate_session_name("a/b").is_err());
    }

    #[test]
    fn tells_the_caller_of_a_piped_open_to_start_the_server_itself() {
        let failure = spawn_failure("work", &DetachError::HoldsCallerPipe);
        assert_eq!(failure.kind, ErrorKind::Usage);
        let message = failure.to_string();
        assert!(
            message.contains("run `foffice serve --session work`"),
            "{message}"
        );
        assert!(message.contains("pipe"), "{message}");
    }

    #[test]
    fn formats_rfc3339_timestamps() {
        assert_eq!(format_unix_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_unix_rfc3339(1_700_000_000), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn session_guard_locks_writes_and_cleans_up_record() {
        let tmp = tempfile::tempdir().expect("tmp");
        let rec = ServerRecord {
            protocol_version: PROTOCOL_VERSION,
            version: "0.4.2".to_owned(),
            session: "test-sess".to_owned(),
            pid: std::process::id(),
            url: "http://127.0.0.1:4190".to_owned(),
            mcp_url: "http://127.0.0.1:4190/mcp".to_owned(),
            token: "a".repeat(64),
            started_at: now_rfc3339(),
        };
        let guard = SessionGuard::acquire(tmp.path(), &rec).expect("lock");
        let path = tmp.path().join("server.json");
        assert!(path.exists());
        // Second acquisition on the same directory must fail because server.lock is held.
        assert!(SessionGuard::acquire(tmp.path(), &rec).is_err());
        drop(guard);
        assert!(!path.exists());
    }
}
