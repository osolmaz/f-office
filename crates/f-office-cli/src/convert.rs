//! `foffice convert`: a PDF file of every page, or a PNG image of each page, written as files,
//! or, when the call names no output file or folder, page images that the result carries.

use std::fs::File;
use std::io::BufWriter;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use f_office::Document;
use serde::Serialize;

use crate::Done;
use crate::args::{ConvertArgs, MarkupArg, OutputKind, PageRange};
use crate::context::Context;
use crate::document;
use crate::failure::{Choice, ErrorKind, Failure, Piece, text};
use crate::files::{Staged, png, prepare_outputs, stem, write_page_png};
use crate::limits::{MAX_DPI, check_dpi};
use crate::next::Next;
use crate::output::{Format, Notes, Out, escaped, stop_if_cancelled};
use crate::pages::{out_of_range, page_span};

/// The resolution of page images when a call names none, in pixels per inch.
pub(crate) const DEFAULT_DPI: u32 = 96;

/// The most page images that one result carries, so that one result does not fill the agent's
/// context: about 13,000 tokens of images at 96 pixels per inch.
pub(crate) const MAX_IMAGE_PAGES: usize = 8;

/// The highest resolution of images that a result carries, in pixels per inch: a US Letter page
/// is then 1,700 × 2,200 pixels, and clients scale larger images down.
pub(crate) const MAX_IMAGE_DPI: u32 = 200;

/// What `convert` is asked for.
#[derive(Debug)]
pub(crate) struct ConvertRequest {
    /// The DOCX file.
    pub(crate) file: PathBuf,
    /// What to write.
    pub(crate) to: OutputKind,
    /// The PDF file to write, in place of `NAME.pdf` in `outdir`.
    pub(crate) out: Option<PathBuf>,
    /// The folder of the output files. Without it and without `out`, the result carries the
    /// page images, and no file is written.
    pub(crate) outdir: Option<PathBuf>,
    /// The pages of the page images, or every page.
    pub(crate) pages: Option<PageRange>,
    /// The resolution of the page images, in pixels per inch, when the call names one.
    pub(crate) dpi: Option<NonZeroU32>,
    /// Markup display mode for tracked changes and comments.
    pub(crate) markup_mode: MarkupArg,
    /// Whether to write over output files that exist.
    pub(crate) overwrite: bool,
}

impl ConvertRequest {
    /// The request for one input file from `args`.
    pub(crate) fn of_single(file: PathBuf, args: &ConvertArgs) -> Self {
        Self {
            file,
            to: args.to,
            out: args.out.clone(),
            outdir: Some(args.outdir.clone()),
            pages: args.pages,
            dpi: args.dpi,
            markup_mode: args.markup_mode,
            overwrite: args.overwrite,
        }
    }
}

/// The reply of `convert`: the written files, or the size of each page image of the result.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct ConvertReply {
    /// The pages of the document.
    pub(crate) page_count: usize,
    /// The written files, in page order.
    pub(crate) files: Vec<WrittenFile>,
    /// The page images that the result carries, in page order, when the call names no output
    /// file or folder.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) pages: Vec<PageImage>,
    /// What the call wrote.
    #[serde(skip)]
    pub(crate) to: OutputKind,
}

/// The size of the image of one page that the result carries.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct PageImage {
    /// The page, from 1.
    pub(crate) page: usize,
    /// The width of its image, in pixels.
    pub(crate) width_px: u32,
    /// The height of its image, in pixels.
    pub(crate) height_px: u32,
}

/// What `convert` gives: the reply and the next step, and the PNG file of each page image of
/// the reply's `pages`.
pub(crate) struct Converted {
    /// The reply and the next step.
    pub(crate) done: Done<ConvertReply>,
    /// The PNG file of each page image that the result carries, in page order.
    pub(crate) images: Vec<Vec<u8>>,
}

/// A file that `convert` wrote.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub(crate) enum WrittenFile {
    /// The image of one page.
    Page {
        /// The file.
        path: PathBuf,
        /// The page, from 1.
        page: usize,
    },
    /// A PDF file of every page.
    Pdf {
        /// The file.
        path: PathBuf,
        /// The number of pages.
        pages: usize,
    },
}

/// Runs `foffice convert`.
///
/// # Errors
///
/// When [`execute`] or batch conversion fails.
pub(crate) fn run(args: &ConvertArgs, context: &Context, out: &mut Out<'_>) -> Result<(), Failure> {
    if let [single] = args.file.as_slice()
        && !single.is_dir()
    {
        let Converted { done, .. } = execute(
            &ConvertRequest::of_single(single.clone(), args),
            context,
            out,
        )?;
        print(&done.reply, out);
        if let Some(next) = &done.next {
            out.next(next.command_line());
        }
        return Ok(());
    }
    crate::convert_batch::run_batch(args, context, out)
}

/// Validates `--to` against `--pages`, `--dpi`, and `--out`.
pub(crate) fn validate_output_options(
    to: OutputKind,
    pages: Option<PageRange>,
    dpi: Option<NonZeroU32>,
    has_out: bool,
) -> Result<(), Failure> {
    if to == OutputKind::Pdf && pages.is_some() {
        return Err(Failure::of(
            ErrorKind::Usage,
            vec![
                Piece::Choice(Choice::Pages),
                text(" chooses page images, and a PDF file holds every page: use "),
                Piece::Choice(Choice::ToPng),
                text(", or leave out "),
                Piece::Choice(Choice::Pages),
            ],
        ));
    }
    if to == OutputKind::Pdf && dpi.is_some() {
        return Err(Failure::of(
            ErrorKind::Usage,
            vec![
                Piece::Choice(Choice::Dpi),
                text(" is the resolution of page images, and a PDF file has none: use "),
                Piece::Choice(Choice::ToPng),
                text(", or leave out "),
                Piece::Choice(Choice::Dpi),
            ],
        ));
    }
    if to == OutputKind::Png && has_out {
        return Err(Failure::of(
            ErrorKind::Usage,
            vec![
                Piece::Choice(Choice::Out),
                text(" names one PDF file: use "),
                Piece::Choice(Choice::Outdir),
                text(" DIR for PNG page images"),
            ],
        ));
    }
    Ok(())
}

/// Writes the files of `request`, or draws its page images into the result when it names no
/// output file or folder, with the warnings on `notes`.
///
/// # Errors
///
/// When the request asks for pages of a PDF file or for one file of page images, the document
/// does not open, the pages are out of range, the files cannot be made, or an output file exists
/// without `overwrite` or cannot be written; and for page images in the result, when the request
/// asks for a PDF file, for more than [`MAX_IMAGE_PAGES`] pages or a resolution above
/// [`MAX_IMAGE_DPI`].
pub(crate) fn execute(
    request: &ConvertRequest,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Converted, Failure> {
    validate_output_options(
        request.to,
        request.pages,
        request.dpi,
        request.out.is_some(),
    )?;
    let outdir = match (&request.outdir, &request.out) {
        (Some(outdir), _) => outdir.clone(),
        (None, Some(out)) => folder_of(out),
        (None, None) => return draw_into_result(request, context, notes),
    };
    if let Some(dpi) = request.dpi {
        check_dpi(dpi, MAX_DPI)?;
    }
    context.check_allowed(&request.file)?;
    context.check_allowed(request.out.as_deref().unwrap_or(&outdir))?;
    let document =
        document::open_with_markup(&request.file, request.markup_mode.into(), context, notes)?;
    let stem = stem(&request.file);
    let files = match request.to {
        OutputKind::Pdf => write_pdf(&document, request, &outdir, &stem, context, notes)?,
        OutputKind::Png => write_page_images(&document, request, &outdir, &stem, notes)?,
    };
    Ok(Converted {
        done: Done {
            reply: ConvertReply {
                page_count: document.page_count(),
                files,
                pages: Vec::new(),
                to: request.to,
            },
            next: Some(Next::Read {
                file: request.file.clone(),
            }),
        },
        images: Vec::new(),
    })
}

/// The folder of the file `path`: its parent, or the working folder.
fn folder_of(path: &Path) -> PathBuf {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

/// Draws the pages of `request` as PNG images that the result carries, and writes no file, with
/// the warnings and the progress on `notes`.
fn draw_into_result(
    request: &ConvertRequest,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Converted, Failure> {
    if request.to == OutputKind::Pdf {
        return Err(Failure::of(
            ErrorKind::Usage,
            vec![
                text("a PDF file goes to a file: give "),
                Piece::Choice(Choice::Out),
                text(" or "),
                Piece::Choice(Choice::Outdir),
            ],
        ));
    }
    let dpi = request
        .dpi
        .unwrap_or(NonZeroU32::new(DEFAULT_DPI).unwrap_or(NonZeroU32::MIN));
    check_dpi(dpi, MAX_IMAGE_DPI)?;
    if let Some(pages) = request.pages {
        check_image_pages(pages.last().get() - pages.first().get() + 1)?;
    }
    context.check_allowed(&request.file)?;
    let document =
        document::open_with_markup(&request.file, request.markup_mode.into(), context, notes)?;
    let count = document.page_count();
    let span = page_span(request.pages, count)?;
    let total = span.clone().count();
    check_image_pages(total)?;
    let next = PageRange::new(*span.start(), *span.end()).map(|pages| Next::ReadPages {
        file: request.file.clone(),
        pages,
    });
    let fonts = document.fonts();
    let mut rasterizer = f_office_raster::Rasterizer::new();
    let mut pages = Vec::with_capacity(total);
    let mut images = Vec::with_capacity(total);
    for number in span {
        stop_if_cancelled(notes)?;
        let page = number
            .checked_sub(1)
            .and_then(|index| document.page(index))
            .ok_or_else(|| out_of_range(number, count))?;
        let drawn = rasterizer
            .render_page(page, fonts, dpi.get())
            .map_err(|error| {
                Failure::of(
                    ErrorKind::Render,
                    vec![
                        text(format!(
                            "page {number} cannot be drawn at {dpi} pixels per inch: {error}: \
                             choose a lower "
                        )),
                        Piece::Choice(Choice::Dpi),
                        text(", or report the file to F-Office"),
                    ],
                )
            })?;
        notes.drawing_warnings(&drawn.warnings);
        pages.push(PageImage {
            page: number,
            width_px: drawn.value.width(),
            height_px: drawn.value.height(),
        });
        images.push(png(&drawn.value, number)?);
        notes.progress(pages.len(), total);
    }
    Ok(Converted {
        done: Done {
            reply: ConvertReply {
                page_count: count,
                files: Vec::new(),
                pages,
                to: request.to,
            },
            next,
        },
        images,
    })
}

/// Checks that `total` page images fit in one result.
fn check_image_pages(total: usize) -> Result<(), Failure> {
    if total <= MAX_IMAGE_PAGES {
        return Ok(());
    }
    Err(Failure::of(
        ErrorKind::LimitExceeded,
        vec![
            text(format!(
                "{total} pages are more than the {MAX_IMAGE_PAGES} page images of one result: \
                 give fewer "
            )),
            Piece::Choice(Choice::Pages),
            text(" and call again for the rest, or give "),
            Piece::Choice(Choice::Outdir),
            text(" to write them as files"),
        ],
    ))
}

/// Writes the PDF file of `document` to `request.out`, or to `STEM.pdf` in `outdir`, with the
/// warnings of the writer on `notes`.
pub(crate) fn write_pdf(
    document: &Document,
    request: &ConvertRequest,
    outdir: &Path,
    stem: &str,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Vec<WrittenFile>, Failure> {
    let (dir, path) = match &request.out {
        Some(path) => (folder_of(path), path.clone()),
        None => (outdir.to_path_buf(), outdir.join(format!("{stem}.pdf"))),
    };
    prepare_outputs(std::slice::from_ref(&path), &dir, request.overwrite)?;
    let mut staged = Staged::default();
    let file = File::create(staged.stage(&path)).map_err(|error| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot write {}: {error}", path.display()),
        )
    })?;
    let mut writer = BufWriter::new(file);
    let pdf = match document.write_pdf_to(&mut writer) {
        Ok(pdf) => pdf,
        Err(error) => {
            return Err(Failure::of_document(
                &request.file,
                &error,
                context.layered()?,
            ));
        }
    };
    writer.into_inner().map_err(|error| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot write {}: {}", path.display(), error.error()),
        )
    })?;
    stop_if_cancelled(notes)?;
    staged.commit()?;
    notes.warnings(&pdf.warnings);
    Ok(vec![WrittenFile::Pdf {
        path,
        pages: document.page_count(),
    }])
}

/// Renders and streams each requested page image directly to disk in `outdir` without buffering
/// all PNG files in memory, checking existing files up front so `--overwrite` rules remain
/// atomic.
pub(crate) fn write_page_images(
    document: &Document,
    request: &ConvertRequest,
    outdir: &Path,
    stem: &str,
    notes: &mut dyn Notes,
) -> Result<Vec<WrittenFile>, Failure> {
    let fonts = document.fonts();
    let count = document.page_count();
    let span = page_span(request.pages, count)?;
    let digits = count.to_string().len();
    let targets: Vec<(usize, PathBuf)> = span
        .map(|number| (number, outdir.join(format!("{stem}-{number:0digits$}.png"))))
        .collect();
    let paths: Vec<PathBuf> = targets.iter().map(|(_, path)| path.clone()).collect();
    prepare_outputs(&paths, outdir, request.overwrite)?;

    let dpi = request.dpi.map_or(DEFAULT_DPI, NonZeroU32::get);
    let mut rasterizer = f_office_raster::Rasterizer::new();
    let mut reported = Vec::with_capacity(targets.len());
    let mut staged = Staged::default();
    let total = targets.len();
    for (number, path) in targets {
        stop_if_cancelled(notes)?;
        let page = number
            .checked_sub(1)
            .and_then(|index| document.page(index))
            .ok_or_else(|| out_of_range(number, count))?;
        let warnings = write_page_png(
            &staged.stage(&path),
            page,
            fonts,
            dpi,
            (&request.file, number),
            &mut rasterizer,
        )?;
        notes.drawing_warnings(&warnings);
        reported.push(WrittenFile::Page { path, page: number });
        notes.progress(reported.len(), total);
    }
    stop_if_cancelled(notes)?;
    staged.commit()?;
    Ok(reported)
}

/// Writes the reply in the format of `out`.
pub(crate) fn print(reply: &ConvertReply, out: &mut Out<'_>) {
    match out.format {
        Format::Json => out.reply(reply),
        Format::Quiet => {
            for file in &reply.files {
                out.data(file.path().display());
            }
        }
        Format::Agent => {
            out.data(if reply.to == OutputKind::Pdf {
                "path\tpages"
            } else {
                "path\tpage"
            });
            for file in &reply.files {
                let (path, number) = match file {
                    WrittenFile::Page { path, page } => (path, page),
                    WrittenFile::Pdf { path, pages } => (path, pages),
                };
                let path = path.to_string_lossy();
                out.data(format_args!("{}\t{number}", escaped(&path)));
            }
        }
        Format::Human => {
            let p = out.palette();
            for file in &reply.files {
                match file {
                    WrittenFile::Page { path, page } => {
                        out.data(format_args!(
                            "{}  {}",
                            p.success(path.display()),
                            p.dim(format_args!("page {page}"))
                        ));
                    }
                    WrittenFile::Pdf { path, pages } => {
                        out.data(format_args!(
                            "{}  {}",
                            p.success(path.display()),
                            p.dim(format_args!("{pages} pages"))
                        ));
                    }
                }
            }
        }
    }
}

impl WrittenFile {
    /// The file's path.
    const fn path(&self) -> &PathBuf {
        match self {
            Self::Page { path, .. } | Self::Pdf { path, .. } => path,
        }
    }
}
