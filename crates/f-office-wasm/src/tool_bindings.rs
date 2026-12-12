//! The base tools of `foffice` for JavaScript, on a host without a file system (**Tool host**):
//! what a call needs of its host, and a call on the files that the host gives. A server without
//! fonts calls [`call_tool`]; a page calls `Renderer.callTool`, which lays out with the
//! renderer's fonts and hyphenation patterns. A call gives the host each HTTP request that it
//! needs, such as the upload of `report`, and takes its response, until it is done. The tools,
//! their arguments, replies and errors are those of `foffice mcp`; the package's
//! `foffice-mcp.json` lists them.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use f_office_cli::{
    HttpRequest, HttpResponse, ToolBlock, ToolCall, ToolFile, ToolFiles, ToolNeeds, ToolResult,
};
use js_sys::Array;
use wasm_bindgen::prelude::*;

use crate::bindings::{JsFontNeed, JsRenderer};

/// The files that a host gives a call: those that it reads, and the other paths in the folders
/// that it writes into, as `toolNeeds` names them.
#[wasm_bindgen(js_name = ToolFiles)]
#[derive(Debug, Default)]
pub struct JsToolFiles(ToolFiles);

#[wasm_bindgen(js_class = ToolFiles)]
impl JsToolFiles {
    /// No files.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the file `path`, from the root of the store, with its bytes, which the call reads.
    #[wasm_bindgen(js_name = addFile)]
    pub fn add_file(&mut self, path: String, bytes: Vec<u8>) {
        self.0.files.push(ToolFile::new(path, bytes));
    }

    /// Adds the folder `path`, a path of `folderReads` at which the store holds a folder, which
    /// the call reads as a folder: its files are those added with `addFile` under it.
    #[wasm_bindgen(js_name = addFolder)]
    pub fn add_folder(&mut self, path: String) {
        self.0.folders.push(path);
    }

    /// Adds `path`, which the store holds in a folder that the call writes into, so that a call
    /// without its `overwrite` refuses to write it.
    #[wasm_bindgen(js_name = addTaken)]
    pub fn add_taken(&mut self, path: String) {
        self.0.taken.push(path);
    }
}

/// What a call needs of its host.
#[wasm_bindgen(js_name = ToolNeeds)]
#[derive(Debug)]
pub struct JsToolNeeds(ToolNeeds);

#[wasm_bindgen(js_class = ToolNeeds)]
impl JsToolNeeds {
    /// How the call stands to the layout of the pages, which needs the fonts of a page:
    /// `required` (it lays out pages and fails without the fonts), `optional` (it runs without
    /// the layout, and its reply gives the pages only with it) or `none` (it gains nothing from
    /// the layout).
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn layout(&self) -> String {
        self.0.layout.name().to_owned()
    }

    /// Whether the call sends HTTP requests through the host, as `report` does.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn network(&self) -> bool {
        self.0.network
    }

    /// The files that the call reads, by their paths from the root of the store; a path of
    /// `folderReads` may name a folder.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn reads(&self) -> Vec<String> {
        self.0.reads.clone()
    }

    /// The paths of `reads` that the call reads as a folder where the store holds a folder: the
    /// host then adds the folder with `addFolder`, and each file under it, at any depth, whose
    /// extension is one of `folderExtensions`, with `addFile`.
    #[wasm_bindgen(getter, js_name = folderReads)]
    #[must_use]
    pub fn folder_reads(&self) -> Vec<String> {
        self.0.folder_reads.clone()
    }

    /// The extensions of the files that the call reads in a folder, such as `docx`, compared
    /// without case.
    #[wasm_bindgen(getter, js_name = folderExtensions)]
    #[must_use]
    pub fn folder_extensions(&self) -> Vec<String> {
        self.0.folder_extensions.clone()
    }

    /// The folders that the call may write files into; the root is the empty path.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn folders(&self) -> Vec<String> {
        self.0.folders.clone()
    }

    /// The fonts that the layout of the call looks for and that the renderer lacks, each once:
    /// none from `toolNeeds`, which has no fonts, none while a file of `reads` is missing, and
    /// none when the call lays out no pages. The host adds a face of each that it can get and
    /// asks `Renderer.toolNeeds` again, until the answer names no family that it has not tried.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn fonts(&self) -> Vec<JsFontNeed> {
        self.0.fonts.iter().cloned().map(JsFontNeed).collect()
    }
}

/// A block of the result of a call after its JSON: a file that the call wrote, a line of text,
/// or a PNG image.
#[wasm_bindgen(js_name = ToolBlock)]
#[derive(Debug)]
pub struct JsToolBlock(ToolBlock);

#[wasm_bindgen(js_class = ToolBlock)]
impl JsToolBlock {
    /// The kind of the block: `file`, `text` or `image`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn kind(&self) -> String {
        self.0.kind().to_owned()
    }

    /// The path of a file block, from the root of the store.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn path(&self) -> Option<String> {
        match &self.0 {
            ToolBlock::File { path, .. } => Some(path.clone()),
            _ => None,
        }
    }

    /// The media type of a file block, or `image/png` of an image.
    #[wasm_bindgen(getter, js_name = mediaType)]
    #[must_use]
    pub fn media_type(&self) -> Option<String> {
        self.0.media_type().map(str::to_owned)
    }

    /// The text of a text block.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn text(&self) -> Option<String> {
        match &self.0 {
            ToolBlock::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    /// The PNG file of an image block.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn png(&self) -> Option<Vec<u8>> {
        match &self.0 {
            ToolBlock::Png(png) => Some(png.clone()),
            _ => None,
        }
    }
}

/// A file that a call wrote, which the host keeps in its store.
#[wasm_bindgen(js_name = ToolFile)]
#[derive(Debug)]
pub struct JsToolFile(ToolFile);

#[wasm_bindgen(js_class = ToolFile)]
impl JsToolFile {
    /// The path of the file, from the root of the store.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn path(&self) -> String {
        self.0.path.clone()
    }

    /// The bytes of the file.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        self.0.bytes.clone()
    }
}

/// The result of a call: its JSON and blocks, or its error, and the files that it wrote.
#[wasm_bindgen(js_name = ToolResult)]
#[derive(Debug)]
pub struct JsToolResult(ToolResult);

#[wasm_bindgen(js_class = ToolResult)]
impl JsToolResult {
    /// Whether the call failed.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn failed(&self) -> bool {
        self.0.failed
    }

    /// Takes the JSON of the result's structured content, or the error of a call that failed,
    /// as `error[KIND]: MESSAGE`; a second call gives an empty text.
    #[wasm_bindgen(js_name = takeText)]
    pub fn take_text(&mut self) -> String {
        std::mem::take(&mut self.0.text)
    }

    /// Takes the blocks after the JSON, in order; a second call gives none.
    #[wasm_bindgen(js_name = takeBlocks)]
    pub fn take_blocks(&mut self) -> Vec<JsToolBlock> {
        std::mem::take(&mut self.0.blocks)
            .into_iter()
            .map(JsToolBlock)
            .collect()
    }

    /// Takes the files that the call wrote, in order; a second call gives none.
    #[wasm_bindgen(js_name = takeWritten)]
    pub fn take_written(&mut self) -> Vec<JsToolFile> {
        std::mem::take(&mut self.0.written)
            .into_iter()
            .map(JsToolFile)
            .collect()
    }
}

/// An HTTP request that a call gives its host to send, after a delay.
#[wasm_bindgen(js_name = HttpRequest)]
#[derive(Debug)]
pub struct JsHttpRequest(HttpRequest);

#[wasm_bindgen(js_class = HttpRequest)]
impl JsHttpRequest {
    /// The method, such as `GET` or `POST`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn method(&self) -> String {
        self.0.method.clone()
    }

    /// The URL.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn url(&self) -> String {
        self.0.url.clone()
    }

    /// The headers, in order, each as an array of its name and its value, as `Headers` takes
    /// them.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn headers(&self) -> Array {
        (self.0.headers.iter())
            .map(|(name, value)| Array::of2(&JsValue::from_str(name), &JsValue::from_str(value)))
            .collect()
    }

    /// The body, empty when the request has none.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn body(&self) -> Vec<u8> {
        self.0.body.clone()
    }

    /// How long the host waits before it sends the request, in milliseconds.
    #[wasm_bindgen(getter, js_name = delayMs)]
    #[must_use]
    pub fn delay_ms(&self) -> u32 {
        u32::try_from(self.0.delay.as_millis()).unwrap_or(u32::MAX)
    }
}

/// A call of a base tool: it gives the host the HTTP requests that it needs, one at a time, and
/// takes their responses, until it is done and gives its result.
#[wasm_bindgen(js_name = ToolCall)]
#[derive(Debug)]
pub struct JsToolCall(Option<ToolCall>);

#[wasm_bindgen(js_class = ToolCall)]
impl JsToolCall {
    /// The request that the host sends next, after its delay, and then gives the call its
    /// response with `respond` or why none came with `fail`; none when the call is done.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn request(&self) -> Option<JsHttpRequest> {
        match &self.0 {
            Some(ToolCall::Waiting(exchange)) => Some(JsHttpRequest(exchange.request().clone())),
            _ => None,
        }
    }

    /// Gives the call the response of its request: the HTTP status and the body.
    ///
    /// # Errors
    ///
    /// Throws when the call waits for no response.
    pub fn respond(&mut self, status: u16, body: Vec<u8>) -> Result<(), JsError> {
        self.go_on(Ok(HttpResponse::new(status, body)))
    }

    /// Tells the call that its request got no response, and why, such as a failure of the
    /// network or a request that the host does not send: the call fails with a network error.
    ///
    /// # Errors
    ///
    /// Throws when the call waits for no response.
    pub fn fail(&mut self, message: String) -> Result<(), JsError> {
        self.go_on(Err(message))
    }

    /// Takes the result of the call, once it is done.
    ///
    /// # Errors
    ///
    /// Throws while the call waits for a response, and when its result is taken.
    #[wasm_bindgen(js_name = takeResult)]
    pub fn take_result(&mut self) -> Result<JsToolResult, JsError> {
        match self.0.take() {
            Some(ToolCall::Done(result)) => Ok(JsToolResult(result)),
            other => {
                self.0 = other;
                Err(JsError::new(
                    "the call is not done: send its request and give it the response",
                ))
            }
        }
    }
}

impl JsToolCall {
    /// Goes on with the response of the call's request.
    fn go_on(&mut self, response: Result<HttpResponse, String>) -> Result<(), JsError> {
        match self.0.take() {
            Some(ToolCall::Waiting(exchange)) => {
                self.0 = Some(exchange.respond(response));
                Ok(())
            }
            other => {
                self.0 = other;
                Err(JsError::new("the call waits for no response"))
            }
        }
    }
}

/// What a call of the tool `name` with `arguments`, a JSON object, needs of a host without
/// fonts: its fonts are none, and `Renderer.toolNeeds` gives them.
///
/// # Errors
///
/// Throws when no tool is named `name`, or `arguments` are not its arguments.
#[wasm_bindgen(js_name = toolNeeds)]
pub fn tool_needs(name: &str, arguments: &str) -> Result<JsToolNeeds, JsError> {
    f_office_cli::tool_needs(name, arguments, &ToolFiles::default(), None)
        .map(JsToolNeeds)
        .map_err(JsError::from)
}

/// The time `now_ms`, in milliseconds after 1970 as `Date.getTime()` gives it, which a page
/// gives a call because WebAssembly in a page has no clock that Rust's standard library reads.
fn call_time(now_ms: f64) -> Result<SystemTime, JsError> {
    (Duration::try_from_secs_f64(now_ms / 1000.0).ok())
        .and_then(|since| UNIX_EPOCH.checked_add(since))
        .ok_or_else(|| JsError::new("the time of the call is no time after 1970"))
}

/// Starts a call of the tool `name` with `arguments`, a JSON object, on `files`, without fonts,
/// at the time `now_ms`, in milliseconds after 1970, which `edit` writes as the date of the
/// comments and the tracked changes that the call gives none: a call whose layout need is
/// `required` fails with the error kind `no-fonts`, and one whose need is `optional` gives no
/// pages.
///
/// # Errors
///
/// Throws when no tool is named `name`, `arguments` are not its arguments, `now_ms` is no time
/// after 1970, or a file, a folder or a taken path has no path of the store. A call that fails
/// gives a result whose `failed` is set.
#[wasm_bindgen(js_name = callTool)]
pub fn call_tool(
    name: &str,
    arguments: &str,
    files: JsToolFiles,
    now_ms: f64,
) -> Result<JsToolCall, JsError> {
    f_office_cli::call_tool(name, arguments, files.0, None, call_time(now_ms)?)
        .map(|call| JsToolCall(Some(call)))
        .map_err(JsError::from)
}

#[wasm_bindgen(js_class = Renderer)]
impl JsRenderer {
    /// What a call of the tool `name` with `arguments`, a JSON object, on `files` needs of the
    /// host, with the fonts that its layout looks for and that the renderer lacks. The host adds
    /// the files of `reads` and a face of each font that it can get, and asks again, until
    /// nothing that it can get is missing; then `callTool` reads every file and draws with every
    /// font that the call needs, also for an edit that adds text in another font, such as an
    /// equation.
    ///
    /// # Errors
    ///
    /// Throws when the renderer adds a font, no tool is named `name`, `arguments` are not its
    /// arguments, or a file, a folder or a taken path has no path of the store.
    #[wasm_bindgen(js_name = toolNeeds)]
    pub fn tool_needs(
        &self,
        name: &str,
        arguments: &str,
        files: &JsToolFiles,
    ) -> Result<JsToolNeeds, JsError> {
        let layout = self
            .0
            .tool_layout()
            .map_err(|error| JsError::new(&f_office::error_chain(&error)))?;
        f_office_cli::tool_needs(name, arguments, &files.0, Some(&layout))
            .map(JsToolNeeds)
            .map_err(JsError::from)
    }

    /// Starts a call of the tool `name` with `arguments`, a JSON object, on `files`, laid out
    /// with the renderer's fonts and hyphenation patterns, at the time `now_ms`, in milliseconds
    /// after 1970, which `edit` writes as the date of the comments and the tracked changes that
    /// the call gives none.
    ///
    /// # Errors
    ///
    /// Throws when the renderer adds a font, no tool is named `name`, `arguments` are not its
    /// arguments, `now_ms` is no time after 1970, or a file, a folder or a taken path has no path
    /// of the store. A call that fails gives a result whose `failed` is set.
    #[wasm_bindgen(js_name = callTool)]
    pub fn call_tool(
        &self,
        name: &str,
        arguments: &str,
        files: JsToolFiles,
        now_ms: f64,
    ) -> Result<JsToolCall, JsError> {
        let now = call_time(now_ms)?;
        let layout = self
            .0
            .tool_layout()
            .map_err(|error| JsError::new(&f_office::error_chain(&error)))?;
        f_office_cli::call_tool(name, arguments, files.0, Some(layout), now)
            .map(|call| JsToolCall(Some(call)))
            .map_err(JsError::from)
    }
}
