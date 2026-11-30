//! Writes the ICU4X word-break data blob that F-Office Docs loads lazily when a document needs it:
//!
//! ```text
//! f-office-docs-data OUT
//! ```
//!
//! `OUT` gets an ICU4X data blob with the word dictionaries of ICU4X's compiled data, for the
//! scripts that do not separate their words: Chinese and Japanese, Burmese, Khmer, Lao and
//! Thai. They are about 3 MB, most of what word boundaries need, so the WebAssembly module leaves
//! them out and F-Office Docs fetches the blob only for a document whose text needs them.

mod dictionaries;

use std::process::ExitCode;

const USAGE: &str = "usage: f-office-docs-data OUT";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(out), None) = (args.next(), args.next()) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let mut blob = Vec::new();
    let written = dictionaries::write(&mut blob)
        .map_err(|error| error.to_string())
        .and_then(|()| std::fs::write(&out, &blob).map_err(|error| error.to_string()));
    match written {
        Ok(()) => {
            println!("{} bytes in {out}", blob.len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
