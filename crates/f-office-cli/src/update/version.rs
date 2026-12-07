//! The versions of `foffice` releases: Semantic Versioning 2.0.0, read strictly and ordered by
//! its precedence.

use std::fmt;

/// A version `MAJOR.MINOR.PATCH`, with an optional pre-release (`-rc.1`). Its order is the
/// precedence of Semantic Versioning. Build metadata (`+abc`) does not count for precedence, so
/// [`Version::parse`] reads it and leaves it out.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Version {
    /// The major, minor and patch numbers.
    core: (u64, u64, u64),
    /// Whether the version is a pre-release of its core or the release.
    stage: Stage,
}

/// A pre-release, which comes before the release of its core.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    /// A pre-release, with its dot-separated identifiers, compared one by one; when all of the
    /// shorter list are equal, the shorter list comes first.
    PreRelease(Vec<Identifier>),
    /// The release.
    Release,
}

/// One identifier of a pre-release. A numeric identifier is lower than an alphanumeric one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Identifier {
    /// Digits only: compared as a number.
    Numeric(u64),
    /// Letters, digits and hyphens: compared by their ASCII order.
    Alphanumeric(String),
}

/// A text that is not a version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VersionError {
    text: String,
}

impl fmt::Display for VersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "`{}` is not a version of the form MAJOR.MINOR.PATCH[-PRERELEASE][+BUILD]",
            self.text
        )
    }
}

impl Version {
    /// Reads `text`, with an optional leading `v`.
    ///
    /// # Errors
    ///
    /// When `text` is not a version: the core does not have three numbers, a number has a
    /// leading zero or is too large, or an identifier of the pre-release or the build metadata
    /// is empty or has a character other than ASCII letters, digits and hyphens.
    pub(crate) fn parse(text: &str) -> Result<Self, VersionError> {
        let error = || VersionError {
            text: text.to_owned(),
        };
        let written = text.strip_prefix('v').unwrap_or(text);
        let (precedence, build) = written
            .split_once('+')
            .map_or((written, None), |(precedence, build)| {
                (precedence, Some(build))
            });
        if let Some(build) = build
            && !build.split('.').all(is_identifier)
        {
            return Err(error());
        }
        let (core, pre_release) = precedence
            .split_once('-')
            .map_or((precedence, None), |(core, pre_release)| {
                (core, Some(pre_release))
            });
        let mut numbers = core.split('.').map(number);
        let (Some(Some(major)), Some(Some(minor)), Some(Some(patch)), None) = (
            numbers.next(),
            numbers.next(),
            numbers.next(),
            numbers.next(),
        ) else {
            return Err(error());
        };
        let stage = match pre_release {
            None => Stage::Release,
            Some(pre_release) => Stage::PreRelease(
                pre_release
                    .split('.')
                    .map(|part| {
                        if !is_identifier(part) {
                            None
                        } else if part.bytes().all(|byte| byte.is_ascii_digit()) {
                            number(part).map(Identifier::Numeric)
                        } else {
                            Some(Identifier::Alphanumeric(part.to_owned()))
                        }
                    })
                    .collect::<Option<_>>()
                    .ok_or_else(error)?,
            ),
        };
        Ok(Self {
            core: (major, minor, patch),
            stage,
        })
    }
}

/// Whether `part` is a non-empty identifier of ASCII letters, digits and hyphens.
fn is_identifier(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// The number of `part`: ASCII digits without a leading zero, which fit in a `u64`.
fn number(part: &str) -> Option<u64> {
    let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = part.len() > 1 && part.starts_with('0');
    if digits && !leading_zero {
        part.parse().ok()
    } else {
        None
    }
}

impl fmt::Display for Version {
    /// `MAJOR.MINOR.PATCH`, with `-` and the identifiers of a pre-release.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (major, minor, patch) = self.core;
        write!(formatter, "{major}.{minor}.{patch}")?;
        if let Stage::PreRelease(identifiers) = &self.stage {
            for (index, identifier) in identifiers.iter().enumerate() {
                formatter.write_str(if index == 0 { "-" } else { "." })?;
                match identifier {
                    Identifier::Numeric(number) => write!(formatter, "{number}")?,
                    Identifier::Alphanumeric(text) => formatter.write_str(text)?,
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Version;

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn orders_by_the_precedence_of_semantic_versioning() {
        let ascending = [
            "0.4.1",
            "0.4.2",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1",
            "1.10.0",
            "2.0.0",
        ];
        for pair in ascending.windows(2) {
            assert!(version(pair[0]) < version(pair[1]), "{pair:?}");
        }
        assert!(version("0.5.0-rc.10") > version("0.5.0-rc.9"));
        assert_eq!(version("v1.2.3"), version("1.2.3+build.5"));
        assert_eq!(version("v1.2.3-rc.1+abc").to_string(), "1.2.3-rc.1");
        assert_eq!(version("0.4.2").to_string(), "0.4.2");
    }

    #[test]
    fn refuses_a_text_that_is_not_a_version() {
        for text in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.x.3",
            "01.2.3",
            "1.2.3-",
            "1.2.3-rc..1",
            "1.2.3-rc.01",
            "1.2.3-rc_1",
            "1.2.3+",
            "18446744073709551616.0.0",
            "vv1.2.3",
        ] {
            assert!(Version::parse(text).is_err(), "{text:?}");
        }
    }
}
