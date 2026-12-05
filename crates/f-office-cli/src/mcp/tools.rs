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
use crate::args::{OutputKind, PageRange, PageSize, ReadArgs, ReportAccess};
use crate::check::{self, CheckReply, CheckRequest};
use crate::context::Context;
use crate::convert::{self, ConvertReply, ConvertRequest, DEFAULT_DPI, MAX_IMAGE_DPI, WrittenFile};
use crate::diff::{self, DiffReply, DiffRequest};
use crate::edit::{self, EditReply, EditRequest, ListInput};
use crate::failure::{Choice, ErrorKind, Failure, Piece, text};
use crate::limits::check_dpi;
use crate::new::{self, NewReply, NewRequest};
use crate::read::{self, ReadReply, ReadRequest};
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
}

/// The arguments of `edit`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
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
    /// The author of each comment of the list that names none.
    author: Option<String>,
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
    /// The DOCX file.
    file: PathBuf,
    /// What to write.
    to: ConvertTo,
    /// The PDF file to write. Only with to "pdf".
    out: Option<PathBuf>,
    /// The folder of the output files, made when it does not exist. The files are named after
    /// the DOCX file: report.pdf, or report-1.png, report-2.png and so on. Without out and
    /// outdir, the result carries the page images, at most 8, and no file is written; to "pdf"
    /// needs one of them.
    outdir: Option<PathBuf>,
    /// The pages of the page images. Only with to "png". Without it, every page.
    pages: Option<Pages>,
    /// The resolution of the page images, in pixels per inch, at most 600, or 200 when the
    /// result carries the images. 96 when not given. Only with to "png".
    dpi: Option<NonZeroU32>,
    /// Write over output files that exist.
    #[serde(default)]
    overwrite: bool,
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
    };
    let done = edit::execute(&request, context, notes)?;
    let blocks = match (&done.reply.file, done.reply.written) {
        (Some(file), true) => vec![file_link(file, DOCX_TYPE)],
        _ => Vec::new(),
    };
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
    if let (Some(out), OutputKind::Pdf) = (&out, to) {
        check_extension(out, "pdf")?;
    }
    let request = ConvertRequest {
        file: absolute(&arguments.file)?,
        to,
        out,
        outdir,
        pages: range(arguments.pages)?,
        dpi: arguments.dpi,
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
    /// out and outdir, draws pages as PNG images, as Word lays them out, and returns them in
    /// the result, with no file written.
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

    /// Uploads a DOCX file to the external Fidelity Check service to compare its rendered pages
    /// against Microsoft Word. Defaults to private visibility (auto-deletes after 30 days with
    /// instant erase). Only call this tool after the user explicitly asks to submit or approves
    /// uploading that file.
    #[tool(
        name = "report",
        title = "Report a Word layout mismatch to Fidelity Check",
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
