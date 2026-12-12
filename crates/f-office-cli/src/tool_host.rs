//! The base tools on a host without a file system (**Tool host**), such as a page in a browser or
//! a server without fonts. The host gives a call its arguments, the files that the call reads and,
//! when it has them, the fonts and the hyphenation patterns of the layout; it sends the HTTP
//! requests that the call gives it and gives the call their responses; and it takes the call's
//! result and the files that the call wrote. The tools, their arguments, their replies and their
//! failures are those of `foffice mcp`. A path is one of the host's own store, from its root.

use std::error::Error;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use f_office::{FontDatabase, FontNeed, HyphenationPatterns};

use crate::context::Context;
use crate::document;
use crate::failure::Failure;
use crate::http::{HttpRequest, HttpResponse};
use crate::report;
use crate::store::{FileStore, MemoryFiles, store_path};
use crate::tools::{self, Block, CallResult, Called, DocumentTool, WarningLine, error_text};

/// The fonts and the hyphenation patterns that a host lays out with.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ToolLayout {
    /// The fonts.
    pub fonts: FontDatabase,
    /// The hyphenation patterns, such as those of the languages that the host loaded.
    pub hyphenation_patterns: HyphenationPatterns,
}

impl ToolLayout {
    /// The layout with `fonts` and `hyphenation_patterns`.
    #[must_use]
    pub fn new(fonts: FontDatabase, hyphenation_patterns: HyphenationPatterns) -> Self {
        Self {
            fonts,
            hyphenation_patterns,
        }
    }
}

/// A file of a call, by its path in the host's store: one that the call reads, or one that it
/// wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ToolFile {
    /// The path, from the root of the host's store, such as `Reports/2026/summary.docx`.
    pub path: String,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
}

impl ToolFile {
    /// The file `path` with `bytes`.
    #[must_use]
    pub fn new(path: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self {
            path: path.into(),
            bytes,
        }
    }
}

/// What a host gives a call of the files of its store: the files that the call reads, the
/// folders that it reads, and the other paths in the folders that the call writes into, which a
/// call without its `overwrite` refuses to write. [`tool_needs`] names them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ToolFiles {
    /// The files that the call reads, with those that it reads in the folders of `folders`.
    pub files: Vec<ToolFile>,
    /// The paths of [`ToolNeeds::folder_reads`] at which the host's store holds a folder: the
    /// call reads each as a folder, whose files are those of `files` under it.
    pub folders: Vec<String>,
    /// The other paths that the host's store holds in the folders that the call writes into.
    pub taken: Vec<String>,
}

impl ToolFiles {
    /// No files.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// How a call stands to the layout of the pages, which needs the fonts (**Layout need**).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayoutNeed {
    /// The call lays out pages and fails without the fonts, with the error kind `no-fonts`: a
    /// host without fonts sends it to a host that has them.
    Required,
    /// The call runs without the layout, and its reply gives what only the layout gives, such
    /// as the pages of the blocks of `read`, only with it: a host that can reach fonts runs it
    /// there.
    Optional,
    /// The call runs without the layout and gains nothing from it.
    None,
}

impl LayoutNeed {
    /// The need as a word: `required`, `optional` or `none`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Optional => "optional",
            Self::None => "none",
        }
    }
}

/// What a call needs of its host, as its arguments name it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ToolNeeds {
    /// How the call stands to the layout of the pages.
    pub layout: LayoutNeed,
    /// Whether the call sends HTTP requests through the host ([`ToolCall::Waiting`]), as
    /// `report` sends its file to Fidelity Check.
    pub network: bool,
    /// The files that the call reads, by their paths in the store. A path of `folder_reads` may
    /// name a folder instead.
    pub reads: Vec<String>,
    /// The paths of `reads` that the call reads as a folder where the store holds a folder, such
    /// as the `file` of `convert`. The host then gives the folder in [`ToolFiles::folders`], and
    /// in [`ToolFiles::files`] each file under it, at any depth, whose extension is one of
    /// `folder_extensions`; the call passes over any other file. The call writes the files of
    /// each folder under it into the same folder under a folder of `folders`, so the host gives
    /// the taken paths at any depth under those.
    pub folder_reads: Vec<String>,
    /// The extensions of the files that the call reads in a folder, such as `docx`, compared
    /// without case: none when `folder_reads` is empty.
    pub folder_extensions: Vec<String>,
    /// The folders that the call may write files into, by their paths in the store; the root is
    /// the empty path.
    pub folders: Vec<String>,
    /// The fonts that the layout of the call looks for and that the host's fonts lack, each
    /// once: none when the call lays out no pages, when the host gives no layout, or while a
    /// file of `reads` is missing from the host's files. The host adds a face of each that it
    /// can get and asks again, until the answer names no family that it has not tried.
    pub fonts: Vec<FontNeed>,
}

/// A block of the result of a call after its JSON, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolBlock {
    /// A file that the call wrote.
    File {
        /// The path of the file in the store.
        path: String,
        /// The media type of the file, such as `image/png`.
        media_type: String,
    },
    /// A line of text, such as the label of the image after it.
    Text(String),
    /// A PNG image that the call drew.
    Png(Vec<u8>),
}

impl ToolBlock {
    /// The kind of the block, as a word: `file`, `text` or `image`.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::File { .. } => "file",
            Self::Text(_) => "text",
            Self::Png(_) => "image",
        }
    }

    /// The media type of a file or an image, none of a text.
    #[must_use]
    pub fn media_type(&self) -> Option<&str> {
        match self {
            Self::File { media_type, .. } => Some(media_type),
            Self::Png(_) => Some("image/png"),
            Self::Text(_) => None,
        }
    }
}

/// The result of a call: its JSON and its blocks, or its error, and the files that it wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ToolResult {
    /// Whether the call failed.
    pub failed: bool,
    /// The JSON of the reply with the warnings, the next step and what each image shows, which
    /// is the result's structured content; or, when the call failed, its error as
    /// `error[KIND]: MESSAGE`.
    pub text: String,
    /// The blocks after the JSON, in order: none when the call failed.
    pub blocks: Vec<ToolBlock>,
    /// The files that the call wrote, in order, which the host keeps in its store.
    pub written: Vec<ToolFile>,
}

/// A call of a base tool on a tool host: done, with its result, or waiting for the response of an
/// HTTP request that it gives the host to send, as `report` sends its file to Fidelity Check.
#[derive(Debug)]
#[non_exhaustive]
pub enum ToolCall {
    /// The call is done.
    Done(ToolResult),
    /// The call waits for the response of a request that the host sends.
    Waiting(ToolExchange),
}

/// A call that waits for the response of the HTTP request that it gave its host to send. The
/// call keeps every rule of the exchange, such as the form that it sends, the replies that it
/// takes and how often it polls; the host only moves the bytes.
#[derive(Debug)]
#[non_exhaustive]
pub struct ToolExchange {
    /// The request that the host sends.
    request: HttpRequest,
    /// The exchange of `report` with Fidelity Check.
    report: Box<report::Exchange>,
    /// The warnings of the call so far.
    warnings: Vec<WarningLine>,
}

impl ToolExchange {
    /// The request, which the host sends after its delay.
    #[must_use]
    pub const fn request(&self) -> &HttpRequest {
        &self.request
    }

    /// Goes on with the response of the request, or with why no response came, such as a
    /// failure of the network or a request that the host does not send: to the next request, or
    /// to the result. When no response came, the call fails with the error kind `network`.
    #[must_use]
    pub fn respond(self, response: Result<HttpResponse, String>) -> ToolCall {
        let Self {
            report, warnings, ..
        } = self;
        let finished = match (*report).respond(response) {
            Ok(report::Step::Send(report, request)) => {
                return ToolCall::Waiting(Self {
                    request,
                    report: Box::new(report),
                    warnings,
                });
            }
            Ok(report::Step::Done(reply)) => {
                tools::report_answer(reply).and_then(|answer| answer.finish(warnings))
            }
            Err(failure) => Err(failure),
        };
        ToolCall::Done(tool_result(finished, Vec::new()))
    }
}

/// Why a host cannot make a call.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolCallError {
    /// No base tool has the name.
    UnknownTool(String),
    /// The arguments are not those of the tool, or name a path that the store does not take.
    Arguments(String),
    /// A file or a path that the host gave is not a path of the store.
    Files(String),
}

impl fmt::Display for ToolCallError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTool(name) => write!(formatter, "no tool is named \"{name}\""),
            Self::Arguments(message) => write!(formatter, "the arguments: {message}"),
            Self::Files(message) => write!(formatter, "the files of the call: {message}"),
        }
    }
}

impl Error for ToolCallError {}

/// What a call of the tool `name` with `arguments`, a JSON object, needs of its host, which gives
/// it `files` and, when it has them, the fonts and the hyphenation patterns of `layout`: how it
/// stands to the layout of the pages, whether it sends HTTP requests, the files that it reads,
/// the folders that it may write into, and the fonts that its layout looks for and that the
/// host lacks. The host asks, adds what is missing, and asks again until nothing that it can get
/// is missing; then the call reads every file and draws with every font that it needs.
///
/// # Errors
///
/// When no tool is named `name`, `arguments` are not its arguments, or a file, a folder or a
/// taken path of `files` has no path of the store.
pub fn tool_needs(
    name: &str,
    arguments: &str,
    files: &ToolFiles,
    layout: Option<&ToolLayout>,
) -> Result<ToolNeeds, ToolCallError> {
    let (tool, arguments) = parse(name, arguments)?;
    let layout_need = tool.layout_need(&arguments).map_err(arguments_error)?;
    let paths = tool.paths(&arguments).map_err(arguments_error)?;
    let texts = |paths: &[PathBuf]| {
        (paths.iter())
            .map(|path| Ok(store_text(&store_path(path).map_err(path_error)?)))
            .collect::<Result<Vec<_>, ToolCallError>>()
    };
    let reads = texts(&paths.reads)?;
    let fonts = match layout {
        Some(layout) if layout_need != LayoutNeed::None && gives_all(files, &reads)? => {
            fonts_lacking(tool, &arguments, files, layout)?
        }
        _ => Vec::new(),
    };
    Ok(ToolNeeds {
        layout: layout_need,
        network: tool.sends_requests(),
        reads,
        folder_reads: texts(&paths.folder_reads)?,
        folder_extensions: (paths.folder_extensions.iter())
            .map(|extension| (*extension).to_owned())
            .collect(),
        folders: (paths.folders.iter())
            .map(|folder| folder_text(folder))
            .collect::<Result<_, _>>()?,
        fonts,
    })
}

/// Whether `files` holds each path of `reads`, as a file or as a folder.
///
/// # Errors
///
/// When a file or a folder of `files` has no path of the store.
fn gives_all(files: &ToolFiles, reads: &[String]) -> Result<bool, ToolCallError> {
    let given = (files.files.iter().map(|file| file.path.as_str()))
        .chain(files.folders.iter().map(String::as_str))
        .map(|path| {
            Ok(store_text(
                &store_path(Path::new(path)).map_err(files_error)?,
            ))
        })
        .collect::<Result<Vec<_>, ToolCallError>>()?;
    Ok((reads.iter()).all(|read| given.contains(read)))
}

/// The fonts that a call of `tool` with `arguments` on `files` lays out with and that the fonts
/// of `layout` lack, each once, in order: those of each Word file of `files`, then those of the
/// package that the call makes, such as the file that `edit` makes. A file that does not open
/// as a Word file needs no fonts, as the call reads it as another kind of file or fails on it;
/// and when the call's package cannot be made, the call fails before its layout.
///
/// # Errors
///
/// When `arguments` are not those of the tool, or a file, a folder or a taken path of `files`
/// has no path of the store.
fn fonts_lacking(
    tool: DocumentTool,
    arguments: &serde_json::Map<String, serde_json::Value>,
    files: &ToolFiles,
    layout: &ToolLayout,
) -> Result<Vec<FontNeed>, ToolCallError> {
    let (_, context) = host_context(files.clone(), Some(layout.clone()), SystemTime::UNIX_EPOCH)?;
    // The configuration of a host is the default one, which always reads.
    let Ok(layered) = context.layered() else {
        return Ok(Vec::new());
    };
    let mut warnings = Vec::<WarningLine>::new();
    let made = (tools::made_package(tool, arguments, &context, &mut warnings))
        .map_err(arguments_error)?
        .ok()
        .flatten();
    let packages = (files.files.iter().map(|file| file.bytes.as_slice())).chain(made.as_deref());
    let mut needs = Vec::new();
    for package in packages {
        let Ok(lacking) = document::fonts_lacking(package, &layout.fonts, (layered, &context))
        else {
            continue;
        };
        for need in lacking {
            if !needs.contains(&need) {
                needs.push(need);
            }
        }
    }
    Ok(needs)
}

/// The store of the files `files` and the context of a call on it, laid out with `layout` when
/// the host has it, at the time `now`.
///
/// # Errors
///
/// When a file, a folder or a taken path of `files` has no path of the store.
fn host_context(
    files: ToolFiles,
    layout: Option<ToolLayout>,
    now: SystemTime,
) -> Result<(Arc<MemoryFiles>, Context), ToolCallError> {
    let mut store = MemoryFiles::default();
    for file in files.files {
        (store.add_file(Path::new(&file.path), file.bytes)).map_err(files_error)?;
    }
    for folder in &files.folders {
        store.add_folder(Path::new(folder)).map_err(files_error)?;
    }
    for path in &files.taken {
        store.add_taken(Path::new(path)).map_err(files_error)?;
    }
    let store = Arc::new(store);
    let shared: Arc<dyn FileStore> = Arc::clone(&store) as Arc<dyn FileStore>;
    let layout = layout.map(|layout| (layout.fonts, layout.hyphenation_patterns));
    Ok((store, Context::for_host(shared, layout, now)))
}

/// Runs a call of the tool `name` with `arguments`, a JSON object, on the files `files`, laid out
/// with `layout` when the host has it, at the time `now`, which `edit` writes as the date of the
/// comments and the tracked changes that the call gives none. A call whose layout need is
/// [`LayoutNeed::Required`] fails without the layout, with the error kind `no-fonts`, and one
/// whose need is [`LayoutNeed::Optional`] gives no pages. A call that needs the network,
/// `report`, waits for the responses of the HTTP requests that it gives the host to send
/// ([`ToolCall::Waiting`]).
///
/// # Errors
///
/// When no tool is named `name`, `arguments` are not its arguments, or a file, a folder or a
/// taken path of `files` has no path of the store. A call that fails gives a [`ToolResult`]
/// whose `failed` is set.
pub fn call_tool(
    name: &str,
    arguments: &str,
    files: ToolFiles,
    layout: Option<ToolLayout>,
    now: SystemTime,
) -> Result<ToolCall, ToolCallError> {
    let (tool, arguments) = parse(name, arguments)?;
    let (store, context) = host_context(files, layout, now)?;
    // A host sees no progress and cancels no call: its notes are the call's warnings.
    let mut warnings = Vec::<WarningLine>::new();
    let called = tools::call(tool, &arguments, &context, &mut warnings).map_err(arguments_error)?;
    let answer = match called {
        Called::Answered(answer) => answer,
        Called::Exchanging(report, request) => {
            return Ok(ToolCall::Waiting(ToolExchange {
                request,
                report,
                warnings,
            }));
        }
    };
    let finished = answer.and_then(|answer| answer.finish(warnings));
    Ok(ToolCall::Done(tool_result(finished, store.take_written())))
}

/// The result of a call that `finished` with its answer or its failure, after it wrote the files
/// `written`.
fn tool_result(
    finished: Result<CallResult, Failure>,
    written: Vec<(PathBuf, Vec<u8>)>,
) -> ToolResult {
    let written = (written.into_iter())
        .map(|(path, bytes)| ToolFile::new(store_text(&path), bytes))
        .collect();
    match finished {
        Ok(done) => ToolResult {
            failed: false,
            text: done.json,
            blocks: done.blocks.into_iter().map(tool_block).collect(),
            written,
        },
        Err(failure) => ToolResult {
            failed: true,
            text: error_text(&failure),
            blocks: Vec::new(),
            written,
        },
    }
}

/// The tool `name` and its arguments, the JSON object `arguments`.
fn parse(
    name: &str,
    arguments: &str,
) -> Result<(DocumentTool, serde_json::Map<String, serde_json::Value>), ToolCallError> {
    let tool =
        DocumentTool::named(name).ok_or_else(|| ToolCallError::UnknownTool(name.to_owned()))?;
    let arguments = serde_json::from_str(arguments).map_err(arguments_error)?;
    Ok((tool, arguments))
}

/// The error of arguments that do not read as the tool's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "it maps the error of a Result, which gives it by value"
)]
fn arguments_error(error: serde_json::Error) -> ToolCallError {
    ToolCallError::Arguments(error.to_string())
}

/// The error of a path of the arguments that the store does not take.
#[expect(
    clippy::needless_pass_by_value,
    reason = "it maps the error of a Result, which gives it by value"
)]
fn path_error(failure: Failure) -> ToolCallError {
    ToolCallError::Arguments(error_text(&failure))
}

/// The error of a file or a path of the host that the store does not take.
#[expect(
    clippy::needless_pass_by_value,
    reason = "it maps the error of a Result, which gives it by value"
)]
fn files_error(failure: Failure) -> ToolCallError {
    ToolCallError::Files(error_text(&failure))
}

/// The path `path` of the store as text, with `/` between its names. A path of the store holds
/// only names, each from the text of a path that the host or the arguments gave, so the text
/// loses nothing.
fn store_text(path: &Path) -> String {
    let names: Vec<_> = (path.components())
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    names.join("/")
}

/// The folder `folder` of a call as a path of the store: the root is the empty path.
fn folder_text(folder: &Path) -> Result<String, ToolCallError> {
    let root =
        (folder.components()).all(|part| matches!(part, Component::RootDir | Component::CurDir));
    if root {
        return Ok(String::new());
    }
    Ok(store_text(&store_path(folder).map_err(path_error)?))
}

/// The block of the host's result of `block`.
fn tool_block(block: Block) -> ToolBlock {
    match block {
        Block::File { path, media_type } => ToolBlock::File {
            path: store_text(&path),
            media_type: media_type.to_owned(),
        },
        Block::Text(text) => ToolBlock::Text(text),
        Block::Png(png) => ToolBlock::Png(png),
    }
}
