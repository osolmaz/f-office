//! `foffice diff`: the pages that differ between two DOCX files laid out for one target, paired
//! by number, and the changed regions of each changed page, with an image of each (**Changed
//! region** and **Region image**).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use f_office::{Document, FontDatabase, Page, Warned, Warning, Warnings};
use f_office_raster::Pixmap;
use serde_json::json;

use crate::Environment;
use crate::args::{Cli, DiffArgs};
use crate::configuration::{self, Layered};
use crate::document;
use crate::failure::{ErrorKind, Failure};
use crate::files::{Written, png, stem, write_all};
use crate::output::{Format, Out, escaped, shell_word};
use crate::pages::{PageChanges, page_span, pages_word};

mod regions;

use regions::{PixelBox, changed_regions, region_image};

/// The exit code of `foffice diff` when a page differs, as diff(1) gives it; the codes of errors
/// start at 2.
pub const PAGES_DIFFER: u8 = 1;

/// How many times the resolution of the comparison the region images are drawn at.
const IMAGE_SCALE: u32 = 2;

/// Points in an inch, for the boxes of the regions.
const POINTS_PER_INCH: f64 = 72.0;

/// A changed region: its page and its number on the page, each from 1, its box in pixels at the
/// resolution of the comparison, and its image file, when the run drew one.
struct Region {
    page: usize,
    number: usize,
    area: PixelBox,
    image: Option<PathBuf>,
}

/// What the comparison of the changed pages found: the regions, the region images to write and
/// the warnings of the drawn pages.
#[derive(Default)]
struct Found {
    regions: Vec<Region>,
    files: Vec<Written>,
    drawing: f_office_raster::Warnings,
}

/// Runs `foffice diff`, and returns whether a page of the compared pages differs.
///
/// # Errors
///
/// When a file cannot be read or does not open, the fonts do not load, `--pages` lies past the
/// last page of both files, a page cannot be drawn, or a region image exists without `--force`
/// or cannot be written.
pub(crate) fn run(
    cli: &Cli,
    args: &DiffArgs,
    environment: &Environment,
    out: &mut Out<'_>,
) -> Result<bool, Failure> {
    let layered = configuration::read(cli)?;
    let fonts = document::load_fonts(cli, environment, out)?;
    let before = open(&args.before, &fonts, &layered)?;
    let after = open(&args.after, &fonts, &layered)?;
    out.warnings(&both_warnings(&before.warnings, &after.warnings));
    let (old, new) = (before.value.pages(), after.value.pages());
    let span = page_span(args.pages, old.len().max(new.len()))?;
    let changes = PageChanges::between(old, new).within(&span);
    let found = compare(
        &changes,
        (old, new),
        (before.value.fonts(), after.value.fonts()),
        args,
    )?;
    for (warning, count) in found.drawing.iter() {
        out.warning(warning.kind(), warning, count);
    }
    write_all(&found.files, &args.outdir, args.force)?;
    report(
        &Report {
            args,
            pages: (old.len(), new.len()),
            changes: &changes,
            regions: &found.regions,
        },
        out,
    );
    Ok(!changes.is_empty())
}

/// The DOCX file `file` laid out with `fonts` and the configuration `layered`.
fn open(file: &Path, fonts: &FontDatabase, layered: &Layered) -> Result<Warned<Document>, Failure> {
    document::check_readable(file)?;
    document::lay_out_file(file, fonts, layered)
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
/// image of each of the first `--max-regions` regions.
fn compare(
    changes: &PageChanges,
    (old, new): (&[Page], &[Page]),
    fonts: (&FontDatabase, &FontDatabase),
    args: &DiffArgs,
) -> Result<Found, Failure> {
    let mut found = Found::default();
    let mut rasterizer = f_office_raster::Rasterizer::new();
    let names = ImageNames {
        outdir: &args.outdir,
        stem: stem(&args.after),
        digits: old.len().max(new.len()).to_string().len(),
    };
    for &number in &changes.changed {
        let mut drawer = Drawer {
            fonts,
            args,
            number,
            rasterizer: &mut rasterizer,
        };
        let index = number - 1;
        if let Some(pages) = old.get(index).zip(new.get(index)) {
            drawer.compare(pages, &names, &mut found)?;
        }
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
    args: &'a DiffArgs,
    /// The page's number, from 1.
    number: usize,
    rasterizer: &'a mut f_office_raster::Rasterizer,
}

impl Drawer<'_> {
    /// Adds the changed regions of the page, `old` before and `new` after, to `found`, with the
    /// image of each while `found` holds fewer than `--max-regions` images.
    fn compare(
        &mut self,
        (old, new): (&Page, &Page),
        names: &ImageNames<'_>,
        found: &mut Found,
    ) -> Result<(), Failure> {
        let areas = changed_regions(
            &self.draw(old, self.fonts.0, 1, &mut found.drawing)?,
            &self.draw(new, self.fonts.1, 1, &mut found.drawing)?,
            self.args.dpi.get(),
        );
        let room = self.args.max_regions.saturating_sub(found.files.len());
        let drawn = areas.len().min(room);
        let mut images = if drawn > 0 {
            let first = areas.get(..drawn).unwrap_or_default();
            self.images((old, new), first, &mut found.drawing)?
        } else {
            Vec::new()
        }
        .into_iter();
        for (at, area) in areas.into_iter().enumerate() {
            let image = images.next().map(|bytes| {
                let path = names.path(self.number, at + 1);
                found.files.push(Written {
                    path: path.clone(),
                    bytes,
                });
                path
            });
            found.regions.push(Region {
                page: self.number,
                number: at + 1,
                area,
                image,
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
        let dpi = self.args.dpi.get().saturating_mul(scale);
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

/// What `foffice diff` reports.
struct Report<'r> {
    args: &'r DiffArgs,
    /// The page counts of the files before and after.
    pages: (usize, usize),
    /// The pages that differ, within `--pages`.
    changes: &'r PageChanges,
    regions: &'r [Region],
}

impl Report<'_> {
    /// The regions of the page `page`.
    fn regions_of(&self, page: usize) -> impl Iterator<Item = &Region> {
        self.regions
            .iter()
            .filter(move |region| region.page == page)
    }

    /// The number of regions without an image.
    fn without_image(&self) -> usize {
        self.regions
            .iter()
            .filter(|region| region.image.is_none())
            .count()
    }

    /// The box of `region` in points from the page's top left corner, to a tenth of a point.
    fn points(&self, region: &Region) -> [f64; 4] {
        let dpi = f64::from(self.args.dpi.get());
        let point = |pixels: u32| (f64::from(pixels) * POINTS_PER_INCH / dpi * 10.0).round() / 10.0;
        let area = region.area;
        [
            point(area.x0),
            point(area.y0),
            point(area.x1),
            point(area.y1),
        ]
    }
}

/// Writes the report and the next command.
fn report(report: &Report<'_>, out: &mut Out<'_>) {
    match out.format {
        Format::Json => report_json(report, out),
        Format::Quiet => {
            for path in report
                .regions
                .iter()
                .filter_map(|region| region.image.as_ref())
            {
                out.data(path.display());
            }
        }
        Format::Agent => report_agent(report, out),
        Format::Human => report_human(report, out),
    }
    next(report, out);
}

fn report_json(report: &Report<'_>, out: &mut Out<'_>) {
    let regions: Vec<_> = report
        .regions
        .iter()
        .map(|region| {
            json!({
                "page": region.page,
                "region": region.number,
                "box": report.points(region),
                "image": region.image,
            })
        })
        .collect();
    let changes = report.changes;
    out.json(&json!({
        "before": report.args.before,
        "after": report.args.after,
        "pages_before": report.pages.0,
        "pages_after": report.pages.1,
        "changed": changes.changed,
        "added": changes.added,
        "removed": changes.removed,
        "regions": regions,
        "regions_without_image": report.without_image(),
    }));
}

fn report_agent(report: &Report<'_>, out: &mut Out<'_>) {
    out.data("page\tstate\tregion\tx0\ty0\tx1\ty1\timage");
    for &page in &report.changes.changed {
        let mut any = false;
        for region in report.regions_of(page) {
            any = true;
            let [x0, y0, x1, y1] = report.points(region);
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
    for (state, pages) in [
        ("added", &report.changes.added),
        ("removed", &report.changes.removed),
    ] {
        for page in pages {
            out.data(format_args!("{page}\t{state}\t\t\t\t\t\t"));
        }
    }
}

fn report_human(report: &Report<'_>, out: &mut Out<'_>) {
    let (before, after) = report.pages;
    out.data(format_args!("pages: {before} before, {after} after"));
    if report.changes.is_empty() {
        out.data("no page differs");
    }
    for &page in &report.changes.changed {
        let count = report.regions_of(page).count();
        out.data(format_args!("page {page} changed, regions: {count}"));
        for region in report.regions_of(page) {
            let [x0, y0, x1, y1] = report.points(region);
            let image = region.image.as_ref().map_or_else(
                || format!("no image: past --max-regions {}", report.args.max_regions),
                |path| path.display().to_string(),
            );
            out.data(format_args!(
                "  region {}: {x0:.1} {y0:.1} {x1:.1} {y1:.1} pt  {image}",
                region.number
            ));
        }
    }
    for (state, pages) in [
        ("added", &report.changes.added),
        ("removed", &report.changes.removed),
    ] {
        for page in pages {
            out.data(format_args!("page {page} {state}"));
        }
    }
}

/// Writes the next command: the same comparison from the first page with a region without an
/// image, unless `--max-regions 0` asked for none; else the page images of the changed and added
/// pages of the file after, or its blocks.
fn next(report: &Report<'_>, out: &mut Out<'_>) {
    let args = report.args;
    let after = shell_word(&args.after);
    let first_without = report
        .regions
        .iter()
        .find(|region| region.image.is_none())
        .map(|region| region.page)
        .filter(|_| args.max_regions > 0);
    match (first_without, report.changes.span()) {
        (Some(first), Some((_, last))) => {
            let drawn_on_first = report
                .regions_of(first)
                .any(|region| region.image.is_some());
            out.next(format_args!(
                "foffice diff {} {after} --pages {} --outdir {} --dpi {} --max-regions {}{}",
                shell_word(&args.before),
                pages_word(first, last.max(first)),
                shell_word(&args.outdir),
                args.dpi,
                args.max_regions,
                if drawn_on_first { " --force" } else { "" }
            ));
        }
        (_, Some((first, last))) => out.next(format_args!(
            "foffice convert {after} --to png --pages {}",
            pages_word(first, last)
        )),
        (_, None) => out.next(format_args!("foffice read {after}")),
    }
}
