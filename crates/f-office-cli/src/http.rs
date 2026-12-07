//! Shared HTTP client, `User-Agent`, multipart builder, and the SHA-256 and hexadecimal helpers
//! of `foffice report`, `foffice update` and `foffice serve`.

use std::fmt::Write as _;
use std::time::Duration;

use sha2::{Digest as _, Sha256};

use crate::failure::{ErrorKind, Failure};

/// Builds a `User-Agent` header value identifying `foffice` and any detected agent harness.
#[must_use]
pub(crate) fn user_agent(agent_name: Option<&str>) -> String {
    let version = env!("CARGO_PKG_VERSION");
    match agent_name {
        Some(harness) => format!("foffice/{version} agent/{harness}"),
        None => format!("foffice/{version}"),
    }
}

/// Builds a `ureq` agent backed by the OS native TLS stack and platform root certificates.
#[must_use]
pub(crate) fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .into()
}

/// Lowercase 64-character hex SHA-256 digest of `bytes`.
#[must_use]
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    lowercase_hex(&Sha256::digest(bytes))
}

/// `bytes` as lowercase hexadecimal, two digits for each byte.
#[must_use]
pub(crate) fn lowercase_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Maps a `ureq` transport error into a [`Failure`] of [`ErrorKind::Network`].
pub(crate) fn network_error(context: &str, error: &ureq::Error) -> Failure {
    Failure::new(
        ErrorKind::Network,
        format!("{context}: {error}: check your network connection and retry"),
    )
}

/// A simple `multipart/form-data` payload builder without external crate dependencies.
#[derive(Debug)]
pub(crate) struct Multipart {
    boundary: String,
    body: Vec<u8>,
}

impl Multipart {
    /// Starts a new multipart body using a deterministic-length boundary.
    #[must_use]
    pub(crate) fn new(boundary_seed: &str) -> Self {
        let short = &boundary_seed[..boundary_seed.len().min(24)];
        Self {
            boundary: format!("----foffice-{short}"),
            body: Vec::new(),
        }
    }

    /// Appends a plain UTF-8 text field.
    pub(crate) fn text(&mut self, name: &str, value: &str) {
        self.write_boundary();
        let _ = write!(
            self.body_string_mut_adapter(),
            "Content-Disposition: form-data; name=\"{}\"\r\n\r\n",
            escape_quoted(name)
        );
        self.body.extend_from_slice(value.as_bytes());
        self.body.extend_from_slice(b"\r\n");
    }

    /// Appends a binary file field.
    pub(crate) fn file(&mut self, name: &str, filename: &str, content_type: &str, bytes: &[u8]) {
        self.write_boundary();
        let header = format!(
            "Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n\
             Content-Type: {content_type}\r\n\r\n",
            escape_quoted(name),
            escape_quoted(filename),
        );
        self.body.extend_from_slice(header.as_bytes());
        self.body.extend_from_slice(bytes);
        self.body.extend_from_slice(b"\r\n");
    }

    /// Finalizes the payload and returns `(content_type_header, body_bytes)`.
    #[must_use]
    pub(crate) fn finish(mut self) -> (String, Vec<u8>) {
        self.body.extend_from_slice(b"--");
        self.body.extend_from_slice(self.boundary.as_bytes());
        self.body.extend_from_slice(b"--\r\n");
        let content_type = format!("multipart/form-data; boundary={}", self.boundary);
        (content_type, self.body)
    }

    fn write_boundary(&mut self) {
        self.body.extend_from_slice(b"--");
        self.body.extend_from_slice(self.boundary.as_bytes());
        self.body.extend_from_slice(b"\r\n");
    }

    fn body_string_mut_adapter(&mut self) -> ByteWriter<'_> {
        ByteWriter(&mut self.body)
    }
}

/// Minimal `fmt::Write` adapter into a `Vec<u8>`.
struct ByteWriter<'a>(&'a mut Vec<u8>);

impl std::fmt::Write for ByteWriter<'_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

/// Escapes quotes and strips CR/LF so header parameters stay valid.
fn escape_quoted(value: &str) -> String {
    value
        .chars()
        .filter(|ch| *ch != '\r' && *ch != '\n')
        .map(|ch| if ch == '"' { '\'' } else { ch })
        .collect()
}
