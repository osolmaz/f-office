//! The output files of `foffice convert` and `foffice diff`: PNG images, and the rule that no
//! file is written when one of them exists, unless `--force`.

use std::path::{Path, PathBuf};

use crate::failure::{ErrorKind, Failure};

/// A file that a command writes: its path, its bytes, and the page of a page or region image,
/// from 1.
pub(crate) struct Written {
    pub(crate) path: PathBuf,
    pub(crate) bytes: Vec<u8>,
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

/// Writes `files` into `outdir`, which is made when it does not exist and a file goes into it.
/// When a file exists and `force` is not set, nothing is written.
///
/// # Errors
///
/// When a file exists without `force`, or a file or the folder cannot be written.
pub(crate) fn write_all(files: &[Written], outdir: &Path, force: bool) -> Result<(), Failure> {
    if files.is_empty() {
        return Ok(());
    }
    let existing = files.iter().find(|file| !force && file.path.exists());
    if let Some(existing) = existing {
        return Err(Failure::new(
            ErrorKind::OutputExists,
            format!(
                "{} exists: pass --force to overwrite it, or choose another --outdir",
                existing.path.display()
            ),
        ));
    }
    let unwritable = |path: &Path, error: std::io::Error| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!(
                "{} cannot be written: {error}: choose an --outdir that can be written",
                path.display()
            ),
        )
    };
    std::fs::create_dir_all(outdir).map_err(|error| unwritable(outdir, error))?;
    for file in files {
        std::fs::write(&file.path, &file.bytes).map_err(|error| unwritable(&file.path, error))?;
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
