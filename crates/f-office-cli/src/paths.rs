//! The folders of `foffice` on the user's machine: the home folder, the cache folder (the
//! updater's state and the server's undo snapshots), the runtime folder (the files of a running
//! server) and the state folder (the browser sessions of a server). Each folder has one rule, which
//! reads the environment variables through [`Folders`], so that a test gives the variables and the
//! platform of its case.

use std::ffi::OsString;
use std::path::PathBuf;

/// The environment variable that names the cache folder of `foffice`.
pub(crate) const CACHE_DIR_ENV: &str = "FOFFICE_CACHE_DIR";

/// The environment variable that names the runtime folder of `foffice`.
pub(crate) const RUNTIME_DIR_ENV: &str = "FOFFICE_RUNTIME_DIR";

/// The environment variable that names the state folder of `foffice`.
pub(crate) const STATE_DIR_ENV: &str = "FOFFICE_STATE_DIR";

/// The name of the cache and runtime folders inside the folders of the platform.
const CACHE_FOLDER: &str = "foffice";

/// The name of the state folder inside the folders of the platform.
const STATE_FOLDER: &str = "f-office";

/// The platforms whose folder rules differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Platform {
    /// Windows: the folders are in `LOCALAPPDATA`.
    Windows,
    /// macOS: the XDG folders, and the state in `Library/Application Support`.
    MacOs,
    /// Linux and the other systems: the XDG folders.
    Unix,
}

impl Platform {
    /// The platform that this build runs on.
    pub(crate) const CURRENT: Self = if cfg!(windows) {
        Self::Windows
    } else if cfg!(target_os = "macos") {
        Self::MacOs
    } else {
        Self::Unix
    };
}

/// The environment variables of a process and its platform, from which the folders follow.
pub(crate) struct Folders<'a> {
    platform: Platform,
    variable: &'a dyn Fn(&str) -> Option<OsString>,
}

/// The value of the environment variable `name` of this process.
fn process_variable(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

impl Folders<'static> {
    /// The folders of this process, from its environment variables.
    pub(crate) fn of_process() -> Self {
        Self::new(Platform::CURRENT, &process_variable)
    }
}

impl<'a> Folders<'a> {
    /// The folders that follow from the environment variables that `variable` gives, on
    /// `platform`.
    pub(crate) fn new(platform: Platform, variable: &'a dyn Fn(&str) -> Option<OsString>) -> Self {
        Self { platform, variable }
    }

    /// The path in the environment variable `name`, when it is set and not empty.
    pub(crate) fn variable(&self, name: &str) -> Option<PathBuf> {
        (self.variable)(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    }

    /// The home folder: `HOME`, else `USERPROFILE`. An empty `HOME` counts as not set.
    pub(crate) fn home(&self) -> Option<PathBuf> {
        self.variable("HOME")
            .or_else(|| self.variable("USERPROFILE"))
    }

    /// The cache folder: `FOFFICE_CACHE_DIR`, else `foffice` in `LOCALAPPDATA` (Windows) or in
    /// `XDG_CACHE_HOME` (the other platforms), else `.cache/foffice` in the home folder.
    pub(crate) fn cache(&self) -> Option<PathBuf> {
        if let Some(folder) = self.variable(CACHE_DIR_ENV) {
            return Some(folder);
        }
        let platform_folder = match self.platform {
            Platform::Windows => self.variable("LOCALAPPDATA"),
            Platform::MacOs | Platform::Unix => self.variable("XDG_CACHE_HOME"),
        };
        if let Some(folder) = platform_folder {
            return Some(folder.join(CACHE_FOLDER));
        }
        self.home()
            .map(|home| home.join(".cache").join(CACHE_FOLDER))
    }

    /// The runtime folder: `FOFFICE_RUNTIME_DIR`, else `foffice` in `XDG_RUNTIME_DIR` (not on
    /// Windows), else the cache folder.
    pub(crate) fn runtime(&self) -> Option<PathBuf> {
        if let Some(folder) = self.variable(RUNTIME_DIR_ENV) {
            return Some(folder);
        }
        if self.platform != Platform::Windows
            && let Some(folder) = self.variable("XDG_RUNTIME_DIR")
        {
            return Some(folder.join(CACHE_FOLDER));
        }
        self.cache()
    }

    /// The state folder: `FOFFICE_STATE_DIR`, else `f-office` in `LOCALAPPDATA` (Windows) or in
    /// `XDG_STATE_HOME` (the other platforms), else `Library/Application Support/f-office`
    /// (macOS) or `.local/state/f-office` (the other platforms) in the home folder.
    pub(crate) fn state(&self) -> Option<PathBuf> {
        if let Some(folder) = self.variable(STATE_DIR_ENV) {
            return Some(folder);
        }
        let platform_folder = match self.platform {
            Platform::Windows => self.variable("LOCALAPPDATA"),
            Platform::MacOs | Platform::Unix => self.variable("XDG_STATE_HOME"),
        };
        if let Some(folder) = platform_folder {
            return Some(folder.join(STATE_FOLDER));
        }
        let home = self.home()?;
        Some(match self.platform {
            Platform::MacOs => home
                .join("Library")
                .join("Application Support")
                .join(STATE_FOLDER),
            Platform::Windows | Platform::Unix => {
                home.join(".local").join("state").join(STATE_FOLDER)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::{Folders, Platform};

    /// The folder rules of [`Folders`].
    #[derive(Clone, Copy, Debug)]
    enum Rule {
        Home,
        Cache,
        Runtime,
        State,
    }

    /// The folder of `rule` on `platform` with the environment variables `variables`.
    fn folder(rule: Rule, platform: Platform, variables: &[(&str, &str)]) -> Option<PathBuf> {
        let map: HashMap<&str, OsString> = variables
            .iter()
            .map(|(name, value)| (*name, OsString::from(value)))
            .collect();
        let lookup = move |name: &str| map.get(name).cloned();
        let folders = Folders::new(platform, &lookup);
        match rule {
            Rule::Home => folders.home(),
            Rule::Cache => folders.cache(),
            Rule::Runtime => folders.runtime(),
            Rule::State => folders.state(),
        }
    }

    const ALL: [Platform; 3] = [Platform::Windows, Platform::MacOs, Platform::Unix];
    const WINDOWS: [Platform; 1] = [Platform::Windows];
    const MAC_OS: [Platform; 1] = [Platform::MacOs];
    const UNIX: [Platform; 1] = [Platform::Unix];
    const NOT_WINDOWS: [Platform; 2] = [Platform::MacOs, Platform::Unix];
    const NOT_MAC_OS: [Platform; 2] = [Platform::Windows, Platform::Unix];

    /// Each case: the rule, its platforms, the variables and the folder that they give.
    type Case = (
        Rule,
        &'static [Platform],
        &'static [(&'static str, &'static str)],
        Option<&'static str>,
    );

    const CASES: &[Case] = &[
        (
            Rule::Home,
            &ALL,
            &[("HOME", "/h"), ("USERPROFILE", "/u")],
            Some("/h"),
        ),
        (
            Rule::Home,
            &ALL,
            &[("HOME", ""), ("USERPROFILE", "/u")],
            Some("/u"),
        ),
        (Rule::Home, &ALL, &[("HOME", "")], None),
        (
            Rule::Cache,
            &ALL,
            &[
                ("FOFFICE_CACHE_DIR", "/c"),
                ("LOCALAPPDATA", "/l"),
                ("XDG_CACHE_HOME", "/x"),
                ("HOME", "/h"),
            ],
            Some("/c"),
        ),
        (
            Rule::Cache,
            &WINDOWS,
            &[
                ("LOCALAPPDATA", "/l"),
                ("XDG_CACHE_HOME", "/x"),
                ("HOME", "/h"),
            ],
            Some("/l/foffice"),
        ),
        (
            Rule::Cache,
            &NOT_WINDOWS,
            &[
                ("LOCALAPPDATA", "/l"),
                ("XDG_CACHE_HOME", "/x"),
                ("HOME", "/h"),
            ],
            Some("/x/foffice"),
        ),
        (
            Rule::Cache,
            &NOT_WINDOWS,
            &[("LOCALAPPDATA", "/l"), ("HOME", "/h")],
            Some("/h/.cache/foffice"),
        ),
        (
            Rule::Cache,
            &WINDOWS,
            &[("XDG_CACHE_HOME", "/x"), ("HOME", "/h")],
            Some("/h/.cache/foffice"),
        ),
        (
            Rule::Cache,
            &ALL,
            &[("HOME", ""), ("USERPROFILE", "/u")],
            Some("/u/.cache/foffice"),
        ),
        (Rule::Cache, &ALL, &[], None),
        (
            Rule::Runtime,
            &ALL,
            &[
                ("FOFFICE_RUNTIME_DIR", "/r"),
                ("XDG_RUNTIME_DIR", "/x"),
                ("FOFFICE_CACHE_DIR", "/c"),
            ],
            Some("/r"),
        ),
        (
            Rule::Runtime,
            &NOT_WINDOWS,
            &[("XDG_RUNTIME_DIR", "/x"), ("FOFFICE_CACHE_DIR", "/c")],
            Some("/x/foffice"),
        ),
        (
            Rule::Runtime,
            &WINDOWS,
            &[("XDG_RUNTIME_DIR", "/x"), ("FOFFICE_CACHE_DIR", "/c")],
            Some("/c"),
        ),
        (
            Rule::Runtime,
            &ALL,
            &[("FOFFICE_CACHE_DIR", "/c")],
            Some("/c"),
        ),
        (Rule::Runtime, &ALL, &[], None),
        (
            Rule::State,
            &ALL,
            &[
                ("FOFFICE_STATE_DIR", "/s"),
                ("LOCALAPPDATA", "/l"),
                ("XDG_STATE_HOME", "/x"),
                ("HOME", "/h"),
            ],
            Some("/s"),
        ),
        (
            Rule::State,
            &WINDOWS,
            &[
                ("LOCALAPPDATA", "/l"),
                ("XDG_STATE_HOME", "/x"),
                ("HOME", "/h"),
            ],
            Some("/l/f-office"),
        ),
        (
            Rule::State,
            &NOT_WINDOWS,
            &[
                ("LOCALAPPDATA", "/l"),
                ("XDG_STATE_HOME", "/x"),
                ("HOME", "/h"),
            ],
            Some("/x/f-office"),
        ),
        (
            Rule::State,
            &MAC_OS,
            &[("HOME", "/h")],
            Some("/h/Library/Application Support/f-office"),
        ),
        (
            Rule::State,
            &NOT_MAC_OS,
            &[("HOME", "/h")],
            Some("/h/.local/state/f-office"),
        ),
        (
            Rule::State,
            &UNIX,
            &[("LOCALAPPDATA", "/l"), ("USERPROFILE", "/u")],
            Some("/u/.local/state/f-office"),
        ),
        (Rule::State, &ALL, &[], None),
    ];

    #[test]
    fn finds_each_folder_by_its_variable_the_platform_or_the_home_folder() {
        for &(rule, platforms, variables, expected) in CASES {
            for &platform in platforms {
                assert_eq!(
                    folder(rule, platform, variables),
                    expected.map(PathBuf::from),
                    "{rule:?} on {platform:?} with {variables:?}"
                );
            }
        }
    }
}
