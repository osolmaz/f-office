//! Hyphenation points of words.
//!
//! A point is a place inside a word where a line may end with a hyphen, given as the number of
//! letters before it. [`points`] gives the points of a word in a [`Language`]: from the
//! language's list of words with their points when the word is in it, and else from the
//! language's hyphenation patterns (Liang's method). A list holds the points that leave at
//! least [`LISTED_BEFORE`] letters before them and [`LISTED_AFTER`] after them; the patterns give
//! a listed word's points nearer its edges. The fewest letters that a point leaves before and
//! after it are the caller's rule.
//!
//! The patterns are files of the hyph-utf8 project under permissive licences (MIT, LPPL, BSD, or
//! FSF All-Permissive), each with its copyright and licence notice in the crate's folder `data`.
//! English, French, Spanish, and German (reformed orthography) are always embedded; the remaining
//! languages are embedded when the default `extended-languages` feature is enabled and can
//! otherwise be loaded on demand with [`load_patterns`]. The word lists (`words-en.txt`,
//! `words-fr.txt`, `words-es.txt`) hold the points that Word for Windows gives words of general
//! word lists, for the words where they differ from those of the patterns: one word a line, with
//! a hyphen at each point.

mod liang;

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

use liang::{Patterns, split_marked};

/// The fewest letters before a point that the lists cover: the points of a listed word that
/// leave fewer letters before them come from the patterns.
pub const LISTED_BEFORE: usize = 2;

/// The fewest letters after a point that the lists cover: the points of a listed word that
/// leave fewer letters after them come from the patterns.
pub const LISTED_AFTER: usize = 3;

/// Maximum byte size accepted by [`load_patterns`] for a single hyph-utf8 `.tex` pattern blob
/// (1 MiB).
pub const MAX_PATTERN_BYTES: usize = 1_048_576;

/// All languages recognized by [`Language`].
pub const ALL_LANGUAGES: &[Language] = &[
    Language::English,
    Language::French,
    Language::Spanish,
    Language::German,
    Language::GermanSwiss,
    Language::Italian,
    Language::Portuguese,
    Language::Dutch,
    Language::Russian,
    Language::Polish,
    Language::Turkish,
    Language::Swedish,
    Language::NorwegianBokmal,
    Language::NorwegianNynorsk,
    Language::Danish,
    Language::Greek,
    Language::Ukrainian,
];

/// Why [`load_patterns`] rejected a pattern blob.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoadError {
    /// The input exceeded [`MAX_PATTERN_BYTES`].
    TooLarge {
        /// Byte length of the supplied text.
        bytes: usize,
        /// Maximum allowed byte length.
        limit: usize,
    },
    /// The input contained no `\patterns{...}` entries.
    Empty,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { bytes, limit } => {
                write!(
                    f,
                    "hyphenation pattern blob is {bytes} bytes (limit {limit})"
                )
            }
            Self::Empty => f.write_str("hyphenation pattern blob contains no patterns"),
        }
    }
}

impl std::error::Error for LoadError {}

/// A language with hyphenation patterns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Language {
    /// English, of every region.
    English,
    /// French, of every region.
    French,
    /// Spanish, of every region.
    Spanish,
    /// German (reformed orthography, `de`, `de-DE`, `de-AT`).
    German,
    /// Swiss German (`de-CH`, `de-LI`).
    GermanSwiss,
    /// Italian (`it`).
    Italian,
    /// Portuguese (`pt`).
    Portuguese,
    /// Dutch (`nl`).
    Dutch,
    /// Russian (`ru`).
    Russian,
    /// Polish (`pl`).
    Polish,
    /// Turkish (`tr`).
    Turkish,
    /// Swedish (`sv`).
    Swedish,
    /// Norwegian Bokmål (`nb`, `no`).
    NorwegianBokmal,
    /// Norwegian Nynorsk (`nn`).
    NorwegianNynorsk,
    /// Danish (`da`).
    Danish,
    /// Modern Greek, monotonic spelling (`el`).
    Greek,
    /// Ukrainian (`uk`).
    Ukrainian,
}

/// Embedded static pattern sources for a built-in language.
struct EmbeddedSources {
    patterns: &'static str,
    extra_exceptions: &'static str,
    word_list: &'static str,
}

impl Language {
    /// The language of a BCP-47 language tag such as `en-US` or `de-CH`, in any case;
    /// `None` for a language without patterns.
    #[must_use]
    pub fn of_tag(tag: &str) -> Option<Self> {
        let mut parts = tag.split(['-', '_']);
        let primary = parts.next().unwrap_or_default().to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Self::English),
            "fr" => Some(Self::French),
            "es" => Some(Self::Spanish),
            "de" => {
                let swiss = parts
                    .any(|sub| sub.eq_ignore_ascii_case("ch") || sub.eq_ignore_ascii_case("li"));
                Some(if swiss {
                    Self::GermanSwiss
                } else {
                    Self::German
                })
            }
            "it" => Some(Self::Italian),
            "pt" => Some(Self::Portuguese),
            "nl" => Some(Self::Dutch),
            "ru" => Some(Self::Russian),
            "pl" => Some(Self::Polish),
            "tr" => Some(Self::Turkish),
            "sv" => Some(Self::Swedish),
            "nb" | "no" => Some(Self::NorwegianBokmal),
            "nn" => Some(Self::NorwegianNynorsk),
            "da" => Some(Self::Danish),
            "el" => Some(Self::Greek),
            "uk" => Some(Self::Ukrainian),
            _ => None,
        }
    }

    /// Canonical BCP-47 tag for this language (such as `"en"` or `"de-CH"`).
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
            Self::Spanish => "es",
            Self::German => "de",
            Self::GermanSwiss => "de-CH",
            Self::Italian => "it",
            Self::Portuguese => "pt",
            Self::Dutch => "nl",
            Self::Russian => "ru",
            Self::Polish => "pl",
            Self::Turkish => "tr",
            Self::Swedish => "sv",
            Self::NorwegianBokmal => "nb",
            Self::NorwegianNynorsk => "nn",
            Self::Danish => "da",
            Self::Greek => "el",
            Self::Ukrainian => "uk",
        }
    }

    /// Static slot holding the parsed patterns for `self`.
    fn slot(self) -> &'static OnceLock<Tables> {
        static ENGLISH: OnceLock<Tables> = OnceLock::new();
        static FRENCH: OnceLock<Tables> = OnceLock::new();
        static SPANISH: OnceLock<Tables> = OnceLock::new();
        static GERMAN: OnceLock<Tables> = OnceLock::new();
        static GERMAN_SWISS: OnceLock<Tables> = OnceLock::new();
        static ITALIAN: OnceLock<Tables> = OnceLock::new();
        static PORTUGUESE: OnceLock<Tables> = OnceLock::new();
        static DUTCH: OnceLock<Tables> = OnceLock::new();
        static RUSSIAN: OnceLock<Tables> = OnceLock::new();
        static POLISH: OnceLock<Tables> = OnceLock::new();
        static TURKISH: OnceLock<Tables> = OnceLock::new();
        static SWEDISH: OnceLock<Tables> = OnceLock::new();
        static NORWEGIAN_BOKMAL: OnceLock<Tables> = OnceLock::new();
        static NORWEGIAN_NYNORSK: OnceLock<Tables> = OnceLock::new();
        static DANISH: OnceLock<Tables> = OnceLock::new();
        static GREEK: OnceLock<Tables> = OnceLock::new();
        static UKRAINIAN: OnceLock<Tables> = OnceLock::new();

        match self {
            Self::English => &ENGLISH,
            Self::French => &FRENCH,
            Self::Spanish => &SPANISH,
            Self::German => &GERMAN,
            Self::GermanSwiss => &GERMAN_SWISS,
            Self::Italian => &ITALIAN,
            Self::Portuguese => &PORTUGUESE,
            Self::Dutch => &DUTCH,
            Self::Russian => &RUSSIAN,
            Self::Polish => &POLISH,
            Self::Turkish => &TURKISH,
            Self::Swedish => &SWEDISH,
            Self::NorwegianBokmal => &NORWEGIAN_BOKMAL,
            Self::NorwegianNynorsk => &NORWEGIAN_NYNORSK,
            Self::Danish => &DANISH,
            Self::Greek => &GREEK,
            Self::Ukrainian => &UKRAINIAN,
        }
    }

    /// Embedded sources for core languages (always compiled in).
    const fn core_sources(self) -> Option<EmbeddedSources> {
        match self {
            Self::English => Some(EmbeddedSources {
                patterns: include_str!("../data/hyph-en-gb.tex"),
                extra_exceptions: "",
                word_list: include_str!("../data/words-en.txt"),
            }),
            Self::French => Some(EmbeddedSources {
                patterns: include_str!("../data/hyph-fr.tex"),
                extra_exceptions: "",
                word_list: include_str!("../data/words-fr.txt"),
            }),
            Self::Spanish => Some(EmbeddedSources {
                patterns: include_str!("../data/hyph-es.tex"),
                extra_exceptions: "",
                word_list: include_str!("../data/words-es.txt"),
            }),
            Self::German => Some(EmbeddedSources {
                patterns: include_str!("../data/hyph-de-1996.tex"),
                extra_exceptions: "",
                word_list: "",
            }),
            _ => None,
        }
    }

    /// Embedded sources for extended languages (compiled in with `extended-languages`).
    #[cfg(feature = "extended-languages")]
    const fn extended_sources(self) -> Option<EmbeddedSources> {
        const fn plain(patterns: &'static str) -> EmbeddedSources {
            EmbeddedSources {
                patterns,
                extra_exceptions: "",
                word_list: "",
            }
        }
        match self {
            Self::GermanSwiss => Some(plain(include_str!("../data/hyph-de-ch-1901.tex"))),
            Self::Italian => Some(plain(include_str!("../data/hyph-it.tex"))),
            Self::Portuguese => Some(plain(include_str!("../data/hyph-pt.tex"))),
            Self::Dutch => Some(plain(include_str!("../data/hyph-nl.tex"))),
            Self::Russian => Some(plain(include_str!("../data/hyph-ru.tex"))),
            Self::Polish => Some(plain(include_str!("../data/hyph-pl.tex"))),
            Self::Turkish => Some(plain(include_str!("../data/hyph-tr.tex"))),
            Self::Swedish => Some(plain(include_str!("../data/hyph-sv.tex"))),
            Self::NorwegianBokmal => Some(EmbeddedSources {
                patterns: include_str!("../data/hyph-no.tex"),
                extra_exceptions: include_str!("../data/hyph-nb.tex"),
                word_list: "",
            }),
            Self::NorwegianNynorsk => Some(EmbeddedSources {
                patterns: include_str!("../data/hyph-no.tex"),
                extra_exceptions: include_str!("../data/hyph-nn.tex"),
                word_list: "",
            }),
            Self::Danish => Some(plain(include_str!("../data/hyph-da.tex"))),
            Self::Greek => Some(plain(include_str!("../data/hyph-el-monoton.tex"))),
            Self::Ukrainian => Some(plain(include_str!("../data/hyph-uk.tex"))),
            _ => None,
        }
    }

    #[cfg(not(feature = "extended-languages"))]
    const fn extended_sources(self) -> Option<EmbeddedSources> {
        let _ = self;
        None
    }

    const fn embedded_sources(self) -> Option<EmbeddedSources> {
        if let Some(core) = self.core_sources() {
            Some(core)
        } else {
            self.extended_sources()
        }
    }

    /// The language's patterns and list, read once if embedded or loaded via [`load_patterns`].
    fn tables(self) -> Option<&'static Tables> {
        let cell = self.slot();
        if let Some(loaded) = cell.get() {
            return Some(loaded);
        }
        let sources = self.embedded_sources()?;
        Some(cell.get_or_init(|| Tables {
            patterns: Patterns::read_with_exceptions(sources.patterns, sources.extra_exceptions),
            listed: read_list(sources.word_list),
        }))
    }
}

/// Whether hyphenation patterns for `language` are available (either embedded in this build or
/// loaded at runtime via [`load_patterns`]).
#[must_use]
pub fn is_loaded(language: Language) -> bool {
    language.slot().get().is_some() || language.embedded_sources().is_some()
}

/// Loads a `hyph-utf8` `.tex` pattern file at runtime for `language` (used in lean builds without
/// the `extended-languages` feature, such as browser WebAssembly bundles).
///
/// Returns `Ok(true)` if the patterns were newly installed, or `Ok(false)` if `language` already
/// has patterns available.
///
/// # Errors
///
/// Returns [`LoadError::TooLarge`] if `patterns_tex` exceeds [`MAX_PATTERN_BYTES`], or
/// [`LoadError::Empty`] if no `\patterns{...}` entries were parsed.
pub fn load_patterns(language: Language, patterns_tex: &str) -> Result<bool, LoadError> {
    if patterns_tex.len() > MAX_PATTERN_BYTES {
        return Err(LoadError::TooLarge {
            bytes: patterns_tex.len(),
            limit: MAX_PATTERN_BYTES,
        });
    }
    if is_loaded(language) {
        return Ok(false);
    }
    let patterns = Patterns::read(patterns_tex);
    if patterns.is_empty() {
        return Err(LoadError::Empty);
    }
    let tables = Tables {
        patterns,
        listed: HashMap::new(),
    };
    Ok(language.slot().set(tables).is_ok())
}

/// The patterns and the list of one language.
struct Tables {
    patterns: Patterns,
    listed: HashMap<Box<str>, Box<[usize]>>,
}

impl Tables {
    /// The points of `word`, a word of lowercase letters, as [`points`] gives them.
    fn points(&self, word: &str) -> Vec<usize> {
        let patterns = self.patterns.points(word);
        let Some(listed) = self.listed.get(word) else {
            return patterns;
        };
        let letters = word.chars().count();
        let mut points = listed.to_vec();
        points.extend(
            patterns
                .into_iter()
                .filter(|point| !listed_range(*point, letters)),
        );
        points.sort_unstable();
        points
    }
}

/// Whether a point after `point` of a word's `letters` letters lies in the range that the lists
/// cover.
const fn listed_range(point: usize, letters: usize) -> bool {
    point >= LISTED_BEFORE && point + LISTED_AFTER <= letters
}

/// The words of a list with their points: one word a line, with a hyphen at each point; a line
/// that starts with `#` is a comment.
fn read_list(text: &str) -> HashMap<Box<str>, Box<[usize]>> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (word, points) = split_marked(line, '-');
            (word.into(), points.into())
        })
        .collect()
}

/// Lowercases `word` for `language`, preserving Turkish dotted/dotless `I`/`İ` mapping, and
/// returning `None` if lowercasing changes the number of Unicode scalar values.
fn lowercase_word(language: Language, word: &str) -> Option<String> {
    let lower = if language == Language::Turkish {
        let mut out = String::with_capacity(word.len());
        for ch in word.chars() {
            match ch {
                'I' => out.push('ı'),
                '\u{0130}' => out.push('i'),
                other => out.extend(other.to_lowercase()),
            }
        }
        out
    } else {
        word.to_lowercase()
    };
    (lower.chars().count() == word.chars().count()).then_some(lower)
}

/// The points of `word`, a word of letters, in `language`, as the numbers of letters before
/// them, in increasing order, from 1 letter before to 1 letter after: the caller keeps those
/// that leave enough letters on each side. The word counts in lower case; a word whose lower
/// case has another number of letters has no points. Returns an empty list if `language` has not
/// been embedded or loaded with [`load_patterns`].
#[must_use]
pub fn points(language: Language, word: &str) -> Vec<usize> {
    let Some(lower) = lowercase_word(language, word) else {
        return Vec::new();
    };
    let Some(tables) = language.tables() else {
        return Vec::new();
    };
    tables.points(&lower)
}

/// The points that the patterns of `language` alone give `word`, a word of letters, in the
/// range that the lists cover: those that leave at least [`LISTED_BEFORE`] letters before them
/// and [`LISTED_AFTER`] after them.
#[must_use]
pub fn pattern_points(language: Language, word: &str) -> Vec<usize> {
    let Some(lower) = lowercase_word(language, word) else {
        return Vec::new();
    };
    let Some(tables) = language.tables() else {
        return Vec::new();
    };
    let letters = lower.chars().count();
    let mut points = tables.patterns.points(&lower);
    points.retain(|point| listed_range(*point, letters));
    points
}

#[cfg(test)]
mod tests {
    use super::{
        ALL_LANGUAGES, Language, LoadError, MAX_PATTERN_BYTES, Patterns, Tables, is_loaded,
        load_patterns, pattern_points, points, read_list,
    };

    #[test]
    fn tags_give_their_language() {
        let cases = [
            ("en-US", Some(Language::English)),
            ("FR-ch", Some(Language::French)),
            ("es", Some(Language::Spanish)),
            ("de-DE", Some(Language::German)),
            ("de-AT", Some(Language::German)),
            ("de-CH", Some(Language::GermanSwiss)),
            ("de_LI", Some(Language::GermanSwiss)),
            ("it-IT", Some(Language::Italian)),
            ("pt-BR", Some(Language::Portuguese)),
            ("nl-NL", Some(Language::Dutch)),
            ("ru-RU", Some(Language::Russian)),
            ("pl-PL", Some(Language::Polish)),
            ("tr-TR", Some(Language::Turkish)),
            ("sv-SE", Some(Language::Swedish)),
            ("nb-NO", Some(Language::NorwegianBokmal)),
            ("no", Some(Language::NorwegianBokmal)),
            ("nn-NO", Some(Language::NorwegianNynorsk)),
            ("da-DK", Some(Language::Danish)),
            ("el-GR", Some(Language::Greek)),
            ("uk-UA", Some(Language::Ukrainian)),
            ("ja-JP", None),
        ];
        for (tag, expected) in cases {
            assert_eq!(Language::of_tag(tag), expected, "tag={tag}");
        }
        for &lang in ALL_LANGUAGES {
            assert_eq!(Language::of_tag(lang.tag()), Some(lang), "lang={lang:?}");
        }
    }

    #[test]
    fn a_list_gives_each_word_its_points() {
        let listed = read_list("# a comment\nab-bey\nabdominal\n\nmanoeu-vra-bil-ity\n");
        assert_eq!(listed.get("abbey").map(|p| p.to_vec()), Some(vec![2]));
        assert_eq!(listed.get("abdominal").map(|p| p.to_vec()), Some(vec![]));
        assert_eq!(
            listed.get("manoeuvrability").map(|p| p.to_vec()),
            Some(vec![6, 9, 12])
        );
    }

    #[test]
    fn a_listed_word_takes_the_patterns_points_only_near_its_end() {
        let tables = Tables {
            patterns: Patterns::read(
                "% hyphenmins:\n%     typesetting:\n%         left: 2\n%         right: 2\n\
                 \\patterns{\n1ba 1ca\n}\n",
            ),
            listed: read_list("xxba-xxba\n"),
        };
        assert_eq!(tables.points("xxcaxxba"), vec![2, 6]);
        assert_eq!(tables.points("xxbaxxba"), vec![4, 6]);
    }

    #[test]
    fn every_embedded_language_reads_and_hyphenates() {
        let samples = [
            (Language::English, "hyphenation"),
            (Language::French, "constitutionnel"),
            (Language::Spanish, "internacional"),
            (Language::German, "Donaudampfschifffahrt"),
            #[cfg(feature = "extended-languages")]
            (Language::GermanSwiss, "Strassenbahn"),
            #[cfg(feature = "extended-languages")]
            (Language::Italian, "internazionale"),
            #[cfg(feature = "extended-languages")]
            (Language::Portuguese, "desenvolvimento"),
            #[cfg(feature = "extended-languages")]
            (Language::Dutch, "verantwoordelijkheid"),
            #[cfg(feature = "extended-languages")]
            (Language::Russian, "программирование"),
            #[cfg(feature = "extended-languages")]
            (Language::Polish, "międzynarodowy"),
            #[cfg(feature = "extended-languages")]
            (Language::Turkish, "İSTANBULLULAR"),
            #[cfg(feature = "extended-languages")]
            (Language::Swedish, "universitetet"),
            #[cfg(feature = "extended-languages")]
            (Language::NorwegianBokmal, "attende"),
            #[cfg(feature = "extended-languages")]
            (Language::NorwegianNynorsk, "attende"),
            #[cfg(feature = "extended-languages")]
            (Language::Danish, "uddannelse"),
            #[cfg(feature = "extended-languages")]
            (Language::Greek, "δημοκρατία"),
            #[cfg(feature = "extended-languages")]
            (Language::Ukrainian, "програмування"),
        ];
        for (language, word) in samples {
            assert!(is_loaded(language), "{language:?} not loaded");
            let pts = points(language, word);
            assert!(!pts.is_empty(), "{language:?} gave no points for {word:?}");
        }
        assert_eq!(
            points(Language::English, "Hyphenation"),
            points(Language::English, "hyphenation")
        );
        assert_eq!(
            points(Language::English, "zzhyphenation"),
            pattern_points(Language::English, "zzhyphenation")
        );
    }

    #[cfg(feature = "extended-languages")]
    #[test]
    fn norwegian_bokmal_and_nynorsk_apply_distinct_exceptions() {
        // hyph-nb.tex: at-ten-de (2, 5); hyph-nn.tex: att-en-de (3, 5)
        assert_eq!(points(Language::NorwegianBokmal, "attende"), vec![2, 5]);
        assert_eq!(points(Language::NorwegianNynorsk, "attende"), vec![3, 5]);
    }

    #[test]
    fn load_patterns_enforces_size_limit_and_validates_empty() {
        let huge = "a".repeat(MAX_PATTERN_BYTES + 1);
        assert_eq!(
            load_patterns(Language::Italian, &huge),
            Err(LoadError::TooLarge {
                bytes: MAX_PATTERN_BYTES + 1,
                limit: MAX_PATTERN_BYTES,
            })
        );
        // Already loaded core language is a no-op returning Ok(false).
        assert_eq!(load_patterns(Language::English, ""), Ok(false));
    }

    #[cfg(not(feature = "extended-languages"))]
    #[test]
    fn runtime_load_patterns_enables_extended_language_on_demand() {
        assert!(!is_loaded(Language::Italian));
        assert!(points(Language::Italian, "internazionale").is_empty());
        assert_eq!(
            load_patterns(Language::Italian, "% empty\n"),
            Err(LoadError::Empty)
        );
        let tex = include_str!("../data/hyph-it.tex");
        assert_eq!(load_patterns(Language::Italian, tex), Ok(true));
        assert!(is_loaded(Language::Italian));
        assert!(!points(Language::Italian, "internazionale").is_empty());
        // Second load is an idempotent no-op.
        assert_eq!(load_patterns(Language::Italian, tex), Ok(false));
    }
}
