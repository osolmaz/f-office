//! The output files of `foffice convert` and `foffice diff`: PNG images, and the rule that no
//! file is written when one of them exists, unless `--force`.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use f_office::{FontDatabase, Page};
use f_office_raster::{PixelRegion, Rasterizer};

use crate::failure::{ErrorKind, Failure};

/// Pixel threshold above which PNG export renders in horizontal bands (~16 MiB RGBA) rather than
/// allocating a full-page pixmap at once.
const BAND_PIXEL_BUDGET: u64 = 4 * 1024 * 1024;

/// A file that a command writes: its path and its bytes.
pub(crate) struct Written {
    pub(crate) path: PathBuf,
    pub(crate) bytes: Vec<u8>,
}

/// A written file entry for reporting (without keeping the encoded bytes in memory).
pub(crate) struct ReportedFile {
    pub(crate) path: PathBuf,
    pub(crate) page: Option<usize>,
}

/// The PNG file of `image`, an image of the page `page`.
///
/// # Errors
///
/// When the encoder fails.
pub(crate) fn png(image: &f_office_raster::Pixmap, page: usize) -> Result<Vec<u8>, Failure> {
    let failed = |error: png::EncodingError| {
        Failure::new(
            ErrorKind::Render,
            format!("the image of page {page} cannot be written as PNG: {error}"),
        )
    };
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(failed)?;
    writer.write_image_data(image.data()).map_err(failed)?;
    writer.finish().map_err(failed)?;
    Ok(bytes)
}

/// Checks that none of `paths` exists unless `force` is set, and creates `outdir`.
///
/// # Errors
///
/// When a file exists without `force`, or `outdir` cannot be created.
pub(crate) fn prepare_outputs(
    paths: &[PathBuf],
    outdir: &Path,
    force: bool,
) -> Result<(), Failure> {
    if paths.is_empty() {
        return Ok(());
    }
    if let Some(existing) = paths.iter().find(|path| !force && path.exists()) {
        return Err(Failure::new(
            ErrorKind::OutputExists,
            format!(
                "{} exists: pass --force to overwrite it, or choose another --outdir",
                existing.display()
            ),
        ));
    }
    std::fs::create_dir_all(outdir).map_err(|error| unwritable(outdir, &error))
}

/// Renders `page` and streams its RGBA PNG directly to `path`, using horizontal bands when the
/// full page exceeds [`BAND_PIXEL_BUDGET`] pixels so high-DPI exports stay bounded in memory.
///
/// # Errors
///
/// When rendering, PNG encoding, or writing `path` fails.
pub(crate) fn write_page_png(
    path: &Path,
    page: &Page,
    fonts: &FontDatabase,
    dpi: u32,
    (input, page_number): (&Path, usize),
    rasterizer: &mut Rasterizer,
) -> Result<f_office_raster::Warnings, Failure> {
    let (width, height) = f_office_raster::page_size(page, dpi)
        .map_err(|error| render_failure(input, page_number, dpi, error))?;
    let total_pixels = u64::from(width) * u64::from(height);
    if total_pixels > f_office_raster::MAX_PIXELS {
        return Err(render_failure(
            input,
            page_number,
            dpi,
            f_office_raster::RasterError::TooManyPixels { width, height },
        ));
    }
    if total_pixels <= BAND_PIXEL_BUDGET || width == 0 || height == 0 {
        let drawn = rasterizer
            .render_page(page, fonts, dpi)
            .map_err(|error| render_failure(input, page_number, dpi, error))?;
        write_pixmap_png(path, &drawn.value, page_number)?;
        return Ok(drawn.warnings);
    }
    write_banded_png(
        path,
        (width, height),
        page,
        fonts,
        dpi,
        (input, page_number),
        rasterizer,
    )
}

fn write_pixmap_png(
    path: &Path,
    image: &f_office_raster::Pixmap,
    page_number: usize,
) -> Result<(), Failure> {
    let file = File::create(path).map_err(|error| unwritable(path, &error))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|error| png_failure(page_number, &error))?;
    writer
        .write_image_data(image.data())
        .map_err(|error| png_failure(page_number, &error))?;
    writer
        .finish()
        .map_err(|error| png_failure(page_number, &error))
}

fn write_banded_png(
    path: &Path,
    (width, height): (u32, u32),
    page: &Page,
    fonts: &FontDatabase,
    dpi: u32,
    (input, page_number): (&Path, usize),
    rasterizer: &mut Rasterizer,
) -> Result<f_office_raster::Warnings, Failure> {
    let file = File::create(path).map_err(|error| unwritable(path, &error))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|error| png_failure(page_number, &error))?;
    let mut stream = writer
        .stream_writer()
        .map_err(|error| png_failure(page_number, &error))?;
    let band_height =
        u32::try_from((BAND_PIXEL_BUDGET / u64::from(width.max(1))).clamp(64, 512)).unwrap_or(512);
    let mut warnings = f_office_raster::Warnings::new();
    let mut y = 0;
    while y < height {
        let h = band_height.min(height - y);
        let region = PixelRegion {
            x: 0,
            y,
            width,
            height: h,
        };
        let drawn = rasterizer
            .render_region(page, fonts, region, dpi)
            .map_err(|error| render_failure(input, page_number, dpi, error))?;
        for (warning, count) in drawn.warnings.iter() {
            warnings.add(warning.clone(), count);
        }
        stream
            .write_all(drawn.value.data())
            .map_err(|error| unwritable(path, &error))?;
        y += h;
    }
    stream
        .finish()
        .map_err(|error| png_failure(page_number, &error))?;
    Ok(warnings)
}

fn render_failure(
    input: &Path,
    page_number: usize,
    dpi: u32,
    error: f_office_raster::RasterError,
) -> Failure {
    Failure::new(
        ErrorKind::Render,
        format!(
            "page {page_number} of {} cannot be drawn at {dpi} pixels per inch: {error}: \
             choose a lower --dpi, or report the file to F-Office",
            input.display()
        ),
    )
}

fn png_failure(page_number: usize, error: &png::EncodingError) -> Failure {
    Failure::new(
        ErrorKind::Render,
        format!("the image of page {page_number} cannot be written as PNG: {error}"),
    )
}

fn unwritable(path: &Path, error: &std::io::Error) -> Failure {
    Failure::new(
        ErrorKind::OutputUnwritable,
        format!(
            "{} cannot be written: {error}: choose an --outdir that can be written",
            path.display()
        ),
    )
}

/// Writes `files` into `outdir`, which is made when it does not exist and a file goes into it.
/// When a file exists and `force` is not set, nothing is written.
///
/// # Errors
///
/// When a file exists without `force`, or a file or the folder cannot be written.
pub(crate) fn write_all(files: &[Written], outdir: &Path, force: bool) -> Result<(), Failure> {
    let paths: Vec<PathBuf> = files.iter().map(|file| file.path.clone()).collect();
    prepare_outputs(&paths, outdir, force)?;
    for file in files {
        std::fs::write(&file.path, &file.bytes).map_err(|error| unwritable(&file.path, &error))?;
    }
    Ok(())
}

/// The name of the output files of `file`: its name without its extension.
pub(crate) fn stem(file: &Path) -> String {
    file.file_stem().map_or_else(
        || "document".to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use std::fs::File;

    use f_office::{Document, FontDatabase, Options};
    use f_office_docx::testing::WordParts as _;
    use f_office_raster::Rasterizer;

    use super::{write_banded_png, write_pixmap_png};

    fn decode_rgba(path: &std::path::Path) -> Vec<u8> {
        let decoder = png::Decoder::new(std::io::BufReader::new(File::open(path).unwrap()));
        let mut reader = decoder.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        buf.truncate(info.buffer_size());
        buf
    }

    #[test]
    fn banded_png_matches_single_pass_png_pixels() {
        let dir = tempfile::tempdir().unwrap();
        let body = r#"<w:p><w:r><w:t>Banded render check</w:t></w:r></w:p><w:sectPr><w:pgSz w:w="2880" w:h="4320"/></w:sectPr>"#;
        let docx = f_office_docx::testing::docx(body)
            .plain_styles()
            .zip()
            .unwrap();
        let mut fonts = FontDatabase::new();
        let font_path =
            std::path::Path::new(env!("F_OFFICE_UNIT_TEST_FONTS")).join("Carlito-Regular.ttf");
        fonts.add_font(std::fs::read(font_path).unwrap()).unwrap();
        let doc = Document::open(&docx, &fonts, &Options::default())
            .unwrap()
            .value;
        let page = doc.page(0).unwrap();
        let mut rasterizer = Rasterizer::new();
        let full = rasterizer.render_page(page, &fonts, 96).unwrap().value;
        let single_path = dir.path().join("single.png");
        let banded_path = dir.path().join("banded.png");
        write_pixmap_png(&single_path, &full, 1).unwrap();
        write_banded_png(
            &banded_path,
            (full.width(), full.height()),
            page,
            &fonts,
            96,
            (std::path::Path::new("test.docx"), 1),
            &mut rasterizer,
        )
        .unwrap();
        assert_eq!(decode_rgba(&banded_path), decode_rgba(&single_path));
    }
}
