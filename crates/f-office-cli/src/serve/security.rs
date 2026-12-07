//! Security middleware, credential verification, and `.docx`-only filesystem confinement.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::Read as _;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sha2::{Digest as _, Sha256};

use super::error::ServeError;
use super::sessions::BrowserSessionStore;
use crate::http::lowercase_hex;

/// Cookie name holding the `HttpOnly; SameSite=Strict` browser session token.
pub(crate) const SESSION_COOKIE_NAME: &str = "foffice_session";

/// Lifetime of one single-use `#bootstrap=<token>` launch token in seconds (1 hour).
pub(crate) const BOOTSTRAP_TTL_SECS: u64 = 3600;

/// Lifetime of one single-use `#bootstrap=<token>` launch token (1 hour).
const BOOTSTRAP_TTL: Duration = Duration::from_secs(BOOTSTRAP_TTL_SECS);

/// Maximum number of pending unused bootstrap tokens kept in memory.
const MAX_BOOTSTRAP_TOKENS: usize = 32;

/// Security configuration and live credential store for one `foffice serve` instance.
#[derive(Clone)]
pub(crate) struct SecurityContext {
    /// Expected lowercase `Host` values allowed by the anti-DNS-rebinding check.
    allowed_hosts: Arc<Vec<String>>,
    /// Expected lowercase `Origin` values allowed on same-origin browser requests.
    allowed_origins: Arc<Vec<String>>,
    /// Canonicalized `--allow` directory roots (empty on loopback = any user `.docx`).
    allowed_roots: Arc<Vec<PathBuf>>,
    /// 64-char hex bearer token stored in `server.json` (MCP + CLI auth).
    bearer_token: Arc<String>,
    /// Per-browser hashed session store (durable on disk or ephemeral in memory).
    browser_sessions: Arc<BrowserSessionStore>,
    /// Pending single-use bootstrap tokens mapped to their expiration instant.
    bootstrap_tokens: Arc<Mutex<HashMap<String, Instant>>>,
}

impl SecurityContext {
    /// Constructs a new security context with ephemeral in-memory browser sessions.
    ///
    /// # Errors
    ///
    /// Returns an error if OS CSPRNG fails or a non-loopback bind omits `--allow`.
    #[cfg(test)]
    pub(crate) fn new(
        bind_ip: IpAddr,
        port: u16,
        allowed_roots: Vec<PathBuf>,
        bearer_override: Option<String>,
    ) -> Result<Self, String> {
        Self::new_with_sessions(bind_ip, port, allowed_roots, bearer_override, None, false)
    }

    /// Constructs a new security context with optional durable hashed browser session storage.
    ///
    /// # Errors
    ///
    /// Returns an error if OS CSPRNG fails, session storage cannot be initialized, or a
    /// non-loopback bind omits `--allow`.
    pub(crate) fn new_with_sessions(
        bind_ip: IpAddr,
        port: u16,
        allowed_roots: Vec<PathBuf>,
        bearer_override: Option<String>,
        sessions_path: Option<PathBuf>,
        reset_sessions: bool,
    ) -> Result<Self, String> {
        if !bind_ip.is_loopback() && allowed_roots.is_empty() {
            return Err(
                "refusing to bind on a non-loopback address without at least one --allow directory"
                    .to_owned(),
            );
        }
        let bearer = match bearer_override {
            Some(tok) if tok.len() >= 32 => tok,
            _ => random_hex_token()?,
        };
        let browser_sessions = BrowserSessionStore::open(sessions_path, reset_sessions)?;
        let (hosts, origins) = build_allowed_hosts_and_origins(bind_ip, port);
        Ok(Self {
            allowed_hosts: Arc::new(hosts),
            allowed_origins: Arc::new(origins),
            allowed_roots: Arc::new(allowed_roots),
            bearer_token: Arc::new(bearer),
            browser_sessions: Arc::new(browser_sessions),
            bootstrap_tokens: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Returns the server's bearer token (written to `0600` `server.json`).
    #[must_use]
    pub(crate) fn bearer_token(&self) -> &str {
        &self.bearer_token
    }

    /// Returns the allowed `Host` header values (`host:port`) for this listener.
    #[must_use]
    pub(crate) fn allowed_hosts(&self) -> &[String] {
        &self.allowed_hosts
    }

    /// Mints a single-use bootstrap token (default 1 hour TTL) for opening the browser UI.
    ///
    /// # Errors
    ///
    /// Returns an error if OS randomness fails.
    pub(crate) fn mint_bootstrap_token(&self) -> Result<String, String> {
        let token = random_hex_token()?;
        let now = Instant::now();
        let mut map = self
            .bootstrap_tokens
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        map.retain(|_, exp| *exp > now);
        if map.len() >= MAX_BOOTSTRAP_TOKENS
            && let Some(oldest_key) = map
                .iter()
                .min_by_key(|(_, exp)| **exp)
                .map(|(k, _)| k.clone())
        {
            map.remove(&oldest_key);
        }
        map.insert(token.clone(), now + BOOTSTRAP_TTL);
        Ok(token)
    }

    /// Consumes a valid single-use bootstrap token, mints a unique per-browser cookie, and returns
    /// the `Set-Cookie` header value.
    #[must_use]
    pub(crate) fn exchange_bootstrap(
        &self,
        candidate: &str,
        user_agent: Option<&str>,
        is_https: bool,
    ) -> Option<String> {
        let now = Instant::now();
        let mut map = self
            .bootstrap_tokens
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        map.retain(|_, exp| *exp > now);
        let matched = map.keys().find(|k| ct_eq(k, candidate)).cloned()?;
        map.remove(&matched);
        drop(map);

        let raw_cookie = self.browser_sessions.issue(user_agent).ok()?;
        let mut header =
            format!("{SESSION_COOKIE_NAME}={raw_cookie}; HttpOnly; SameSite=Strict; Path=/");
        if let Some(max_age) = self.browser_sessions.cookie_max_age() {
            let _ = write!(header, "; Max-Age={max_age}");
        }
        if is_https {
            header.push_str("; Secure");
        }
        Some(header)
    }

    /// Revokes the browser session cookie carried in `headers` (if any) and returns an expiring
    /// `Set-Cookie` header value.
    #[must_use]
    pub(crate) fn logout_cookie(&self, headers: &HeaderMap, is_https: bool) -> String {
        if let Some(raw_cookie) = extract_session_cookie(headers) {
            let _ = self.browser_sessions.revoke_cookie(raw_cookie);
        }
        let mut header =
            format!("{SESSION_COOKIE_NAME}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0");
        if is_https {
            header.push_str("; Secure");
        }
        header
    }

    /// Checks whether `headers` carries a valid `Authorization: Bearer <token>`.
    #[must_use]
    pub(crate) fn has_valid_bearer(&self, headers: &HeaderMap) -> bool {
        headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .is_some_and(|tok| ct_eq(tok.trim(), &self.bearer_token))
    }

    /// Checks whether `headers` carries a valid `foffice_session` cookie.
    #[must_use]
    pub(crate) fn has_valid_cookie(&self, headers: &HeaderMap) -> bool {
        extract_session_cookie(headers).is_some_and(|val| self.browser_sessions.verify(val))
    }

    /// Returns whether `host` matches our anti-DNS-rebinding allowlist.
    #[must_use]
    pub(crate) fn is_host_allowed(&self, host: &str) -> bool {
        let lower = host.trim().to_ascii_lowercase();
        self.allowed_hosts.iter().any(|allowed| allowed == &lower)
    }

    /// Returns whether an optional `Origin` header matches our exact server origin.
    #[must_use]
    pub(crate) fn is_origin_allowed(&self, origin: Option<&str>) -> bool {
        let Some(origin) = origin else {
            return true;
        };
        let lower = origin.trim().to_ascii_lowercase();
        self.allowed_origins.iter().any(|allowed| allowed == &lower)
    }

    /// Validates that `path` is a canonical `.docx` file within `--allow` roots (if configured).
    ///
    /// # Errors
    ///
    /// Returns a [`ServeError`] if the path escapes `--allow`, is not `.docx`, or fails OPC check.
    pub(crate) fn validate_existing_docx(&self, path: &Path) -> Result<PathBuf, ServeError> {
        let canonical = std::fs::canonicalize(path)
            .map_err(|err| ServeError::NotFound(format!("cannot access file: {err}")))?;
        self.check_within_allowed_roots(&canonical)?;
        if !has_docx_extension(&canonical) {
            return Err(ServeError::UnsupportedMediaType(
                "only .docx files are permitted".to_owned(),
            ));
        }
        verify_docx_archive(&canonical)?;
        Ok(canonical)
    }

    /// Validates that `path` is a canonical directory within `--allow` roots (if configured).
    ///
    /// # Errors
    ///
    /// Returns a [`ServeError`] if the directory is missing or escapes `--allow`.
    pub(crate) fn validate_directory(&self, path: &Path) -> Result<PathBuf, ServeError> {
        let canonical = std::fs::canonicalize(path)
            .map_err(|err| ServeError::NotFound(format!("cannot access folder: {err}")))?;
        if !canonical.is_dir() {
            return Err(ServeError::BadRequest("path is not a directory".to_owned()));
        }
        self.check_within_allowed_roots(&canonical)?;
        Ok(canonical)
    }

    fn check_within_allowed_roots(&self, canonical: &Path) -> Result<(), ServeError> {
        if self.allowed_roots.is_empty() {
            return Ok(());
        }
        if self
            .allowed_roots
            .iter()
            .any(|root| canonical.starts_with(root))
        {
            return Ok(());
        }
        Err(ServeError::Forbidden(
            "path lies outside the server's --allow directories".to_owned(),
        ))
    }
}

/// Extracts the `foffice_session` cookie value from `Cookie` request headers.
fn extract_session_cookie(headers: &HeaderMap) -> Option<&str> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    let prefix = format!("{SESSION_COOKIE_NAME}=");
    raw.split(';').find_map(|part| {
        let val = part.trim().strip_prefix(&prefix)?.trim();
        (!val.is_empty()).then_some(val)
    })
}

/// Returns whether request headers indicate the client reached this server over HTTPS.
#[must_use]
pub(crate) fn is_https_request(headers: &HeaderMap) -> bool {
    if headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("https"))
    {
        return true;
    }
    headers
        .get(header::FORWARDED)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.to_ascii_lowercase().contains("proto=https"))
}

/// Axum middleware enforcing `Host`, `Origin`, `Sec-Fetch-Site`, and response security headers.
pub(crate) async fn security_headers_middleware(
    State(sec): State<SecurityContext>,
    request: Request,
    next: Next,
) -> Response {
    if let Some(resp) = reject_bad_request_headers(&sec, request.headers(), request.uri().path()) {
        return resp;
    }
    let mut response = next.run(request).await;
    apply_response_headers(response.headers_mut());
    response
}

fn reject_bad_request_headers(
    sec: &SecurityContext,
    headers: &HeaderMap,
    path: &str,
) -> Option<Response> {
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !sec.is_host_allowed(host) {
        return Some(ServeError::Forbidden("disallowed Host header".to_owned()).into_response());
    }
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if !sec.is_origin_allowed(origin) {
        return Some(
            ServeError::Forbidden("cross-origin request blocked".to_owned()).into_response(),
        );
    }
    if (path.starts_with("/api/") || path.starts_with("/mcp"))
        && let Some(site) = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok())
        && site != "same-origin"
        && site != "none"
    {
        return Some(ServeError::Forbidden("cross-site fetch blocked".to_owned()).into_response());
    }
    None
}

fn apply_response_headers(headers: &mut HeaderMap) {
    let pairs = [
        ("cross-origin-opener-policy", "same-origin"),
        ("cross-origin-resource-policy", "same-origin"),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        (
            "content-security-policy",
            "default-src 'self'; img-src 'self' blob: data:; style-src 'self' 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'",
        ),
    ];
    for (name, val) in pairs {
        if let (Ok(k), Ok(v)) = (
            header::HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(val),
        ) {
            headers.insert(k, v);
        }
    }
}

/// Middleware requiring either the browser session cookie OR the bearer token.
pub(crate) async fn require_api_auth(
    State(sec): State<SecurityContext>,
    request: Request,
    next: Next,
) -> Response {
    if sec.has_valid_bearer(request.headers()) || sec.has_valid_cookie(request.headers()) {
        return next.run(request).await;
    }
    ServeError::Unauthorized("authentication required".to_owned()).into_response()
}

/// Middleware requiring strictly the bearer token (never the browser cookie), used for `/mcp`.
pub(crate) async fn require_bearer_auth(
    State(sec): State<SecurityContext>,
    request: Request,
    next: Next,
) -> Response {
    if sec.has_valid_bearer(request.headers()) {
        return next.run(request).await;
    }
    ServeError::Unauthorized("valid bearer token required".to_owned()).into_response()
}

/// Builds the allowed `Host` and `Origin` allowlists for `bind_ip:port`.
fn build_allowed_hosts_and_origins(bind_ip: IpAddr, port: u16) -> (Vec<String>, Vec<String>) {
    let mut hosts = Vec::new();
    if bind_ip.is_loopback() {
        hosts.push(format!("127.0.0.1:{port}"));
        hosts.push(format!("localhost:{port}"));
        hosts.push(format!("[::1]:{port}"));
    } else if bind_ip.is_ipv6() {
        hosts.push(format!("[{bind_ip}]:{port}"));
    } else {
        hosts.push(format!("{bind_ip}:{port}"));
    }
    let origins = hosts.iter().map(|h| format!("http://{h}")).collect();
    (hosts, origins)
}

/// Generates a 64-character lowercase hex string from 32 OS CSPRNG bytes.
///
/// # Errors
///
/// Returns an error if `getrandom` fails.
pub(crate) fn random_hex_token() -> Result<String, String> {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).map_err(|err| format!("OS randomness failed: {err}"))?;
    Ok(lowercase_hex(&buf))
}

/// Constant-time equality comparison for secret tokens.
#[must_use]
pub(crate) fn ct_eq(left: &str, right: &str) -> bool {
    let a = left.as_bytes();
    let b = right.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Computes the 16-char opaque hex `doc_id` (or `folder_id`) of a canonical path.
#[must_use]
pub(crate) fn opaque_id_of(canonical: &Path) -> String {
    let digest = Sha256::digest(canonical.as_os_str().as_encoded_bytes());
    let full = lowercase_hex(&digest);
    full.chars().take(16).collect()
}

/// A validated 64-character lowercase hexadecimal SHA-256 revision identifier.
///
/// Parsing client-supplied revision IDs into this type prevents parent-directory traversal,
/// path separators, or absolute-path substitution when resolving snapshot files under
/// `<undo_root>/<doc_id>/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RevisionId(String);

impl RevisionId {
    /// Parses `raw` as a 64-character lowercase hexadecimal revision identifier.
    ///
    /// # Errors
    ///
    /// Returns `400 Bad Request` when `raw` is not 64 lowercase ASCII hex digits.
    pub(crate) fn parse(raw: &str) -> Result<Self, ServeError> {
        if raw.len() == 64
            && raw
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            Ok(Self(raw.to_owned()))
        } else {
            Err(ServeError::BadRequest(
                "invalid revision identifier".to_owned(),
            ))
        }
    }

    /// Returns the validated revision identifier string.
    #[must_use]
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// Returns whether `path` ends in `.docx` (case-insensitive).
#[must_use]
pub(crate) fn has_docx_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("docx"))
}

/// Verifies that `path` is a readable ZIP archive containing `[Content_Types].xml`.
fn verify_docx_archive(path: &Path) -> Result<(), ServeError> {
    let mut file =
        File::open(path).map_err(|err| ServeError::NotFound(format!("cannot open file: {err}")))?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic).map_err(|_| {
        ServeError::UnsupportedMediaType("file is not a valid .docx archive".to_owned())
    })?;
    if &magic != b"PK\x03\x04" && &magic != b"PK\x05\x06" {
        return Err(ServeError::UnsupportedMediaType(
            "file is not a valid ZIP/.docx package".to_owned(),
        ));
    }
    let file = File::open(path)
        .map_err(|err| ServeError::NotFound(format!("cannot reopen file: {err}")))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| {
        ServeError::UnsupportedMediaType("file is not a readable .docx ZIP package".to_owned())
    })?;
    if archive.by_name("[Content_Types].xml").is_err() {
        return Err(ServeError::UnsupportedMediaType(
            "archive is missing [Content_Types].xml".to_owned(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_loopback_bind_requires_allow_roots() {
        let ip: IpAddr = "0.0.0.0".parse().expect("ip");
        assert!(SecurityContext::new(ip, 4190, Vec::new(), None).is_err());
    }

    #[test]
    fn host_and_origin_reject_dns_rebinding_and_cross_origin() {
        let ip: IpAddr = "127.0.0.1".parse().expect("ip");
        let sec = SecurityContext::new(ip, 4190, Vec::new(), None).expect("sec");
        assert!(sec.is_host_allowed("127.0.0.1:4190"));
        assert!(sec.is_host_allowed("localhost:4190"));
        assert!(!sec.is_host_allowed("evil.com:4190"));
        assert!(!sec.is_host_allowed("127.0.0.1:9999"));
        assert!(sec.is_origin_allowed(None));
        assert!(sec.is_origin_allowed(Some("http://127.0.0.1:4190")));
        assert!(!sec.is_origin_allowed(Some("https://evil.com")));
    }

    #[test]
    fn bootstrap_token_is_single_use_and_cookie_validates() {
        let ip: IpAddr = "127.0.0.1".parse().expect("ip");
        let sec = SecurityContext::new(ip, 4190, Vec::new(), None).expect("sec");
        let boot = sec.mint_bootstrap_token().expect("boot");
        let cookie_hdr = sec
            .exchange_bootstrap(&boot, None, false)
            .expect("first exchange");
        assert!(sec.exchange_bootstrap(&boot, None, false).is_none());
        let mut headers = HeaderMap::new();
        let val = cookie_hdr.split(';').next().unwrap_or("");
        headers.insert(header::COOKIE, HeaderValue::from_str(val).expect("hdr"));
        assert!(sec.has_valid_cookie(&headers));
        assert!(!sec.has_valid_bearer(&headers));
    }

    #[test]
    fn docx_gate_rejects_non_docx_and_fake_zip() {
        let tmp = tempfile::tempdir().expect("tmp");
        let secret = tmp.path().join(".env");
        std::fs::write(&secret, b"API_KEY=123").expect("write");
        let fake = tmp.path().join("fake.docx");
        std::fs::write(&fake, b"not a zip").expect("write");

        let ip: IpAddr = "127.0.0.1".parse().expect("ip");
        let sec = SecurityContext::new(ip, 4190, vec![tmp.path().canonicalize().expect("c")], None)
            .expect("sec");
        assert!(matches!(
            sec.validate_existing_docx(&secret),
            Err(ServeError::UnsupportedMediaType(_))
        ));
        assert!(matches!(
            sec.validate_existing_docx(&fake),
            Err(ServeError::UnsupportedMediaType(_))
        ));
    }
}
