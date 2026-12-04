//! The package layer of the package check: the faults that the content types and the
//! relationships of a package show, each as a finding with its part and the path of its
//! element. It reads the content types part and every relationships part, and of the parts that
//! the relationships name only whether the package holds them and their content types.

use std::collections::{BTreeMap, HashSet, btree_map};

use f_office_xml::Document;

use crate::{Error, Package, Relationship, RelationshipsPart, XmlLimits, key};

/// The name of the content types part (ECMA-376 Part 2, 10.1.2).
const CONTENT_TYPES: &str = "[Content_Types].xml";

/// The namespace of the content types part.
const CONTENT_TYPES_NS: &str = "http://schemas.openxmlformats.org/package/2006/content-types";

/// The name of the package's relationships part, which names the main document.
const PACKAGE_RELATIONSHIPS: &str = "_rels/.rels";

/// The extension of a relationships part.
const RELS: &str = ".rels";

/// The folder of the relationships parts of the parts of one folder, with its slash.
const RELS_FOLDER: &str = "_rels/";

/// The content types of the kinds of part that ECMA-376 names, each with the last segments of
/// the relationship types that target a part of the kind, the first the kind's own.
const KINDS: &[(&str, &[&str])] = &[
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
        &["officeDocument"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.template.main+xml",
        &["officeDocument"],
    ),
    (
        "application/vnd.ms-word.document.macroEnabled.main+xml",
        &["officeDocument"],
    ),
    (
        "application/vnd.ms-word.template.macroEnabledTemplate.main+xml",
        &["officeDocument"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document.glossary+xml",
        &["glossaryDocument"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml",
        &["styles"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml",
        &["settings"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.webSettings+xml",
        &["webSettings"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml",
        &["fontTable"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml",
        &["numbering"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml",
        &["footnotes"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.endnotes+xml",
        &["endnotes"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml",
        &["comments"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml",
        &["header"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml",
        &["footer"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.theme+xml",
        &["theme"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.drawingml.chart+xml",
        &["chart"],
    ),
    (
        "application/vnd.openxmlformats-package.core-properties+xml",
        &["core-properties"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.extended-properties+xml",
        // Files that Word opens also write the type as `extendedProperties`.
        &["extended-properties", "extendedProperties"],
    ),
    (
        "application/vnd.openxmlformats-officedocument.custom-properties+xml",
        &["custom-properties"],
    ),
];

/// The start of the content type of a picture.
const PICTURE: &str = "image/";

/// The last segments of the relationship types that target a picture: a picture of the
/// document, the package's thumbnail, or an HD Photo.
const PICTURE_TYPES: &[&str] = &["image", "thumbnail", "hdphoto"];

/// What a finding of the package layer is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PackageFindingKind {
    /// The package has no content types part, `[Content_Types].xml`.
    ContentTypesMissing,
    /// The content types part or a relationships part does not read as XML.
    NotXml,
    /// A part has no content type: no `Override` of its name and no `Default` of its
    /// extension.
    NoContentType,
    /// An earlier `Default` of the content types part has the same extension, or an earlier
    /// `Override` the same part name, compared without case.
    DuplicateContentType,
    /// The package's relationships name no main document.
    NoMainDocument,
    /// A relationship's target is a part that the package does not hold.
    TargetMissing,
    /// An earlier relationship of the same relationships part has the same ID.
    DuplicateRelationshipId,
    /// A relationship's type does not fit the content type of its target.
    TargetTypeMismatch,
}

impl PackageFindingKind {
    /// The kind's name, which stays the same across versions, such as `target-missing`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ContentTypesMissing => "content-types-missing",
            Self::NotXml => "not-xml",
            Self::NoContentType => "no-content-type",
            Self::DuplicateContentType => "duplicate-content-type",
            Self::NoMainDocument => "no-main-document",
            Self::TargetMissing => "target-missing",
            Self::DuplicateRelationshipId => "duplicate-relationship-id",
            Self::TargetTypeMismatch => "target-type-mismatch",
        }
    }
}

/// One fault of a package that the package layer of the package check finds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct PackageFinding {
    /// The part where the fault lies, as the package writes its name, without a leading `/`.
    pub part: String,
    /// The path of the element of the part where the fault lies: the steps from the part's
    /// root element, each a name with `[N]`, from 1, when siblings share the name, such as
    /// `Relationships/Relationship[3]`. None for a fault of the whole part.
    pub path: Option<String>,
    /// What the fault is about.
    pub kind: PackageFindingKind,
    /// What the rule that the fault breaks is about, where Word's answer to the fault depends on
    /// it: the first folder of the part's name, such as `word` or `[trash]`, for a part without
    /// a content type, and the last segment of the relationship's type, such as `comments` or
    /// `thumbnail`, for a relationship whose target is missing; none for the other kinds.
    pub subject: Option<String>,
    /// What is wrong and how to fix it, in plain words.
    pub message: String,
}

impl PackageFinding {
    /// A finding of `kind` in `part`, at `path`, with `message`.
    fn new(part: &str, path: Option<String>, kind: PackageFindingKind, message: String) -> Self {
        Self {
            part: part.to_owned(),
            path,
            kind,
            subject: None,
            message,
        }
    }

    /// The finding with the subject `subject`.
    fn about(self, subject: &str) -> Self {
        Self {
            subject: Some(subject.to_owned()),
            ..self
        }
    }

    /// The finding of the part `part`, which does not read as XML for `error`.
    fn not_xml(part: &str, error: &f_office_xml::Error) -> Self {
        Self::new(
            part,
            None,
            PackageFindingKind::NotXml,
            format!("the part does not read as XML: {error}: write it as well-formed XML"),
        )
    }
}

impl Package {
    /// The faults that the content types and the relationships of the package show (the
    /// package layer of the package check): no two entries of the content types give one
    /// extension or one part a content type; each part has a content type; the target of each
    /// relationship that is not external is a part of the package; no two relationships of one
    /// relationships part have one ID; the package's relationships name a main document; and the
    /// type of each relationship fits the content type of its target, where that content type
    /// names a kind of part. The findings come in the order of the parts' names.
    ///
    /// # Errors
    ///
    /// Returns an error when a part that the check reads does not decompress or breaks a limit.
    pub fn check(&self) -> Result<Vec<PackageFinding>, Error> {
        let mut findings = Vec::new();
        let types = self.content_types(&mut findings)?;
        if let Some(types) = &types {
            self.check_content_types(types, &mut findings);
        }
        for (name, source) in self.relationships_parts() {
            match self.relationships(&source) {
                Ok(read) => self.check_relationships(read, types.as_ref(), &mut findings),
                Err(Error::Xml(error)) => findings.push(PackageFinding::not_xml(&name, &error)),
                Err(error) => return Err(error),
            }
        }
        self.check_main_document(&mut findings)?;
        Ok(findings)
    }

    /// The content types of the package, with a finding when it has no content types part or
    /// the part does not read: none then.
    fn content_types(
        &self,
        findings: &mut Vec<PackageFinding>,
    ) -> Result<Option<ContentTypes>, Error> {
        let name = self.part_name(CONTENT_TYPES).unwrap_or(CONTENT_TYPES);
        let Some(bytes) = self.read_part(CONTENT_TYPES)? else {
            findings.push(PackageFinding::new(
                name,
                None,
                PackageFindingKind::ContentTypesMissing,
                "the package has no content types part: add [Content_Types].xml with a Default \
                 for the extension of each part or an Override for its name"
                    .to_owned(),
            ));
            return Ok(None);
        };
        match ContentTypes::read(&bytes, &self.limits.xml) {
            Ok((types, repeats)) => {
                findings.extend(repeats.into_iter().map(|repeat| repeat.finding(name)));
                Ok(Some(types))
            }
            Err(error) => {
                findings.push(PackageFinding::not_xml(name, &error));
                Ok(None)
            }
        }
    }

    /// A finding for each part that has no content type in `types`.
    fn check_content_types(&self, types: &ContentTypes, findings: &mut Vec<PackageFinding>) {
        let own = key(CONTENT_TYPES);
        let lacking = (self.parts.iter())
            .filter(|(part_key, part)| **part_key != own && types.of(&part.name).is_none());
        for (_, part) in lacking {
            let folder = part.name.split_once('/').map_or("", |(folder, _)| folder);
            let finding = PackageFinding::new(
                &part.name,
                None,
                PackageFindingKind::NoContentType,
                format!(
                    "the part has no content type: add <Override PartName=\"/{}\" \
                     ContentType=\"...\"/>, or a Default for its extension, to [Content_Types].xml",
                    part.name
                ),
            );
            findings.push(finding.about(folder));
        }
    }

    /// Each relationships part of the package, as the package writes its name, with the part
    /// whose relationships it holds: `""` for the package's own.
    fn relationships_parts(&self) -> Vec<(String, String)> {
        (self.relationships.keys())
            .filter_map(|part_key| {
                let part = self.parts.get(part_key)?;
                Some((part.name.clone(), source_of(&part.name)?))
            })
            .collect()
    }

    /// A finding for each relationship of `read` whose ID an earlier one has, whose target the
    /// package lacks, or whose type does not fit the content type of its target in `types`.
    fn check_relationships(
        &self,
        read: &RelationshipsPart,
        types: Option<&ContentTypes>,
        findings: &mut Vec<PackageFinding>,
    ) {
        let count = read.relationships.len();
        let mut ids = HashSet::new();
        for (index, rel) in read.relationships.iter().enumerate() {
            let place = Place {
                part: &read.name,
                path: relationship_path(index, count),
            };
            if !ids.insert(rel.id.as_str()) {
                findings.push(place.finding(
                    PackageFindingKind::DuplicateRelationshipId,
                    format!(
                        "an earlier relationship of this part has the ID {}: give each \
                         relationship an ID of its own, and change the references to this one",
                        rel.id
                    ),
                ));
            }
            if !rel.external {
                findings.extend(self.check_target(rel, &place, types));
            }
        }
    }

    /// The finding of the relationship `rel` at `place` whose target the package lacks, or whose
    /// type does not fit the content type of its target in `types`.
    fn check_target(
        &self,
        rel: &Relationship,
        place: &Place<'_>,
        types: Option<&ContentTypes>,
    ) -> Option<PackageFinding> {
        let Some(target) = self.target_part(&rel.target) else {
            let last = rel.rel_type.rsplit('/').next().unwrap_or(&rel.rel_type);
            let finding = place.finding(
                PackageFindingKind::TargetMissing,
                format!(
                    "relationship {} names the part {}, which the package does not hold: add \
                     the part, or remove the relationship and each reference to {}",
                    rel.id, rel.target, rel.id
                ),
            );
            return Some(finding.about(last));
        };
        let content_type = types?.of(target)?;
        let fitting = type_mismatch(&rel.rel_type, content_type)?;
        Some(place.finding(
            PackageFindingKind::TargetTypeMismatch,
            format!(
                "relationship {} has the type {}, and its target {target} has the content type \
                 {content_type}, which a relationship of the type .../{fitting} targets: give \
                 the relationship that type, or name a part of its own type",
                rel.id, rel.rel_type
            ),
        ))
    }

    /// The name of the part that a relationship's target `target` names: as it is, or with its
    /// percent-encoded bytes decoded.
    fn target_part(&self, target: &str) -> Option<&str> {
        self.part_name(target)
            .or_else(|| self.part_name(&percent_decoded(target)?))
    }

    /// The finding of a package whose relationships name no main document.
    fn check_main_document(&self, findings: &mut Vec<PackageFinding>) -> Result<(), Error> {
        match self.main_document() {
            // A relationships part that does not read has its own finding.
            Ok(_) | Err(Error::Xml(_)) => Ok(()),
            Err(Error::NoMainDocument) => {
                let name = self
                    .part_name(PACKAGE_RELATIONSHIPS)
                    .unwrap_or(PACKAGE_RELATIONSHIPS);
                findings.push(PackageFinding::new(
                    name,
                    None,
                    PackageFindingKind::NoMainDocument,
                    "the package names no main document: add a relationship of the type \
                     officeDocument to _rels/.rels whose target is the main document part, such \
                     as word/document.xml"
                        .to_owned(),
                ));
                Ok(())
            }
            Err(error) => Err(error),
        }
    }
}

/// Where a fault of a relationship lies: its relationships part and the path of its element.
struct Place<'p> {
    /// The relationships part.
    part: &'p str,
    /// The path of the relationship's element.
    path: String,
}

impl Place<'_> {
    /// The finding of `kind` with `message` at this place.
    fn finding(&self, kind: PackageFindingKind, message: String) -> PackageFinding {
        PackageFinding::new(self.part, Some(self.path.clone()), kind, message)
    }
}

/// The path of the relationship at `index`, from 0, of the `count` relationships of a
/// relationships part: `Relationships/Relationship`, with `[N]` from 1 when the part has more
/// than one.
fn relationship_path(index: usize, count: usize) -> String {
    if count > 1 {
        format!("Relationships/Relationship[{}]", index.saturating_add(1))
    } else {
        "Relationships/Relationship".to_owned()
    }
}

/// The content types of a package: those of the `Default` elements by extension, in lower
/// case, and those of the `Override` elements by the key of their part.
#[derive(Debug, Default)]
struct ContentTypes {
    /// The content type of each extension.
    defaults: BTreeMap<String, String>,
    /// The content type of each part.
    overrides: BTreeMap<String, String>,
}

/// One element of the content types part.
enum ContentTypeEntry {
    /// A `Default`: an extension in lower case and its content type.
    Default(String, String),
    /// An `Override`: the key of a part and its content type.
    Override(String, String),
}

/// An entry of the content types part whose extension or part an earlier entry has.
struct Repeat {
    /// The path of the entry's element, such as `Types/Default[4]`.
    path: String,
    /// The entry: its extension or the key of its part.
    entry: ContentTypeEntry,
}

impl Repeat {
    /// The finding of the repeat in the content types part `part`.
    fn finding(self, part: &str) -> PackageFinding {
        let message = match self.entry {
            ContentTypeEntry::Default(extension, _) => format!(
                "an earlier Default of this part has the extension {extension}: keep one \
                 Default for each extension, and remove this one"
            ),
            ContentTypeEntry::Override(name, _) => format!(
                "an earlier Override of this part names the part /{name}: keep one Override \
                 for each part, and remove this one"
            ),
        };
        PackageFinding::new(
            part,
            Some(self.path),
            PackageFindingKind::DuplicateContentType,
            message,
        )
    }
}

impl ContentTypes {
    /// The content types of the content types part `bytes`, parsed within `limits`, and each
    /// entry whose extension or part an earlier entry has. Of two such entries, the first
    /// counts.
    fn read(bytes: &[u8], limits: &XmlLimits) -> Result<(Self, Vec<Repeat>), f_office_xml::Error> {
        let doc = Document::parse(bytes, limits)?;
        let root = doc.root()?;
        let mut types = Self::default();
        let mut repeats = Vec::new();
        let (mut defaults, mut overrides) = (0_usize, 0_usize);
        for id in doc.child_elements(root) {
            let (element, number) = if doc.is(id, CONTENT_TYPES_NS, "Default") {
                ("Default", &mut defaults)
            } else if doc.is(id, CONTENT_TYPES_NS, "Override") {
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

    /// The content type of the part `name`: its override, else the default of its extension.
    fn of(&self, name: &str) -> Option<&str> {
        (self.overrides.get(&key(name)))
            .or_else(|| self.defaults.get(&extension(name)))
            .map(String::as_str)
    }
}

/// The entry of the element `id` of a content types part, if it is a `Default` or an
/// `Override` with its attributes.
fn entry(doc: &Document, id: f_office_xml::NodeId) -> Option<ContentTypeEntry> {
    let content_type = doc.attribute(id, None, "ContentType")?.to_owned();
    if doc.is(id, CONTENT_TYPES_NS, "Default") {
        let extension = doc.attribute(id, None, "Extension")?;
        return Some(ContentTypeEntry::Default(
            extension.to_ascii_lowercase(),
            content_type,
        ));
    }
    if doc.is(id, CONTENT_TYPES_NS, "Override") {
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

/// The last segment of the relationship type that a part of `content_type` takes, when the
/// content type names a kind of part and `rel_type` is not one of the kind's types; none when
/// it fits or the kind is not known.
fn type_mismatch(rel_type: &str, content_type: &str) -> Option<&'static str> {
    let fitting = fitting_types(content_type)?;
    let last = rel_type.rsplit('/').next().unwrap_or(rel_type);
    if fitting.contains(&last) {
        None
    } else {
        fitting.first().copied()
    }
}

/// The last segments of the relationship types that target a part of `content_type`, when the
/// content type names a kind of part. Content types compare without case.
fn fitting_types(content_type: &str) -> Option<&'static [&'static str]> {
    let lower = content_type.to_ascii_lowercase();
    if lower.starts_with(PICTURE) {
        return Some(PICTURE_TYPES);
    }
    (KINDS.iter())
        .find(|(kind, _)| kind.eq_ignore_ascii_case(content_type))
        .map(|(_, types)| *types)
}

/// The part whose relationships the relationships part `name` holds, `""` for the package's
/// own: `word/document.xml` for `word/_rels/document.xml.rels`, in the case of `name`. None for
/// a name that is not in a `_rels` folder or does not end in `.rels`.
fn source_of(name: &str) -> Option<String> {
    let lower = name.to_ascii_lowercase();
    let stem_end = lower.strip_suffix(RELS)?.len();
    let folder = lower.rfind(RELS_FOLDER)?;
    let file = folder.saturating_add(RELS_FOLDER.len());
    let in_folder = !lower.get(file..)?.contains('/');
    let at_start = folder == 0 || lower.get(..folder)?.ends_with('/');
    if !(in_folder && at_start) {
        return None;
    }
    Some(format!(
        "{}{}",
        name.get(..folder)?,
        name.get(file..stem_end)?
    ))
}

/// `name` with each `%` and two hexadecimal digits replaced by the byte that they name, when
/// it holds one and the bytes are UTF-8.
fn percent_decoded(name: &str) -> Option<String> {
    if !name.contains('%') {
        return None;
    }
    let mut bytes = Vec::with_capacity(name.len());
    let mut rest = name.as_bytes();
    while let Some((&first, tail)) = rest.split_first() {
        let decoded = (first == b'%').then(|| tail.get(..2).and_then(hex_byte));
        if let Some(Some(byte)) = decoded {
            bytes.push(byte);
            rest = tail.get(2..).unwrap_or_default();
        } else {
            bytes.push(first);
            rest = tail;
        }
    }
    String::from_utf8(bytes).ok()
}

/// The byte of two hexadecimal digits; none when `digits` holds another character, such as the
/// sign that a number may start with.
fn hex_byte(digits: &[u8]) -> Option<u8> {
    if !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()
}

#[cfg(test)]
mod tests;
