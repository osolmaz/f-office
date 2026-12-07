//! Transparent stdio <-> Streamable HTTP JSON-RPC bridge for `foffice mcp`.
//!
//! When a compatible `foffice serve` is running for the active session, `foffice mcp` forwards
//! newline-delimited JSON-RPC messages from stdin to `record.mcp_url` with the session's `0600`
//! bearer token and writes each JSON-RPC response back to stdout.
//!
//! If the live server restarts or expires an `Mcp-Session-Id` (HTTP 401/404 or transport error),
//! the proxy transparently reloads `server.json`, replays the saved `initialize` handshake to
//! obtain a fresh session ID, and retries the in-flight request once. Any non-JSON HTTP error is
//! wrapped as a proper JSON-RPC error frame so stdio clients never hang waiting on a reply.

use std::io;
use std::time::Duration;

use serde_json::{Value, json};

use crate::failure::{ErrorKind, Failure};

use super::discovery::{ProbeResult, ServerRecord, probe_session};

/// Runs the stdio-to-HTTP JSON-RPC bridge against `record` until stdin reaches EOF.
///
/// # Errors
///
/// Returns [`ErrorKind::Network`] if an HTTP round-trip fails unexpectedly.
pub(crate) fn run_stdio_proxy(record: &ServerRecord) -> Result<(), Failure> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    proxy_streams(record, &mut reader, &mut writer)
}

/// Bridges newline-delimited JSON-RPC from `reader` to `record.mcp_url` and writes replies to `writer`.
pub(crate) fn proxy_streams(
    record: &ServerRecord,
    reader: &mut dyn io::BufRead,
    writer: &mut dyn io::Write,
) -> Result<(), Failure> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(120)))
        .build()
        .into();
    let mut active = record.clone();
    let mut session_id: Option<String> = None;
    let mut init_request: Option<String> = None;
    let mut line = String::new();

    loop {
        line.clear();
        let read = reader.read_line(&mut line).map_err(|err| {
            Failure::new(
                ErrorKind::InputUnreadable,
                format!("failed reading MCP stdin: {err}"),
            )
        })?;
        if read == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed = serde_json::from_str::<Value>(trimmed).ok();
        let method = parsed
            .as_ref()
            .and_then(|v| v.get("method"))
            .and_then(Value::as_str);
        let request_id = parsed.as_ref().and_then(|v| v.get("id")).cloned();
        let is_initialize = method == Some("initialize");
        if is_initialize {
            init_request = Some(trimmed.to_owned());
        }

        let reply = send_with_reconnect(
            &agent,
            &mut active,
            &mut session_id,
            init_request.as_deref(),
            trimmed,
            is_initialize,
        );

        match reply {
            Ok(http_reply) => {
                emit_http_reply(
                    http_reply.status,
                    &http_reply.content_type,
                    &http_reply.body,
                    request_id.as_ref(),
                    writer,
                )?;
            }
            Err(err_msg) => {
                if let Some(id) = request_id.as_ref() {
                    emit_jsonrpc_error(id, &err_msg, writer)?;
                }
            }
        }
    }
    Ok(())
}

struct HttpReply {
    status: u16,
    content_type: String,
    body: String,
}

fn send_with_reconnect(
    agent: &ureq::Agent,
    active: &mut ServerRecord,
    session_id: &mut Option<String>,
    init_request: Option<&str>,
    payload: &str,
    is_initialize: bool,
) -> Result<HttpReply, String> {
    let first = post_jsonrpc(agent, active, session_id, payload);
    let should_reconnect = match &first {
        Ok(reply) => matches!(reply.status, 401 | 404),
        Err(_) => true,
    };
    if !should_reconnect || is_initialize {
        return first;
    }
    let Some(saved_init) = init_request else {
        return first;
    };
    if reinitialize_session(agent, active, session_id, saved_init).is_err() {
        return first;
    }
    post_jsonrpc(agent, active, session_id, payload)
}

fn reinitialize_session(
    agent: &ureq::Agent,
    active: &mut ServerRecord,
    session_id: &mut Option<String>,
    saved_init: &str,
) -> Result<(), String> {
    if let Ok(ProbeResult::Running(fresh)) = probe_session(&active.session) {
        *active = fresh;
    }
    *session_id = None;
    let init_reply = post_jsonrpc(agent, active, session_id, saved_init)?;
    if init_reply.status >= 400 {
        return Err(format!(
            "MCP re-initialize failed with HTTP {}: {}",
            init_reply.status,
            init_reply.body.trim()
        ));
    }
    let initialized = r#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#;
    let _ = post_jsonrpc(agent, active, session_id, initialized);
    Ok(())
}

fn post_jsonrpc(
    agent: &ureq::Agent,
    active: &ServerRecord,
    session_id: &mut Option<String>,
    payload: &str,
) -> Result<HttpReply, String> {
    let mut req = agent
        .post(&active.mcp_url)
        .header("Authorization", &format!("Bearer {}", active.token))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream");
    if let Some(sid) = session_id.as_deref() {
        req = req.header("Mcp-Session-Id", sid);
    }
    let mut resp = req
        .send(payload.as_bytes())
        .map_err(|err| format!("MCP proxy POST to {} failed: {err}", active.mcp_url))?;
    let status = resp.status().as_u16();
    if let Some(sid) = resp
        .headers()
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.is_empty())
    {
        *session_id = Some(sid.to_owned());
    }
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let body = resp.body_mut().read_to_string().unwrap_or_default();
    Ok(HttpReply {
        status,
        content_type,
        body,
    })
}

fn emit_http_reply(
    status: u16,
    content_type: &str,
    body: &str,
    request_id: Option<&Value>,
    writer: &mut dyn io::Write,
) -> Result<(), Failure> {
    if status >= 400 {
        let trimmed = body.trim();
        let is_jsonrpc = serde_json::from_str::<Value>(trimmed)
            .ok()
            .and_then(|v| v.get("jsonrpc").cloned())
            .is_some();
        if is_jsonrpc {
            return write_json_line(writer, trimmed);
        }
        if let Some(id) = request_id {
            let detail = if trimmed.is_empty() {
                format!("MCP server returned HTTP {status}")
            } else {
                format!("MCP server returned HTTP {status}: {trimmed}")
            };
            return emit_jsonrpc_error(id, &detail, writer);
        }
        return Ok(());
    }
    emit_response_frames(content_type, body, writer)
}

fn emit_jsonrpc_error(
    id: &Value,
    message: &str,
    writer: &mut dyn io::Write,
) -> Result<(), Failure> {
    let payload = json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": -32000,
            "message": message,
        }
    })
    .to_string();
    write_json_line(writer, &payload)
}

fn emit_response_frames(
    content_type: &str,
    body: &str,
    writer: &mut dyn io::Write,
) -> Result<(), Failure> {
    if body.trim().is_empty() {
        return Ok(());
    }
    if content_type.contains("text/event-stream") {
        for raw_line in body.lines() {
            if let Some(payload) = raw_line.strip_prefix("data:") {
                let data = payload.trim();
                if !data.is_empty() {
                    write_json_line(writer, data)?;
                }
            }
        }
        return Ok(());
    }
    write_json_line(writer, body.trim())
}

fn write_json_line(writer: &mut dyn io::Write, payload: &str) -> Result<(), Failure> {
    writeln!(writer, "{payload}")
        .and_then(|()| writer.flush())
        .map_err(|err| {
            Failure::new(
                ErrorKind::OutputUnwritable,
                format!("failed writing MCP stdout: {err}"),
            )
        })
}
