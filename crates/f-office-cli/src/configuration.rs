//! The configuration of a command: the target profile's defaults, then `--target`, then the file
//! of `--config`, then each `--set` in order, a later layer winning key by key, with the layer
//! (the configuration layer) that gave each value, which `foffice config` prints.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use f_office::{Configuration, ConfigurationError, Target};

use crate::context::GlobalOptions;
use crate::failure::{ErrorKind, Failure};

/// The largest file of `--config`, in bytes: a configuration file is outside input.
pub(crate) const MOST_FILE_BYTES: u64 = 64 * 1024;

/// A configuration layer: a part of the command that gives values of the configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Layer {
    /// The `[configuration]` table of the target's profile.
    Profile(Target),
    /// `--target`.
    TargetOption,
    /// The file of `--config`.
    File(PathBuf),
    /// A `--set KEY=VALUE`.
    Set,
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(target) => write!(f, "{target} profile"),
            Self::TargetOption => f.write_str("--target"),
            Self::File(path) => write!(f, "{}", path.display()),
            Self::Set => f.write_str("--set"),
        }
    }
}

/// A value of the configuration: its key, its value, its layer, and the target profile's value
/// when a later layer changed it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    /// The key, such as `printer.dots_per_inch` or `fonts.installed."Comic Sans MS"`.
    pub(crate) key: String,
    /// The value, as the configuration's JSON writes it.
    pub(crate) value: serde_json::Value,
    /// The layer that gave it.
    pub(crate) layer: Layer,
    /// The target profile's value, when the value differs from it.
    pub(crate) profile: Option<serde_json::Value>,
}

/// The configuration of a command, with each of its values and the layer that gave it.
#[derive(Clone, Debug)]
pub(crate) struct Layered {
    /// The configuration.
    pub(crate) configuration: Configuration,
    /// Each value that it sets, by its key.
    pub(crate) entries: Vec<Entry>,
}

impl Layered {
    /// Whether `--config` or a `--set` gave the value of the key `key`, such as
    /// `printer.dots_per_inch`.
    pub(crate) fn set_by_user(&self, key: &str) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.key == key && matches!(entry.layer, Layer::File(_) | Layer::Set))
    }
}

/// A layer as it reads: its configuration and the layer.
struct Parsed {
    configuration: Configuration,
    layer: Layer,
}

/// The configuration of the global options `cli`.
///
/// # Errors
///
/// A usage failure when the file of `--config` or a `--set` is no configuration, or names
/// another target than `--target`; an input failure when the file cannot be read or is larger
/// than [`MOST_FILE_BYTES`].
pub(crate) fn read(cli: &GlobalOptions) -> Result<Layered, Failure> {
    let file = cli.config.as_deref().map(file_layer).transpose()?;
    let sets = (cli.set.iter())
        .map(|set| set_layer(set))
        .collect::<Result<Vec<_>, _>>()?;
    if let (Some(option), Some(file)) = (cli.target, &file)
        && let Some(named) = file.configuration.target
        && named != option
    {
        return Err(usage(format!(
            "--target {option} and the target {named} of {} differ: give the target once",
            file.layer
        )));
    }
    let target = (sets.iter().rev())
        .chain(&file)
        .find_map(|parsed| parsed.configuration.target)
        .or(cli.target)
        .unwrap_or_default();
    let profile = Configuration::of(target);
    let option = cli.target.map(|option| Configuration {
        target: Some(option),
        ..Configuration::default()
    });
    let mut layers = vec![(&profile, Layer::Profile(target))];
    layers.extend(option.iter().map(|option| (option, Layer::TargetOption)));
    layers.extend(
        (file.iter().chain(&sets)).map(|parsed| (&parsed.configuration, parsed.layer.clone())),
    );
    let configurations: Vec<&Configuration> = layers.iter().map(|(layer, _)| *layer).collect();
    let (configuration, values) = Configuration::layered(&configurations);
    let (_, profile) = Configuration::layered(&[&profile]);
    let profile: BTreeMap<String, String> = (profile.into_iter())
        .map(|own| (own.path, own.value))
        .collect();
    let entries = (values.into_iter())
        .map(|set| Entry {
            layer: (layers.get(set.layer))
                .map_or(Layer::Profile(target), |(_, layer)| layer.clone()),
            profile: (profile.get(&set.path))
                .filter(|own| **own != set.value)
                .map(|own| json_value(own)),
            value: json_value(&set.value),
            key: set.path,
        })
        .collect();
    Ok(Layered {
        configuration,
        entries,
    })
}

/// The failure of the configuration error `error` of a document that does not open: a usage
/// failure when the user's layers gave the value that it names, and else a fault of the target's
/// profile, `None`.
pub(crate) fn failure_kind(error: &ConfigurationError, layered: &Layered) -> Option<ErrorKind> {
    match error {
        ConfigurationError::NotRead(_) => Some(ErrorKind::Usage),
        ConfigurationError::Value(key) if layered.set_by_user(key) => Some(ErrorKind::Usage),
        _ => None,
    }
}

/// The layer of the file `path`.
fn file_layer(path: &Path) -> Result<Parsed, Failure> {
    let unreadable = |error: &dyn fmt::Display| {
        Failure::new(
            ErrorKind::InputUnreadable,
            format!("{} cannot be read: {error}: check the path", path.display()),
        )
    };
    let file = std::fs::File::open(path).map_err(|error| unreadable(&error))?;
    let mut text = String::new();
    file.take(MOST_FILE_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|error| unreadable(&error))?;
    if text.len() as u64 > MOST_FILE_BYTES {
        return Err(unreadable(&format_args!(
            "it is larger than {MOST_FILE_BYTES} bytes, the most that a configuration file holds"
        )));
    }
    let wrong = |error: &dyn fmt::Display| {
        usage(format!(
            "{} is no configuration: {error}: foffice config --help lists the keys",
            path.display()
        ))
    };
    // Read as a configuration first, whose errors name the line of a key that it lacks.
    let configuration = toml::from_str::<Configuration>(&text).map_err(|error| wrong(&error))?;
    Ok(Parsed {
        configuration,
        layer: Layer::File(path.to_path_buf()),
    })
}

/// The layer of `--set KEY=VALUE`: VALUE read as a TOML value, else as a text.
fn set_layer(set: &str) -> Result<Parsed, Failure> {
    let wrong = |why: &dyn fmt::Display| {
        usage(format!(
            "--set {set}: {why}: write KEY=VALUE with a key that foffice config --help lists"
        ))
    };
    let Some((key, value)) = split_set(set) else {
        return Err(wrong(&"it has no ="));
    };
    let table = toml::from_str::<toml::Table>(&format!("{key} = {value}"))
        .or_else(|_| toml::from_str::<toml::Table>(&format!("{key} = {}", quoted(value))))
        .map_err(|error| wrong(&error))?;
    let configuration = configuration_of(table).map_err(|error| wrong(&error))?;
    if Configuration::layered(&[&configuration]).1.len() != 1 {
        return Err(wrong(&"it sets more than one key"));
    }
    Ok(Parsed {
        configuration,
        layer: Layer::Set,
    })
}

/// `set` split at its first `=` outside double quotes, into a key and a value.
fn split_set(set: &str) -> Option<(&str, &str)> {
    let mut quoted = false;
    let at = set.char_indices().find_map(|(at, ch)| {
        match ch {
            '"' => quoted = !quoted,
            '=' if !quoted => return Some(at),
            _ => {}
        }
        None
    })?;
    Some((set[..at].trim(), set[at + 1..].trim()))
}

/// `text` as a TOML basic string.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ch if ch.is_control() => {
                let _ = write!(out, "\\u{:04X}", u32::from(ch));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// The table `table` read as a configuration, which refuses a key that it does not know.
fn configuration_of(table: toml::Table) -> Result<Configuration, toml::de::Error> {
    toml::Value::Table(table).try_into()
}

/// The value of the JSON text `text`, which the configuration wrote, else the text itself.
fn json_value(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|_| serde_json::Value::String(text.to_owned()))
}

/// `value` as `foffice config` shows it: a text without quotes, a number or a truth value.
pub(crate) fn value_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A usage failure with the text `message`.
fn usage(message: String) -> Failure {
    Failure::new(ErrorKind::Usage, message)
}

#[cfg(test)]
mod tests;
