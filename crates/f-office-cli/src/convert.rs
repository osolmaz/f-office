//! `foffice convert`: a PDF file of every page, or a PNG image of each page.

use std::fs::File;
use std::io::BufWriter;

use f_office::Document;
use serde_json::json;

use crate::Environment;
use crate::args::{Cli, ConvertArgs, OutputKind};
use crate::document::{self, Opened};
use crate::failure::{ErrorKind, Failure};
use crate::files::{ReportedFile, prepare_outputs, stem, write_page_png};
use crate::output::{Format, Out, escaped, shell_word};
use crate::pages::{out_of_range, page_span};

/// Runs `foffice convert`.
///
/// # Errors
///
/// When the document does not open, the pages are out of range, the files cannot be made, or
/// an output file exists without `--force` or cannot be written.
pub(crate) fn run(
    cli: &Cli,
    args: &ConvertArgs,
    environment: &Environment,
    out: &mut Out<'_>,
) -> Result<(), Failure> {
    if args.to == OutputKind::Pdf && args.pages.is_some() {
        return Err(Failure::new(
            ErrorKind::Usage,
            "--pages chooses page images, and a PDF file holds every page: use --to png, or \
             leave out --pages",
        ));
    }
    if args.to == OutputKind::Png && args.out.is_some() {
        return Err(Failure::new(
            ErrorKind::Usage,
            "--out names one PDF file: use --outdir DIR for PNG page images",
        ));
    }
    let Opened {
        document,
        fonts,
        layered,
    } = document::open(&args.file, cli, environment, out)?;
    let stem = stem(&args.file);
    let reported = match args.to {
        OutputKind::Pdf => {
            let (dir, path) = match &args.out {
                Some(path) => {
                    let parent = path
                        .parent()
                        .filter(|p| !p.as_os_str().is_empty())
                        .unwrap_or_else(|| std::path::Path::new("."));
                    (parent.to_path_buf(), path.clone())
                }
                None => (args.outdir.clone(), args.outdir.join(format!("{stem}.pdf"))),
            };
            prepare_outputs(std::slice::from_ref(&path), &dir, args.force)?;
            let file = File::create(&path).map_err(|error| {
                Failure::new(
                    ErrorKind::OutputUnwritable,
                    format!("cannot write {}: {error}", path.display()),
                )
            })?;
            let mut writer = BufWriter::new(file);
            let pdf = match document.write_pdf_to(&fonts, &mut writer) {
                Ok(warned) => warned,
                Err(error) => {
                    drop(writer);
                    let _ = std::fs::remove_file(&path);
                    return Err(Failure::of_document(&args.file, &error, &layered));
                }
            };
            out.warnings(&pdf.warnings);
            vec![ReportedFile { path, page: None }]
        }
        OutputKind::Png => write_page_images(&document, &fonts, args, &stem, out)?,
    };
    report(&reported, document.page_count(), args, out);
    Ok(())
}

/// Renders and streams each requested page image directly to disk without buffering all PNG files
/// in memory, checking existing files up front so `--force` rules remain atomic.
fn write_page_images(
    document: &Document,
    fonts: &f_office::FontDatabase,
    args: &ConvertArgs,
    stem: &str,
    out: &mut Out<'_>,
) -> Result<Vec<ReportedFile>, Failure> {
    let count = document.page_count();
    let span = page_span(args.pages, count)?;
    let digits = count.to_string().len();
    let targets: Vec<(usize, std::path::PathBuf)> = span
        .map(|number| {
            (
                number,
                args.outdir.join(format!("{stem}-{number:0digits$}.png")),
            )
        })
        .collect();
    let paths: Vec<std::path::PathBuf> = targets.iter().map(|(_, path)| path.clone()).collect();
    prepare_outputs(&paths, &args.outdir, args.force)?;

    let dpi = args.dpi.get();
    let mut rasterizer = f_office_raster::Rasterizer::new();
    let mut reported = Vec::with_capacity(targets.len());
    for (number, path) in targets {
        let page = number
            .checked_sub(1)
            .and_then(|index| document.page(index))
            .ok_or_else(|| out_of_range(number, count))?;
        let warnings = write_page_png(
            &path,
            page,
            fonts,
            dpi,
            (&args.file, number),
            &mut rasterizer,
        )?;
        for (warning, times) in warnings.iter() {
            out.warning(warning.kind(), warning, times);
        }
        reported.push(ReportedFile {
            path,
            page: Some(number),
        });
    }
    Ok(reported)
}

/// Writes the names of the written files, with their pages, and the next command.
fn report(files: &[ReportedFile], page_count: usize, args: &ConvertArgs, out: &mut Out<'_>) {
    match out.format {
        Format::Json => {
            let written: Vec<_> = files
                .iter()
                .map(|file| match file.page {
                    Some(page) => json!({"path": file.path, "page": page}),
                    None => json!({"path": file.path, "pages": page_count}),
                })
                .collect();
            out.json(&json!({"files": written}));
        }
        Format::Quiet => {
            for file in files {
                out.data(file.path.display());
            }
        }
        Format::Agent => {
            out.data(if args.to == OutputKind::Pdf {
                "path\tpages"
            } else {
                "path\tpage"
            });
            for file in files {
                let page = file.page.unwrap_or(page_count);
                let path = file.path.to_string_lossy();
                out.data(format_args!("{}\t{page}", escaped(&path)));
            }
        }
        Format::Human => {
            for file in files {
                match file.page {
                    Some(page) => out.data(format_args!("{}  page {page}", file.path.display())),
                    None => out.data(format_args!("{}  {page_count} pages", file.path.display())),
                }
            }
        }
    }
    out.next(format_args!("foffice read {}", shell_word(&args.file)));
}
