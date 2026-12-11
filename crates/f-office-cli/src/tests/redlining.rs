//! Integration tests for `foffice edit --track-changes`, `foffice redline`,
//! `foffice read --revisions --comments`, `foffice convert --markup` and its default, and MCP
//! parity.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{ErrorKind, foffice, paragraph, text, write_checked_docx};

fn json_run(args: &[&str]) -> Value {
    let mut all = args.to_vec();
    all.extend(["--format", "json"]);
    let ran = foffice(&all);
    assert_eq!(ran.code, 0, "stderr: {}", ran.stderr);
    serde_json::from_str(&ran.stdout).unwrap()
}

fn write_tracked_sample(dir: &Path) -> PathBuf {
    let v1 = write_checked_docx(
        dir,
        "v1.docx",
        &format!(
            "{}{}",
            paragraph("", "Payment is due within 30 days."),
            paragraph("", "Governing law is New York.")
        ),
    );
    let edits = dir.join("edits.json");
    std::fs::write(
        &edits,
        r#"[
            {"op": "replace", "at": "p1", "text": "30 days", "value": "45 business days"},
            {"op": "add", "at": "p2", "text": "New York", "comment": {"value": "Verify venue."}}
        ]"#,
    )
    .unwrap();
    let out = dir.join("tracked.docx");
    let reply = json_run(&[
        "edit",
        text(&v1),
        text(&edits),
        "--track-changes",
        "--author",
        "Alice",
        "--date",
        "2026-12-07T09:00:00Z",
        "--enable-track-revisions",
        "--out",
        text(&out),
    ]);
    assert_eq!(reply["written"], true);
    assert_eq!(reply["edits"], 2);
    out
}

#[test]
fn edit_track_changes_requires_author() {
    let dir = tempfile::tempdir().unwrap();
    let v1 = write_checked_docx(dir.path(), "v1.docx", &paragraph("", "Term is 30 days."));
    let replace_only = dir.path().join("replace.json");
    std::fs::write(
        &replace_only,
        r#"[{"op": "replace", "at": "p1", "text": "30 days", "value": "45 days"}]"#,
    )
    .unwrap();
    let out = dir.path().join("tracked.docx");
    let fail = foffice(&[
        "edit",
        text(&v1),
        text(&replace_only),
        "--track-changes",
        "--out",
        text(&out),
    ]);
    assert_eq!(fail.code, ErrorKind::Usage.code());
}

#[test]
fn read_revisions_comments_json_and_address_filter() {
    let dir = tempfile::tempdir().unwrap();
    let out = write_tracked_sample(dir.path());

    let review = json_run(&["read", text(&out), "--revisions", "--comments"]);
    assert_eq!(review["revisions"].as_array().unwrap().len(), 2);
    assert_eq!(review["revisions"][0]["author"], "Alice");
    assert_eq!(review["comments"].as_array().unwrap().len(), 1);
    assert_eq!(review["comments"][0]["anchor_text"], "New York");
    assert_eq!(review["comments"][0]["resolved"], false);

    let p2_only = json_run(&[
        "read",
        text(&out),
        "--revisions",
        "--comments",
        "--at",
        "p2",
    ]);
    assert_eq!(p2_only["revisions"], json!([]));
    assert_eq!(p2_only["comments"].as_array().unwrap().len(), 1);
}

#[test]
fn read_revisions_comments_formats_and_part_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let out = write_tracked_sample(dir.path());

    for fmt in ["human", "agent", "quiet"] {
        let ran = foffice(&[
            "read",
            text(&out),
            "--revisions",
            "--comments",
            "--format",
            fmt,
        ]);
        assert_eq!(ran.code, 0, "{fmt}: {}", ran.stderr);
        assert_ne!(ran.stdout, "");
    }

    let bad = foffice(&[
        "read",
        text(&out),
        "--revisions",
        "--part",
        "word/document.xml",
        "--at",
        "w:document/w:body/w:p[1]",
    ]);
    assert_eq!(bad.code, ErrorKind::Usage.code());
}

fn convert_pdf_mode(docx: &Path, dir: &Path, mode: &str) -> Vec<u8> {
    let pdf = dir.join(format!("{mode}.pdf"));
    let ran = foffice(&[
        "convert",
        text(docx),
        "--to",
        "pdf",
        "--markup",
        mode,
        "--out",
        text(&pdf),
    ]);
    assert_eq!(ran.code, 0, "{mode}: {}", ran.stderr);
    let bytes = std::fs::read(&pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    bytes
}

#[test]
fn redline_command_and_convert_markup_modes() {
    let dir = tempfile::tempdir().unwrap();
    let v1 = write_checked_docx(
        dir.path(),
        "v1.docx",
        &paragraph("", "Liability is capped at $100,000."),
    );
    let v2 = write_checked_docx(
        dir.path(),
        "v2.docx",
        &paragraph("", "Liability is capped at $250,000."),
    );
    let out = dir.path().join("redline.docx");

    let reply = json_run(&[
        "redline",
        text(&v1),
        text(&v2),
        "--author",
        "Legal AI",
        "--date",
        "2026-12-07T10:00:00Z",
        "--enable-track-revisions",
        "--out",
        text(&out),
    ]);
    assert!(reply["revisions"].as_u64().unwrap() >= 2);
    assert_eq!(reply["pages"], 1);

    let exists = foffice(&[
        "redline",
        text(&v1),
        text(&v2),
        "--author",
        "Legal AI",
        "--out",
        text(&out),
    ]);
    assert_eq!(exists.code, ErrorKind::OutputExists.code());

    let none_bytes = convert_pdf_mode(&out, dir.path(), "none");
    let _simple_bytes = convert_pdf_mode(&out, dir.path(), "simple");
    let all_bytes = convert_pdf_mode(&out, dir.path(), "all");
    let orig_bytes = convert_pdf_mode(&out, dir.path(), "original");
    assert_ne!(none_bytes, all_bytes);
    assert_ne!(none_bytes, orig_bytes);
}

/// The first page of `docx` as a PNG image, with `markup` as the arguments of the markup mode
/// (none for the default).
fn first_page_png(docx: &Path, dir: &Path, name: &str, markup: &[&str]) -> Vec<u8> {
    let outdir = dir.join(name);
    let mut args = vec![
        "convert",
        text(docx),
        "--to",
        "png",
        "--pages",
        "1",
        "--outdir",
        text(&outdir),
    ];
    args.extend_from_slice(markup);
    let ran = foffice(&args);
    assert_eq!(ran.code, 0, "{name}: {}", ran.stderr);
    let mut pages: Vec<PathBuf> = std::fs::read_dir(&outdir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(pages.len(), 1, "{name}: {pages:?}");
    std::fs::read(pages.remove(0)).unwrap()
}

#[test]
fn convert_shows_all_markup_by_default_as_word_saves_a_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let tracked = write_tracked_sample(dir.path());
    let default = first_page_png(&tracked, dir.path(), "default", &[]);
    let all = first_page_png(&tracked, dir.path(), "all", &["--markup", "all-markup"]);
    let none = first_page_png(&tracked, dir.path(), "none", &["--markup", "no-markup"]);
    assert_eq!(default, all);
    assert_ne!(default, none);
}

#[cfg(feature = "mcp")]
#[tokio::test]
async fn mcp_redline_review_and_markup_match_cli() {
    use std::sync::Arc;

    use rmcp::ServiceExt as _;
    use rmcp::model::{CallToolRequestParams, ClientConfig, ProtocolVersion};

    use crate::Environment;
    use crate::context::{Context, GlobalOptions};
    use crate::mcp::Server;
    use crate::tools::{DocumentTool, ToolAccess};

    let dir = tempfile::tempdir().unwrap();
    let v1 = write_checked_docx(dir.path(), "v1.docx", &paragraph("", "Term is 30 days."));
    let v2 = write_checked_docx(dir.path(), "v2.docx", &paragraph("", "Term is 60 days."));
    let out = dir.path().join("mcp-redline.docx");

    let access_args = json!({
        "original": text(&v1),
        "revised": text(&v2),
        "out": text(&out),
        "author": "Counsel"
    });
    let access = DocumentTool::Redline
        .access(access_args.as_object().unwrap())
        .unwrap();
    assert_eq!(
        access,
        ToolAccess::Writes {
            target: out.clone(),
            dry_run: false,
            addresses: Vec::new(),
        }
    );

    let ctx = Context::new(
        GlobalOptions {
            fonts: vec![PathBuf::from(super::TEST_FONTS)],
            no_system_fonts: true,
            allow: vec![dir.path().to_path_buf()],
            ..GlobalOptions::default()
        },
        &Environment::empty(),
    )
    .unwrap();
    let (server_end, client_end) = tokio::io::duplex(1 << 20);
    let server = Server::new(Arc::new(ctx)).unwrap();
    tokio::spawn(async move {
        if let Ok(running) = server.serve(server_end).await {
            let _ = running.waiting().await;
        }
    });
    let client = ClientConfig::default()
        .with_protocol_version(ProtocolVersion::V_2025_11_25)
        .serve(client_end)
        .await
        .unwrap();

    let call = |tool: &str, args: Value| {
        let map = args.as_object().unwrap().clone();
        CallToolRequestParams::new(tool.to_owned()).with_arguments(map)
    };

    let red = client
        .call_tool(call("redline", access_args))
        .await
        .unwrap();
    assert_eq!(red.is_error, Some(false));
    assert!(
        red.structured_content.unwrap()["revisions"]
            .as_u64()
            .unwrap()
            >= 2
    );

    let read_rev = client
        .call_tool(call(
            "read",
            json!({ "file": text(&out), "revisions": true, "comments": true }),
        ))
        .await
        .unwrap();
    assert_eq!(read_rev.is_error, Some(false));
    let review_json = read_rev.structured_content.unwrap();
    assert_eq!(review_json["revisions"].as_array().unwrap().len(), 2);
    assert_eq!(review_json["comments"], json!([]));

    // The page images of all markup, of the default and of no markup.
    let mut images = Vec::new();
    for mode in [Some("all-markup"), None, Some("no-markup")] {
        let mut args = json!({ "file": text(&out), "to": "png" });
        if let Some(mode) = mode {
            args["markup_mode"] = json!(mode);
        }
        let conv = client.call_tool(call("convert", args)).await.unwrap();
        assert_eq!(conv.is_error, Some(false));
        images.push(serde_json::to_value(&conv.content).unwrap());
    }
    assert_eq!(images[1], images[0]);
    assert_ne!(images[1], images[2]);

    client.cancel().await.unwrap();
}
