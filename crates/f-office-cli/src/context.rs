//! The command context (**Command context**): what every call of one process shares. The
//! configuration and the fonts are made once, when a call first needs them: the command line
//! makes them for its one call at the step where that command needs them, and the MCP server
//! makes them at its start for all its calls.

use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use f_office::edit::EditLimits;
use f_office::{FontDatabase, Target};

use crate::Environment;
use crate::configuration::{self, Layered};
use crate::failure::{ErrorKind, Failure};
use crate::fonts;
use crate::http;
use crate::output::Notes;

/// The global options of `foffice`: the target, the layers of the configuration and the font
/// folders.
#[derive(Clone, Debug, Default)]
pub(crate) struct GlobalOptions {
    /// `--target`.
    pub(crate) target: Option<Target>,
    /// `--config`.
    pub(crate) config: Option<PathBuf>,
    /// Each `--set`, in order.
    pub(crate) set: Vec<String>,
    /// Each `--fonts` folder, in order.
    pub(crate) fonts: Vec<PathBuf>,
    /// `--no-system-fonts`.
    pub(crate) no_system_fonts: bool,
    /// Each `--allow` folder: when there is one, every path that a call reads or writes lies in
    /// one of them.
    pub(crate) allow: Vec<PathBuf>,
}

/// What every call of one process shares: the options, the configuration, the fonts and the
/// limits of edit lists.
#[derive(Debug)]
pub(crate) struct Context {
    /// The global options.
    pub(crate) options: GlobalOptions,
    /// The font folders of the system, which `--no-system-fonts` leaves out.
    system_fonts: Vec<PathBuf>,
    /// The configuration, once read.
    layered: OnceLock<Layered>,
    /// The fonts, once loaded.
    fonts: OnceLock<FontDatabase>,
    /// The limits of edit lists.
    pub(crate) limits: EditLimits,
    /// The `--allow` folders, each resolved through its links.
    allowed: Vec<PathBuf>,
    /// The HTTP `User-Agent` value identifying `foffice` and any detected agent harness.
    user_agent: String,
}

// The MCP server shares one context between the threads of its calls.
const _: fn() = || {
    fn shared<T: Send + Sync>() {}
    shared::<Context>();
};

impl Context {
    /// The context of the options `options` in `environment`, with nothing read yet but the
    /// `--allow` folders.
    ///
    /// # Errors
    ///
    /// A usage failure when an `--allow` folder does not exist or is not a folder.
    pub(crate) fn new(options: GlobalOptions, environment: &Environment) -> Result<Self, Failure> {
        let allowed = (options.allow.iter())
            .map(|folder| {
                std::fs::canonicalize(folder)
                    .ok()
                    .filter(|resolved| resolved.is_dir())
                    .ok_or_else(|| {
                        Failure::new(
                            ErrorKind::Usage,
                            format!(
                                "--allow {}: not a folder that exists: name a folder that the \
                                 calls may read and write in",
                                folder.display()
                            ),
                        )
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            options,
            system_fonts: environment.system_fonts.clone(),
            layered: OnceLock::new(),
            fonts: OnceLock::new(),
            limits: EditLimits::default(),
            allowed,
            user_agent: http::user_agent(environment.agent_name.as_deref()),
        })
    }

    /// The HTTP `User-Agent` header value for outbound requests.
    #[must_use]
    pub(crate) fn user_agent(&self) -> &str {
        &self.user_agent
    }

    /// Checks that the call may read or write `path`: that it lies in an `--allow` folder, when
    /// there is one. A path that exists counts where its links lead; a path that does not exist
    /// yet counts through its nearest folder that exists, and the rest of it may hold no `..`.
    ///
    /// # Errors
    ///
    /// A failure of [`ErrorKind::PathNotAllowed`] when the path lies outside every `--allow`
    /// folder.
    pub(crate) fn check_allowed(&self, path: &Path) -> Result<(), Failure> {
        if self.allowed.is_empty() {
            return Ok(());
        }
        let inside = resolved(path)
            .is_some_and(|path| self.allowed.iter().any(|folder| path.starts_with(folder)));
        if inside {
            return Ok(());
        }
        let folders: Vec<String> = (self.allowed.iter())
            .map(|folder| folder.display().to_string())
            .collect();
        Err(Failure::new(
            ErrorKind::PathNotAllowed,
            format!(
                "{} lies outside the folders that the calls may use: {}: name a path in one of \
                 them",
                path.display(),
                folders.join(", ")
            ),
        ))
    }

    /// The configuration, read on the first call.
    ///
    /// # Errors
    ///
    /// When the file of `--config` or a `--set` is no configuration, or the file cannot be read.
    pub(crate) fn layered(&self) -> Result<&Layered, Failure> {
        if let Some(layered) = self.layered.get() {
            return Ok(layered);
        }
        let layered = configuration::read(&self.options)?;
        Ok(self.layered.get_or_init(|| layered))
    }

    /// The fonts: those of `--fonts`, then those of the system unless `--no-system-fonts`,
    /// loaded on the first call with the warnings of the font files on `notes`.
    ///
    /// # Errors
    ///
    /// When a font folder cannot be read or no font file is found.
    pub(crate) fn fonts(&self, notes: &mut dyn Notes) -> Result<&FontDatabase, Failure> {
        if let Some(fonts) = self.fonts.get() {
            return Ok(fonts);
        }
        let system: &[PathBuf] = if self.options.no_system_fonts {
            &[]
        } else {
            &self.system_fonts
        };
        let fonts = fonts::load(&self.options.fonts, system, notes)?;
        Ok(self.fonts.get_or_init(|| fonts))
    }
}

/// `path` made absolute against the working folder and resolved through its links: its longest
/// start that exists, resolved, with the rest of the path, whose parts must all be names (no `..`
/// and no `.`); none when no start of it exists or the rest holds another part.
fn resolved(path: &Path) -> Option<PathBuf> {
    let absolute = std::path::absolute(path).ok()?;
    let parts: Vec<Component<'_>> = absolute.components().collect();
    for split in (0..=parts.len()).rev() {
        let (start, rest) = (parts.get(..split)?, parts.get(split..)?);
        let Ok(resolved) = std::fs::canonicalize(start.iter().collect::<PathBuf>()) else {
            continue;
        };
        if !rest.iter().all(|part| matches!(part, Component::Normal(_))) {
            return None;
        }
        return Some(rest.iter().fold(resolved, |path, part| path.join(part)));
    }
    None
}
