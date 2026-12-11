//! The command context (**Command context**): what every call of one process shares. The
//! configuration and the fonts are made once, when a call first needs them: the command line
//! makes them for its one call at the step where that command needs them, and the MCP server
//! makes them at its start for all its calls.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::SystemTime;

use f_office::edit::EditLimits;
use f_office::{FontDatabase, HyphenationPatterns, Target};

use crate::Environment;
use crate::configuration::{self, Layered};
use crate::failure::{ErrorKind, Failure};
use crate::fonts;
use crate::http;
use crate::output::Notes;
use crate::store::{FileStore, LocalFiles};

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

/// Where the time of a call comes from.
#[derive(Clone, Copy, Debug)]
enum Clock {
    /// The clock of the system, read when a call asks for the time.
    System,
    /// The time that a tool host gives its call, which may have no clock of the system, as a
    /// page in a browser has none that Rust's standard library reads.
    At(SystemTime),
}

/// What every call of one process shares: the options, the configuration, the fonts, the limits
/// of edit lists, the file store and the clock. A host without fonts runs only the calls that
/// need no layout, and its replies leave out what only the layout gives. A host without a file
/// system (**Tool host**) gives its file store, its fonts and its hyphenation patterns, and the
/// time of its call.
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
    /// Whether the host has fonts, and so lays out every call that opens a file.
    lays_out: bool,
    /// The hyphenation patterns of a host that loads them itself, in place of those that the
    /// engine compiles in.
    hyphenation_patterns: Option<HyphenationPatterns>,
    /// The limits of edit lists.
    pub(crate) limits: EditLimits,
    /// Where the calls read and write files.
    files: Arc<dyn FileStore>,
    /// The HTTP `User-Agent` value identifying `foffice` and any detected agent harness.
    user_agent: String,
    /// Where the time of a call comes from.
    clock: Clock,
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
        let files = Arc::new(LocalFiles::new(&options.allow)?);
        Ok(Self {
            options,
            system_fonts: environment.system_fonts.clone(),
            layered: OnceLock::new(),
            fonts: OnceLock::new(),
            lays_out: true,
            hyphenation_patterns: None,
            limits: EditLimits::default(),
            files,
            user_agent: http::user_agent(environment.agent_name.as_deref()),
            clock: Clock::System,
        })
    }

    /// The context of a host without a file system: its calls read and write the files of
    /// `files`, lay out with `layout`, its fonts and its hyphenation patterns, when it has them,
    /// and else run only the calls that need no layout, and take `now` as the time of the call.
    /// The host reads no configuration file and no font folder, so the target is the default
    /// one.
    pub(crate) fn for_host(
        files: Arc<dyn FileStore>,
        layout: Option<(FontDatabase, HyphenationPatterns)>,
        now: SystemTime,
    ) -> Self {
        let (fonts, hyphenation_patterns) = match layout {
            Some((fonts, patterns)) => (OnceLock::from(fonts), Some(patterns)),
            None => (OnceLock::new(), None),
        };
        Self {
            options: GlobalOptions::default(),
            system_fonts: Vec::new(),
            layered: OnceLock::new(),
            lays_out: fonts.get().is_some(),
            fonts,
            hyphenation_patterns,
            limits: EditLimits::default(),
            files,
            user_agent: http::user_agent(None),
            clock: Clock::At(now),
        }
    }

    /// The time of the call: that of the system's clock, or that which the tool host gave.
    pub(crate) fn now(&self) -> SystemTime {
        match self.clock {
            Clock::System => SystemTime::now(),
            Clock::At(now) => now,
        }
    }

    /// The context of a host without fonts, which runs only the calls that need no layout.
    #[cfg(test)]
    pub(crate) fn without_fonts(
        options: GlobalOptions,
        environment: &Environment,
    ) -> Result<Self, Failure> {
        Ok(Self {
            lays_out: false,
            ..Self::new(options, environment)?
        })
    }

    /// The HTTP `User-Agent` header value for outbound requests.
    #[must_use]
    pub(crate) fn user_agent(&self) -> &str {
        &self.user_agent
    }

    /// Where the calls read and write files.
    pub(crate) fn files(&self) -> &dyn FileStore {
        self.files.as_ref()
    }

    /// The hyphenation patterns of a host that loads them itself, or none when the layout takes
    /// those that the engine compiles in.
    pub(crate) fn hyphenation_patterns(&self) -> Option<&HyphenationPatterns> {
        self.hyphenation_patterns.as_ref()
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

    /// The fonts of a call that needs the layout: those of `--fonts`, then those of the system
    /// unless `--no-system-fonts`, loaded on the first call with the warnings of the font files
    /// on `notes`.
    ///
    /// # Errors
    ///
    /// When the host has no fonts, a font folder cannot be read or no font file is found.
    pub(crate) fn fonts(&self, notes: &mut dyn Notes) -> Result<&FontDatabase, Failure> {
        if !self.lays_out {
            return Err(Failure::new(
                ErrorKind::NoFonts,
                "this call needs the layout of the pages, and this host has no fonts: run it \
                 where F-Office has fonts",
            ));
        }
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

    /// The fonts of a call that needs no layout: none when the host has no fonts, so that the
    /// call reads its file without the layout.
    ///
    /// # Errors
    ///
    /// When a font folder cannot be read or no font file is found.
    pub(crate) fn layout_fonts(
        &self,
        notes: &mut dyn Notes,
    ) -> Result<Option<&FontDatabase>, Failure> {
        if self.lays_out {
            self.fonts(notes).map(Some)
        } else {
            Ok(None)
        }
    }
}
