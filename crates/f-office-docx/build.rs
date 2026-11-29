//! Turns each target profile of `profiles/` and each font environment of `profiles/fonts/` into
//! JSON in the build's output folder, which the profile module reads with serde, so that the
//! library carries no TOML reader. A font environment's JSON is named `fonts-<target>.json`.

use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = Path::new("profiles");
    println!("cargo::rerun-if-changed={}", folder.display());
    let out = std::env::var_os("OUT_DIR").ok_or("cargo sets OUT_DIR")?;
    for (folder, prefix) in [(folder.to_owned(), ""), (folder.join("fonts"), "fonts-")] {
        for entry in std::fs::read_dir(folder)? {
            let path = entry?.path();
            let Some(name) = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(".toml"))
            else {
                continue;
            };
            let table: toml::Table = toml::from_str(&std::fs::read_to_string(&path)?)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            std::fs::write(
                Path::new(&out).join(format!("{prefix}{name}.json")),
                serde_json::to_string(&table)?,
            )?;
        }
    }
    Ok(())
}
