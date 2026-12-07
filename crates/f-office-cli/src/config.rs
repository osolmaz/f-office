//! `foffice config`: each value of the configuration, with the layer that gave it and the
//! target profile's value when another layer changed it.

use serde_json::json;

use crate::configuration::{Entry, value_text};
use crate::context::Context;
use crate::failure::Failure;
use crate::output::{Format, Out, escaped};

/// Runs `foffice config`.
///
/// # Errors
///
/// When the file of `--config` or a `--set` is no configuration.
pub(crate) fn run(context: &Context, out: &mut Out<'_>) -> Result<(), Failure> {
    let entries = &context.layered()?.entries;
    match out.format {
        Format::Json => out.json(&json_of(entries)),
        Format::Quiet => {
            for entry in entries {
                out.data(&entry.key);
            }
        }
        Format::Agent => {
            out.data("key\tvalue\tlayer\tprofile");
            for entry in entries {
                let profile = entry.profile.as_ref().map_or_default(value_text);
                out.data(format_args!(
                    "{}\t{}\t{}\t{}",
                    escaped(&entry.key),
                    escaped(&value_text(&entry.value)),
                    escaped(&entry.layer.to_string()),
                    escaped(&profile)
                ));
            }
        }
        Format::Human => human(entries, out),
    }
    Ok(())
}

/// The entries as one JSON value: a list of objects with the key, the value, the layer, and
/// the profile's value or null.
fn json_of(entries: &[Entry]) -> serde_json::Value {
    let list: Vec<serde_json::Value> = (entries.iter())
        .map(|entry| {
            json!({
                "key": entry.key,
                "value": entry.value,
                "layer": entry.layer.to_string(),
                "profile": entry.profile,
            })
        })
        .collect();
    serde_json::Value::Array(list)
}

/// Writes the entries in columns of the key, the value and the layer, with the profile's
/// value after a changed value, such as `(profile: 600)`.
fn human(entries: &[Entry], out: &mut Out<'_>) {
    let values: Vec<String> = (entries.iter())
        .map(|entry| escaped(&value_text(&entry.value)).into_owned())
        .collect();
    let key_width = (entries.iter())
        .map(|entry| entry.key.chars().count())
        .max()
        .unwrap_or(0);
    let value_width = (values.iter())
        .map(|value| value.chars().count())
        .max()
        .unwrap_or(0);
    let p = out.palette();
    for (entry, value) in entries.iter().zip(&values) {
        let layer = entry.layer.to_string();
        let key_text = format!("{:key_width$}", escaped(&entry.key));
        let key = p.accent(key_text);
        let line = match &entry.profile {
            Some(own) => format!(
                "{key}  {}  {}  {}",
                p.bold(format_args!("{value:value_width$}")),
                p.dim(layer),
                p.dim(format_args!("(profile: {})", escaped(&value_text(own))))
            ),
            None => format!("{key}  {value:value_width$}  {}", p.dim(layer)),
        };
        out.data(line.trim_end());
    }
}
