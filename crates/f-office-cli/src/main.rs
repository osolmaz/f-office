//! The `foffice` command. All its work is in the library of the crate.

use std::process::ExitCode;

fn main() -> ExitCode {
    let environment = f_office_cli::Environment::of_process();
    // Pass ANSI through unchanged (f-office-cli decides color policy itself), while letting
    // anstream enable Windows virtual-terminal console processing when writing to a console.
    // Not locked: `foffice mcp` writes its messages to stdout from another thread.
    let mut stdout = anstream::AutoStream::new(std::io::stdout(), anstream::ColorChoice::Always);
    let mut stderr = anstream::AutoStream::new(std::io::stderr(), anstream::ColorChoice::Always);
    let code = f_office_cli::run(std::env::args_os(), &environment, &mut stdout, &mut stderr);
    ExitCode::from(code)
}
