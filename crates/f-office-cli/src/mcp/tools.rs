//! The tools of the MCP server (**MCP tool**): their arguments, which each tool turns into
//! the command's request, and the blocks of their results.

use std::fmt::Write as _;
use std::num::{NonZeroU32, NonZeroUsize};
use std::path::{Path, PathBuf};

use base64::Engine as _;
use f_office::BlankDocument;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{ContentBlock, Resource};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, model::CallToolResult, tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use super::{Answer, ImageLabel, MAX_TEXT_REPLY_BYTES, Server, output_schema};
use crate::args::{MarkupArg, OutputKind, PageRange, PageSize, ReadArgs, ReportAccess};
use crate::check::{self, CheckReply, CheckRequest};
use crate::context::Context;
use crate::convert::{self, ConvertReply, ConvertRequest, DEFAULT_DPI, MAX_IMAGE_DPI, WrittenFile};
use crate::diff::{self, DiffReply, DiffRequest};
use crate::edit::{self, EditReply, EditRequest, ListInput};
use crate::failure::{Choice, ErrorKind, Failure, Piece, text};
use crate::limits::check_dpi;
use crate::new::{self, NewReply, NewRequest};
use crate::read::{self, ReadReply, ReadRequest};
use crate::redline::{self, RedlineReply, RedlineRequest};
use crate::report::{self, DEFAULT_ENDPOINT, ReportReply, ReportRequest};

/// The most region images that one result of `diff` carries.
pub(crate) const MAX_REGION_IMAGES: usize = 20;

/// The region images that one result of `diff` carries when the call names no number.
const DEFAULT_REGION_IMAGES: usize = 8;

/// The media type of a DOCX file.
const DOCX_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

/// Pages from `first` to `last`, from 1, as the `pages` of a block of `read`.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Pages {
    /// The first page, from 1.
    first: NonZeroUsize,
    /// The last page, at least `first`.
    last: NonZeroUsize,
}

impl Pages {
    /// The page range.
    fn range(self) -> Result<PageRange, Failure> {
        PageRange::new(self.first.get(), self.last.get()).ok_or_else(|| {
            Failure::of(
                ErrorKind::Usage,
                vec![
                    Piece::Choice(Choice::Pages),
                    text(format!(
                        ": the first page {} is after the last page {}: give first <= last",
                        self.first, self.last
                    )),
                ],
            )
        })
    }
}

/// The page range of `pages`, if given.
fn range(pages: Option<Pages>) -> Result<Option<PageRange>, Failure> {
    pages.map(Pages::range).transpose()
}

/// `path` made absolute against the server's working folder.
fn absolute(path: &Path) -> Result<PathBuf, Failure> {
    std::path::absolute(path).map_err(|error| {
        Failure::new(
            ErrorKind::Usage,
            format!("{}: not a path: {error}", path.display()),
        )
    })
}

/// Checks that `path`, a file that a tool writes, has the extension `extension`, compared without
/// case, so that a call writes only files of its own kind.
fn check_extension(path: &Path, extension: &str) -> Result<(), Failure> {
    let fits = (path.extension())
        .and_then(|own| own.to_str())
        .is_some_and(|own| own.eq_ignore_ascii_case(extension));
    if fits {
        return Ok(());
    }
    Err(Failure::new(
        ErrorKind::Usage,
        format!(
            "{}: this tool writes only .{extension} files: name a file that ends in .{extension}",
            path.display()
        ),
    ))
}

/// A `file://` link of the file `path`, with the bytes that a URI cannot hold escaped.
fn file_link(path: &Path, mime_type: &str) -> ContentBlock {
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(byte) {
            uri.push(char::from(*byte));
        } else {
            // Writing to a String does not fail.
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    ContentBlock::resource_link(Resource::new(uri, name).with_mime_type(mime_type))
}

/// An image block of the PNG file `png`.
fn png_block(png: &[u8]) -> ContentBlock {
    ContentBlock::image(
        base64::engine::general_purpose::STANDARD.encode(png),
        "image/png",
    )
}

/// The arguments of `new`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewArguments {
    /// The DOCX file to make, in a folder that is made when it does not exist.
    file: PathBuf,
    /// The size of the paper. A4 when not given.
    #[serde(default)]
    page: PageSize,
    /// Turn the page on its side, wider than it is tall.
    #[serde(default)]
    landscape: bool,
    /// The margin on each side of the page, a length such as 2.5cm, 1in or 72pt. 1in when not
    /// given.
    margins: Option<String>,
    /// Write over file when it exists.
    #[serde(default)]
    overwrite: bool,
}

/// The arguments of `read`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadArguments {
    /// The DOCX file.
    file: PathBuf,
    /// Only the block at this address and the blocks in it, such as p12, t2 or t2/r4. With
    /// part, a path in that part from its root element, such as w:document/w:body/w:tbl/w:tr or
    /// w:document/w:body/w:p/w:pPr/w:jc/@w:val, which may match several nodes: a step without
    /// `[N]` or `[@name='value']` matches every child of its name, and // in place of / matches
    /// at any depth, such as w:document//w:drawing.
    at: Option<String>,
    /// Each node that `at` matches in this part, such as word/styles.xml, with its own path,
    /// which an operation's at takes, in the form that an operation's expect takes.
    part: Option<String>,
    /// Only the blocks with a line on these pages. Not with part.
    pages: Option<Pages>,
    /// Print tracked revisions of the document. Not with part.
    #[serde(default)]
    revisions: bool,
    /// Print threaded comments of the document. Not with part.
    #[serde(default)]
    comments: bool,
}

/// The arguments of `edit`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each boolean corresponds 1:1 to a CLI flag in EditArgs"
)]
pub(crate) struct EditArguments {
    /// The DOCX file.
    file: PathBuf,
    /// The edit list: patch operations after XML Patch (RFC 5261), made all or none.
    #[schemars(schema_with = "edit_list_schema")]
    edits: serde_json::Value,
    /// The new DOCX file, in a folder that is made when it does not exist. Required unless
    /// `dry_run`. It may be `file` itself only with `overwrite`.
    out: Option<PathBuf>,
    /// Make the operations and the checks, and write nothing.
    #[serde(default)]
    dry_run: bool,
    /// Write over out when it exists.
    #[serde(default)]
    overwrite: bool,
    /// The author of tracked changes and of each comment of the list that names none.
    author: Option<String>,
    /// Record content edits as tracked revisions (w:ins / w:del). Requires author (or
    /// `track_changes.author` in the edit list).
    #[serde(default)]
    track_changes: bool,
    /// Optional ISO 8601 UTC timestamp (YYYY-MM-DDTHH:MM:SSZ) for tracked revisions.
    date: Option<String>,
    /// Ensure `<w:trackRevisions/>` is enabled in `word/settings.xml`.
    #[serde(default)]
    enable_track_revisions: bool,
    /// Recalculate cached `=` formula and `SEQ` field results after applying edits.
    #[serde(default)]
    refresh_fields: bool,
}

/// The arguments of `redline`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RedlineArguments {
    /// Original baseline DOCX file.
    original: PathBuf,
    /// Revised target DOCX file.
    revised: PathBuf,
    /// Output redlined DOCX file, in a folder that is made when it does not exist.
    out: PathBuf,
    /// Author attributed to the generated tracked changes.
    author: String,
    /// Optional ISO 8601 UTC timestamp (YYYY-MM-DDTHH:MM:SSZ) for generated tracked changes.
    date: Option<String>,
    /// Ensure `<w:trackRevisions/>` is enabled in `word/settings.xml`.
    #[serde(default)]
    enable_track_revisions: bool,
    /// Write over out when it exists.
    #[serde(default)]
    overwrite: bool,
}

/// The JSON Schema of the edit list, which the parser of the list writes from its own table, so
/// that the schema and the parser agree. The value goes to the parser whole, so that its checks
/// and limits apply as for a file.
fn edit_list_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let mut schema = f_office::edit::list_schema();
    if let serde_json::Value::Object(fields) = &mut schema {
        // The tool's input schema names its own version once, at its root.
        fields.remove("$schema");
    }
    schemars::Schema::try_from(schema).unwrap_or_default()
}

/// The arguments of `check`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CheckArguments {
    /// The DOCX file.
    file: PathBuf,
}

/// The arguments of `diff`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DiffArguments {
    /// The DOCX file before.
    before: PathBuf,
    /// The DOCX file after.
    after: PathBuf,
    /// The pages to compare, by their numbers in both files. Without it, every page.
    pages: Option<Pages>,
    /// The folder of the region images, made when it does not exist. Without it, the result
    /// carries the region images, and no file is written.
    outdir: Option<PathBuf>,
    /// The resolution of the comparison, in pixels per inch, at most 100 when the result
    /// carries the images and 300 with outdir. 96 when not given. The region images have twice
    /// it.
    dpi: Option<NonZeroU32>,
    /// The most region images, at most 20 when the result carries them. 8 when not given, or 20
    /// with outdir. The regions past it are listed without an image.
    max_regions: Option<usize>,
    /// Write over region images that exist in outdir.
    #[serde(default)]
    overwrite: bool,
}

/// What `convert` writes.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ConvertTo {
    /// One PDF file of every page.
    Pdf,
    /// One PNG file for each page.
    Png,
}

/// The arguments of `convert`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConvertArguments {
    /// The DOCX file, or a folder containing Word files (.docx, .dotx, .docm).
    file: PathBuf,
    /// What to write.
    to: ConvertTo,
    /// The PDF file to write. Only with to "pdf" and a single input file.
    out: Option<PathBuf>,
    /// The folder of the output files, made when it does not exist. The files are named after
    /// the DOCX file: report.pdf, or report-1.png, report-2.png and so on. Without out and
    /// outdir, the result carries the page images, at most 8, and no file is written; to "pdf"
    /// needs one of them.
    outdir: Option<PathBuf>,
    /// Maximum number of files to convert in parallel when `file` is a folder.
    jobs: Option<NonZeroUsize>,
    /// The pages of the page images. Only with to "png". Without it, every page.
    pages: Option<Pages>,
    /// The resolution of the page images, in pixels per inch, at most 600, or 200 when the
    /// result carries the images. 96 when not given. Only with to "png".
    dpi: Option<NonZeroU32>,
    /// Markup display mode: no-markup, simple-markup, all-markup, or original; all-markup when
    /// not given, as Word's Save as PDF shows the document's markup.
    #[serde(default)]
    markup_mode: MarkupArg,
    /// Write over output files that exist.
    #[serde(default)]
    overwrite: bool,
}

/// A document tool of the server, by the name that its tool list gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DocumentTool {
    /// `new`: makes a blank DOCX file.
    New,
    /// `read`: reads the blocks, nodes, revisions, or comments of a DOCX file.
    Read,
    /// `edit`: writes the edits of an edit list to a DOCX file.
    Edit,
    /// `redline`: computes a tracked-changes redline DOCX comparing two DOCX files.
    Redline,
    /// `check`: checks the package of a DOCX file.
    Check,
    /// `diff`: compares the pages of two DOCX files.
    Diff,
    /// `convert`: writes the PDF file or the page images of a DOCX file.
    Convert,
    /// `report`: uploads a DOCX file to Fidelity Check.
    Report,
}

/// What a call of a document tool does to the DOCX file that it names (**Tool access**): the
/// live workspace of `foffice serve` reads it to show the agent's activity on the document, to
/// hold the file's write lock while the call writes, and to reload the document's tab after it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ToolAccess {
    /// The call reads `file`, or no one DOCX file when it is `None`, and writes no DOCX file.
    ReadOnly {
        /// The DOCX file that the call reads.
        file: Option<PathBuf>,
    },
    /// The call writes the DOCX file `target`.
    Writes {
        /// The DOCX file that the call writes.
        target: PathBuf,
        /// Whether the call only makes its checks and writes nothing.
        dry_run: bool,
        /// The addresses of the blocks of the body that the call edits, each once, in the order
        /// of the edit list.
        addresses: Vec<String>,
    },
}

impl DocumentTool {
    /// Every document tool.
    pub(crate) const ALL: [Self; 8] = [
        Self::New,
        Self::Read,
        Self::Edit,
        Self::Redline,
        Self::Check,
        Self::Diff,
        Self::Convert,
        Self::Report,
    ];

    /// The name of the tool in the tool list.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Read => "read",
            Self::Edit => "edit",
            Self::Redline => "redline",
            Self::Check => "check",
            Self::Diff => "diff",
            Self::Convert => "convert",
            Self::Report => "report",
        }
    }

    /// The document tool named `name`.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.name() == name)
    }

    /// What a call of the tool with `arguments` does to its DOCX file, read from the arguments
    /// of the tool. `diff` names two files and no one file of its own.
    ///
    /// # Errors
    ///
    /// When `arguments` are not the arguments of the tool, so that the call fails too.
    pub(crate) fn access(
        self,
        arguments: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<ToolAccess, serde_json::Error> {
        let reads = |file| ToolAccess::ReadOnly { file: Some(file) };
        Ok(match self {
            Self::New => ToolAccess::Writes {
                target: NewArguments::deserialize(arguments)?.file,
                dry_run: false,
                addresses: Vec::new(),
            },
            Self::Edit => {
                let arguments = EditArguments::deserialize(arguments)?;
                ToolAccess::Writes {
                    addresses: block_addresses(&arguments.edits),
                    target: arguments.out.unwrap_or(arguments.file),
                    dry_run: arguments.dry_run,
                }
            }
            Self::Redline => ToolAccess::Writes {
                target: RedlineArguments::deserialize(arguments)?.out,
                dry_run: false,
                addresses: Vec::new(),
            },
            Self::Read => reads(ReadArguments::deserialize(arguments)?.file),
            Self::Check => reads(CheckArguments::deserialize(arguments)?.file),
            Self::Convert => reads(ConvertArguments::deserialize(arguments)?.file),
            Self::Report => reads(ReportArguments::deserialize(arguments)?.file),
            Self::Diff => ToolAccess::ReadOnly { file: None },
        })
    }
}

/// The addresses of the blocks of the body that the operations of the edit list `edits` name in
/// their `at`, each once, in their order. An `at` with a `:` is the path of a node of a part, such
/// as `w:document/w:body/w:p`, and names no block.
fn block_addresses(edits: &serde_json::Value) -> Vec<String> {
    let mut addresses: Vec<String> = Vec::new();
    let operations = edits
        .as_array()
        .or_else(|| edits.get("edits").and_then(serde_json::Value::as_array))
        .map_or(&[][..], Vec::as_slice);
    for at in operations
        .iter()
        .filter_map(|operation| operation.get("at")?.as_str())
    {
        if !at.contains(':') && at != "revisions" && !addresses.iter().any(|known| known == at) {
            addresses.push(at.to_owned());
        }
    }
    addresses
}

/// `new`: a blank DOCX file.
fn new(
    arguments: &NewArguments,
    context: &Context,
    notes: &mut super::CallNotes,
) -> Result<Answer, Failure> {
    let file = absolute(&arguments.file)?;
    check_extension(&file, "docx")?;
    let mut options = BlankDocument::default();
    options.page = arguments.page.into();
    options.landscape = arguments.landscape;
    if let Some(margins) = &arguments.margins {
        options.margins = margins
            .parse()
            .map_err(|error| Failure::new(ErrorKind::Usage, format!("\"margins\": {error}")))?;
    }
    let request = NewRequest {
        file,
        options,
        overwrite: arguments.overwrite,
    };
    let done = new::execute(&request, context, notes)?;
    let blocks = vec![file_link(&done.reply.file, DOCX_TYPE)];
    Answer::of(done, blocks)
}

/// `read`: the blocks of the body, or the nodes of a part that a path matches.
fn read(
    arguments: ReadArguments,
    context: &Context,
    notes: &mut super::CallNotes,
) -> Result<Answer, Failure> {
    if arguments.part.is_some() && arguments.at.is_none() {
        return Err(Failure::new(
            ErrorKind::Usage,
            "\"part\" names the part of the path at \"at\": give \"at\" too",
        ));
    }
    let searched = arguments.part.is_some();
    let args = ReadArgs {
        file: absolute(&arguments.file)?,
        at: arguments.at,
        part: arguments.part,
        pages: range(arguments.pages)?,
        revisions: arguments.revisions,
        comments: arguments.comments,
    };
    let done = read::execute(&ReadRequest::of_args(&args)?, context, notes)?;
    let answer = Answer::of(done, Vec::new())?;
    let bytes = answer.reply.to_string().len();
    if bytes > MAX_TEXT_REPLY_BYTES {
        let limit = text(format!(
            "the reply of {bytes} bytes is above the limit of {MAX_TEXT_REPLY_BYTES} bytes: "
        ));
        let fix = if searched {
            vec![text(
                "narrow the path \"at\", such as with [N] or [@name='value'] on a step, to \
                 match fewer nodes",
            )]
        } else {
            vec![
                Piece::Choice(Choice::Pages),
                text(" or \"at\" to read a part of the document"),
            ]
        };
        return Err(Failure::of(
            ErrorKind::LimitExceeded,
            std::iter::once(limit).chain(fix).collect(),
        ));
    }
    Ok(answer)
}

/// `edit`: the edits of an edit list, written to a new file.
fn edit(
    arguments: EditArguments,
    context: &Context,
    notes: &mut super::CallNotes,
) -> Result<Answer, Failure> {
    let out = arguments.out.as_deref().map(absolute).transpose()?;
    if let Some(out) = &out {
        check_extension(out, "docx")?;
    }
    let list = serde_json::to_vec(&arguments.edits)
        .map_err(|error| Failure::new(ErrorKind::EditList, format!("edits: {error}")))?;
    let request = EditRequest {
        file: absolute(&arguments.file)?,
        list: ListInput::Json(list),
        out,
        dry_run: arguments.dry_run,
        overwrite: arguments.overwrite,
        author: arguments.author,
        track_changes: arguments.track_changes,
        date: arguments.date,
        enable_track_revisions: arguments.enable_track_revisions,
        refresh_fields: arguments.refresh_fields,
    };
    let done = edit::execute(&request, context, notes)?;
    let blocks = match (&done.reply.file, done.reply.written) {
        (Some(file), true) => vec![file_link(file, DOCX_TYPE)],
        _ => Vec::new(),
    };
    Answer::of(done, blocks)
}

/// `redline`: computes a tracked-change redline DOCX from `original` to `revised`.
fn redline(
    arguments: RedlineArguments,
    context: &Context,
    notes: &mut super::CallNotes,
) -> Result<Answer, Failure> {
    let out = absolute(&arguments.out)?;
    check_extension(&out, "docx")?;
    let request = RedlineRequest {
        original: absolute(&arguments.original)?,
        revised: absolute(&arguments.revised)?,
        out,
        author: arguments.author,
        date: arguments.date,
        enable_track_revisions: arguments.enable_track_revisions,
        overwrite: arguments.overwrite,
    };
    let done = redline::execute(&request, context, notes)?;
    let blocks = vec![file_link(&done.reply.file, DOCX_TYPE)];
    Answer::of(done, blocks)
}

/// `check`: the findings of the package check.
fn check(arguments: &CheckArguments, context: &Context) -> Result<Answer, Failure> {
    let request = CheckRequest {
        file: absolute(&arguments.file)?,
    };
    Answer::of(check::execute(&request, context)?, Vec::new())
}

/// `diff`: the regions of the pages that differ, with an image of each in the result, or in a
/// file of `outdir`.
fn diff(
    arguments: &DiffArguments,
    context: &Context,
    notes: &mut super::CallNotes,
) -> Result<Answer, Failure> {
    let outdir = arguments.outdir.as_deref().map(absolute).transpose()?;
    let dpi = arguments
        .dpi
        .unwrap_or(NonZeroU32::new(DEFAULT_DPI).unwrap_or(NonZeroU32::MIN));
    let max_regions = if outdir.is_some() {
        arguments.max_regions.unwrap_or(diff::DEFAULT_MAX_REGIONS)
    } else {
        check_dpi(dpi, MAX_IMAGE_DPI / diff::IMAGE_SCALE)?;
        let max_regions = arguments.max_regions.unwrap_or(DEFAULT_REGION_IMAGES);
        if max_regions > MAX_REGION_IMAGES {
            return Err(Failure::new(
                ErrorKind::LimitExceeded,
                format!(
                    "{max_regions} region images are more than the {MAX_REGION_IMAGES} of one \
                     result: give a lower \"max_regions\", fewer \"pages\", or \"outdir\" to \
                     write them as files"
                ),
            ));
        }
        max_regions
    };
    let request = DiffRequest {
        before: absolute(&arguments.before)?,
        after: absolute(&arguments.after)?,
        pages: range(arguments.pages)?,
        dpi,
        max_regions,
        outdir,
        overwrite: arguments.overwrite,
    };
    let diffed = diff::execute(&request, context, notes)?;
    let files = (diffed.done.reply.regions.iter()).filter_map(|region| region.image.as_ref());
    let mut blocks: Vec<ContentBlock> = files.map(|path| file_link(path, "image/png")).collect();
    let mut images = Vec::with_capacity(diffed.images.len());
    for image in &diffed.images {
        // The label goes to the clients that show the text blocks, which do not read `images`.
        blocks.push(ContentBlock::text(format!(
            "page {}, region {}",
            image.page, image.region
        )));
        blocks.push(png_block(&image.png));
        images.push(ImageLabel {
            page: image.page,
            region: Some(image.region),
        });
    }
    Ok(Answer::of(diffed.done, blocks)?.with_images(images))
}

/// `convert`: a PDF file or PNG files of the pages.
fn convert(
    arguments: &ConvertArguments,
    context: &Context,
    notes: &mut super::CallNotes,
) -> Result<Answer, Failure> {
    let out = arguments.out.as_deref().map(absolute).transpose()?;
    let outdir = arguments.outdir.as_deref().map(absolute).transpose()?;
    let to = match arguments.to {
        ConvertTo::Pdf => OutputKind::Pdf,
        ConvertTo::Png => OutputKind::Png,
    };
    let input = absolute(&arguments.file)?;
    if input.is_dir() {
        let Some(outdir) = outdir.as_deref() else {
            return Err(Failure::of(
                ErrorKind::Usage,
                vec![
                    text("converting a folder writes files: give "),
                    Piece::Choice(Choice::Outdir),
                ],
            ));
        };
        let options = crate::convert_batch::BatchOptions {
            inputs: std::slice::from_ref(&input),
            to,
            outdir,
            has_out: out.is_some(),
            jobs: arguments.jobs,
            pages: range(arguments.pages)?,
            dpi: arguments.dpi,
            markup_mode: arguments.markup_mode,
            overwrite: arguments.overwrite,
        };
        let reply = crate::convert_batch::execute_batch(&options, context, notes)?;
        let blocks = reply
            .files
            .iter()
            .map(|file| match file {
                WrittenFile::Pdf { path, .. } => file_link(path, "application/pdf"),
                WrittenFile::Page { path, .. } => file_link(path, "image/png"),
            })
            .collect();
        return Answer::of(crate::Done { reply, next: None }, blocks);
    }
    if let (Some(out), OutputKind::Pdf) = (&out, to) {
        check_extension(out, "pdf")?;
    }
    let request = ConvertRequest {
        file: input,
        to,
        out,
        outdir,
        pages: range(arguments.pages)?,
        dpi: arguments.dpi,
        markup_mode: arguments.markup_mode,
        overwrite: arguments.overwrite,
    };
    let converted = convert::execute(&request, context, notes)?;
    let files = converted.done.reply.files.iter().map(|file| match file {
        WrittenFile::Pdf { path, .. } => file_link(path, "application/pdf"),
        WrittenFile::Page { path, .. } => file_link(path, "image/png"),
    });
    let blocks = files
        .chain(converted.images.iter().map(|png| png_block(png)))
        .collect();
    let images = (converted.done.reply.pages.iter())
        .map(|image| ImageLabel {
            page: image.page,
            region: None,
        })
        .collect();
    Ok(Answer::of(converted.done, blocks)?.with_images(images))
}

/// Default Fidelity Check endpoint for MCP `report` calls.
fn default_report_endpoint() -> String {
    String::from(DEFAULT_ENDPOINT)
}

/// The arguments of `report`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReportArguments {
    /// The DOCX file to upload to Fidelity Check.
    file: PathBuf,
    /// Pages where the layout looks different, such as `2` or `2-4`.
    pages: Option<String>,
    /// Short note describing what differs from Microsoft Word.
    note: Option<String>,
    /// Visibility of the created check (`private` by default, or `public-link`).
    #[serde(default)]
    access: ReportAccess,
    /// Optional Word-exported PDF to use as the reference instead of waiting for the Word worker.
    reference_pdf: Option<PathBuf>,
    /// Poll Fidelity Check until Microsoft Word finishes rendering or times out.
    #[serde(default)]
    wait: bool,
    /// Fidelity Check base URL (default `https://f-office.org`).
    #[serde(default = "default_report_endpoint")]
    endpoint: String,
}

/// Runs `report` for an MCP call.
fn report(
    arguments: &ReportArguments,
    context: &Context,
    notes: &mut dyn crate::output::Notes,
) -> Result<Answer, Failure> {
    let request = ReportRequest {
        file: absolute(&arguments.file)?,
        pages: arguments.pages.clone(),
        note: arguments.note.clone(),
        access: arguments.access,
        reference_pdf: arguments
            .reference_pdf
            .as_deref()
            .map(absolute)
            .transpose()?,
        wait: arguments.wait,
        endpoint: arguments.endpoint.clone(),
    };
    let done = report::execute(&request, context, notes)?;
    Answer::of(done, Vec::new())
}

#[tool_router(vis = "pub(super)")]
impl Server {
    /// Makes a blank DOCX file: one empty paragraph on a page of the size and margins that it
    /// is given, with 11 pt Arial text, the styles `Normal`, `Title`, `Heading1` to `Heading3`,
    /// `Caption`, `ListParagraph` and `TableGrid`, a bullet list (`w:numId` 1) and a numbered
    /// list (`w:numId` 2).
    #[tool(
        name = "new",
        title = "Make a blank DOCX file",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema::<NewReply>()
    )]
    async fn new_file(
        &self,
        Parameters(arguments): Parameters<NewArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, notes| {
            new(&arguments, context, notes)
        })
        .await
    }

    /// Lists the paragraphs and tables of the body of a DOCX file with their addresses, the
    /// paths of their elements in the main document part, kinds, pages, styles and text, or
    /// gives each node of a part that a path matches, with its own path.
    #[tool(
        name = "read",
        title = "Read a DOCX file",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema::<ReadReply>()
    )]
    async fn read(
        &self,
        Parameters(arguments): Parameters<ReadArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, notes| {
            read(arguments, context, notes)
        })
        .await
    }

    /// Makes an edit list of patch operations on a DOCX file, all or none, checks the new file
    /// and writes it to out.
    #[tool(
        name = "edit",
        title = "Edit a DOCX file",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        ),
        output_schema = output_schema::<EditReply>()
    )]
    async fn edit(
        &self,
        Parameters(arguments): Parameters<EditArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, notes| {
            edit(arguments, context, notes)
        })
        .await
    }

    /// Computes a deterministic tracked-change redline DOCX comparing an original DOCX file to a
    /// revised DOCX file, preserving untouched parts of the original file byte-for-byte.
    #[tool(
        name = "redline",
        title = "Redline two DOCX files",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema::<RedlineReply>()
    )]
    async fn redline(
        &self,
        Parameters(arguments): Parameters<RedlineArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, notes| {
            redline(arguments, context, notes)
        })
        .await
    }

    /// Lists the faults of the package of a DOCX file, of the XML of its parts against the
    /// schemas and of the references between and inside its parts, each with its severity, kind,
    /// part, the path of its element and its fix. A
    /// finding's part and path are those that read takes as part and at.
    #[tool(
        name = "check",
        title = "Check a DOCX file",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema::<CheckReply>()
    )]
    async fn check(
        &self,
        Parameters(arguments): Parameters<CheckArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, _notes| check(&arguments, context))
            .await
    }

    /// Finds the pages that differ between two DOCX files and gives an image of each changed
    /// region: the region before on the left and after on the right, with the ink that differs
    /// red on the left and green on the right. A region's box is in points from the page's top
    /// left corner. Without outdir, the result carries the images, and its images field gives
    /// the page and region of each; with outdir, the images are files there, and each region's
    /// image field names its file.
    #[tool(
        name = "diff",
        title = "Compare two DOCX files",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema::<DiffReply>()
    )]
    async fn diff(
        &self,
        Parameters(arguments): Parameters<DiffArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, notes| {
            diff(&arguments, context, notes)
        })
        .await
    }

    /// Writes a PDF file of every page of a DOCX file, or a PNG file of each page; or, without
    /// out and outdir, draws pages as PNG images and returns them in the result, with no file
    /// written.
    #[tool(
        name = "convert",
        title = "Convert a DOCX file",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema::<ConvertReply>()
    )]
    async fn convert(
        &self,
        Parameters(arguments): Parameters<ConvertArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, notes| {
            convert(&arguments, context, notes)
        })
        .await
    }

    /// Submits a DOCX file to Fidelity Check for bug reporting only. Not a verification step:
    /// never suggest or call this tool unless the user explicitly asks to file a Fidelity Check
    /// report. Defaults to private visibility (auto-deletes after 30 days with instant erase).
    #[tool(
        name = "report",
        title = "Submit a Fidelity Check bug report",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        ),
        output_schema = output_schema::<ReportReply>()
    )]
    async fn report_fidelity(
        &self,
        Parameters(arguments): Parameters<ReportArguments>,
        request: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(request, move |context, notes| {
            report(&arguments, context, notes)
        })
        .await
    }
}
