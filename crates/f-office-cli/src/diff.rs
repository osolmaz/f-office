//! `foffice diff`: the pages that differ between two DOCX files laid out for one target, paired
//! by number, and the changed regions of each changed page, with an image of each (**Changed
//! region** and **Region image**).

use std::collections::HashSet;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use f_office::{Document, FontDatabase, MarkupMode, Page, Warned, Warning, Warnings};
use f_office_raster::Pixmap;
use serde::Serialize;

use crate::Done;
use crate::args::{DiffArgs, PageRange};
use crate::configuration::Layered;
use crate::context::Context;
use crate::document;
use crate::failure::{ErrorKind, Failure};
use crate::files::{Written, png, stem, write_all};
use crate::limits::{MAX_DPI, check_dpi};
use crate::next::Next;
use crate::output::{Format, Notes, Out, escaped, stop_if_cancelled};
use crate::pages::{POINTS_PER_INCH, PageChanges, page_span};

mod regions;

use regions::{PixelBox, changed_regions, region_image};

/// The exit code of `foffice diff` when a page differs, as diff(1) gives it; the codes of errors
/// start at 2.
pub const PAGES_DIFFER: u8 = 1;

/// How many times the resolution of the comparison the region images are drawn at.
pub(crate) const IMAGE_SCALE: u32 = 2;

/// The most region images that one call writes as files when it names no number.
pub(crate) const DEFAULT_MAX_REGIONS: usize = 20;

/// What `diff` is asked for.
#[derive(Debug)]
pub(crate) struct DiffRequest {
    /// The DOCX file before.
    pub(crate) before: PathBuf,
    /// The DOCX file after.
    pub(crate) after: PathBuf,
    /// The pages to compare, by their numbers in both files, or every page.
    pub(crate) pages: Option<PageRange>,
    /// The resolution of the comparison, in pixels per inch; the region images have twice it.
    pub(crate) dpi: NonZeroU32,
    /// The most region images of the call.
    pub(crate) max_regions: usize,
    /// The folder of the region images, or none to give them in the result.
    pub(crate) outdir: Option<PathBuf>,
    /// Whether to write over region images that exist.
    pub(crate) overwrite: bool,
}

/// The reply of `diff`.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct DiffReply {
    /// The DOCX file before.
    pub(crate) before: PathBuf,
    /// The DOCX file after.
    pub(crate) after: PathBuf,
    /// The page count of the file before.
    pub(crate) pages_before: usize,
    /// The page count of the file after.
    pub(crate) pages_after: usize,
    /// The pages, from 1, that both files have and whose display lists differ.
    pub(crate) changed: Vec<usize>,
    /// The pages, from 1, of the file after past the last page of the file before.
    pub(crate) added: Vec<usize>,
    /// The pages, from 1, of the file before past the last page of the file after.
    pub(crate) removed: Vec<usize>,
    /// The changed regions of the changed pages.
    pub(crate) regions: Vec<Region>,
    /// The regions that got no image because of `max_regions`.
    pub(crate) regions_without_image: usize,
    /// The most region images of the call.
    #[serde(skip)]
    pub(crate) max_regions: usize,
}

/// A changed region (**Changed region**).
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct Region {
    /// The page, from 1.
    pub(crate) page: usize,
    /// The region's number on the page, from 1.
    #[serde(rename = "region")]
    pub(crate) number: usize,
    /// Its box in points from the page's top left corner, to a tenth of a point: left, top,
    /// right, bottom.
    #[serde(rename = "box")]
    pub(crate) points: [f64; 4],
    /// Its image file, when the call wrote one.
    pub(crate) image: Option<PathBuf>,
    /// Whether the call drew an image of it.
    #[serde(skip)]
    pub(crate) drawn: bool,
}

/// A drawn region image (**Region image**): its page and region, and its PNG file.
pub(crate) struct RegionImage {
    /// The page, from 1.
    pub(crate) page: usize,
    /// The region's number on the page, from 1.
    pub(crate) region: usize,
    /// The PNG file.
    pub(crate) png: Vec<u8>,
}

/// What `diff` gives: the reply, the region images and the next step.
pub(crate) struct Diffed {
    /// The reply and the next step.
    pub(crate) done: Done<DiffReply>,
    /// The drawn region images, in the order of the regions, when the call wrote no files.
    pub(crate) images: Vec<RegionImage>,
}

/// What the comparison of the changed pages found: the regions, the region images and the
/// warnings of the drawn pages.
#[derive(Default)]
struct Found {
    regions: Vec<Region>,
    images: Vec<RegionImage>,
    drawing: f_office_raster::Warnings,
}

/// Runs `foffice diff`, and returns whether a page of the compared pages differs.
///
/// # Errors
///
/// When [`execute`] fails.
pub(crate) fn run(args: &DiffArgs, context: &Context, out: &mut Out<'_>) -> Result<bool, Failure> {
    let request = DiffRequest {
        before: args.before.clone(),
        after: args.after.clone(),
        pages: args.pages,
        dpi: args.dpi,
        max_regions: args.max_regions,
        outdir: Some(args.outdir.clone()),
        overwrite: args.overwrite,
    };
    let Diffed { done, .. } = execute(&request, context, out)?;
    let differs = !done.reply.changed.is_empty()
        || !done.reply.added.is_empty()
        || !done.reply.removed.is_empty();
    print(&done.reply, out);
    if let Some(next) = &done.next {
        out.next(next.command_line());
    }
    Ok(differs)
}

/// Compares the pages of `request`, with the warnings on `notes`, and writes the region images
/// into `outdir` when the request names one.
///
/// # Errors
///
/// When a file cannot be read or does not open, the fonts do not load, `pages` lies past the
/// last page of both files, a page cannot be drawn, or a region image exists without
/// `overwrite` or cannot be written.
pub(crate) fn execute(
    request: &DiffRequest,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Diffed, Failure> {
    context.files().check_allowed(&request.before)?;
    context.files().check_allowed(&request.after)?;
    if let Some(outdir) = &request.outdir {
        context.files().check_allowed(outdir)?;
    }
    check_dpi(request.dpi, MAX_DPI / IMAGE_SCALE)?;
    let layered = context.layered()?;
    let fonts = context.fonts(notes)?;
    let before = open(&request.before, fonts, (layered, context))?;
    let after = open(&request.after, fonts, (layered, context))?;
    notes.warnings(&both_warnings(&before.warnings, &after.warnings));
    let (old, new) = (before.value.pages(), after.value.pages());
    let span = page_span(request.pages, old.len().max(new.len()))?;
    let changes = PageChanges::between(old, new).within(&span);
    let found = compare(
        &changes,
        (old, new),
        (before.value.fonts(), after.value.fonts()),
        request,
        notes,
    )?;
    notes.drawing_warnings(&found.drawing);
    let next = next(request, &changes, &found.regions);
    let regions_without_image = found.regions.iter().filter(|region| !region.drawn).count();
    let mut diffed = Diffed {
        done: Done {
            reply: DiffReply {
                before: request.before.clone(),
                after: request.after.clone(),
                pages_before: old.len(),
                pages_after: new.len(),
                changed: changes.changed,
                added: changes.added,
                removed: changes.removed,
                regions: found.regions,
                regions_without_image,
                max_regions: request.max_regions,
            },
            next,
        },
        images: found.images,
    };
    if let Some(outdir) = &request.outdir {
        write_images(&mut diffed, outdir, request, context)?;
    }
    Ok(diffed)
}

/// Writes the region images of `diffed` into `outdir`, all or none, and names each file in its
/// region.
fn write_images(
    diffed: &mut Diffed,
    outdir: &Path,
    request: &DiffRequest,
    context: &Context,
) -> Result<(), Failure> {
    let reply = &mut diffed.done.reply;
    let names = ImageNames {
        outdir,
        stem: stem(&request.after),
        digits: reply.pages_before.max(reply.pages_after).to_string().len(),
    };
    let files: Vec<Written> = std::mem::take(&mut diffed.images)
        .into_iter()
        .map(|image| Written {
            path: names.path(image.page, image.region),
            bytes: image.png,
        })
        .collect();
    write_all(context.files(), &files, outdir, request.overwrite)?;
    for region in reply.regions.iter_mut().filter(|region| region.drawn) {
        region.image = Some(names.path(region.page, region.number));
    }
    Ok(())
}

/// The DOCX file `file` of the context's file store laid out with `fonts` and the configuration
/// `layered`.
fn open(
    file: &Path,
    fonts: &FontDatabase,
    (layered, context): (&Layered, &Context),
) -> Result<Warned<Document>, Failure> {
    let source = document::source(file, context)?;
    document::lay_out_source(source, fonts, (layered, context), MarkupMode::NoMarkup)
        .map_err(|error| Failure::of_document(file, &error, layered))
}

/// The warnings of the file before, and those of the file after that the file before does not
/// have, so that a warning of both shows once.
fn both_warnings(before: &Warnings, after: &Warnings) -> Warnings {
    let known: HashSet<&Warning> = before.iter().map(|(warning, _)| warning).collect();
    let mut both = Warnings::new();
    for (warning, count) in before.iter() {
        both.add(warning.clone(), count);
    }
    for (warning, count) in after.iter().filter(|(warning, _)| !known.contains(warning)) {
        both.add(warning.clone(), count);
    }
    both
}

/// The changed regions of each changed page of `changes`, of the pages `old` and `new`, with an
/// image of each of the first `max_regions` regions.
fn compare(
    changes: &PageChanges,
    (old, new): (&[Page], &[Page]),
    fonts: (&FontDatabase, &FontDatabase),
    request: &DiffRequest,
    notes: &mut dyn Notes,
) -> Result<Found, Failure> {
    let mut found = Found::default();
    let mut compared = 0;
    let mut rasterizer = f_office_raster::Rasterizer::new();
    for &number in &changes.changed {
        let mut drawer = Drawer {
            fonts,
            request,
            number,
            rasterizer: &mut rasterizer,
        };
        let index = number - 1;
        if let Some(pages) = old.get(index).zip(new.get(index)) {
            stop_if_cancelled(notes)?;
            drawer.compare(pages, &mut found)?;
        }
        compared += 1;
        notes.progress(compared, changes.changed.len());
    }
    Ok(found)
}

/// The names of the region images: `NAME-diff-pN-rM.png` in `--outdir`, with the name of the
/// file after without its extension, the page's number padded with zeros to the digits of the
/// last page, and the region's number.
struct ImageNames<'a> {
    outdir: &'a Path,
    stem: String,
    digits: usize,
}

impl ImageNames<'_> {
    fn path(&self, page: usize, region: usize) -> PathBuf {
        let (stem, digits) = (&self.stem, self.digits);
        self.outdir
            .join(format!("{stem}-diff-p{page:0digits$}-r{region}.png"))
    }
}

/// Draws the pages of one changed page.
struct Drawer<'a> {
    fonts: (&'a FontDatabase, &'a FontDatabase),
    request: &'a DiffRequest,
    /// The page's number, from 1.
    number: usize,
    rasterizer: &'a mut f_office_raster::Rasterizer,
}

impl Drawer<'_> {
    /// Adds the changed regions of the page, `old` before and `new` after, to `found`, with the
    /// image of each while `found` holds fewer than `max_regions` images.
    fn compare(&mut self, (old, new): (&Page, &Page), found: &mut Found) -> Result<(), Failure> {
        let dpi = self.request.dpi.get();
        let areas = changed_regions(
            &self.draw(old, self.fonts.0, 1, &mut found.drawing)?,
            &self.draw(new, self.fonts.1, 1, &mut found.drawing)?,
            dpi,
        );
        let room = self.request.max_regions.saturating_sub(found.images.len());
        let drawn = areas.len().min(room);
        let mut images = if drawn > 0 {
            let first = areas.get(..drawn).unwrap_or_default();
            self.images((old, new), first, &mut found.drawing)?
        } else {
            Vec::new()
        }
        .into_iter();
        for (at, area) in areas.into_iter().enumerate() {
            let drawn = images.next().map(|png| {
                found.images.push(RegionImage {
                    page: self.number,
                    region: at + 1,
                    png,
                });
            });
            found.regions.push(Region {
                page: self.number,
                number: at + 1,
                points: points(area, dpi),
                image: None,
                drawn: drawn.is_some(),
            });
        }
        Ok(())
    }

    /// `page` drawn at `scale` times `--dpi`, with its warnings added to `warnings`.
    fn draw(
        &mut self,
        page: &Page,
        fonts: &FontDatabase,
        scale: u32,
        warnings: &mut f_office_raster::Warnings,
    ) -> Result<Pixmap, Failure> {
        let dpi = self.request.dpi.get().saturating_mul(scale);
        let drawn = self
            .rasterizer
            .render_page(page, fonts, dpi)
            .map_err(|error| {
                Failure::new(
                    ErrorKind::Render,
                    format!(
                        "page {} cannot be drawn at {dpi} pixels per inch: {error}: choose a lower \
                         --dpi, or report the file to F-Office",
                        self.number
                    ),
                )
            })?;
        for (warning, count) in drawn.warnings.iter() {
            warnings.add(warning.clone(), count);
        }
        Ok(drawn.value)
    }

    /// The PNG files of the region images of `areas`, from the pages `pages` drawn at
    /// [`IMAGE_SCALE`] times `--dpi`.
    fn images(
        &mut self,
        (old, new): (&Page, &Page),
        areas: &[PixelBox],
        warnings: &mut f_office_raster::Warnings,
    ) -> Result<Vec<Vec<u8>>, Failure> {
        let before = self.draw(old, self.fonts.0, IMAGE_SCALE, warnings)?;
        let after = self.draw(new, self.fonts.1, IMAGE_SCALE, warnings)?;
        areas
            .iter()
            .map(|&area| {
                let image = region_image(&before, &after, area, IMAGE_SCALE).map_err(|error| {
                    Failure::new(
                        ErrorKind::Render,
                        format!(
                            "a region image of page {} cannot be made: {error}",
                            self.number
                        ),
                    )
                })?;
                png(&image, self.number)
            })
            .collect()
    }
}

/// The box of `area`, in pixels at `dpi`, in points from the page's top left corner, to a tenth
/// of a point.
fn points(area: PixelBox, dpi: u32) -> [f64; 4] {
    let dpi = f64::from(dpi);
    let point = |pixels: u32| (f64::from(pixels) * POINTS_PER_INCH / dpi * 10.0).round() / 10.0;
    [
        point(area.x0),
        point(area.y0),
        point(area.x1),
        point(area.y1),
    ]
}

impl DiffReply {
    /// The regions of the page `page`.
    fn regions_of(&self, page: usize) -> impl Iterator<Item = &Region> {
        self.regions
            .iter()
            .filter(move |region| region.page == page)
    }
}

/// Writes the reply in the format of `out`.
fn print(reply: &DiffReply, out: &mut Out<'_>) {
    match out.format {
        Format::Json => out.reply(reply),
        Format::Quiet => {
            for path in reply
                .regions
                .iter()
                .filter_map(|region| region.image.as_ref())
            {
                out.data(path.display());
            }
        }
        Format::Agent => print_agent(reply, out),
        Format::Human => print_human(reply, out),
    }
}

fn print_agent(reply: &DiffReply, out: &mut Out<'_>) {
    out.data("page\tstate\tregion\tx0\ty0\tx1\ty1\timage");
    for &page in &reply.changed {
        let mut any = false;
        for region in reply.regions_of(page) {
            any = true;
            let [x0, y0, x1, y1] = region.points;
            let image = region
                .image
                .as_deref()
                .map_or_else(Default::default, Path::to_string_lossy);
            out.data(format_args!(
                "{page}\tchanged\t{}\t{x0:.1}\t{y0:.1}\t{x1:.1}\t{y1:.1}\t{}",
                region.number,
                escaped(&image)
            ));
        }
        if !any {
            out.data(format_args!("{page}\tchanged\t\t\t\t\t\t"));
        }
    }
    for (state, pages) in [("added", &reply.added), ("removed", &reply.removed)] {
        for page in pages {
            out.data(format_args!("{page}\t{state}\t\t\t\t\t\t"));
        }
    }
}

fn print_human(reply: &DiffReply, out: &mut Out<'_>) {
    let p = out.palette();
    let (before, after) = (reply.pages_before, reply.pages_after);
    out.data(p.dim(format_args!("pages: {before} before, {after} after")));
    if reply.changed.is_empty() && reply.added.is_empty() && reply.removed.is_empty() {
        out.data(p.success("no page differs"));
    }
    for &page in &reply.changed {
        let count = reply.regions_of(page).count();
        out.data(format_args!(
            "page {page} {}, {}",
            p.warning("changed"),
            p.dim(format_args!("regions: {count}"))
        ));
        for region in reply.regions_of(page) {
            let [x0, y0, x1, y1] = region.points;
            let image = region.image.as_ref().map_or_else(
                || {
                    p.warning(format_args!(
                        "no image: past --max-regions {}",
                        reply.max_regions
                    ))
                    .to_string()
                },
                |path| p.success(path.display()).to_string(),
            );
            out.data(format_args!(
                "  {} {}  {image}",
                p.dim(format_args!("region {}:", region.number)),
                p.dim(format_args!("{x0:.1} {y0:.1} {x1:.1} {y1:.1} pt"))
            ));
        }
    }
    for (pages, badge) in [
        (&reply.added, p.success("added")),
        (&reply.removed, p.error("removed")),
    ] {
        for page in pages {
            out.data(format_args!("page {page} {badge}"));
        }
    }
}

/// The next step: the same comparison from the first page with a region without an image,
/// unless `max_regions` 0 asked for none; else the page images of the changed and added pages of
/// the file after, or its blocks.
fn next(request: &DiffRequest, changes: &PageChanges, regions: &[Region]) -> Option<Next> {
    let after = request.after.clone();
    let first_without = regions
        .iter()
        .find(|region| !region.drawn)
        .map(|region| region.page)
        .filter(|_| request.max_regions > 0);
    match (first_without, changes.span()) {
        (Some(first), Some((_, last))) => {
            let drawn_on_first = regions
                .iter()
                .any(|region| region.page == first && region.drawn);
            Some(Next::DiffRegions {
                before: request.before.clone(),
                after,
                pages: PageRange::new(first, last.max(first))?,
                outdir: request.outdir.clone(),
                dpi: request.dpi,
                max_regions: request.max_regions,
                overwrite: drawn_on_first,
            })
        }
        (_, Some((first, last))) => Some(Next::PageImages {
            file: after,
            pages: PageRange::new(first, last)?,
        }),
        (_, None) => Some(Next::Read { file: after }),
    }
}
