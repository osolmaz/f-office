//! The output files of `foffice convert` and `foffice diff`: PNG images, and the rule that no
//! file is written when one of them exists, unless `--overwrite`. Also the file writes and reads
//! of the whole command: the atomic write through a temporary file, and the read of a source up
//! to a limit.

use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use f_office::{FontDatabase, Page};
use f_office_raster::{PixelRegion, Rasterizer};

use crate::failure::{Choice, ErrorKind, Failure, Piece, text};

/// Pixel threshold above which PNG export renders in horizontal bands (~16 MiB RGBA) rather than
/// allocating a full-page pixmap at once.
const BAND_PIXEL_BUDGET: u64 = 4 * 1024 * 1024;

/// A file that a command writes: its path and its bytes.
pub(crate) struct Written {
    pub(crate) path: PathBuf,
    pub(crate) bytes: Vec<u8>,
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

/// Checks that none of `paths` exists unless `overwrite` is set, and creates `outdir`.
///
/// # Errors
///
/// When a file exists without `overwrite`, or `outdir` cannot be created.
pub(crate) fn prepare_outputs(
    paths: &[PathBuf],
    outdir: &Path,
    overwrite: bool,
) -> Result<(), Failure> {
    if paths.is_empty() {
        return Ok(());
    }
    if let Some(existing) = paths.iter().find(|path| !overwrite && path.exists()) {
        return Err(Failure::of(
            ErrorKind::OutputExists,
            vec![
                text(format!("{} exists: pass ", existing.display())),
                Piece::Choice(Choice::Overwrite),
                text(" to overwrite it, or choose another "),
                Piece::Choice(Choice::Outdir),
            ],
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
    Failure::of(
        ErrorKind::Render,
        vec![
            text(format!(
                "page {page_number} of {} cannot be drawn at {dpi} pixels per inch: {error}: \
                 choose a lower ",
                input.display()
            )),
            Piece::Choice(Choice::Dpi),
            text(", or report the file to F-Office"),
        ],
    )
}

fn png_failure(page_number: usize, error: &png::EncodingError) -> Failure {
    Failure::new(
        ErrorKind::Render,
        format!("the image of page {page_number} cannot be written as PNG: {error}"),
    )
}

fn unwritable(path: &Path, error: &std::io::Error) -> Failure {
    Failure::of(
        ErrorKind::OutputUnwritable,
        vec![
            text(format!(
                "{} cannot be written: {error}: choose an ",
                path.display()
            )),
            Piece::Choice(Choice::Outdir),
            text(" that can be written"),
        ],
    )
}

/// Writes `files` into `outdir`, which is made when it does not exist and a file goes into it.
/// When a file exists and `overwrite` is not set, nothing is written.
///
/// # Errors
///
/// When a file exists without `overwrite`, or a file or the folder cannot be written.
pub(crate) fn write_all(files: &[Written], outdir: &Path, overwrite: bool) -> Result<(), Failure> {
    let paths: Vec<PathBuf> = files.iter().map(|file| file.path.clone()).collect();
    prepare_outputs(&paths, outdir, overwrite)?;
    for file in files {
        std::fs::write(&file.path, &file.bytes).map_err(|error| unwritable(&file.path, &error))?;
    }
    Ok(())
}

/// Refuses the output file `path` when it exists and `overwrite` is not set, with a fix that
/// names `overwrite` or another `choice`, the option that named the file.
///
/// # Errors
///
/// When `path` exists without `overwrite`.
pub(crate) fn check_new(path: &Path, overwrite: bool, choice: Choice) -> Result<(), Failure> {
    if overwrite || !path.exists() {
        return Ok(());
    }
    Err(Failure::of(
        ErrorKind::OutputExists,
        vec![
            text(format!("{} exists: pass ", path.display())),
            Piece::Choice(Choice::Overwrite),
            text(" to overwrite it, or choose another "),
            Piece::Choice(choice),
        ],
    ))
}

/// Writes `bytes` to the file `path` through a temporary file in its folder and a rename, so
/// that `path` holds the old bytes or the new bytes and never a part of them. The folder is made
/// when it does not exist, as `convert` makes its output folder, so that a caller without a shell,
/// such as an agent with the MCP server only, can write into a new folder.
///
/// # Errors
///
/// When the folder or the file cannot be written, with a fix that names `choice`, the option
/// that named the file.
pub(crate) fn write_new(path: &Path, bytes: &[u8], choice: Choice) -> Result<(), Failure> {
    let unwritable = |error: std::io::Error| {
        Failure::of(
            ErrorKind::OutputUnwritable,
            vec![
                text(format!(
                    "{} cannot be written: {error}: choose another ",
                    path.display()
                )),
                Piece::Choice(choice),
                text(" in a folder that can be written"),
            ],
        )
    };
    if let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        std::fs::create_dir_all(folder).map_err(&unwritable)?;
    }
    write_atomic(path, bytes, FileAccess::Default).map_err(unwritable)
}

/// Who may read a file that [`write_atomic`] writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileAccess {
    /// The rights that the system gives a new file of this process.
    Default,
    /// The owner only (mode `0600` on Unix), for a file that holds a secret, such as a token.
    OwnerOnly,
}

/// Writes `bytes` to the file `path` through a new temporary file in its folder, which is synced
/// to the disk and renamed to `path`, so that `path` holds the old bytes or the new bytes and
/// never a part of them. The folder must exist. When a step fails, the temporary file is removed.
///
/// # Errors
///
/// When the temporary file cannot be made, written or synced, or cannot be renamed to `path`.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], access: FileAccess) -> std::io::Result<()> {
    let temporary = temporary_path(path);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    restrict(&mut options, access);
    let written = options
        .open(&temporary)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&temporary, path));
    if written.is_err() {
        // The temporary file may not exist; a failure to remove it changes nothing to report.
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

#[cfg(unix)]
fn restrict(options: &mut OpenOptions, access: FileAccess) {
    use std::os::unix::fs::OpenOptionsExt as _;
    if access == FileAccess::OwnerOnly {
        options.mode(0o600);
    }
}

/// Outside Unix, the folders of `foffice` are the user's own, so a file needs no mode.
#[cfg(not(unix))]
const fn restrict(_options: &mut OpenOptions, _access: FileAccess) {}

/// Why [`read_bounded`] gave no bytes.
#[derive(Debug)]
pub(crate) enum BoundedReadError {
    /// The source holds more bytes than the limit.
    TooLarge,
    /// The source cannot be read.
    Read(std::io::Error),
}

/// Reads every byte of `source`, which may hold at most `limit_bytes`. It reads at most one byte
/// more than the limit, so a larger source costs no more memory than the limit.
///
/// # Errors
///
/// [`BoundedReadError::TooLarge`] when `source` holds more than `limit_bytes`, and
/// [`BoundedReadError::Read`] when it cannot be read.
pub(crate) fn read_bounded(
    source: impl Read,
    limit_bytes: u64,
) -> Result<Vec<u8>, BoundedReadError> {
    let mut bytes = Vec::new();
    source
        .take(limit_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(BoundedReadError::Read)?;
    if u64::try_from(bytes.len()).map_or(true, |length| length > limit_bytes) {
        return Err(BoundedReadError::TooLarge);
    }
    Ok(bytes)
}

/// The temporary files of this process so far, which makes each temporary name new.
static TEMPORARY_FILES: AtomicU64 = AtomicU64::new(0);

/// A new temporary path for the file `path`, in its folder: `.NAME.foffice-PID-N.tmp`, with the
/// process ID and a count of this process, so that two calls of one process that write into one
/// folder do not meet.
pub(crate) fn temporary_path(path: &Path) -> PathBuf {
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .map_or_else(|| "file".into(), |name| name.to_string_lossy());
    let count = TEMPORARY_FILES.fetch_add(1, Ordering::Relaxed);
    folder.join(format!(
        ".{name}.foffice-{}-{count}.tmp",
        std::process::id()
    ))
}

/// The files of a call, written under temporary names in their folders and renamed to their names
/// only when the call commits them, so that a call that fails or is cancelled leaves no file of
/// its own: the temporary files that it does not commit are removed.
#[derive(Debug, Default)]
pub(crate) struct Staged {
    /// Each temporary file with the name that the commit gives it.
    files: VecDeque<(PathBuf, PathBuf)>,
}

impl Staged {
    /// The temporary path of the file `path`, which the commit renames to `path`.
    pub(crate) fn stage(&mut self, path: &Path) -> PathBuf {
        let temporary = temporary_path(path);
        self.files
            .push_back((temporary.clone(), path.to_path_buf()));
        temporary
    }

    /// Renames each temporary file to its name.
    ///
    /// # Errors
    ///
    /// When a file cannot be renamed; the temporary files not yet renamed are then removed.
    pub(crate) fn commit(mut self) -> Result<(), Failure> {
        while let Some((temporary, path)) = self.files.pop_front() {
            if let Err(error) = std::fs::rename(&temporary, &path) {
                // The rename failed, so the temporary file may still exist.
                let _ = std::fs::remove_file(&temporary);
                return Err(unwritable(&path, &error));
            }
        }
        Ok(())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        for (temporary, _) in self.files.drain(..) {
            // A temporary file that was never made has nothing to remove.
            let _ = std::fs::remove_file(&temporary);
        }
    }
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

    use super::{
        BoundedReadError, FileAccess, read_bounded, write_atomic, write_banded_png,
        write_pixmap_png,
    };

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

    /// The names of the entries of `folder`, sorted.
    fn entries(folder: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn writes_a_file_atomically_and_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        write_atomic(&path, b"old", FileAccess::Default).unwrap();
        write_atomic(&path, b"new", FileAccess::Default).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        assert_eq!(entries(dir.path()), ["state.json"]);
    }

    #[test]
    fn removes_the_temporary_file_when_the_rename_fails() {
        let dir = tempfile::tempdir().unwrap();
        // A file cannot take the name of a folder that holds a file.
        let path = dir.path().join("taken");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("inside"), b"x").unwrap();
        assert!(write_atomic(&path, b"new", FileAccess::Default).is_err());
        assert_eq!(entries(dir.path()), ["taken"]);
    }

    #[cfg(unix)]
    #[test]
    fn gives_a_file_of_the_owner_only_mode_0600() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.json");
        write_atomic(&path, b"{}", FileAccess::OwnerOnly).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn reads_a_source_up_to_its_limit_and_refuses_one_byte_more() {
        assert_eq!(read_bounded(&b""[..], 4).unwrap(), b"");
        assert_eq!(read_bounded(&b"four"[..], 4).unwrap(), b"four");
        assert!(matches!(
            read_bounded(&b"fives"[..], 4),
            Err(BoundedReadError::TooLarge)
        ));
        // An endless source costs the limit and one byte.
        assert!(matches!(
            read_bounded(std::io::repeat(0), 1024),
            Err(BoundedReadError::TooLarge)
        ));
    }
}
