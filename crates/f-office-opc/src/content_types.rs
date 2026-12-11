//! The content types of a package, which its content types part gives (ECMA-376 Part 2,
//! 10.1.2): a content type for each extension, from the `Default` elements, and for each part,
//! from the `Override` elements.

use std::collections::{BTreeMap, btree_map};

use f_office_xml::Document;

use crate::{CONTENT_TYPES_NAMESPACE, CONTENT_TYPES_PART, Error, Package, XmlLimits, key};

/// The content types that the content types part of a package gives. Of two entries for one
/// extension, or for one part, the first counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContentTypes {
    /// The content type of each extension, in lower case.
    defaults: BTreeMap<String, String>,
    /// The content type of each part, by its key.
    overrides: BTreeMap<String, String>,
}

impl ContentTypes {
    /// Reads the content types part `bytes` within `limits`.
    ///
    /// # Errors
    ///
    /// Returns the error of the XML reader when the part is not XML within `limits`, or has
    /// no root element.
    pub fn parse(bytes: &[u8], limits: &XmlLimits) -> Result<Self, f_office_xml::Error> {
        read(bytes, limits).map(|(types, _)| types)
    }

    /// The content type of the part `name`: its override, else the default of its extension.
    /// The name may start with `/`, and its ASCII letters may differ in case from the part's.
    #[must_use]
    pub fn of(&self, name: &str) -> Option<&str> {
        self.of_override(name)
            .or_else(|| self.of_extension(&extension(name)))
    }

    /// The content type that an `Override` gives the part `name`. The name may start with
    /// `/`, and its ASCII letters may differ in case from the part's.
    #[must_use]
    pub fn of_override(&self, name: &str) -> Option<&str> {
        self.overrides.get(&key(name)).map(String::as_str)
    }

    /// The content type that the `Default` of the extension `extension` gives, whatever the
    /// case of its ASCII letters.
    #[must_use]
    pub fn of_extension(&self, extension: &str) -> Option<&str> {
        (self.defaults.get(&extension.to_ascii_lowercase())).map(String::as_str)
    }

    /// The names of the parts that an `Override` names, without a leading `/` and with their
    /// ASCII letters in lower case.
    pub fn overridden(&self) -> impl Iterator<Item = &str> {
        self.overrides.keys().map(String::as_str)
    }
}

impl Package {
    /// Returns the content types of the package, read from its content types part within the
    /// package's XML limits: none when the package has no content types part. Each call reads
    /// the part again.
    ///
    /// # Errors
    ///
    /// Returns an error when the content types part cannot be decompressed or breaks a limit,
    /// or when it is not XML within the limits ([`Error::ContentTypes`]).
    pub fn content_types(&self) -> Result<Option<ContentTypes>, Error> {
        let Some(bytes) = self.read_part(CONTENT_TYPES_PART)? else {
            return Ok(None);
        };
        (ContentTypes::parse(&bytes, &self.limits.xml))
            .map(Some)
            .map_err(Error::ContentTypes)
    }
}

/// One element of the content types part.
pub(crate) enum ContentTypeEntry {
    /// A `Default`: an extension in lower case and its content type.
    Default(String, String),
    /// An `Override`: the key of a part and its content type.
    Override(String, String),
}

/// An entry of the content types part whose extension or part an earlier entry has.
pub(crate) struct Repeat {
    /// The path of the entry's element, such as `Types/Default[4]`.
    pub(crate) path: String,
    /// The entry: its extension or the key of its part.
    pub(crate) entry: ContentTypeEntry,
}

/// The content types of the content types part `bytes`, parsed within `limits`, and each entry
/// whose extension or part an earlier entry has. Of two such entries, the first counts.
pub(crate) fn read(
    bytes: &[u8],
    limits: &XmlLimits,
) -> Result<(ContentTypes, Vec<Repeat>), f_office_xml::Error> {
    let doc = Document::parse(bytes, limits)?;
    let root = doc.root()?;
    let mut types = ContentTypes::default();
    let mut repeats = Vec::new();
    let (mut defaults, mut overrides) = (0_usize, 0_usize);
    for id in doc.child_elements(root) {
        let (element, number) = if doc.is(id, CONTENT_TYPES_NAMESPACE, "Default") {
            ("Default", &mut defaults)
        } else if doc.is(id, CONTENT_TYPES_NAMESPACE, "Override") {
            ("Override", &mut overrides)
        } else {
            continue;
        };
        *number = number.saturating_add(1);
        let Some(entry) = entry(&doc, id) else {
            continue;
        };
        let (map, name, content_type) = match &entry {
            ContentTypeEntry::Default(name, kind) => (&mut types.defaults, name, kind),
            ContentTypeEntry::Override(name, kind) => (&mut types.overrides, name, kind),
        };
        match map.entry(name.clone()) {
            btree_map::Entry::Vacant(vacant) => {
                vacant.insert(content_type.clone());
            }
            btree_map::Entry::Occupied(_) => repeats.push(Repeat {
                path: format!("Types/{element}[{number}]"),
                entry,
            }),
        }
    }
    Ok((types, repeats))
}

/// The entry of the element `id` of a content types part, if it is a `Default` or an
/// `Override` with its attributes.
fn entry(doc: &Document, id: f_office_xml::NodeId) -> Option<ContentTypeEntry> {
    let content_type = doc.attribute(id, None, "ContentType")?.to_owned();
    if doc.is(id, CONTENT_TYPES_NAMESPACE, "Default") {
        let extension = doc.attribute(id, None, "Extension")?;
        return Some(ContentTypeEntry::Default(
            extension.to_ascii_lowercase(),
            content_type,
        ));
    }
    if doc.is(id, CONTENT_TYPES_NAMESPACE, "Override") {
        let part = doc.attribute(id, None, "PartName")?;
        return Some(ContentTypeEntry::Override(key(part), content_type));
    }
    None
}

/// The extension of the part `name` in lower case, after the last `.` of its last segment:
/// `rels` for `_rels/.rels`.
fn extension(name: &str) -> String {
    let file = name.rsplit('/').next().unwrap_or(name);
    file.rsplit_once('.')
        .map_or_else(String::new, |(_, extension)| extension.to_ascii_lowercase())
}

#[cfg(test)]
mod tests;
