//! The `foffice` command. All its work is in the library of the crate.

use std::process::ExitCode;

fn main() -> ExitCode {
    let environment = f_office_cli::Environment::of_process();
    let code = f_office_cli::run(
        std::env::args_os(),
        &environment,
        // Not locked: `foffice mcp` writes its messages to stdout from another thread.
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    ExitCode::from(code)
}
