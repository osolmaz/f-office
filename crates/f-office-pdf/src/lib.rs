//! Writes a display list as PDF.
//!
//! [`write_pdf`] writes one PDF page for each page of a display list, with the same size. Each
//! glyph run becomes text in its font from the font database, which krilla subsets and embeds,
//! at the run's size and color. F-Office shapes all text itself, so the glyph IDs pass through
//! unchanged and krilla never shapes, reorders or substitutes a glyph. Each glyph sits at the
//! position that the display list gives it, and carries its range of the run's text, so that a
//! viewer can search and copy the text. A run with an outline also strokes its glyphs, with
//! the outline's joins. Rectangles and paths are filled, each path with its own
//! fill rule. PNG, JPEG, GIF, BMP and TIFF images are embedded once for each image's data, a
//! JPEG file without a change and a GIF, BMP or TIFF file as a PNG file, and scaled to their
//! rectangle inside their clip. Metafiles, images of an unknown format and images whose data
//! does not decode are left out, each with a [`Warning`] beside the PDF.
//!
//! Lengths become PDF points as `units / 25,400`. The PDF has the display list's coordinates,
//! with the origin at the top left corner of the page and y growing downwards.
//!
//! krilla writes every number in single precision, as its shortest decimal, which holds a
//! number of 512 points or more only to 2^-14 points, about 1.5 half-EMUs, and adds a run's
//! glyph advances with a rounding at each glyph. So that a reader finds each place at its own
//! half-EMU, each glyph, or each group of glyphs that shows one part of the text, gets its own
//! text position, and each item is moved by whole numbers of points from the page's left edge
//! and foot, its anchor, with its own numbers measured from there. A filled path or rectangle
//! whose points reach 255 points or more from its anchor also gets a scale, so that its numbers
//! stay below 256 points, where each has a decimal within half a half-EMU of its place. krilla
//! turns each page upside down with the single-precision value of its height, whose decimal in
//! the file can differ from it, by 1.24 half-EMUs on a page of 1,190.55 points; the writer draws
//! the page's items in one form and turns it back with the same value, so that only whole
//! numbers and the small numbers of each item reach the file. An image is drawn in a form of its
//! own, so that its rectangle and clip, too, are numbers measured from its anchor, and so is each
//! clipped group, so that the numbers of its clip are measured from the anchor of the clip.
//!
//! A glyph is its outline in its run's color: a face with color tables goes to krilla without
//! them.
//!
//! The PDF holds no dates and no XMP metadata, so the same display list and fonts always give
//! the same bytes.

mod outline_font;
mod text;

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use f_office_fonts::{FontDb, FontId};
use f_office_paint::{
    self as paint, DisplayList, GlyphRun, GradientItem, GradientStop, GroupClip, Image, ImageColor,
    ImageFault, ImageFormat, ImageItem, InkConversion, Page, Painted, PathItem, Rect, Rgb,
};
use f_office_units::Length;
use krilla::color::rgb;
use krilla::geom::{Path, PathBuilder, Point, Size, Transform};
use krilla::graphic::Graphic;
use krilla::image::Image as PdfImage;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, LineJoin, LinearGradient, SpreadMethod, Stop, Stroke};
use krilla::surface::Surface;
use krilla::text::Font;
use krilla::{Data, Document, SerializeSettings};

/// Why a display list could not be written as PDF.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The display list has no page. A PDF needs at least one.
    NoPages,
    /// A page has a width or a height that is not positive.
    PageSize,
    /// A glyph run names a font that the font database does not hold.
    UnknownFont(FontId),
    /// krilla cannot read a font from the font database.
    UnreadableFont(FontId),
    /// A glyph run names a glyph that its font does not have. The raster output stops on such
    /// a glyph with its error of the same name, so both outputs give one answer.
    UnknownGlyph {
        /// The font of the run.
        font: FontId,
        /// The glyph ID.
        glyph: u32,
    },
    /// A glyph's text range is not a range of whole characters in the text of its run.
    TextRange,
    /// A group's clip is a path that krilla cannot build, which a clip with area never is.
    Clip,
    /// krilla could not write the PDF. The value is krilla's message.
    Write(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPages => f.write_str("the display list has no page"),
            Self::PageSize => f.write_str("a page has a size that is not positive"),
            Self::UnknownFont(id) => write!(f, "the font database has no font {}", id.index()),
            Self::UnreadableFont(id) => write!(f, "font {} cannot be embedded", id.index()),
            Self::UnknownGlyph { font, glyph } => {
                write!(f, "font {} has no glyph {glyph}", font.index())
            }
            Self::TextRange => f.write_str("a glyph's text range is not in its run's text"),
            Self::Clip => f.write_str("a group's clip is not a path that krilla can build"),
            Self::Write(message) => write!(f, "the PDF cannot be written: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// What the PDF writer left out of a display list, and went on.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Warning {
    /// An image that the PDF leaves out: its format, and why.
    ImageSkipped {
        /// The image's format.
        format: ImageFormat,
        /// Why the PDF leaves it out.
        fault: ImageFault,
    },
}

impl Warning {
    /// The warning's kind, a short name that stays the same across versions, for a caller
    /// that counts warnings.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::ImageSkipped { .. } => "pdf-image-skipped",
        }
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ImageSkipped { format, fault } => {
                write!(
                    f,
                    "an image in {format} format is left out of the PDF: {fault}"
                )
            }
        }
    }
}

/// The warnings of a written PDF.
pub type Warnings = f_office_warnings::Warnings<Warning>;

/// A written PDF with its warnings.
pub type Warned<T> = f_office_warnings::Warned<T, Warning>;

/// Writes a display list as a PDF file, and returns its bytes with the warnings of what it left
/// out.
///
/// Each page of the list becomes one PDF page of the same size, and its items paint in order.
/// Fonts are subset to the glyphs that the list uses and embedded.
///
/// # Errors
///
/// Returns an error when the list has no page, when a page size is not positive, when a glyph
/// run names a font or a glyph that `fonts` does not hold, when a glyph's text range is not in
/// its run's text, or when krilla cannot embed a font.
pub fn write_pdf(list: &DisplayList, fonts: &FontDb) -> Result<Warned<Vec<u8>>, Error> {
    if list.pages().is_empty() {
        return Err(Error::NoPages);
    }
    let mut document = Document::new_with(settings());
    let mut faces = Faces {
        db: fonts,
        loaded: HashMap::new(),
    };
    let mut images = Images::default();
    let mut warnings = Warnings::new();
    for page in list.pages() {
        write_page(
            &mut document,
            page,
            (&mut faces, &mut images),
            &mut warnings,
        )?;
    }
    let pdf = document
        .finish()
        .map_err(|error| Error::Write(error.to_string()))?;
    Ok(Warned::new(pdf, warnings))
}

/// krilla's settings without XMP metadata. krilla writes no date unless it is given one, and
/// derives the file ID from the content, so the bytes depend only on the display list and the
/// fonts.
fn settings() -> SerializeSettings {
    SerializeSettings {
        xmp_metadata: false,
        ..SerializeSettings::default()
    }
}

fn write_page(
    document: &mut Document,
    page: &Page,
    (faces, images): (&mut Faces<'_>, &mut Images),
    warnings: &mut Warnings,
) -> Result<(), Error> {
    let height = points(page.height());
    let size = PageSettings::from_wh(points(page.width()), height);
    let mut pdf_page = document.start_page_with(size.ok_or(Error::PageSize)?);
    let mut surface = pdf_page.surface();
    // krilla turns the page's space upside down with the page's height in single precision,
    // and multiplies each transform of the page's stream by that turn in single precision,
    // which rounds the move of a place more than 1024 pt from the turn's height. The page's
    // items go into a form, whose stream krilla does not turn, so that their numbers, from the
    // page's foot upwards, reach the file as they are; the same turn undoes krilla's turn of
    // the form exactly.
    let mut form = surface.stream_builder();
    let mut inner = form.surface();
    let mut shared = Shared {
        faces,
        images,
        warnings,
    };
    let mut painted = page.painted().into_iter();
    let written = write_items(&mut inner, page.height(), &mut painted, &mut shared);
    inner.finish();
    let stream = form.finish();
    written?;
    surface.push_transform(&Transform::from_row(1.0, 0.0, 0.0, -1.0, 0.0, height));
    surface.draw_graphic(Graphic::new(stream, false));
    // krilla's surface asserts, when it is dropped, that each push has its pop.
    surface.pop();
    surface.finish();
    pdf_page.finish();
    Ok(())
}

/// What the pages of one file share: the fonts and images that it embeds, and its warnings.
struct Shared<'f, 'w> {
    faces: &'w mut Faces<'f>,
    images: &'w mut Images,
    warnings: &'w mut Warnings,
}

/// Draws the items that `painted` gives, in painting order, on `surface`, which is in the
/// space of a page of `height` from its foot upwards, up to the end of the clip that is open
/// or to the end of the page. A clipped group goes into a form of its own ([`draw_clipped`]).
/// A glyph run whose font or glyph the database lacks stops the file, and an image that
/// krilla cannot read, or of a format that is left out, is left out with a warning.
///
/// The PDF writer walks [`Page::painted`] itself rather than through a
/// [`paint::PageSink`]: the surface of a form borrows the surface that holds it, so a form
/// can stay open only while the items inside it are drawn.
fn write_items(
    surface: &mut Surface<'_>,
    height: Length,
    painted: &mut std::vec::IntoIter<Painted<'_>>,
    shared: &mut Shared<'_, '_>,
) -> Result<(), Error> {
    while let Some(item) = painted.next() {
        match item {
            Painted::Glyphs(run) => draw_run(surface, height, run, shared.faces)?,
            Painted::Rect(rect) => fill_rect(surface, height, rect),
            Painted::Path(path) => fill_path(surface, height, path),
            Painted::Gradient(gradient) => fill_gradient(surface, height, gradient),
            Painted::Image(image) => {
                draw_image(surface, height, image, (shared.images, shared.warnings));
            }
            Painted::ClipStart(clip) => draw_clipped(surface, height, clip, painted, shared)?,
            Painted::ClipEnd => return Ok(()),
        }
    }
    Ok(())
}

/// Draws the items of a clipped group, which `painted` gives up to the end of its clip, in a
/// form of its own at the [`Anchor`] of the middle of the clip's points. krilla writes a clip
/// path in the numbers of the stream that holds it, so the clip's numbers are measured from
/// the anchor, as a path's are; inside the clip, the form moves back to the page's space by
/// whole points, so that the items keep their own anchors.
fn draw_clipped(
    surface: &mut Surface<'_>,
    height: Length,
    clip: &GroupClip,
    painted: &mut std::vec::IntoIter<Painted<'_>>,
    shared: &mut Shared<'_, '_>,
) -> Result<(), Error> {
    let anchor = path_anchor(height, &clip.commands);
    let commands = clip_commands(&clip.commands);
    let path = krilla_path(&commands, |p| anchor.local(p.x, p.y)).ok_or(Error::Clip)?;
    draw_under_clip(
        surface,
        anchor,
        (&path, krilla_fill_rule(clip.fill_rule)),
        |inner| write_items(inner, height, painted, shared),
    )
}

/// Draws `body` inside a form anchored at `anchor`, clipped by `path` with `rule`, and moved
/// back to page space by whole points before calling `body`.
fn draw_under_clip<E>(
    surface: &mut Surface<'_>,
    anchor: Anchor,
    (path, rule): (&Path, FillRule),
    body: impl FnOnce(&mut Surface<'_>) -> Result<(), E>,
) -> Result<(), E> {
    let mut form = surface.stream_builder();
    let mut inner = form.surface();
    inner.push_clip_path(path, &rule);
    inner.push_transform(&anchor.undone());
    let result = body(&mut inner);
    inner.pop();
    inner.pop();
    inner.finish();
    let stream = form.finish();
    result?;
    surface.push_transform(&anchor.transform());
    surface.draw_graphic(Graphic::new(stream, false));
    surface.pop();
    Ok(())
}

/// The commands of a clip, where a clip of one rectangle gets a fourth line back to its first
/// corner before its close. A reader may leave out a clip whose path has the form of a
/// rectangle when it cuts almost nothing from the clip already in force (hayro does when it
/// cuts less than 1/256 pt from each side), and so cut items less than the clip does. The line
/// back keeps the region and gives the path a form that such a test does not take.
fn clip_commands(commands: &[paint::PathCommand]) -> Vec<paint::PathCommand> {
    use paint::PathCommand::{Close, LineTo, MoveTo};
    match *commands {
        [MoveTo(first), LineTo(a), LineTo(b), LineTo(c), Close] => {
            vec![
                MoveTo(first),
                LineTo(a),
                LineTo(b),
                LineTo(c),
                LineTo(first),
                Close,
            ]
        }
        [MoveTo(first), LineTo(a), LineTo(b), LineTo(c), LineTo(last)] if last == first => {
            vec![
                MoveTo(first),
                LineTo(a),
                LineTo(b),
                LineTo(c),
                LineTo(last),
                Close,
            ]
        }
        _ => commands.to_vec(),
    }
}

/// The krilla images of one document, made once for each image's data, or why an image is left
/// out: data that krilla cannot read, or a format that is left out.
#[derive(Default)]
struct Images {
    /// By the address and length of the shared data, which stays alive while the list is
    /// written, so that no two images share a key, and by the format that the image says the
    /// data has and its conversions, so that a use that names another format or conversion
    /// gets its own result.
    loaded: HashMap<ImageKey, Result<PdfImage, ImageFault>>,
}

/// The key of one image's result: the address and length of its shared data, the format that
/// the image says the data has, its color conversion and its conversion of inks.
type ImageKey = (usize, usize, ImageFormat, ImageColor, InkConversion);

impl Images {
    fn get(&mut self, image: &Image) -> Result<PdfImage, ImageFault> {
        let key = (
            image.data.as_ptr().addr(),
            image.data.len(),
            image.format,
            image.color.clone(),
            image.inks,
        );
        self.loaded
            .entry(key)
            .or_insert_with(|| load_image(image))
            .clone()
    }
}

/// Reads the header of a PNG or JPEG image. A JPEG file goes into the PDF as it is. krilla
/// reads only the header of a PNG file here, and decodes and compresses its pixels again when
/// the PDF is written, into one buffer of the whole image, where a fault would stop the whole
/// file. So the picture decode decodes the pixels of a PNG file here first, within its limit
/// ([`paint::decode_file`]), and a file whose RGBA pixels, or whose decoder's own pixels, need
/// more than the limit, or whose pixels do not decode, is left out, as the picture decode
/// leaves it out; krilla still gets the file itself. A GIF, BMP or TIFF image, an effect
/// picture, an image with a color conversion, and a JPEG file whose inks the decode converts ([`paint::converts_inks`]),
/// become a PNG file first ([`converted_image`]). krilla keeps the ICC profile that
/// a file embeds as the image's color space, which a reader converts the stored colors through,
/// so a file whose profile the picture decode does not apply goes in without it
/// ([`paint::without_profile`]), and the PDF draws the decode's colors.
fn load_image(image: &Image) -> Result<PdfImage, ImageFault> {
    let from_file = match image.format {
        ImageFormat::Png => PdfImage::from_png,
        ImageFormat::Jpeg => PdfImage::from_jpeg,
        ImageFormat::Gif | ImageFormat::Bmp | ImageFormat::Tiff | ImageFormat::EffectPicture => {
            return converted_image(image);
        }
        ImageFormat::Emf | ImageFormat::Wmf | ImageFormat::Unknown => {
            return Err(ImageFault::Format);
        }
    };
    if image.color != ImageColor::Original || paint::converts_inks(image) {
        return converted_image(image);
    }
    if image.format == ImageFormat::Png {
        paint::decode_file(&image.data, image.format, paint::MAX_DECODED_BYTES)?;
    }
    let data = if let Some(kept) = paint::without_profile(&image.data, image.format) {
        Data::from(kept)
    } else {
        let shared: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(Arc::clone(&image.data));
        Data::from(shared)
    };
    from_file(data, true).map_err(|_| ImageFault::Data)
}

/// Decodes an image with the picture decode ([`paint::decode`]), within
/// [`paint::MAX_DECODED_BYTES`] and with its color conversion, and writes its pixels again as
/// a PNG file. A lossless PNG retains source alpha and interpolation.
fn converted_image(image: &Image) -> Result<PdfImage, ImageFault> {
    use std::io::Cursor;

    let pixels = paint::decode(image)?;
    let mut png = Cursor::new(Vec::new());
    pixels
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|_| ImageFault::Data)?;
    PdfImage::from_png(Data::from(png.into_inner()), true).map_err(|_| ImageFault::Data)
}

/// Draws an image scaled to its rectangle, inside its clip. An image without area shows
/// nothing and is left out, and one with a clip without area is drawn into that clip, which
/// shows nothing; one that krilla cannot read is left out with a warning.
fn draw_image(
    surface: &mut Surface<'_>,
    height: Length,
    item: &ImageItem,
    (images, warnings): (&mut Images, &mut Warnings),
) {
    // A size needs two positive sides.
    if Size::from_wh(points(item.width), points(item.height)).is_none() {
        return;
    }
    let image = match images.get(&item.image) {
        Ok(image) => image,
        Err(fault) => {
            let format = item.image.format;
            warnings.push(Warning::ImageSkipped { format, fault });
            return;
        }
    };
    let draw = |surface: &mut Surface<'_>| match item.turn {
        Some(turn) => draw_turned_image(surface, height, item, image.clone(), turn),
        None => draw_upright_image(surface, height, item, image.clone()),
    };
    match item.clip {
        Some(clip) => draw_image_clipped(surface, height, clip, draw),
        None => draw(surface),
    }
}

/// Draws `draw` inside the axis-aligned `clip` rectangle. When both sides are below 127 pt, one
/// clip rectangle anchored at the top left corner keeps every edge and side within 0.1 half-EMUs
/// in single precision. Wider or taller clips intersect two corner clips — one anchored at the
/// top left corner and one at the bottom right corner — so that every edge lies within `[0, 1)` pt
/// of its own anchor (sub-thousandth of a half-EMU).
fn draw_image_clipped(
    surface: &mut Surface<'_>,
    height: Length,
    clip: paint::Clip,
    draw: impl FnOnce(&mut Surface<'_>),
) {
    let width_pt = exact_points(clip.width).abs();
    let height_pt = exact_points(clip.height).abs();
    if width_pt < 127.0 && height_pt < 127.0 {
        let anchor = Anchor::at(height, clip.x, clip.y);
        let Some(path) = clip_rect_path(anchor, (clip.x, clip.y), (clip.width, clip.height)) else {
            return;
        };
        let Ok(()) = draw_under_clip::<std::convert::Infallible>(
            surface,
            anchor,
            (&path, FillRule::NonZero),
            |inner| {
                draw(inner);
                Ok(())
            },
        );
        return;
    }
    let (left, right) = (
        clip.x.min(clip.x + clip.width),
        clip.x.max(clip.x + clip.width),
    );
    let (top, bottom) = (
        clip.y.min(clip.y + clip.height),
        clip.y.max(clip.y + clip.height),
    );
    let top_left = Anchor::at(height, left, top);
    let bottom_right = Anchor::at(height, right, bottom);
    // Whole points past the opposite corner, so the intersection of the two clips is exactly
    // `clip` while each clip's active corner lies within [0, 1) pt of its anchor.
    let pad_x = to_f32(width_pt.ceil() + 16.0);
    let pad_y = to_f32(height_pt.ceil() + 16.0);
    let (left_x, top_y) = top_left.local(left, top);
    let (right_x, bottom_y) = bottom_right.local(right, bottom);
    let (Some(first), Some(second)) = (
        clip_ltrb_path(left_x, top_y, pad_x, pad_y),
        clip_ltrb_path(-pad_x, -pad_y, right_x, bottom_y),
    ) else {
        return;
    };
    let Ok(()) = draw_under_clip::<std::convert::Infallible>(
        surface,
        top_left,
        (&first, FillRule::NonZero),
        |mid| {
            draw_under_clip(mid, bottom_right, (&second, FillRule::NonZero), |inner| {
                draw(inner);
                Ok(())
            })
        },
    );
}

/// Draws an upright image in a form at the [`Anchor`] of its bottom left corner, and in that
/// form, a form of its own at the corner, in which the image's numbers are its two sides alone,
/// each with its scale as [`side_scale`] gives it. A reader so finds the corner, and an edge at
/// a side's distance from it, at their own half-EMUs, whatever the image's place and size.
fn draw_upright_image(
    surface: &mut Surface<'_>,
    height: Length,
    item: &ImageItem,
    image: PdfImage,
) {
    let bottom = item.y + item.height;
    let anchor = Anchor::at(height, item.x, bottom);
    let (scale_across, across) = side_scale(exact_points(item.width), SideStart::Corner, 1.0);
    let (scale_down, down) = side_scale(exact_points(item.height), SideStart::Corner, 1.0);
    let Some(size) = Size::from_wh(across, down) else {
        return;
    };
    let mut outer = surface.stream_builder();
    let mut at_anchor = outer.surface();
    let mut inner = at_anchor.stream_builder();
    let mut at_corner = inner.surface();
    draw_scaled(&mut at_corner, (scale_across, scale_down), |scaled| {
        // krilla draws an image downwards from its place, and the corner is the image's foot.
        scaled.push_transform(&Transform::from_translate(0.0, -down));
        scaled.push_opacity(opacity(&item.image));
        scaled.draw_image(image, size);
        scaled.pop();
        scaled.pop();
    });
    at_corner.finish();
    let picture = inner.finish();
    let (x, y) = anchor.local(item.x, bottom);
    at_anchor.push_transform(&Transform::from_translate(x, y));
    at_anchor.draw_graphic(Graphic::new(picture, false));
    at_anchor.pop();
    at_anchor.finish();
    let stream = outer.finish();
    surface.push_transform(&anchor.transform());
    surface.draw_graphic(Graphic::new(stream, false));
    surface.pop();
}

/// Draws a turned image in a form of its own at the [`Anchor`] of its centre. In that form, the
/// turn takes the image's centre, measured from the anchor, to its place, and in a form of its
/// own the image lies with its centre at the origin, its two sides each with its scale as
/// [`side_scale`] gives it. A reader so finds the centre and the sides at their own half-EMUs,
/// and krilla multiplies no two of these numbers in single precision.
fn draw_turned_image(
    surface: &mut Surface<'_>,
    height: Length,
    item: &ImageItem,
    image: PdfImage,
    turn: f_office_paint::Turn,
) {
    let [xx, yx, xy, yy] = turn_entries(turn);
    // A reader scales the turn's row and its column to the length one, and so finds a side
    // stretched by the length of its printed row or column, which differs from one when the
    // turn is not by whole quarter turns: each side is written over that length.
    let length = |a: f32, b: f32| printed(a).hypot(printed(b));
    let (scale_across, across) =
        side_scale(exact_points(item.width), SideStart::Centre, length(xx, yx));
    let (scale_down, down) =
        side_scale(exact_points(item.height), SideStart::Centre, length(xy, yy));
    let Some(size) = Size::from_wh(across, down) else {
        return;
    };
    let half = |side: Length| Length::from_units(side.units().div_euclid(2));
    let anchor = Anchor::at(
        height,
        item.x + half(item.width),
        item.y + half(item.height),
    );
    // The centre measured from the anchor: half of twice the distance to it, which halving
    // in double precision keeps exact.
    let centre = |from: Length, side: Length| decimal(exact_points(from + from + side) / 2.0);
    let (centre_x, centre_y) = (
        centre(item.x - anchor.x, item.width),
        centre(item.y - anchor.y, item.height),
    );
    let mut form = surface.stream_builder();
    let mut inner = form.surface();
    inner.push_transform(&Transform::from_row(xx, yx, xy, yy, centre_x, centre_y));
    let mut centred = inner.stream_builder();
    let mut at_centre = centred.surface();
    draw_scaled(&mut at_centre, (scale_across, scale_down), |scaled| {
        // Halving a number in single precision is exact.
        scaled.push_transform(&Transform::from_translate(-across / 2.0, -down / 2.0));
        scaled.push_opacity(opacity(&item.image));
        scaled.draw_image(image, size);
        scaled.pop();
        scaled.pop();
    });
    at_centre.finish();
    let picture = centred.finish();
    inner.draw_graphic(Graphic::new(picture, false));
    inner.pop();
    inner.finish();
    let stream = form.finish();
    surface.push_transform(&anchor.transform());
    surface.draw_graphic(Graphic::new(stream, false));
    surface.pop();
}

/// Draws with `draw` into `surface`, or, when a factor of `scale` is not one, into a form of its
/// own that `surface` scales by the factors across and down, so that krilla multiplies no
/// number of the drawing by them in single precision.
fn draw_scaled(surface: &mut Surface<'_>, scale: (f32, f32), draw: impl FnOnce(&mut Surface<'_>)) {
    if scale == (1.0, 1.0) {
        draw(surface);
        return;
    }
    let mut form = surface.stream_builder();
    let mut scaled = form.surface();
    draw(&mut scaled);
    scaled.finish();
    let stream = form.finish();
    surface.push_transform(&Transform::from_scale(scale.0, scale.1));
    surface.draw_graphic(Graphic::new(stream, false));
    surface.pop();
}

/// The [side scale] of a picture's side of `side` points that starts at `start`, and the
/// side's number at that scale, so that a reader who multiplies them, and the `stretch` by
/// which the turn's row or column lengthens the side (one for an upright picture and whole
/// quarter turns), finds each edge of the side within [`SIDE_ERROR`] ([`SideStart::error`]):
/// one and the number of the side over the stretch, as [`decimal`] gives it, when its edges
/// lie so close, else the first of [`SIDE_SCALES`] single-precision numbers from 2 upwards,
/// one after the other, with a number whose edges lie so close. From 256 pt on, a
/// single-precision number has no decimal within half a half-EMU of every side, but the
/// product of two has; about one scale in four finds one.
///
/// [side scale]: SIDE_ERROR
fn side_scale(side: f64, start: SideStart, stretch: f64) -> (f32, f32) {
    let written = side / stretch;
    let own = decimal(written);
    if start.error(side, stretch, own) <= SIDE_ERROR {
        return (1.0, own);
    }
    let mut scale = 2.0_f32;
    for _ in 0..SIDE_SCALES {
        let factor = printed(scale);
        let number = nearest_printed(written, factor, to_f32(written / factor));
        if start.error(side, factor * stretch, number) <= SIDE_ERROR {
            return (scale, number);
        }
        scale = scale.next_up();
    }
    (1.0, own)
}

/// Where a picture's side starts in the form that draws it.
#[derive(Clone, Copy)]
enum SideStart {
    /// At the form's origin: an upright picture lies at its corner.
    Corner,
    /// At half its number before the origin: a turned picture lies at its centre. A reader finds
    /// both each edge from the centre and the side's whole length from the turned row or column.
    Centre,
}

impl SideStart {
    /// The distance in points by which a reader finds an edge or the whole length of a side of
    /// `side` points off, when the side's number is `number` and its scale `scale`: the side's
    /// far edge from a corner, or the largest of its two edges from the centre and its whole
    /// length, where the reader adds the decimal of the number to the decimal of its half, which
    /// need not be half of it.
    fn error(self, side: f64, scale: f64, number: f32) -> f64 {
        let whole = (scale * printed(number) - side).abs();
        match self {
            Self::Corner => whole,
            Self::Centre => {
                // Halving a number in single precision is exact.
                let half = printed(number / 2.0);
                let before = (scale * half - side / 2.0).abs();
                let after = (scale * (printed(number) - half) - side / 2.0).abs();
                before.max(after).max(whole)
            }
        }
    }
}

/// The greatest distance in points between a picture's side and the product of its scale and
/// its number that [`side_scale`] takes: 0.4 half-EMUs, below the half at which a reader rounds
/// to another half-EMU.
#[expect(
    clippy::cast_precision_loss,
    reason = "the number of half-EMUs to the point is exact in double precision"
)]
const SIDE_ERROR: f64 = 0.4 / Length::UNITS_PER_POINT as f64;

/// How many scales [`side_scale`] tries before it keeps a side's own number.
const SIDE_SCALES: usize = 4_096;

/// The opacity of an image for krilla. The shared image cache keeps the encoded file; the
/// opacity belongs to each use of it.
fn opacity(image: &Image) -> NormalizedF32 {
    let whole = f_office_units::scale::DRAWING_WHOLE;
    #[expect(
        clippy::cast_precision_loss,
        reason = "an opacity has at most 100,000 steps"
    )]
    let share = image.opacity.share() as f32 / whole as f32;
    // An opacity lies within 0 to 1, so `new` never fails here; krilla makes a
    // `NormalizedF32` from a float only through this constructor, which can fail, and the
    // workspace denies `expect`, so the full opacity stands in for the case that cannot come.
    NormalizedF32::new(share).unwrap_or(NormalizedF32::ONE)
}

/// A place of whole points from the page's left edge and from its foot that an item is moved
/// to, with the display list's direction down the page, so that the numbers of the item,
/// measured from it, stay small. Single precision holds a whole number of points below 2^24
/// exactly, and its decimal is the number itself; it holds a number below 256 points to 2^-16
/// points, and its shortest decimal lies as near, so that a reader of either finds a place
/// within half a half-EMU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Anchor {
    /// Whole points from the page's left edge.
    x: Length,
    /// Whole points from the page's foot.
    foot: Length,
    /// The anchor's distance from the page's top edge: the page's height less `foot`.
    y: Length,
}

impl Anchor {
    /// How far the numbers of a glyph may lie from the anchor of its run before the glyph
    /// gets an anchor of its own.
    const REACH: i64 = 256 * Length::UNITS_PER_POINT;

    /// The whole points at or before the place `(x, y)` from the left edge and from the foot
    /// of a page of `height`.
    fn at(height: Length, x: Length, y: Length) -> Self {
        let whole = |length: Length| {
            let point = Length::UNITS_PER_POINT;
            Length::from_units(length.units().div_euclid(point) * point)
        };
        let foot = whole(height - y);
        Self {
            x: whole(x),
            foot,
            y: height - foot,
        }
    }

    /// The anchor of the middle of the box from `(left, top)` to `(right, bottom)` on a page
    /// of `height`.
    fn middle(
        height: Length,
        (left, top): (Length, Length),
        (right, bottom): (Length, Length),
    ) -> Self {
        let half = |a: Length, b: Length| Length::from_units(a.units().midpoint(b.units()));
        Self::at(height, half(left, right), half(top, bottom))
    }

    /// Whether the place `(x, y)` lies within [`Self::REACH`] of the anchor.
    fn reaches(self, x: Length, y: Length) -> bool {
        (x - self.x).units().abs() < Self::REACH && (y - self.y).units().abs() < Self::REACH
    }

    /// The anchor of a line of glyphs from `(x, y)` on a page of `height`: [`Self::at`], or one
    /// point lower down the page when `y` lies on that anchor's line. A pen position of zero
    /// down the page would keep the offset between the groups of one call of krilla
    /// ([`text::joined`]) from rounding away.
    fn of_line(height: Length, x: Length, y: Length) -> Self {
        let anchor = Self::at(height, x, y);
        if anchor.y != y {
            return anchor;
        }
        let point = Length::from_units(Length::UNITS_PER_POINT);
        Self {
            x: anchor.x,
            foot: anchor.foot - point,
            y: anchor.y + point,
        }
    }

    /// The move to the anchor in the page's space, from its foot upwards, with the display
    /// list's direction down the page.
    fn transform(self) -> Transform {
        Transform::from_row(1.0, 0.0, 0.0, -1.0, points(self.x), points(self.foot))
    }

    /// The move from the anchor back to the page's space, in whole points: the inverse of
    /// [`Self::transform`].
    fn undone(self) -> Transform {
        Transform::from_row(1.0, 0.0, 0.0, -1.0, -points(self.x), points(self.foot))
    }

    /// The move to the anchor, then `turn`.
    fn turned(self, turn: f_office_paint::Turn) -> Transform {
        let [xx, yx, xy, yy] = turn_entries(turn);
        Transform::from_row(xx, -yx, xy, -yy, points(self.x), points(self.foot))
    }

    /// The place `(x, y)` measured from the anchor, in points, each as [`decimal`] gives it.
    fn local(self, x: Length, y: Length) -> (f32, f32) {
        (
            decimal(exact_points(x - self.x)),
            decimal(exact_points(y - self.y)),
        )
    }
}

/// The [`Anchor`] of a filled path or rectangle with the scale of its numbers, which a reader
/// multiplies them by. The scale is one when every point of the fill lies within
/// [`Self::REACH`] of the anchor. Otherwise it is the smallest number of hundredths that brings
/// each number within it: from 256 points on, no single-precision number near a place has a
/// shortest decimal within half a half-EMU of it, and below 256 points the nearest one has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FillAnchor {
    anchor: Anchor,
    /// The scale in hundredths.
    hundredths: u32,
}

impl FillAnchor {
    /// How far in points the numbers of a fill may lie from its anchor.
    const REACH: f64 = 255.0;

    /// The anchor of the middle of the box from `(left, top)` to `(right, bottom)` on a page
    /// of `height`, with the scale that brings each corner of the box within [`Self::REACH`].
    fn middle(
        height: Length,
        (left, top): (Length, Length),
        (right, bottom): (Length, Length),
    ) -> Self {
        let anchor = Anchor::middle(height, (left, top), (right, bottom));
        let reach = [
            left - anchor.x,
            right - anchor.x,
            top - anchor.y,
            bottom - anchor.y,
        ]
        .into_iter()
        .map(|distance| exact_points(distance).abs())
        .fold(0.0, f64::max);
        let hundredths = if reach < Self::REACH {
            100
        } else {
            hundredths_above(reach / Self::REACH)
        };
        Self { anchor, hundredths }
    }

    /// The scale as krilla writes it and a reader reads it.
    fn scale(self) -> f64 {
        printed(to_f32(f64::from(self.hundredths) / 100.0))
    }

    /// The move to the anchor and the scale, in the page's space from its foot upwards, with
    /// the display list's direction down the page.
    fn transform(self) -> Transform {
        let scale = to_f32(self.scale());
        let Anchor { x, foot, .. } = self.anchor;
        Transform::from_row(scale, 0.0, 0.0, -scale, points(x), points(foot))
    }

    /// The number for `value` points from the anchor: the [`decimal`] of `value` at the scale
    /// one, else the number near `value` divided by the scale whose decimal, multiplied by the
    /// scale, a reader finds nearest to `value`.
    fn number(self, value: f64) -> f32 {
        if self.hundredths == 100 {
            return decimal(value);
        }
        let scale = self.scale();
        nearest_printed(value, scale, to_f32(value / scale))
    }

    /// The place `(x, y)` measured from the anchor, as [`Self::number`] gives each number.
    fn local(self, x: Length, y: Length) -> (f32, f32) {
        (
            self.number(exact_points(x - self.anchor.x)),
            self.number(exact_points(y - self.anchor.y)),
        )
    }

    /// The two edges of a side that starts at `start` from the anchor and has `length`, in
    /// increasing order, as [`Self::number`] gives each.
    fn span(self, start: Length, length: Length) -> (f32, f32) {
        let from = exact_points(start);
        let to = from + exact_points(length);
        (self.number(from.min(to)), self.number(from.max(to)))
    }
}

/// The smallest number of hundredths at or above `ratio`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the ratio of a place on a page to the reach of a fill is positive and small"
)]
fn hundredths_above(ratio: f64) -> u32 {
    (ratio * 100.0).ceil() as u32
}

/// The krilla fonts of one document, loaded once for each face.
struct Faces<'a> {
    db: &'a FontDb,
    loaded: HashMap<FontId, Font>,
}

impl Faces<'_> {
    fn get(&mut self, id: FontId) -> Result<Font, Error> {
        if let Some(font) = self.loaded.get(&id) {
            return Ok(font.clone());
        }
        let (data, index) = self.db.data(id).ok_or(Error::UnknownFont(id))?;
        // F-Office draws each glyph's outline, so a face with color tables goes to krilla
        // without them.
        let font = if let Some(outlines) = outline_font::without_color_tables(data, index) {
            Font::new(Data::from(outlines), 0)
        } else {
            let shared: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(data.clone());
            Font::new(Data::from(shared), index)
        }
        .ok_or(Error::UnreadableFont(id))?;
        self.loaded.insert(id, font.clone());
        Ok(font)
    }
}

/// Draws a run's glyphs, each group of [`text::positioned_groups`] from its own pen position at
/// the origin of its first glyph ([`draw_groups`]). An upright run's groups are measured from
/// the anchor of its line while they lie within [`Anchor::REACH`] of it. Each group of a turned
/// run is written upright at its own anchor under the turn, at the place that the turn takes to
/// the group's origin, so that the numbers that the turn multiplies stay below a point.
fn draw_run(
    surface: &mut Surface<'_>,
    height: Length,
    run: &GlyphRun,
    faces: &mut Faces<'_>,
) -> Result<(), Error> {
    let font = faces.get(run.font)?;
    if run.glyphs.is_empty() {
        return Ok(());
    }
    // A run without size shows nothing, and its glyphs have no position in ems.
    if run.size == Length::ZERO {
        return Ok(());
    }
    // The offsets of a turned run's glyphs from each other, taken back upright.
    let upright = run.turn.map(|turn| upright_run(run, turn));
    let shown = upright.as_ref().unwrap_or(run);
    let groups = text::positioned_groups(run)
        .into_iter()
        .filter_map(|group| {
            let places = run.glyphs.get(group.clone())?;
            let glyphs = shown.glyphs.get(group)?;
            Some((places, glyphs))
        })
        .map(|(places, glyphs)| Ok((places, text::glyphs(shown, glyphs, faces.db)?)))
        .collect::<Result<Vec<_>, Error>>()?;
    let line = run.outline.filter(|line| line.width > Length::ZERO);
    let stroke = line.map(|line| Stroke {
        paint: rgb::Color::new(line.color.r, line.color.g, line.color.b).into(),
        width: points(line.width),
        // krilla's default miter limit is PDF's, 10.
        line_join: match line.join {
            paint::Join::Round => LineJoin::Round,
            paint::Join::Miter => LineJoin::Miter,
        },
        ..Stroke::default()
    });
    // The line along the outlines goes over the fills of all the run's glyphs, as the raster
    // draws it: the glyphs are filled first, and then stroked.
    // krilla's width of a glyph in thousandths of an em, from the font's own advance as krilla
    // reads it, in the same single-precision steps.
    let units = font.units_per_em();
    let widths = |id: krilla::text::GlyphId| {
        faces
            .db
            .advance(run.font, id.to_u32())
            .map(|advance| f32::from(advance) / units * 1000.0)
    };
    // How far right of its origin a glyph's ink may reach, in points: the right edge of the
    // font's box as krilla reads it, or one em when the font gives none.
    let size = points(run.size);
    let reach = faces
        .db
        .data(run.font)
        .and_then(|(data, index)| outline_font::right_edge(data, index))
        .filter(|edge| *edge > 0)
        .map_or(size, |edge| f32::from(edge) / units * size);
    if run.filled {
        surface.set_stroke(None);
        surface.set_fill(Some(fill(run.color)));
        draw_groups(surface, height, run, &groups, (&font, &widths, reach));
    } else if stroke.is_none() {
        surface.set_stroke(None);
        surface.set_fill(Some(Fill {
            paint: rgb::Color::new(0, 0, 0).into(),
            opacity: NormalizedF32::ZERO,
            rule: FillRule::NonZero,
        }));
        draw_groups(surface, height, run, &groups, (&font, &widths, reach));
    }
    if let Some(stroke) = stroke {
        surface.set_fill(None);
        surface.set_stroke(Some(stroke));
        draw_groups(surface, height, run, &groups, (&font, &widths, reach));
        surface.set_stroke(None);
    }
    Ok(())
}

/// Draws each group of glyphs of `run` at its own text position, with the fill and the stroke
/// that the surface has. A turned run's group lies at its own turned anchor. An upright run's
/// group lies at the anchor of the run's line ([`Anchor::of_line`]) from the first glyph, or
/// from the first group that the anchor before does not reach. Groups next to each other at one
/// anchor share one call of krilla while [`text::joined`] joins them, which writes each from a
/// text position of its own as a call for it alone would, with one color, one text object and
/// one move to the anchor for all of them. `widths` gives krilla's width of a glyph in
/// thousandths of an em, and `reach` how far right of its origin a glyph's ink may reach, in
/// points.
fn draw_groups(
    surface: &mut Surface<'_>,
    height: Length,
    run: &GlyphRun,
    groups: &[(&[paint::Glyph], Vec<krilla::text::KrillaGlyph>)],
    (font, widths, reach): (&Font, &impl Fn(krilla::text::GlyphId) -> Option<f32>, f32),
) {
    let size = points(run.size);
    let mut anchor: Option<Anchor> = None;
    let mut rest = groups;
    while let Some(((places, glyphs), _)) = rest.split_first() {
        let Some(origin) = places.first() else {
            rest = rest.get(1..).unwrap_or_default();
            continue;
        };
        if let Some(turn) = run.turn {
            rest = rest.get(1..).unwrap_or_default();
            let anchor = Anchor::at(height, origin.x, origin.y);
            surface.push_transform(&anchor.turned(turn));
            surface.draw_glyphs(
                upright_start(turn, anchor, origin),
                glyphs,
                font.clone(),
                &run.text,
                size,
                false,
            );
            surface.pop();
            continue;
        }
        let line = match anchor {
            Some(line) if line.reaches(origin.x, origin.y) => line,
            _ => Anchor::of_line(height, origin.x, origin.y),
        };
        anchor = Some(line);
        let shared = rest
            .iter()
            .map_while(|(places, glyphs)| Some((places.first()?, *places, glyphs)))
            .take_while(|(origin, _, _)| line.reaches(origin.x, origin.y))
            .map(|(origin, places, glyphs)| {
                let (x, y) = line.local(origin.x, origin.y);
                text::Placed {
                    start: Point::from_xy(x, y),
                    places,
                    from: line.x,
                    glyphs: glyphs.as_slice(),
                }
            });
        let (joined, count) = text::joined(shared, size, widths, reach);
        let (x, y) = line.local(origin.x, origin.y);
        surface.push_transform(&line.transform());
        surface.draw_glyphs(
            Point::from_xy(x, y),
            &joined,
            font.clone(),
            &run.text,
            size,
            false,
        );
        surface.pop();
        rest = rest.get(count.max(1)..).unwrap_or_default();
    }
}

/// The pen position, before `turn`, of a glyph at `origin` drawn at `anchor` under the turn:
/// the place that the turn takes to the glyph's origin measured from the anchor. A turn
/// without an inverse keeps the place.
fn upright_start(turn: f_office_paint::Turn, anchor: Anchor, origin: &paint::Glyph) -> Point {
    let entries = [turn.xx, turn.yx, turn.xy, turn.yy];
    let [xx, yx, xy, yy] = entries.map(i64::from);
    let (dx, dy) = (
        exact_points(origin.x - anchor.x),
        exact_points(origin.y - anchor.y),
    );
    let determinant = xx * yy - xy * yx;
    if determinant == 0 {
        return Point::from_xy(to_f32(dx), to_f32(dy));
    }
    // The inverse of the turn's entries: its adjugate over its determinant, in which the
    // scale of the entries cancels.
    let [xx, yx, xy, yy, determinant] = [xx, yx, xy, yy, determinant].map(exact_count);
    let scale = f64::from(f_office_paint::Turn::SCALE);
    let (x, y) = (
        (yy * dx - xy * dy) * scale / determinant,
        (xx * dy - yx * dx) * scale / determinant,
    );
    Point::from_xy(to_f32(x), to_f32(y))
}

/// A count as a floating point number.
#[expect(
    clippy::cast_precision_loss,
    reason = "the entries of a turn and their products stay far below 2^53"
)]
fn exact_count(count: i64) -> f64 {
    count as f64
}

/// The entries of a turn as fractions.
fn turn_entries(turn: f_office_paint::Turn) -> [f32; 4] {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a turn's entries are millionths of at most a few units, which f32 holds to about 1e-7"
    )]
    [turn.xx, turn.yx, turn.xy, turn.yy]
        .map(|entry| entry as f32 / f_office_paint::Turn::SCALE as f32)
}

/// A turned run with its glyphs moved back upright about its first glyph's origin: each
/// glyph's offset from that origin taken through the inverse of the turn, which for a quarter
/// turn is its transpose and for a scaled run's factor
/// divides the offset along the run by the factor. A turn without an inverse keeps the offsets.
fn upright_run(run: &GlyphRun, turn: f_office_paint::Turn) -> GlyphRun {
    let mut upright = run.clone();
    upright.turn = None;
    let [xx, yx, xy, yy] = [turn.xx, turn.yx, turn.xy, turn.yy].map(i128::from);
    let determinant = xx * yy - xy * yx;
    if let (Some(first), true) = (run.glyphs.first(), determinant != 0) {
        let (x0, y0) = (first.x.units(), first.y.units());
        let scale = i128::from(f_office_paint::Turn::SCALE);
        let back = |value: i128| i64::try_from(value * scale / determinant).unwrap_or(0);
        for glyph in &mut upright.glyphs {
            let dx = i128::from(glyph.x.units() - x0);
            let dy = i128::from(glyph.y.units() - y0);
            glyph.x = Length::from_units(x0 + back(yy * dx - xy * dy));
            glyph.y = Length::from_units(y0 + back(xx * dy - yx * dx));
        }
    }
    upright
}

/// Fills a rectangle at the anchor of its middle. A rectangle that [`paint::fill_shows`] does
/// not pass, such as one without area, paints nothing and is left out.
fn fill_rect(surface: &mut Surface<'_>, height: Length, rect: &Rect) {
    if !paint::fill_shows(rect.width, rect.height) {
        return;
    }
    let corner = (rect.x, rect.y);
    let far = (rect.x + rect.width, rect.y + rect.height);
    let anchor = FillAnchor::middle(height, corner, far);
    if let Some(path) = rect_path(anchor, corner, (rect.width, rect.height)) {
        surface.set_fill(Some(fill(rect.color)));
        surface.push_transform(&anchor.transform());
        surface.draw_path(&path);
        surface.pop();
    }
}

/// The path of a rectangle with the corner `(x, y)` and the sides `(across, down)`, measured
/// from `anchor`, or `None` when it has no area. A negative side extends to the left or
/// upwards.
fn rect_path(
    anchor: FillAnchor,
    (x, y): (Length, Length),
    (across, down): (Length, Length),
) -> Option<Path> {
    let (left, right) = anchor.span(x - anchor.anchor.x, across);
    let (top, bottom) = anchor.span(y - anchor.anchor.y, down);
    let mut builder = PathBuilder::new();
    builder.push_rect(krilla::geom::Rect::from_ltrb(left, top, right, bottom)?);
    builder.finish()
}

/// The path of a clip rectangle with the corner `(x, y)` and the sides `(across, down)`,
/// measured from `anchor`, with a fourth line back to its first corner before its close, as
/// [`clip_commands`] gives a group's clip; `None` when it has no area.
fn clip_rect_path(
    anchor: Anchor,
    (x, y): (Length, Length),
    (across, down): (Length, Length),
) -> Option<Path> {
    let span = |start: Length, length: Length| {
        let from = exact_points(start);
        let to = from + exact_points(length);
        (decimal(from.min(to)), decimal(from.max(to)))
    };
    let (left, right) = span(x - anchor.x, across);
    let (top, bottom) = span(y - anchor.y, down);
    clip_ltrb_path(left, top, right, bottom)
}

/// The path of a clip rectangle from `(left, top)` to `(right, bottom)`, with a fourth line back
/// to its first corner before its close; `None` when it has no area.
fn clip_ltrb_path(left: f32, top: f32, right: f32, bottom: f32) -> Option<Path> {
    let rect = krilla::geom::Rect::from_ltrb(left, top, right, bottom)?;
    let mut builder = PathBuilder::new();
    builder.move_to(rect.left(), rect.top());
    builder.line_to(rect.right(), rect.top());
    builder.line_to(rect.right(), rect.bottom());
    builder.line_to(rect.left(), rect.bottom());
    builder.line_to(rect.left(), rect.top());
    builder.close();
    builder.finish()
}

/// Fills a path with its fill rule, at the [`FillAnchor`] of the middle of its points. A path
/// that [`paint::path_shows`] does not pass, such as one without segments, paints nothing and is
/// left out.
fn fill_path(surface: &mut Surface<'_>, height: Length, item: &PathItem) {
    if !paint::path_shows(&item.commands) {
        return;
    }
    let anchor = path_bounds(&item.commands).map_or(
        FillAnchor::middle(
            height,
            (Length::ZERO, Length::ZERO),
            (Length::ZERO, Length::ZERO),
        ),
        |(low, high)| FillAnchor::middle(height, (low.x, low.y), (high.x, high.y)),
    );
    if let Some(path) = krilla_path(&item.commands, |p| anchor.local(p.x, p.y)) {
        surface.set_fill(Some(Fill {
            rule: krilla_fill_rule(item.fill_rule),
            ..fill(item.color)
        }));
        surface.push_transform(&anchor.transform());
        surface.draw_path(&path);
        surface.pop();
    }
}

/// Fills a path with an axial gradient that extends at both ends, as [`fill_path`] fills a
/// path, at the [`FillAnchor`] of the middle of the box around its points and the two ends of
/// its axis, so that the numbers of the axis, too, read back to their half-EMUs. A gradient
/// with fewer than two stops, or whose axis has no length, paints one color, that of
/// [`GradientItem::color_at`] at the axis's start, as a filled path.
fn fill_gradient(surface: &mut Surface<'_>, height: Length, item: &GradientItem) {
    if !paint::path_shows(&item.commands) {
        return;
    }
    if item.stops.len() < 2 || item.start == item.end {
        let path = PathItem {
            commands: item.commands.clone(),
            color: item.color_at(i64::from(GradientStop::START)),
            fill_rule: item.fill_rule,
        };
        fill_path(surface, height, &path);
        return;
    }
    let axis = [
        paint::PathCommand::MoveTo(item.start),
        paint::PathCommand::LineTo(item.end),
    ];
    let mut commands = item.commands.clone();
    commands.extend(axis);
    let anchor = path_bounds(&commands).map_or(
        FillAnchor::middle(
            height,
            (Length::ZERO, Length::ZERO),
            (Length::ZERO, Length::ZERO),
        ),
        |(low, high)| FillAnchor::middle(height, (low.x, low.y), (high.x, high.y)),
    );
    let Some(path) = krilla_path(&item.commands, |p| anchor.local(p.x, p.y)) else {
        return;
    };
    let ((x1, y1), (x2, y2)) = (
        anchor.local(item.start.x, item.start.y),
        anchor.local(item.end.x, item.end.y),
    );
    let stops = item
        .stops
        .iter()
        .map(|stop| Stop {
            offset: NormalizedF32::new(stop_offset(stop.place)).unwrap_or(NormalizedF32::ONE),
            color: rgb::Color::new(stop.color.r, stop.color.g, stop.color.b).into(),
            opacity: NormalizedF32::ONE,
        })
        .collect();
    let gradient = LinearGradient {
        x1,
        y1,
        x2,
        y2,
        transform: Transform::identity(),
        spread_method: SpreadMethod::Pad,
        stops,
        anti_alias: false,
    };
    surface.set_fill(Some(Fill {
        paint: gradient.into(),
        opacity: NormalizedF32::ONE,
        rule: krilla_fill_rule(item.fill_rule),
    }));
    surface.push_transform(&anchor.transform());
    surface.draw_path(&path);
    surface.pop();
}

/// The offset of a gradient's stop at `place` millionths of its axis, from 0 to 1, as krilla
/// takes it: the single-precision number nearest to the fraction, which a reader that reads it
/// back and rounds it to millionths finds at `place` again.
fn stop_offset(place: u32) -> f32 {
    to_f32(f64::from(place.min(GradientStop::END)) / f64::from(GradientStop::END))
}

/// The anchor of the middle of the box around the points of `commands` on a page of `height`,
/// or that of the page's top left corner for commands without a point.
fn path_anchor(height: Length, commands: &[paint::PathCommand]) -> Anchor {
    path_bounds(commands).map_or(
        Anchor::at(height, Length::ZERO, Length::ZERO),
        |(low, high)| Anchor::middle(height, (low.x, low.y), (high.x, high.y)),
    )
}

/// The lowest and the highest place of the points of `commands`, control points included, or
/// `None` for commands without a point.
fn path_bounds(commands: &[paint::PathCommand]) -> Option<(paint::Point, paint::Point)> {
    use paint::PathCommand::{Close, CubicTo, LineTo, MoveTo, QuadTo};
    let points = commands.iter().flat_map(|command| match *command {
        MoveTo(p) | LineTo(p) => vec![p],
        QuadTo(c, p) => vec![c, p],
        CubicTo(c0, c1, p) => vec![c0, c1, p],
        Close => Vec::new(),
    });
    points.fold(None, |bounds: Option<(paint::Point, paint::Point)>, p| {
        Some(bounds.map_or((p, p), |(low, high)| {
            (
                paint::Point {
                    x: low.x.min(p.x),
                    y: low.y.min(p.y),
                },
                paint::Point {
                    x: high.x.max(p.x),
                    y: high.y.max(p.y),
                },
            )
        }))
    })
}

/// The krilla rule of a fill rule.
fn krilla_fill_rule(rule: paint::FillRule) -> FillRule {
    match rule {
        paint::FillRule::NonZero => FillRule::NonZero,
        paint::FillRule::EvenOdd => FillRule::EvenOdd,
    }
}

/// The krilla path of `commands` with each point in points as `at` places it, or `None` for a
/// path without segments.
fn krilla_path(
    commands: &[paint::PathCommand],
    at: impl Fn(paint::Point) -> (f32, f32),
) -> Option<Path> {
    use paint::PathCommand::{Close, CubicTo, LineTo, MoveTo, QuadTo};
    let mut builder = PathBuilder::new();
    // The commands that the raster draws: PDF has no quadratic curve.
    for command in &paint::fill_commands(commands) {
        match *command {
            MoveTo(p) => {
                let (x, y) = at(p);
                builder.move_to(x, y);
            }
            LineTo(p) => {
                let (x, y) = at(p);
                builder.line_to(x, y);
            }
            QuadTo(c, p) => {
                let ((cx, cy), (x, y)) = (at(c), at(p));
                builder.quad_to(cx, cy, x, y);
            }
            CubicTo(c0, c1, p) => {
                let ((x0, y0), (x1, y1), (x, y)) = (at(c0), at(c1), at(p));
                builder.cubic_to(x0, y0, x1, y1, x, y);
            }
            Close => builder.close(),
        }
    }
    builder.finish()
}

/// Returns the two edges of a side that starts at `start` and has `length`, in points and in
/// increasing order, so that a negative length extends to the left or upwards.
fn fill(color: Rgb) -> Fill {
    Fill {
        paint: rgb::Color::new(color.r, color.g, color.b).into(),
        opacity: NormalizedF32::ONE,
        rule: FillRule::NonZero,
    }
}

/// Converts a length to points, in the precision that krilla takes.
fn points(length: Length) -> f32 {
    to_f32(exact_points(length))
}

/// The single-precision number for `value` in points whose decimal in the file a reader finds
/// nearest to `value`: the nearest number, or one of its [`DECIMAL_NEIGHBORS`] neighbors on
/// each side whose decimal lies nearer. krilla prints a number as the shortest decimal that
/// gives the number back, which for a number below 256 points lies within 0.4 half-EMUs of
/// `value`; from 256 points on, it can lie more than half a half-EMU away, so that a reader of
/// the decimal finds the place at another half-EMU.
fn decimal(value: f64) -> f32 {
    let nearest = to_f32(value);
    if value.abs() < 256.0 {
        return nearest;
    }
    nearest_printed(value, 1.0, nearest)
}

/// Of `nearest` and its [`DECIMAL_NEIGHBORS`] neighbors on each side, the number whose decimal
/// in the file, multiplied by `scale`, a reader finds nearest to `value`.
fn nearest_printed(value: f64, scale: f64, nearest: f32) -> f32 {
    let error = |number: f32| (scale * printed(number) - value).abs();
    let (mut best, mut best_error) = (nearest, error(nearest));
    let (mut above, mut below) = (nearest, nearest);
    for _ in 0..DECIMAL_NEIGHBORS {
        above = above.next_up();
        below = below.next_down();
        for number in [above, below] {
            let found = error(number);
            if found < best_error {
                (best, best_error) = (number, found);
            }
        }
    }
    best
}

/// How many single-precision numbers on each side of the nearest one [`decimal`] tries.
const DECIMAL_NEIGHBORS: usize = 2;

/// The value of the decimal that krilla prints for `number`: the shortest decimal that gives it
/// back, as `ryu` writes it for krilla's writer between a millionth and 10^12. Of two such
/// decimals that lie as near to the number, `ryu` and Rust's own formatting can take different
/// ones: 422.078125 prints as 422.07812 in the file and as 422.07813 in Rust.
fn printed(number: f32) -> f64 {
    let magnitude = number.abs();
    let text = if number == 0.0 || (magnitude > 1e-6 && magnitude < 1e12) {
        ryu::Buffer::new().format(number).to_owned()
    } else {
        number.to_string()
    };
    text.parse().unwrap_or(f64::from(number))
}

/// Converts a length to points.
#[expect(
    clippy::cast_precision_loss,
    reason = "page coordinates stay far below 2^53 half-EMUs, so the conversion is exact"
)]
pub(crate) fn exact_points(length: Length) -> f64 {
    length.units() as f64 / Length::UNITS_PER_POINT as f64
}

/// Rounds a value to the precision that krilla takes.
#[expect(
    clippy::cast_possible_truncation,
    reason = "krilla takes f32, which keeps page coordinates to well below 0.001 points"
)]
pub(crate) fn to_f32(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests;
