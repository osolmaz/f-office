//! Tests of the base tools on a host without a file system: what a call needs of its host,
//! calls on the files and folders that the host gives, with and without the host's fonts, and
//! the HTTP requests that a call gives the host to send.

use std::fmt::Display;
use std::path::PathBuf;
use std::time::Duration;

use f_office::HyphenationPatterns;
use f_office_docx::testing::{self, WordParts as _};

use super::{TEST_FONTS, paragraph, two_pages};
use crate::output::Notes;
use crate::{
    HttpRequest, HttpResponse, ToolBlock, ToolCall, ToolCallError, ToolExchange, ToolFile,
    ToolFiles, ToolLayout, ToolNeeds, ToolResult, call_tool, tool_needs,
};

/// Notes that keep nothing.
struct Quiet;

impl Notes for Quiet {
    fn warning(&mut self, _kind: &str, _text: &dyn Display, _count: u32) {}
}

/// The media type of a DOCX file.
const DOCX_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

/// The bytes of a DOCX file of `body`, whose package `check` finds no fault in.
fn docx(body: &str) -> Vec<u8> {
    (testing::docx(body).plain_styles())
        .part(testing::CONTENT_TYPES_PART, testing::CONTENT_TYPES)
        .zip()
        .unwrap()
}

/// The files of a call that reads the file `path` with `bytes`.
fn files(path: &str, bytes: Vec<u8>) -> ToolFiles {
    let mut files = ToolFiles::new();
    files.files.push(ToolFile::new(path, bytes));
    files
}

/// The layout of a host with the test fonts.
fn layout() -> ToolLayout {
    let fonts = crate::fonts::load(&[PathBuf::from(TEST_FONTS)], &[], &mut Quiet).unwrap();
    ToolLayout::new(fonts, HyphenationPatterns::embedded())
}

/// The structured content of a result that succeeded.
fn reply(result: &ToolResult) -> serde_json::Value {
    assert!(!result.failed, "{}", result.text);
    serde_json::from_str(&result.text).unwrap()
}

/// The result of a call that is done.
fn done(call: ToolCall) -> ToolResult {
    match call {
        ToolCall::Done(result) => result,
        other @ ToolCall::Waiting(_) => panic!("a call that is done: {other:?}"),
    }
}

/// The exchange of a call that waits for the response of a request.
fn waiting(call: ToolCall) -> ToolExchange {
    match call {
        ToolCall::Waiting(exchange) => exchange,
        ToolCall::Done(result) => panic!("a call that waits: {result:?}"),
    }
}

/// The result of a call of `name` with `arguments` on `files`, which needs no HTTP request.
fn call(name: &str, arguments: &str, files: ToolFiles, layout: Option<ToolLayout>) -> ToolResult {
    done(call_tool(name, arguments, files, layout).unwrap())
}

/// What a call of `name` with `arguments` needs.
fn needs(name: &str, arguments: &str) -> ToolNeeds {
    tool_needs(name, arguments).unwrap()
}

/// The needs of a call that lays out when `layout`, reads `reads` and writes into `folders`.
fn expect(layout: bool, reads: &[&str], folders: &[&str]) -> ToolNeeds {
    let paths = |values: &[&str]| values.iter().map(|value| (*value).to_owned()).collect();
    ToolNeeds {
        layout,
        reads: paths(reads),
        folder_reads: Vec::new(),
        folder_extensions: Vec::new(),
        folders: paths(folders),
    }
}

/// The extensions of the Word files that a call reads in a folder.
fn word_extensions() -> Vec<String> {
    ["docx", "dotx", "docm"].map(str::to_owned).to_vec()
}

#[test]
fn tells_what_a_call_that_reads_needs_of_its_host() {
    assert_eq!(
        needs("read", r#"{"file": "/Reports/./q3.docx"}"#),
        expect(false, &["Reports/q3.docx"], &[])
    );
    assert_eq!(
        needs(
            "read",
            r#"{"file": "q3.docx", "pages": {"first": 2, "last": 2}}"#
        ),
        expect(true, &["q3.docx"], &[])
    );
    assert_eq!(
        needs("check", r#"{"file": "a.docx"}"#),
        expect(false, &["a.docx"], &[])
    );
    assert_eq!(
        needs("diff", r#"{"before": "a.docx", "after": "b.docx"}"#),
        expect(true, &["a.docx", "b.docx"], &[])
    );
}

#[test]
fn tells_what_a_call_that_writes_needs_of_its_host() {
    assert_eq!(
        needs("new", r#"{"file": "blank.docx"}"#),
        expect(false, &[], &[""])
    );
    assert_eq!(
        needs(
            "edit",
            r#"{"file": "a.docx", "edits": [], "out": "Out/b.docx", "refresh_fields": true}"#
        ),
        expect(true, &["a.docx"], &["Out"])
    );
    assert_eq!(
        needs(
            "redline",
            r#"{"original": "a.docx", "revised": "b.docx", "out": "c.docx", "author": "A"}"#
        ),
        expect(false, &["a.docx", "b.docx"], &[""])
    );
    assert_eq!(
        needs(
            "convert",
            r#"{"file": "a.docx", "to": "png", "outdir": "Pages"}"#
        ),
        ToolNeeds {
            folder_reads: vec!["a.docx".to_owned()],
            folder_extensions: word_extensions(),
            ..expect(true, &["a.docx"], &["Pages"])
        }
    );
}

#[test]
fn refuses_an_unknown_tool_and_arguments_of_another_tool() {
    assert_eq!(
        tool_needs("open", "{}"),
        Err(ToolCallError::UnknownTool("open".to_owned()))
    );
    for (name, arguments) in [("read", r#"{"path": "a.docx"}"#), ("read", "[]")] {
        assert!(
            matches!(
                tool_needs(name, arguments),
                Err(ToolCallError::Arguments(_))
            ),
            "{name} {arguments}"
        );
        assert!(matches!(
            call_tool(name, arguments, ToolFiles::new(), None),
            Err(ToolCallError::Arguments(_))
        ));
    }
}

#[test]
fn refuses_a_path_out_of_the_store_as_foffice_mcp_refuses_a_bad_path() {
    let arguments = r#"{"file": "../a.docx"}"#;
    assert!(matches!(
        tool_needs("check", arguments),
        Err(ToolCallError::Arguments(_))
    ));
    let refused = call("check", arguments, ToolFiles::new(), None);
    assert!(refused.failed);
    assert!(
        refused.text.starts_with("error[usage]: "),
        "{}",
        refused.text
    );
}

#[test]
fn refuses_a_file_of_the_host_out_of_the_store() {
    let mut outside = ToolFiles::new();
    outside.files.push(ToolFile::new("../a.docx", Vec::new()));
    assert!(matches!(
        call_tool("check", r#"{"file": "a.docx"}"#, outside, None),
        Err(ToolCallError::Files(_))
    ));
}

#[test]
fn runs_the_calls_that_need_no_layout_on_the_files_of_the_host() {
    let made = call(
        "new",
        r#"{"file": "/Drafts/blank.docx"}"#,
        ToolFiles::new(),
        None,
    );
    reply(&made);
    assert_eq!(
        made.blocks,
        [ToolBlock::File {
            path: "Drafts/blank.docx".to_owned(),
            media_type: DOCX_TYPE.to_owned(),
        }]
    );
    let [written] = made.written.as_slice() else {
        panic!("one file: {:?}", made.written);
    };
    assert_eq!(written.path, "Drafts/blank.docx");

    let body = format!(
        "{}{}",
        paragraph("", "Notice: 30 days"),
        paragraph("", "Venue")
    );
    let read = call(
        "read",
        r#"{"file": "Contract.docx"}"#,
        files("Contract.docx", docx(&body)),
        None,
    );
    let read_reply = reply(&read);
    assert_eq!(read_reply["page_count"], serde_json::Value::Null);
    assert_eq!(read.written, Vec::<ToolFile>::new());

    let edited = call(
        "edit",
        r#"{"file": "Contract.docx", "out": "Contract 2.docx",
            "edits": [{"op": "replace", "at": "p1", "text": "30", "value": "45"}]}"#,
        files("Contract.docx", docx(&body)),
        None,
    );
    reply(&edited);
    let [written] = edited.written.as_slice() else {
        panic!("one file: {:?}", edited.written);
    };
    assert_eq!(written.path, "Contract 2.docx");
    let again = call(
        "read",
        r#"{"file": "Contract 2.docx", "at": "p1"}"#,
        files("Contract 2.docx", written.bytes.clone()),
        None,
    );
    assert!(reply(&again).to_string().contains("Notice: 45 days"));

    let checked = call(
        "check",
        r#"{"file": "Contract.docx"}"#,
        files("Contract.docx", docx(&body)),
        None,
    );
    reply(&checked);
}

#[test]
fn refuses_to_write_over_a_path_of_the_store_without_overwrite() {
    let mut taken = ToolFiles::new();
    taken.taken.push("Drafts/blank.docx".to_owned());
    let refused = call(
        "new",
        r#"{"file": "Drafts/blank.docx"}"#,
        taken.clone(),
        None,
    );
    assert!(refused.failed);
    assert!(
        refused.text.starts_with("error[output-exists]: "),
        "{}",
        refused.text
    );
    assert!(refused.text.contains("\"overwrite\""), "{}", refused.text);
    assert_eq!(refused.written, Vec::<ToolFile>::new());
    let written = call(
        "new",
        r#"{"file": "Drafts/blank.docx", "overwrite": true}"#,
        taken,
        None,
    );
    reply(&written);
    assert_eq!(written.written.len(), 1);
}

#[test]
fn lays_out_only_with_the_fonts_of_the_host() {
    let arguments = r#"{"file": "a.docx", "to": "png", "pages": {"first": 2, "last": 2}}"#;
    let without = call(
        "convert",
        arguments,
        files("a.docx", docx(&two_pages())),
        None,
    );
    assert!(without.failed);
    assert!(
        without.text.starts_with("error[no-fonts]: "),
        "{}",
        without.text
    );

    let with = call(
        "convert",
        arguments,
        files("a.docx", docx(&two_pages())),
        Some(layout()),
    );
    let converted = reply(&with);
    assert_eq!(converted["images"][0]["page"], 2);
    let [ToolBlock::Png(png)] = with.blocks.as_slice() else {
        panic!("one image: {:?}", with.blocks.len());
    };
    assert!(png.starts_with(b"\x89PNG"));
    assert_eq!(with.written, Vec::<ToolFile>::new());

    let read = call(
        "read",
        r#"{"file": "a.docx"}"#,
        files("a.docx", docx(&two_pages())),
        Some(layout()),
    );
    assert_eq!(reply(&read)["page_count"], 2);
}

/// The files of a host's folder `Reports`: Word files at two depths, a lock file of Word and a
/// PDF file, which a call that reads the folder passes over.
const FOLDER_FILES: [&str; 5] = [
    "Reports/b.docx",
    "Reports/Q4/a.dotx",
    "Reports/a.DOCM",
    "Reports/~$b.docx",
    "Reports/notes.pdf",
];

/// The files of a call that reads the folder `Reports` of [`FOLDER_FILES`].
fn folder_files() -> ToolFiles {
    let mut files = ToolFiles::new();
    files.folders.push("Reports".to_owned());
    for path in FOLDER_FILES {
        files
            .files
            .push(ToolFile::new(path, docx(&paragraph("", "Total"))));
    }
    files
}

#[test]
fn converts_a_folder_of_the_host_as_foffice_converts_a_local_folder() {
    let converted = call(
        "convert",
        r#"{"file": "Reports", "to": "pdf", "outdir": "PDF"}"#,
        folder_files(),
        Some(layout()),
    );
    assert_eq!(reply(&converted)["page_count"], 3);
    let blocks: Vec<&str> = (converted.blocks.iter())
        .map(|block| match block {
            ToolBlock::File { path, media_type } if media_type == "application/pdf" => {
                path.as_str()
            }
            other => panic!("a PDF file: {other:?}"),
        })
        .collect();
    let mut written: Vec<&str> = (converted.written.iter())
        .map(|file| file.path.as_str())
        .collect();
    written.sort_unstable();
    assert_eq!(written, ["PDF/Q4/a.pdf", "PDF/a.pdf", "PDF/b.pdf"]);

    let dir = tempfile::tempdir().unwrap();
    for path in FOLDER_FILES {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, docx(&paragraph("", "Total"))).unwrap();
    }
    let (folder, outdir) = (dir.path().join("Reports"), dir.path().join("PDF"));
    let local = super::foffice(&[
        "convert",
        super::text(&folder),
        "--to",
        "pdf",
        "--outdir",
        super::text(&outdir),
        "--format",
        "json",
    ]);
    assert_eq!(local.code, 0, "{}", local.stderr);
    let local: serde_json::Value = serde_json::from_str(&local.stdout).unwrap();
    let local_paths: Vec<String> = (local["files"].as_array().unwrap().iter())
        .map(|file| {
            let path = PathBuf::from(file["path"].as_str().unwrap());
            let path = path.strip_prefix(dir.path()).unwrap();
            path.to_str().unwrap().replace('\\', "/")
        })
        .collect();
    assert_eq!(blocks, local_paths);
}

#[test]
fn refuses_a_folder_of_the_host_without_word_files_and_a_taken_path_under_its_outdir() {
    let mut empty = ToolFiles::new();
    empty.folders.push("Scans".to_owned());
    empty
        .files
        .push(ToolFile::new("Scans/page.pdf", b"%PDF-1.7".to_vec()));
    let refused = call(
        "convert",
        r#"{"file": "Scans", "to": "pdf", "outdir": "PDF"}"#,
        empty,
        Some(layout()),
    );
    assert!(refused.failed);
    assert!(
        refused
            .text
            .starts_with("error[input-unreadable]: no .docx"),
        "{}",
        refused.text
    );

    let mut taken = folder_files();
    taken.taken.push("PDF/Q4/a.pdf".to_owned());
    let refused = call(
        "convert",
        r#"{"file": "Reports", "to": "pdf", "outdir": "PDF"}"#,
        taken,
        Some(layout()),
    );
    assert!(refused.failed);
    assert!(
        refused
            .text
            .starts_with("error[output-exists]: PDF/Q4/a.pdf exists"),
        "{}",
        refused.text
    );
    assert_eq!(refused.written, Vec::<ToolFile>::new());
}

/// A response of Fidelity Check of `status` with the JSON `body`.
fn answered(status: u16, body: &serde_json::Value) -> HttpResponse {
    HttpResponse::new(status, body.to_string().into_bytes())
}

/// Checks that `post` uploads the file `contract.docx` with the form of the arguments of
/// [`reports_through_the_requests_that_the_host_sends`], and without a page count, because a host
/// without fonts lays out no page.
fn check_upload(post: &HttpRequest) {
    assert_eq!(
        (post.method.as_str(), post.url.as_str(), post.delay),
        ("POST", "https://checks.example/api/checks", Duration::ZERO)
    );
    assert!(header(post, "User-Agent").starts_with("foffice/"));
    assert!(header(post, "Content-Type").starts_with("multipart/form-data; boundary="));
    let body = String::from_utf8_lossy(&post.body);
    for part in [
        "name=\"document\"; filename=\"contract.docx\"",
        "name=\"access_mode\"\r\n\r\npublic_link",
        "name=\"affected_pages\"\r\n\r\n2",
        "name=\"issue_note\"\r\n\r\nTable splits early",
    ] {
        assert!(body.contains(part), "{part:?}");
    }
    assert!(!body.contains("name=\"page_count\""));
}

/// Checks that `poll` polls the check of [`created`] after `delay`.
fn check_poll(poll: &HttpRequest, delay: Duration) {
    assert_eq!(
        (poll.method.as_str(), poll.url.as_str(), poll.delay),
        (
            "GET",
            "https://checks.example/api/checks/0194abcd-0000",
            delay
        )
    );
    assert_eq!(header(poll, "X-Manage-Token"), "chk_test_token");
    assert_eq!(poll.body, Vec::<u8>::new());
}

/// The value of the header `name` of `request`.
fn header<'request>(request: &'request HttpRequest, name: &str) -> &'request str {
    let found = request.headers.iter().find(|(own, _)| own == name);
    found.map_or_else(|| panic!("no header {name}"), |(_, value)| value.as_str())
}

/// The reply of Fidelity Check that makes the check of the tests.
fn created() -> serde_json::Value {
    serde_json::json!({
        "id": "0194abcd-0000",
        "manage_token": "chk_test_token",
        "access_mode": "public_link"
    })
}

/// The reply of Fidelity Check while Word renders the file.
fn queued() -> serde_json::Value {
    serde_json::json!({ "reference": { "status": "queued" }, "runs": [] })
}

/// The start of a call of `report` with `arguments` on the file `a.docx`.
fn start_report(arguments: &str) -> ToolExchange {
    let files = files("a.docx", docx(&two_pages()));
    waiting(call_tool("report", arguments, files, None).unwrap())
}

#[test]
fn reports_through_the_requests_that_the_host_sends() {
    let arguments = r#"{"file": "Drafts/contract.docx", "pages": "2", "access": "public-link",
        "note": "Table splits early", "wait": true, "endpoint": "https://checks.example/"}"#;
    let files = files("Drafts/contract.docx", docx(&two_pages()));
    let posting = waiting(call_tool("report", arguments, files, None).unwrap());
    check_upload(posting.request());
    let polling = waiting(posting.respond(Ok(answered(201, &created()))));
    check_poll(polling.request(), Duration::ZERO);
    let again = waiting(polling.respond(Ok(answered(200, &queued()))));
    check_poll(again.request(), Duration::from_secs(2));

    let ready = serde_json::json!({
        "reference": { "status": "ready", "word_producer": "16.0.20625.20174" },
        "runs": [{ "status": "ready", "overall_ink_similarity": 0.9925 }]
    });
    let result = done(again.respond(Ok(answered(200, &ready))));
    let reply = reply(&result);
    assert_eq!(
        (
            &reply["status"],
            &reply["view_url"],
            &reply["page_count"],
            &reply["word_producer"]
        ),
        (
            &serde_json::json!("ready"),
            &serde_json::json!("https://checks.example/check/0194abcd-0000"),
            &serde_json::Value::Null,
            &serde_json::json!("16.0.20625.20174")
        )
    );
    assert!((reply["ink_similarity"].as_f64().unwrap() - 0.9925).abs() < 1e-9);
    assert_eq!(result.written, Vec::<ToolFile>::new());
}

#[test]
fn a_report_gives_its_reply_after_the_check_is_made_unless_it_waits() {
    let made = serde_json::json!({ "id": "c1", "manage_token": "t1" });
    let result = done(start_report(r#"{"file": "a.docx"}"#).respond(Ok(answered(201, &made))));
    let reply = reply(&result);
    assert_eq!(
        (&reply["status"], &reply["access_mode"]),
        (&serde_json::json!("queued"), &serde_json::json!("private"))
    );
}

#[test]
fn a_report_fails_with_a_network_error_without_a_response_or_with_a_refusal() {
    let failed = done(
        start_report(r#"{"file": "a.docx"}"#)
            .respond(Err("the host sends no request to this origin".to_owned())),
    );
    assert!(failed.failed);
    assert!(
        failed.text.starts_with(
            "error[network]: POST https://f-office.org/api/checks: the host sends no request to \
             this origin: "
        ),
        "{}",
        failed.text
    );

    let limit = serde_json::json!({ "message": "Daily submission limit reached." });
    let refused = done(start_report(r#"{"file": "a.docx"}"#).respond(Ok(answered(429, &limit))));
    assert!(refused.failed);
    assert!(
        refused.text.starts_with(
            "error[network]: POST https://f-office.org/api/checks returned HTTP 429: Daily \
             submission limit reached."
        ),
        "{}",
        refused.text
    );
}

#[test]
fn a_report_that_waits_stops_polling_after_two_minutes_of_waits() {
    let start = start_report(r#"{"file": "a.docx", "wait": true}"#);
    let mut exchange = waiting(start.respond(Ok(answered(201, &created()))));
    let (mut polls, mut waited) = (0, Duration::ZERO);
    let result = loop {
        polls += 1;
        waited += exchange.request().delay;
        match exchange.respond(Ok(answered(200, &queued()))) {
            ToolCall::Waiting(next) => exchange = next,
            ToolCall::Done(result) => break result,
        }
    };
    assert_eq!((polls, waited), (61, Duration::from_secs(120)));
    assert_eq!(reply(&result)["status"], "timed_out");
}
