//! The custom properties of a document (`docProps/custom.xml`, ECMA-376 Part 1, 15.2.12.2),
//! which `DOCPROPERTY` fields show, and the application that saved it, which its extended
//! properties name (`docProps/app.xml`, ECMA-376 Part 1, 15.2.12.3).

use std::collections::HashMap;

use f_office_xml::{Document, NodeId};

use crate::dates::DateTime;
use crate::ns::{CUSTOM_PROPERTIES, EXTENDED_PROPERTIES, VT};
use crate::params::EARLY_WORD_VERSION;

/// The value types whose text a field shows as it is: text and numbers.
const TEXT_TYPES: [&str; 14] = [
    "lpwstr", "lpstr", "bstr", "i1", "i2", "i4", "i8", "int", "ui1", "ui2", "ui4", "ui8", "uint",
    "decimal",
];

/// The value of a custom property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Property {
    /// Text or a number, as written.
    Text(String),
    /// A date and time in UTC (`vt:filetime`).
    Date(DateTime),
}

/// The custom properties of a document by name.
pub type Properties = HashMap<String, Property>;

/// Reads a custom properties part: the name of each property with its value as text or as a
/// date. Values of other types, such as yes or no, are left out.
#[must_use]
pub fn read(doc: &Document, root: NodeId) -> Properties {
    doc.child_elements(root)
        .filter(|node| doc.is(*node, CUSTOM_PROPERTIES, "property"))
        .filter_map(|property| {
            let name = doc.attribute(property, None, "name")?;
            doc.child_elements(property).find_map(|value| {
                let text = || doc.text_content(value);
                let found = if TEXT_TYPES.iter().any(|kind| doc.is(value, VT, kind)) {
                    Property::Text(text())
                } else if doc.is(value, VT, "filetime") {
                    Property::Date(DateTime::parse_utc(&text())?)
                } else {
                    return None;
                };
                Some((name.to_owned(), found))
            })
        })
        .collect()
}

/// The names that Word writes as the application that saved a document (`Application`): Word
/// for Windows and Word for Mac.
const WORD_NAMES: [&str; 2] = ["Microsoft Office Word", "Microsoft Macintosh Word"];

/// The **saving application** of a document: the application that saved it, as the
/// `Application` and `AppVersion` of its extended properties name it, in the cases that a
/// measured rule tells apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SavingApplication {
    /// Word for Windows or for Mac ([`WORD_NAMES`]) at a major version of
    /// [`EARLY_WORD_VERSION`] or below, such as Word 2007 (12.0000).
    EarlyWord,
    /// Any other application or version, or a document that names none.
    #[default]
    Other,
}

impl SavingApplication {
    /// The saving application that the extended properties part `root` names: an application
    /// or a version that is missing or does not read is [`Self::Other`].
    pub(crate) fn read(doc: &Document, root: NodeId) -> Self {
        let text = |name| {
            doc.child(root, EXTENDED_PROPERTIES, name)
                .map(|node| doc.text_content(node))
        };
        match (text("Application"), text("AppVersion")) {
            (Some(application), Some(version)) => Self::of(application.trim(), version.trim()),
            _ => Self::Other,
        }
    }

    /// The saving application of the name `application` at the version `version`, such as
    /// `12.0000`, whose major version is the number before its first dot.
    fn of(application: &str, version: &str) -> Self {
        let major = version
            .split('.')
            .next()
            .and_then(|n| n.parse::<u32>().ok());
        match major {
            Some(major) if WORD_NAMES.contains(&application) && major <= EARLY_WORD_VERSION => {
                Self::EarlyWord
            }
            _ => Self::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use f_office_xml::{Document, Limits};

    use super::{Property, SavingApplication, read};
    use crate::dates::DateTime;
    use crate::ns::{CUSTOM_PROPERTIES, EXTENDED_PROPERTIES, VT};

    /// The saving application of an extended properties part with `children`.
    fn saving(children: &str) -> SavingApplication {
        let xml = format!(r#"<Properties xmlns="{EXTENDED_PROPERTIES}">{children}</Properties>"#);
        let doc = Document::parse(xml.as_bytes(), &Limits::default()).unwrap();
        SavingApplication::read(&doc, doc.root().unwrap())
    }

    #[test]
    fn reads_word_of_version_12_or_below_as_early_word() {
        let word = |name: &str, version: &str| {
            format!("<Application>{name}</Application><AppVersion>{version}</AppVersion>")
        };
        let cases = [
            (
                word("Microsoft Office Word", "12.0000"),
                SavingApplication::EarlyWord,
            ),
            (
                word("Microsoft Office Word", "11.0000"),
                SavingApplication::EarlyWord,
            ),
            (
                word("Microsoft Macintosh Word", "12.0000"),
                SavingApplication::EarlyWord,
            ),
            (
                word("Microsoft Office Word", "14.0000"),
                SavingApplication::Other,
            ),
            (
                word("Microsoft Office Word", "16.0000"),
                SavingApplication::Other,
            ),
            (
                word("Another Writer/1.0", "12.0000"),
                SavingApplication::Other,
            ),
            (
                word("Microsoft Office Word", "twelve"),
                SavingApplication::Other,
            ),
            (
                "<Application>Microsoft Office Word</Application>".to_owned(),
                SavingApplication::Other,
            ),
            (String::new(), SavingApplication::Other),
        ];
        for (children, expected) in cases {
            assert_eq!(saving(&children), expected, "{children}");
        }
    }

    #[test]
    fn reads_text_number_and_date_properties() {
        let xml = format!(
            r#"<Properties xmlns="{CUSTOM_PROPERTIES}" xmlns:vt="{VT}"><property fmtid="x" pid="2" name="AsAtDate"><vt:lpwstr>04 Mar 1977</vt:lpwstr></property><property fmtid="x" pid="3" name="Count"><vt:i4>7</vt:i4></property><property fmtid="x" pid="4" name="Start"><vt:filetime>2018-12-28T13:00:00Z</vt:filetime></property><property fmtid="x" pid="5" name="Done"><vt:bool>false</vt:bool></property><property fmtid="x" pid="6" name="Bad"><vt:filetime>2018-12-28</vt:filetime></property></Properties>"#
        );
        let doc = Document::parse(xml.as_bytes(), &Limits::default()).unwrap();
        let properties = read(&doc, doc.root().unwrap());
        let text = |s: &str| Some(Property::Text(s.to_owned()));
        assert_eq!(properties.get("AsAtDate").cloned(), text("04 Mar 1977"));
        assert_eq!(properties.get("Count").cloned(), text("7"));
        let start = DateTime {
            year: 2018,
            month: 12,
            day: 28,
            hour: 13,
            minute: 0,
            second: 0,
        };
        assert_eq!(
            properties.get("Start").cloned(),
            Some(Property::Date(start))
        );
        assert_eq!(
            (properties.get("Done"), properties.get("Bad")),
            (None, None)
        );
    }
}
