//! Tests of `foffice report`, `foffice update`, and agent-harness `User-Agent` detection, using
//! local loopback TCP servers (zero external network traffic).

use std::io::Write as _;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use flate2::Compression;
use flate2::write::GzEncoder;

use super::{Environment, ErrorKind, foffice, has, run_with, text, two_pages, write_docx};
use crate::args::UpdateArgs;
use crate::http;
use crate::update;

/// Records one HTTP request received by the loopback test server.
#[derive(Debug, Clone)]
struct RecordedRequest {
    head: String,
    body: Vec<u8>,
}

/// Spawns a tiny HTTP/1.1 server that serves `responses` in order and captures each request.
fn start_fake_server(
    responses: Vec<(u16, String, Vec<u8>)>,
) -> (
    String,
    Arc<Mutex<Vec<RecordedRequest>>>,
    thread::JoinHandle<()>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let captured = Arc::new(Mutex::new(Vec::new()));
    let captured_bg = Arc::clone(&captured);

    let handle = thread::spawn(move || {
        for (status, content_type, body) in responses {
            let (mut stream, _) = listener.accept().unwrap();
            let req = read_http_request(&mut stream);
            captured_bg.lock().unwrap().push(req);
            let reply = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        }
    });

    (format!("http://{addr}"), captured, handle)
}

fn parse_content_length(head: &str) -> usize {
    head.lines()
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse().ok())
                .flatten()
        })
        .unwrap_or(0)
}

fn read_http_request(stream: &mut impl std::io::Read) -> RecordedRequest {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let mut header_end = None;
    let mut content_length = 0usize;
    loop {
        let n = stream.read(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n")
        {
            header_end = Some(pos + 4);
            content_length = parse_content_length(&String::from_utf8_lossy(&raw[..pos]));
        }
        if let Some(end) = header_end
            && raw.len() >= end + content_length
        {
            break;
        }
    }
    let end = header_end.unwrap_or(raw.len());
    RecordedRequest {
        head: String::from_utf8_lossy(&raw[..end]).into_owned(),
        body: raw[end..].to_vec(),
    }
}

fn assert_report_reply(reply: &serde_json::Value, endpoint: &str) {
    assert_eq!(
        (
            reply["id"].as_str(),
            reply["access_mode"].as_str(),
            reply["view_url"].as_str(),
            reply["manage_url"].as_str(),
            reply["page_count"].as_u64(),
            reply["status"].as_str(),
            reply["word_producer"].as_str(),
        ),
        (
            Some("0194abcd-0000"),
            Some("public_link"),
            Some(format!("{endpoint}/check/0194abcd-0000").as_str()),
            Some(format!("{endpoint}/check/0194abcd-0000#token=chk_test_token").as_str()),
            Some(2),
            Some("ready"),
            Some("16.0.20625.20174"),
        ),
    );
    assert!((reply["ink_similarity"].as_f64().unwrap() - 0.9925).abs() < 1e-6);
}

fn assert_report_requests(reqs: &[RecordedRequest]) {
    assert_eq!(reqs.len(), 2);
    has(&reqs[0].head, "POST /api/checks HTTP/1.1");
    has(&reqs[0].head.to_lowercase(), "agent/cursor");
    let post_body = String::from_utf8_lossy(&reqs[0].body);
    has(&post_body, "name=\"document\"; filename=\"contract.docx\"");
    has(&post_body, "name=\"access_mode\"\r\n\r\npublic_link");
    has(&post_body, "name=\"affected_pages\"\r\n\r\n2");
    has(&post_body, "name=\"issue_note\"\r\n\r\nTable splits early");
    has(&reqs[1].head, "GET /api/checks/0194abcd-0000 HTTP/1.1");
    has(
        &reqs[1].head.to_lowercase(),
        "x-manage-token: chk_test_token",
    );
}

#[test]
fn report_uploads_multipart_form_with_agent_user_agent_and_polls_when_wait_is_set() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "contract.docx", &two_pages());

    let created = serde_json::json!({
        "id": "0194abcd-0000",
        "manage_token": "chk_test_token",
        "access_mode": "public_link"
    })
    .to_string();
    let polled = serde_json::json!({
        "reference": { "status": "ready", "word_producer": "16.0.20625.20174" },
        "runs": [{ "status": "ready", "overall_ink_similarity": 0.9925 }]
    })
    .to_string();

    let (endpoint, captured, handle) = start_fake_server(vec![
        (201, "application/json".into(), created.into_bytes()),
        (200, "application/json".into(), polled.into_bytes()),
    ]);

    let env = Environment {
        agent: true,
        agent_name: Some(String::from("cursor")),
        system_fonts: Vec::new(),
    };
    let ran = run_with(
        &env,
        &[
            "report",
            text(&file),
            "--pages",
            "2",
            "--note",
            "Table splits early",
            "--access",
            "public-link",
            "--wait",
            "--endpoint",
            &endpoint,
            "--format",
            "json",
            "--fonts",
            super::TEST_FONTS,
            "--no-system-fonts",
        ],
    );
    handle.join().unwrap();

    assert_eq!(ran.code, 0, "stderr: {}", ran.stderr);
    let reply: serde_json::Value = serde_json::from_str(&ran.stdout).unwrap();
    assert_report_reply(&reply, &endpoint);
    assert_report_requests(&captured.lock().unwrap());
}

#[test]
fn report_maps_http_errors_to_network_exit_code_and_enforces_allow() {
    let dir = tempfile::tempdir().unwrap();
    let allowed = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "contract.docx", &two_pages());

    let blocked = foffice(&["report", text(&file), "--allow", text(allowed.path())]);
    assert_eq!(blocked.code, ErrorKind::PathNotAllowed.code());

    let (endpoint, _captured, handle) = start_fake_server(vec![(
        429,
        "application/json".into(),
        br#"{"message":"Daily submission limit reached."}"#.to_vec(),
    )]);
    let failed = foffice(&["report", text(&file), "--endpoint", &endpoint]);
    handle.join().unwrap();
    assert_eq!(failed.code, ErrorKind::Network.code());
    has(&failed.stderr, "Daily submission limit reached.");
}

/// Builds a tiny valid ustar `.tar.gz` archive containing `./foffice` with `payload`.
fn make_tar_gz(entry_name: &str, payload: &[u8]) -> Vec<u8> {
    let mut tar = Vec::new();
    let mut header = [0u8; 512];
    let name_bytes = entry_name.as_bytes();
    header[..name_bytes.len()].copy_from_slice(name_bytes);
    header[100..108].copy_from_slice(b"0000755\0");
    header[108..116].copy_from_slice(b"0000000\0");
    header[116..124].copy_from_slice(b"0000000\0");
    let size_octal = format!("{:011o}\0", payload.len());
    header[124..136].copy_from_slice(size_octal.as_bytes());
    header[136..148].copy_from_slice(b"00000000000\0");
    header[148..156].fill(b' ');
    header[156] = b'0';
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let checksum: u32 = header.iter().map(|b| u32::from(*b)).sum();
    let chk = format!("{checksum:06o}\0 ");
    header[148..156].copy_from_slice(chk.as_bytes());
    tar.extend_from_slice(&header);
    tar.extend_from_slice(payload);
    let pad = (512 - (payload.len() % 512)) % 512;
    tar.resize(tar.len() + pad, 0);
    tar.resize(tar.len() + 1024, 0);

    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&tar).unwrap();
    gz.finish().unwrap()
}

#[test]
fn update_verifies_sha256_unpacks_tar_gz_and_replaces_binary() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("foffice");
    std::fs::write(&dest, b"old-binary").unwrap();

    let new_bin = b"#!/bin/sh\necho foffice 0.9.0\n";
    let archive = make_tar_gz("./foffice", new_bin);
    let sha = http::sha256_hex(&archive);
    let sums = format!(
        "{sha}  foffice-v0.9.0-aarch64-unknown-linux-gnu.tar.gz\n\
         0000000000000000000000000000000000000000000000000000000000000000  foffice-v0.9.0-x86_64-pc-windows-msvc.zip\n"
    );

    let (base_url, _captured, handle) = start_fake_server(vec![
        (200, "text/plain".into(), sums.into_bytes()),
        (200, "application/gzip".into(), archive),
    ]);

    let args = UpdateArgs {
        check: false,
        tag: None,
        refresh_skill: false,
    };
    let result = update::execute_update(
        &base_url,
        "aarch64-unknown-linux-gnu",
        "0.4.0",
        &args,
        &dest,
        "foffice/0.4.0",
    )
    .unwrap();
    handle.join().unwrap();

    assert!(result.updated);
    assert_eq!(result.target_version, "0.9.0");
    assert_eq!(std::fs::read(&dest).unwrap(), new_bin);
}

#[test]
fn update_rejects_sha256_mismatch_without_modifying_binary() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("foffice");
    std::fs::write(&dest, b"original-binary").unwrap();

    let archive = make_tar_gz("./foffice", b"tampered");
    let sums = "deadbeef00000000000000000000000000000000000000000000000000000000  foffice-v0.9.0-aarch64-unknown-linux-gnu.tar.gz\n";

    let (base_url, _captured, handle) = start_fake_server(vec![
        (200, "text/plain".into(), sums.as_bytes().to_vec()),
        (200, "application/gzip".into(), archive),
    ]);

    let args = UpdateArgs {
        check: false,
        tag: None,
        refresh_skill: false,
    };
    let err = update::execute_update(
        &base_url,
        "aarch64-unknown-linux-gnu",
        "0.4.0",
        &args,
        &dest,
        "foffice/0.4.0",
    )
    .unwrap_err();
    handle.join().unwrap();

    assert_eq!(err.kind, ErrorKind::Network);
    assert_eq!(std::fs::read(&dest).unwrap(), b"original-binary");
}
