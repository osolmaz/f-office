//! The start of a detached `foffice` child that lives on after this process: the background
//! update check, and the server that `foffice open` starts.
//!
//! On Windows, `Command::spawn` of stable Rust gives the child every handle of this process that
//! can be inherited, until `CommandExt::inherit_handles` is stable (rust-lang/rust#146407). When
//! the caller reads this process's output through a pipe, as an agent or `Command::output()`
//! does, the child then holds the pipe open, and the caller waits until the child ends. So a
//! detached child starts on Windows only when the output goes to a terminal.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};

/// Whether a child that this process starts takes the handles of this process.
const CHILD_TAKES_HANDLES: bool = cfg!(windows);

/// Why a detached child was not started.
#[derive(Debug)]
pub(crate) enum DetachError {
    /// The child would hold the caller's output pipe open: Windows, with the output of this
    /// process in a pipe.
    HoldsCallerPipe,
    /// The system did not start the child.
    Spawn(std::io::Error),
}

/// Whether a detached child that this process starts now would hold the caller's output pipe
/// open.
#[must_use]
pub(crate) fn would_hold_caller_pipe() -> bool {
    use std::io::IsTerminal as _;
    holds_caller_pipe(
        CHILD_TAKES_HANDLES,
        std::io::stdout().is_terminal(),
        std::io::stderr().is_terminal(),
    )
}

/// Whether a child holds the caller's output pipe open: when it takes this process's handles and
/// the standard output or the standard error is not a terminal.
const fn holds_caller_pipe(
    child_takes_handles: bool,
    stdout_is_terminal: bool,
    stderr_is_terminal: bool,
) -> bool {
    child_takes_handles && !(stdout_is_terminal && stderr_is_terminal)
}

/// Starts the program `exe` with `args` as a detached child: in a process group of its own, with
/// no window on Windows, and with its standard input and output closed. It does not wait for the
/// child.
///
/// # Errors
///
/// [`DetachError::HoldsCallerPipe`] when [`would_hold_caller_pipe`], and
/// [`DetachError::Spawn`] when the system does not start the child.
pub(crate) fn spawn_detached<I, S>(exe: &Path, args: I) -> Result<(), DetachError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    if would_hold_caller_pipe() {
        return Err(DetachError::HoldsCallerPipe);
    }
    let mut command = Command::new(exe);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach(&mut command);
    command.spawn().map(drop).map_err(DetachError::Spawn)
}

#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt as _;
    command.process_group(0);
}

#[cfg(windows)]
fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt as _;
    /// The process creation flag of a console program without a console window.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    /// The process creation flag of a new process group, which a Ctrl+C of the caller's
    /// console does not reach.
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    command.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
}

#[cfg(not(any(unix, windows)))]
const fn detach(_command: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::holds_caller_pipe;

    #[test]
    fn holds_the_caller_pipe_only_when_the_child_takes_handles_and_an_output_is_a_pipe() {
        assert!(holds_caller_pipe(true, false, true));
        assert!(holds_caller_pipe(true, true, false));
        assert!(holds_caller_pipe(true, false, false));
        assert!(!holds_caller_pipe(true, true, true));
        assert!(!holds_caller_pipe(false, false, false));
    }
}
