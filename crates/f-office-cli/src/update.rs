//! `foffice update`: checks GitHub Releases for a newer prebuilt `foffice` binary, verifies the
//! SHA-256 digest against `SHA256SUMS.txt`, unpacks the binary, and atomically replaces the
//! running executable.

use std::io::{Cursor, Read as _};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use serde::Serialize;

use crate::args::UpdateArgs;
use crate::context::Context;
use crate::failure::{ErrorKind, Failure};
use crate::http;
use crate::output::{Format, Out, escaped};
use crate::skill;

/// GitHub repository hosting official `foffice` release archives.
const REPO: &str = "osolmaz/f-office";

/// Reply of `foffice update`.
#[derive(Debug, Serialize)]
pub(crate) struct UpdateReply {
    pub(crate) current_version: String,
    pub(crate) target_version: String,
    pub(crate) target_triple: String,
    pub(crate) updated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) refreshed_skills: Vec<PathBuf>,
}

/// Parsed entry from `SHA256SUMS.txt` matching this platform.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ReleaseAsset {
    /// Expected lowercase 64-char hex SHA-256 digest.
    pub(crate) sha256: String,
    /// Archive filename (e.g. `foffice-v0.4.0-aarch64-unknown-linux-gnu.tar.gz`).
    pub(crate) filename: String,
    /// Parsed version string without leading `v` (e.g. `0.4.0`).
    pub(crate) version: String,
}

/// Runs `foffice update`.
///
/// # Errors
///
/// When this platform has no prebuilt release target, the download or SHA-256 check fails, or the
/// executable cannot be replaced.
pub(crate) fn run(args: &UpdateArgs, context: &Context, out: &mut Out<'_>) -> Result<(), Failure> {
    let target = current_target()?;
    let base_url = release_base_url(args.tag.as_deref());
    let exe_path = std::env::current_exe().map_err(|error| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("cannot locate current foffice executable: {error}"),
        )
    })?;
    let reply = execute_update(
        &base_url,
        target,
        env!("CARGO_PKG_VERSION"),
        args,
        &exe_path,
        context.user_agent(),
    )?;
    write_reply(&reply, out);
    Ok(())
}

/// Core update routine, parameterized over `base_url`, `target`, `current_version`, and `dest` so
/// unit tests can exercise it against a local HTTP server and temp binary path.
pub(crate) fn execute_update(
    base_url: &str,
    target: &str,
    current_version: &str,
    args: &UpdateArgs,
    dest: &Path,
    user_agent: &str,
) -> Result<UpdateReply, Failure> {
    let agent = http::agent();
    let sums = fetch_text(&agent, &format!("{base_url}/SHA256SUMS.txt"), user_agent)?;
    let asset = find_asset(&sums, target)?;
    let needs_install = args.tag.is_some() || is_newer(&asset.version, current_version);

    if args.check || !needs_install {
        return Ok(UpdateReply {
            current_version: current_version.to_owned(),
            target_version: asset.version,
            target_triple: target.to_owned(),
            updated: false,
            path: None,
            refreshed_skills: Vec::new(),
        });
    }

    let archive = fetch_bytes(
        &agent,
        &format!("{base_url}/{}", asset.filename),
        user_agent,
    )?;
    verify_sha256(&asset.filename, &archive, &asset.sha256)?;
    let binary = extract_binary(&asset.filename, &archive)?;
    replace_executable(dest, &binary)?;

    let refreshed_skills = if args.refresh_skill {
        skill::refresh_installed()?
    } else {
        Vec::new()
    };

    Ok(UpdateReply {
        current_version: current_version.to_owned(),
        target_version: asset.version,
        target_triple: target.to_owned(),
        updated: true,
        path: Some(dest.to_path_buf()),
        refreshed_skills,
    })
}

/// Returns the supported release target triple for the current compile target.
pub(crate) fn current_target() -> Result<&'static str, Failure> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Ok("aarch64-apple-darwin"),
        ("macos", "x86_64") => Ok("x86_64-apple-darwin"),
        ("linux", "aarch64") => Ok("aarch64-unknown-linux-gnu"),
        ("linux", "x86_64") => Ok("x86_64-unknown-linux-gnu"),
        ("windows", "x86_64") => Ok("x86_64-pc-windows-msvc"),
        (os, arch) => Err(Failure::new(
            ErrorKind::Target,
            format!(
                "no prebuilt release binary for {arch}-{os}: install via cargo install f-office-cli"
            ),
        )),
    }
}

/// Base GitHub Releases download URL for `latest` or an explicit `version` tag.
fn release_base_url(version: Option<&str>) -> String {
    match version {
        Some(raw) => {
            let tag = if raw.starts_with('v') {
                raw.to_owned()
            } else {
                format!("v{raw}")
            };
            format!("https://github.com/{REPO}/releases/download/{tag}")
        }
        None => format!("https://github.com/{REPO}/releases/latest/download"),
    }
}

/// Parses `SHA256SUMS.txt` and finds the release archive matching `target`.
pub(crate) fn find_asset(sums: &str, target: &str) -> Result<ReleaseAsset, Failure> {
    let ext = if target.contains("windows") {
        ".zip"
    } else {
        ".tar.gz"
    };
    let suffix = format!("-{target}{ext}");
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let (Some(sha), Some(raw_name)) = (parts.next(), parts.next()) else {
            continue;
        };
        let filename = raw_name.trim_start_matches('*');
        if let Some(stem) = filename
            .strip_prefix("foffice-v")
            .and_then(|rest| rest.strip_suffix(&suffix))
        {
            return Ok(ReleaseAsset {
                sha256: sha.to_ascii_lowercase(),
                filename: filename.to_owned(),
                version: stem.to_owned(),
            });
        }
    }
    Err(Failure::new(
        ErrorKind::Network,
        format!("no release archive for {target} found in SHA256SUMS.txt"),
    ))
}

/// Simple numeric semver comparison (`candidate > current`).
#[must_use]
pub(crate) fn is_newer(candidate: &str, current: &str) -> bool {
    parse_semver(candidate) > parse_semver(current)
}

fn parse_semver(version: &str) -> (u64, u64, u64) {
    let core = version
        .trim_start_matches('v')
        .split(['-', '+'])
        .next()
        .unwrap_or("");
    let mut parts = core.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

/// Verifies `bytes` against `expected_sha`.
pub(crate) fn verify_sha256(name: &str, bytes: &[u8], expected_sha: &str) -> Result<(), Failure> {
    let actual = http::sha256_hex(bytes);
    if actual == expected_sha.to_ascii_lowercase() {
        Ok(())
    } else {
        Err(Failure::new(
            ErrorKind::Network,
            format!("SHA-256 mismatch for {name}: expected {expected_sha}, got {actual}"),
        ))
    }
}

/// Extracts `foffice` / `foffice.exe` bytes from a `.tar.gz` or `.zip` release archive.
pub(crate) fn extract_binary(filename: &str, archive: &[u8]) -> Result<Vec<u8>, Failure> {
    if Path::new(filename)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    {
        extract_from_zip(archive)
    } else if filename.to_ascii_lowercase().ends_with(".tar.gz") {
        extract_from_tar_gz(archive)
    } else {
        Err(Failure::new(
            ErrorKind::Network,
            format!("unsupported release archive format: {filename}"),
        ))
    }
}

/// Extracts `foffice.exe` from a Windows release ZIP archive.
fn extract_from_zip(archive: &[u8]) -> Result<Vec<u8>, Failure> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive)).map_err(|error| {
        Failure::new(ErrorKind::Network, format!("invalid zip archive: {error}"))
    })?;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|error| {
            Failure::new(ErrorKind::Network, format!("reading zip entry: {error}"))
        })?;
        let raw_name = entry.name().map_err(|error| {
            Failure::new(
                ErrorKind::Network,
                format!("reading zip entry name: {error}"),
            )
        })?;
        let name = raw_name.trim_start_matches("./");
        if name == "foffice.exe" || name.ends_with("/foffice.exe") {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(|error| {
                Failure::new(
                    ErrorKind::Network,
                    format!("extracting foffice.exe: {error}"),
                )
            })?;
            return Ok(bytes);
        }
    }
    Err(Failure::new(
        ErrorKind::Network,
        "release zip archive does not contain foffice.exe",
    ))
}

/// Extracts `foffice` from a POSIX ustar `.tar.gz` archive without extra crate dependencies.
fn extract_from_tar_gz(archive: &[u8]) -> Result<Vec<u8>, Failure> {
    let mut decoder = GzDecoder::new(Cursor::new(archive));
    let mut tar = Vec::new();
    decoder.read_to_end(&mut tar).map_err(|error| {
        Failure::new(
            ErrorKind::Network,
            format!("decompressing tar.gz archive: {error}"),
        )
    })?;
    let mut offset = 0usize;
    while let Some(header) = tar.get(offset..offset + 512) {
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let name = tar_header_name(header);
        let size = tar_header_size(header)?;
        let data_start = offset + 512;
        let data_end = data_start
            .checked_add(size)
            .ok_or_else(|| Failure::new(ErrorKind::Network, "tar entry size overflow"))?;
        let payload = tar
            .get(data_start..data_end)
            .ok_or_else(|| Failure::new(ErrorKind::Network, "truncated tar archive"))?;
        let clean = name.trim_start_matches("./");
        if clean == "foffice" || clean.ends_with("/foffice") {
            return Ok(payload.to_vec());
        }
        let padded = size.div_ceil(512) * 512;
        offset = data_start.saturating_add(padded);
    }
    Err(Failure::new(
        ErrorKind::Network,
        "release tar.gz archive does not contain foffice",
    ))
}

fn tar_header_name(header: &[u8]) -> String {
    let raw = header.get(..100).unwrap_or_default();
    let end = raw.iter().position(|b| *b == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(raw.get(..end).unwrap_or_default()).into_owned()
}

fn tar_header_size(header: &[u8]) -> Result<usize, Failure> {
    let raw = header.get(124..136).unwrap_or_default();
    let end = raw.iter().position(|b| *b == 0).unwrap_or(raw.len());
    let text = std::str::from_utf8(raw.get(..end).unwrap_or_default())
        .unwrap_or("")
        .trim();
    if text.is_empty() {
        return Ok(0);
    }
    usize::from_str_radix(text, 8).map_err(|error| {
        Failure::new(
            ErrorKind::Network,
            format!("invalid tar entry size `{text}`: {error}"),
        )
    })
}

/// Atomically replaces `dest` with `binary`.
fn replace_executable(dest: &Path, binary: &[u8]) -> Result<(), Failure> {
    let parent = dest.parent().ok_or_else(|| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: executable has no parent folder", dest.display()),
        )
    })?;
    let temp = parent.join(format!(".foffice-update-{}.tmp", std::process::id()));
    std::fs::write(&temp, binary).map_err(|error| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: cannot write updated binary: {error}", temp.display()),
        )
    })?;
    set_executable_mode(&temp)?;
    rename_in_place(&temp, dest)
}

#[cfg(unix)]
fn set_executable_mode(path: &Path) -> Result<(), Failure> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|error| {
        let _ = std::fs::remove_file(path);
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: cannot mark executable: {error}", path.display()),
        )
    })
}

#[cfg(not(unix))]
fn set_executable_mode(_path: &Path) -> Result<(), Failure> {
    Ok(())
}

fn rename_in_place(temp: &Path, dest: &Path) -> Result<(), Failure> {
    #[cfg(windows)]
    {
        let backup = dest.with_extension("exe.old");
        let _ = std::fs::remove_file(&backup);
        if dest.exists() {
            std::fs::rename(dest, &backup).map_err(|error| {
                let _ = std::fs::remove_file(temp);
                Failure::new(
                    ErrorKind::OutputUnwritable,
                    format!("{}: cannot move existing binary: {error}", dest.display()),
                )
            })?;
        }
    }
    std::fs::rename(temp, dest).map_err(|error| {
        let _ = std::fs::remove_file(temp);
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!("{}: cannot replace binary: {error}", dest.display()),
        )
    })
}

fn fetch_text(agent: &ureq::Agent, url: &str, user_agent: &str) -> Result<String, Failure> {
    let bytes = fetch_bytes(agent, url, user_agent)?;
    String::from_utf8(bytes).map_err(|error| {
        Failure::new(
            ErrorKind::Network,
            format!("{url}: reply is not UTF-8: {error}"),
        )
    })
}

fn fetch_bytes(agent: &ureq::Agent, url: &str, user_agent: &str) -> Result<Vec<u8>, Failure> {
    let mut response = agent
        .get(url)
        .header("User-Agent", user_agent)
        .call()
        .map_err(|error| http::network_error(&format!("GET {url}"), &error))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(Failure::new(
            ErrorKind::Network,
            format!("GET {url} returned HTTP {status}"),
        ));
    }
    response
        .body_mut()
        .with_config()
        .limit(100 * 1024 * 1024)
        .read_to_vec()
        .map_err(|error| http::network_error(&format!("reading {url}"), &error))
}

fn write_reply(reply: &UpdateReply, out: &mut Out<'_>) {
    match out.format {
        Format::Json => {
            if let Ok(value) = serde_json::to_value(reply) {
                out.json(&value);
            }
        }
        Format::Quiet => out.data(&reply.target_version),
        Format::Agent => {
            out.data("current_version\ttarget_version\tupdated\tpath");
            let path = reply
                .path
                .as_deref()
                .map_or(String::new(), |p| p.display().to_string());
            out.data(format!(
                "{}\t{}\t{}\t{}",
                escaped(&reply.current_version),
                escaped(&reply.target_version),
                reply.updated,
                escaped(&path),
            ));
        }
        Format::Human => {
            if reply.updated {
                out.data(format!(
                    "Updated foffice {} -> {} ({})",
                    reply.current_version,
                    reply.target_version,
                    reply
                        .path
                        .as_deref()
                        .map_or_else(|| String::from("foffice"), |p| p.display().to_string())
                ));
            } else if is_newer(&reply.target_version, &reply.current_version) {
                out.data(format!(
                    "Update available: foffice {} -> {} (run `foffice update` to install)",
                    reply.current_version, reply.target_version
                ));
            } else {
                out.data(format!(
                    "foffice {} is already up to date",
                    reply.current_version
                ));
            }
        }
    }
}
