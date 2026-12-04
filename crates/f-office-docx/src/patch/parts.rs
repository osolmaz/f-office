//! The parts besides the one that an operation names, which comments, pictures and whole
//! parts change or add: the relationships parts, the content types, the comments part and the
//! picture files, with the IDs that the new comments, relationships and drawings take.
//!
//! A new element goes last in its part's root element, so that it changes no byte of the part
//! before it; a new part comes with its content type and, when the operation gives one, its
//! relationship; a removed part takes its content type override and the relationships to it
//! along. The relationship types take the base of the package's own relationship of the main
//! document, Transitional or Strict (ECMA-376 Part 1, 9.1, and the Strict namespaces of Part 1,
//! 8.1).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use f_office_opc::{Package, Relationship, relationships_part};
use f_office_xml::{Document, Limits as XmlLimits, NodeId};

use super::build::{escaped, insert_last, run_text};
use super::kinds::Kind;
use super::{Comment, ImageFile, NewRelationship, PatchError, PatchFault, Splice, WholePartFault};
use crate::ns::{self, W, WP};

/// The relationships namespace of the Open Packaging Conventions (ECMA-376 Part 2, 9.3).
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// The name of the content types part (ECMA-376 Part 2, 10.1.2).
const CONTENT_TYPES: &str = "[Content_Types].xml";

/// The content type of a relationships part (ECMA-376 Part 2, 9.3).
const RELATIONSHIPS_TYPE: &str = "application/vnd.openxmlformats-package.relationships+xml";

/// The content type of a comments part (ECMA-376 Part 1, 11.3.2).
const COMMENTS_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml";

/// The end of the type of the package relationship of the main document part, after the base
/// that the other relationship types share.
const OFFICE_DOCUMENT: &str = "officeDocument";

/// The base of the Transitional relationship types (ECMA-376 Part 1, 15.2).
const TRANSITIONAL_TYPES: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";

/// The start of the Strict namespaces and relationship types.
const STRICT: &str = "http://purl.oclc.org/ooxml/";

/// The relationship type of a comments part, after the base.
const COMMENTS: &str = "comments";

/// The relationship type of an image, after the base.
const IMAGE: &str = "image";

/// The start of the name of a new relationship ID.
const RELATIONSHIP_ID: &str = "rId";

/// A new part that comments and pictures add: the index of the operation that first needs it,
/// its name and its bytes.
pub(super) struct NewPart {
    pub(super) edit: usize,
    pub(super) name: String,
    pub(super) data: Vec<u8>,
}

/// A new comment: the index of its operation, its ID and the comment.
struct NewComment {
    edit: usize,
    id: i64,
    comment: Comment,
}

/// A new relationship: the index of its operation, its source part (empty for the package), its
/// ID, its type after the base, and its target relative to the source's folder.
struct Added {
    edit: usize,
    source: String,
    id: String,
    kind: &'static str,
    target: String,
}

/// The comments part: the one that the main document part has, or a new one.
enum CommentsPart {
    /// The part that the main document part's relationship names, with its bytes.
    Held { name: String, bytes: Vec<u8> },
    /// A new part of this name.
    New { name: String },
}

/// What the comments, the pictures and the whole parts of a list change in other parts.
pub(super) struct Additions<'a> {
    package: &'a Package,
    limits: &'a XmlLimits,
    /// The main document part's name.
    main: &'a str,
    /// The base of the package's relationship types.
    types: String,
    /// Whether the package is Strict, whose new XML takes the Strict namespaces.
    strict: bool,
    relationships: Vec<Added>,
    /// The relationship IDs that each source part takes, by the source, read on first use.
    taken_ids: HashMap<String, HashSet<String>>,
    /// The new defaults of the content types: the index of the operation, the extension and
    /// the type.
    defaults: Vec<(usize, String, &'static str)>,
    /// The new overrides of the content types: the index of the operation, the part and the
    /// type.
    overrides: Vec<(usize, String, &'static str)>,
    /// The defaults of the content types part, by their extension in lower case, read on first
    /// use.
    held_defaults: Option<Vec<(String, String)>>,
    comments: Vec<NewComment>,
    comments_part: Option<CommentsPart>,
    next_comment: Option<i64>,
    next_drawing: Option<u64>,
    pictures: Vec<NewPart>,
    /// The names of the parts that the list adds as a whole.
    reserved: Vec<String>,
    /// The splices that removed parts make in other parts.
    removals: Vec<(String, Splice)>,
}

impl<'a> Additions<'a> {
    /// The additions of a list whose main document part is `main`.
    pub(super) fn new(package: &'a Package, main: &'a str, limits: &'a XmlLimits) -> Self {
        let types = package
            .relationships("")
            .ok()
            .and_then(|part| Relationship::by_type(&part.relationships, "/officeDocument"))
            .and_then(|rel| rel.rel_type.strip_suffix(OFFICE_DOCUMENT))
            .unwrap_or(TRANSITIONAL_TYPES)
            .to_owned();
        Self {
            package,
            limits,
            main,
            strict: types.starts_with(STRICT),
            types,
            relationships: Vec::new(),
            taken_ids: HashMap::new(),
            defaults: Vec::new(),
            overrides: Vec::new(),
            held_defaults: None,
            comments: Vec::new(),
            comments_part: None,
            next_comment: None,
            next_drawing: None,
            pictures: Vec::new(),
            reserved: Vec::new(),
            removals: Vec::new(),
        }
    }

    /// The namespace URI that new XML of the package writes for the Transitional namespace
    /// `namespace`: its Strict spelling in a Strict package.
    pub(super) fn namespace(&self, namespace: &'static str) -> &'static str {
        if !self.strict {
            return namespace;
        }
        ns::STRICT_ALIASES
            .iter()
            .find(|(_, transitional)| *transitional == namespace)
            .map_or(namespace, |(strict, _)| strict)
    }

    /// Keeps the name `name` of a part that the list adds as a whole from the names that new
    /// pictures and comments parts take.
    pub(super) fn reserve_name(&mut self, name: &str) {
        self.reserved.push(name.to_owned());
    }

    /// Adds the comment `comment` of the operation `edit`, and gives its ID: one more than the
    /// largest ID of the comments part and of the comment marks of `main`, the main document
    /// part.
    pub(super) fn comment(
        &mut self,
        edit: usize,
        main: &Document,
        comment: &Comment,
    ) -> Result<i64, PatchFault> {
        if self.comments_part.is_none() {
            self.comments_part = Some(self.find_comments_part(edit)?);
        }
        let id = match self.next_comment {
            Some(id) => id,
            None => self.first_comment_id(main)?,
        };
        self.next_comment = Some(id.checked_add(1).ok_or(PatchFault::NoFreeId("comment"))?);
        self.comments.push(NewComment {
            edit,
            id,
            comment: comment.clone(),
        });
        Ok(id)
    }

    /// The comments part that the main document part has, or a new one with its relationship
    /// and its content type, for the operation `edit`.
    fn find_comments_part(&mut self, edit: usize) -> Result<CommentsPart, PatchFault> {
        let held = self
            .package
            .relationships(self.main)
            .ok()
            .and_then(|part| Relationship::by_type(&part.relationships, ns::REL_COMMENTS))
            .filter(|rel| !rel.external)
            .map(|rel| rel.target.clone());
        if let Some(name) = held {
            let bytes = self
                .package
                .part(&name)
                .ok_or_else(|| PatchFault::Part {
                    part: name.clone(),
                    why: "the package does not hold it".to_owned(),
                })?
                .to_vec();
            return Ok(CommentsPart::Held { name, bytes });
        }
        let name = self.unused_name("comments", ".xml");
        let main = self.main.to_owned();
        self.relationship(edit, &main, COMMENTS, &name, None)?;
        self.overrides
            .push((edit, format!("/{name}"), COMMENTS_TYPE));
        Ok(CommentsPart::New { name })
    }

    /// One more than the largest comment ID of the comments part and of `main`, or 0.
    fn first_comment_id(&self, main: &Document) -> Result<i64, PatchFault> {
        let mut largest: Option<i64> = None;
        let mut take = |doc: &Document, locals: &[&str]| {
            for node in elements(doc) {
                if locals.iter().any(|local| doc.is(node, W, local))
                    && let Some(id) = doc
                        .attribute(node, Some(W), "id")
                        .and_then(|id| id.trim().parse::<i64>().ok())
                {
                    largest = Some(largest.map_or(id, |seen| seen.max(id)));
                }
            }
        };
        take(
            main,
            &["commentRangeStart", "commentRangeEnd", "commentReference"],
        );
        if let Some(CommentsPart::Held { name, bytes }) = &self.comments_part {
            let doc = self.parse(name, bytes)?;
            take(&doc, &["comment"]);
        }
        largest.map_or(Ok(0), |id| {
            id.checked_add(1).ok_or(PatchFault::NoFreeId("comment"))
        })
    }

    /// Adds the picture file of the operation `edit`, with its relationship and its content
    /// type, and gives the relationship's ID, the ID of its drawing and the file's name.
    pub(super) fn picture(
        &mut self,
        edit: usize,
        main: &Document,
        image: &ImageFile,
    ) -> Result<(String, u64, String), PatchFault> {
        let (extension, content_type) = image.extension_and_type();
        let name = self.unused_name("media/image", &format!(".{extension}"));
        let source = self.main.to_owned();
        let id = self.relationship(edit, &source, IMAGE, &name, None)?;
        self.default_type(edit, &name, content_type);
        let drawing = match self.next_drawing {
            Some(id) => id,
            None => self.first_drawing_id(main),
        };
        self.next_drawing = Some(
            drawing
                .checked_add(1)
                .ok_or(PatchFault::NoFreeId("drawing"))?,
        );
        let file = name.rsplit('/').next().unwrap_or(&name).to_owned();
        self.pictures.push(NewPart {
            edit,
            name,
            data: image.data().to_vec(),
        });
        Ok((id, drawing, file))
    }

    /// One more than the largest drawing ID (`wp:docPr`) of the main document part `main` and
    /// of the parts that its relationships name, or 1.
    fn first_drawing_id(&self, main: &Document) -> u64 {
        let mut largest = drawing_ids(main).max();
        let related: Vec<String> = self
            .package
            .relationships(self.main)
            .map_or_default(|part| {
                part.relationships
                    .iter()
                    .filter(|rel| !rel.external && is_xml_name(&rel.target))
                    .map(|rel| rel.target.clone())
                    .collect()
            });
        for name in related {
            let parsed = self.package.part(&name).and_then(|bytes| {
                Document::parse_with_aliases(bytes, self.limits, ns::STRICT_ALIASES).ok()
            });
            if let Some(doc) = parsed {
                largest = largest.max(drawing_ids(&doc).max());
            }
        }
        largest.map_or(1, |id| id.saturating_add(1))
    }

    /// Adds the content type of the new part `name` of the kind `kind`, for the operation
    /// `edit`.
    pub(super) fn content_type(&mut self, edit: usize, name: &str, kind: Kind) {
        if kind.binary {
            self.default_type(edit, name, kind.content_type);
        } else {
            self.overrides
                .push((edit, format!("/{name}"), kind.content_type));
        }
    }

    /// Gives the new binary part `name` the content type `content_type`: by the default of its
    /// extension when the content types have it or can take it, else by an override.
    fn default_type(&mut self, edit: usize, name: &str, content_type: &'static str) {
        let extension = name
            .rsplit('/')
            .next()
            .and_then(|file| file.rsplit_once('.'))
            .map_or_default(|(_, extension)| extension.to_ascii_lowercase());
        if extension.is_empty() {
            self.overrides
                .push((edit, format!("/{name}"), content_type));
            return;
        }
        let held = self
            .held_defaults()
            .iter()
            .find(|(known, _)| *known == extension)
            .map(|(_, held)| held.clone());
        let added = self
            .defaults
            .iter()
            .find(|(_, known, _)| *known == extension)
            .map(|(_, _, added)| (*added).to_owned());
        match held.or(added) {
            Some(known) if known.eq_ignore_ascii_case(content_type) => {}
            Some(_) => self
                .overrides
                .push((edit, format!("/{name}"), content_type)),
            None => self.defaults.push((edit, extension, content_type)),
        }
    }

    /// The defaults of the content types part.
    fn held_defaults(&mut self) -> &[(String, String)] {
        if self.held_defaults.is_none() {
            let found = self
                .package
                .part(CONTENT_TYPES)
                .and_then(|bytes| Document::parse(bytes, self.limits).ok())
                .map_or_default(|doc| {
                    let Ok(root) = doc.root() else {
                        return Vec::new();
                    };
                    doc.child_elements(root)
                        .filter_map(|node| {
                            Some((
                                doc.attribute(node, None, "Extension")?.to_ascii_lowercase(),
                                doc.attribute(node, None, "ContentType")?.to_owned(),
                            ))
                        })
                        .collect()
                });
            self.held_defaults = Some(found);
        }
        self.held_defaults.as_deref().unwrap_or_default()
    }

    /// Adds the relationship `rel` of the operation `edit` to the new part `name`, whose type
    /// ends in `kind`.
    pub(super) fn relationship_of_part(
        &mut self,
        edit: usize,
        rel: &NewRelationship,
        kind: &'static str,
        name: &str,
    ) -> Result<(), PatchFault> {
        let from = rel.from.strip_prefix('/').unwrap_or(&rel.from);
        let source = if from.is_empty() {
            String::new()
        } else {
            self.package
                .part_name(from)
                .map(str::to_owned)
                .ok_or_else(|| {
                    PatchFault::WholePart(WholePartFault::NoRelationshipSource(rel.from.clone()))
                })?
        };
        self.relationship(edit, &source, kind, name, Some(&rel.id))?;
        Ok(())
    }

    /// Adds a relationship of the part `source`, or of the package when it is empty, of the
    /// type `kind` after the base to the part `name`, for the operation `edit`, and gives its
    /// ID: `id` when it is given, or else `rId` and the first number from one more than the
    /// count of the IDs that the part and the list take that no ID takes.
    fn relationship(
        &mut self,
        edit: usize,
        source: &str,
        kind: &'static str,
        name: &str,
        id: Option<&str>,
    ) -> Result<String, PatchFault> {
        let package = self.package;
        let taken = self.taken_ids.entry(source.to_owned()).or_insert_with(|| {
            package.relationships(source).map_or_default(|part| {
                part.relationships
                    .iter()
                    .map(|rel| rel.id.clone())
                    .collect()
            })
        });
        let id = if let Some(id) = id {
            if id.is_empty() || taken.contains(id) {
                return Err(PatchFault::WholePart(WholePartFault::RelationshipIdTaken(
                    id.to_owned(),
                )));
            }
            id.to_owned()
        } else {
            let mut number = taken.len() + 1;
            loop {
                let id = format!("{RELATIONSHIP_ID}{number}");
                if !taken.contains(&id) {
                    break id;
                }
                number += 1;
            }
        };
        taken.insert(id.clone());
        let folder = source
            .rfind('/')
            .map_or("", |at| source.get(..=at).unwrap_or_default());
        let target = name
            .strip_prefix(folder)
            .map_or_else(|| format!("/{name}"), str::to_owned);
        self.relationships.push(Added {
            edit,
            source: source.to_owned(),
            id: id.clone(),
            kind,
            target,
        });
        Ok(id)
    }

    /// Takes the content type override of the part `name` and the relationships to it out of
    /// the package, for the operation `edit` that removes it.
    pub(super) fn remove_part(&mut self, edit: usize, name: &str) -> Result<(), PatchFault> {
        if let Some(types) = self.package.part_name(CONTENT_TYPES) {
            let bytes = self.package.part(types).unwrap_or_default();
            let doc = self.parse(types, bytes)?;
            let (root, _) = root_and_prefix(&doc, types)?;
            let part_name = format!("/{name}");
            for node in doc.child_elements(root) {
                if doc
                    .attribute(node, None, "PartName")
                    .is_some_and(|held| held.eq_ignore_ascii_case(&part_name))
                {
                    let span = doc.span(node).map_err(|error| part_fault(types, &error))?;
                    self.removals
                        .push((types.to_owned(), Splice::new(edit, span, String::new())));
                }
            }
        }
        let own = relationships_part(name);
        let sources: Vec<String> = self
            .package
            .part_names()
            .filter_map(source_of_relationships)
            .filter(|source| !source.eq_ignore_ascii_case(name))
            .collect();
        for source in sources {
            let Ok(relationships) = self.package.relationships(&source) else {
                continue;
            };
            let ids: Vec<String> = relationships
                .relationships
                .iter()
                .filter(|rel| !rel.external && rel.target.eq_ignore_ascii_case(name))
                .map(|rel| rel.id.clone())
                .collect();
            if ids.is_empty() || relationships.name.eq_ignore_ascii_case(&own) {
                continue;
            }
            let held = relationships.name.clone();
            let bytes = self.package.part(&held).unwrap_or_default();
            let doc = self.parse(&held, bytes)?;
            let (root, _) = root_and_prefix(&doc, &held)?;
            for node in doc.child_elements(root) {
                if doc
                    .attribute(node, None, "Id")
                    .is_some_and(|id| ids.iter().any(|gone| gone == id))
                {
                    let span = doc.span(node).map_err(|error| part_fault(&held, &error))?;
                    self.removals
                        .push((held.clone(), Splice::new(edit, span, String::new())));
                }
            }
        }
        Ok(())
    }

    /// The first name `{folder}{stem}{N}{extension}`, or `{folder}{stem}{extension}` for a
    /// comments part, in the folder of the main document part, that the package does not hold
    /// and that no new part of the list takes. The package and the list hold fewer parts than
    /// numbers, so one is free.
    fn unused_name(&self, stem: &str, extension: &str) -> String {
        let folder = self
            .main
            .rfind('/')
            .map_or("", |at| self.main.get(..=at).unwrap_or_default());
        let taken = |name: &str| {
            self.package.part_name(name).is_some()
                || self
                    .pictures
                    .iter()
                    .any(|part| part.name.eq_ignore_ascii_case(name))
                || self
                    .reserved
                    .iter()
                    .any(|reserved| reserved.eq_ignore_ascii_case(name))
        };
        let plain = format!("{folder}{stem}{extension}");
        if stem == "comments" && !taken(&plain) {
            return plain;
        }
        let names =
            self.package.part_names().count() + self.pictures.len() + self.reserved.len() + 1;
        (1..=names)
            .map(|number| format!("{folder}{stem}{number}{extension}"))
            .find(|name| !taken(name))
            .unwrap_or(plain)
    }

    /// The part `name`, parsed.
    fn parse(&self, name: &str, bytes: &[u8]) -> Result<Document, PatchFault> {
        Document::parse(bytes, self.limits).map_err(|error| PatchFault::Part {
            part: name.to_owned(),
            why: error.to_string(),
        })
    }

    /// The splices of the other parts, and the new parts.
    pub(super) fn finish(self) -> Result<Changes, PatchError> {
        let mut splices = self.removals.clone();
        let mut parts = Vec::new();
        self.finish_comments(&mut splices, &mut parts)?;
        let new_relationships = self.finish_relationships(&mut splices, &mut parts)?;
        self.finish_content_types(&mut splices, new_relationships)?;
        parts.extend(self.pictures);
        Ok((splices, parts))
    }

    fn finish_comments(
        &self,
        splices: &mut Vec<(String, Splice)>,
        parts: &mut Vec<NewPart>,
    ) -> Result<(), PatchError> {
        let Some(first) = self.comments.first().map(|comment| comment.edit) else {
            return Ok(());
        };
        let at = fault_at(first);
        match &self.comments_part {
            Some(CommentsPart::Held { name, bytes }) => {
                let doc = self.parse(name, bytes).map_err(at)?;
                let (root, w) = root_and_prefix(&doc, name).map_err(at)?;
                let w = w.ok_or(PatchFault::NoPrefix).map_err(at)?;
                let xml: String = self.comments.iter().map(|c| comment_xml(&w, c)).collect();
                let span = doc
                    .span(root)
                    .map_err(|error| at(part_fault(name, &error)))?;
                let (range, xml) = insert_last(bytes, span, &xml);
                splices.push((name.clone(), Splice::new(first, range, xml)));
            }
            Some(CommentsPart::New { name }) => {
                let xml: String = self.comments.iter().map(|c| comment_xml("w", c)).collect();
                parts.push(NewPart {
                    edit: first,
                    name: name.clone(),
                    data: format!(
                        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>{}<w:comments xmlns:w="{}">{xml}</w:comments>"#,
                        "\r\n",
                        self.namespace(W)
                    )
                    .into_bytes(),
                });
            }
            None => {}
        }
        Ok(())
    }

    /// Adds the new relationships, each to the relationships part of its source, and gives the
    /// index of the first operation that made a new relationships part, if one did.
    fn finish_relationships(
        &self,
        splices: &mut Vec<(String, Splice)>,
        parts: &mut Vec<NewPart>,
    ) -> Result<Option<usize>, PatchError> {
        let mut sources: Vec<&str> = Vec::new();
        for rel in &self.relationships {
            if !sources.contains(&rel.source.as_str()) {
                sources.push(&rel.source);
            }
        }
        let mut new_part = None;
        for source in sources {
            let added: Vec<&Added> = self
                .relationships
                .iter()
                .filter(|rel| rel.source == source)
                .collect();
            let Some(first) = added.first().map(|rel| rel.edit) else {
                continue;
            };
            let at = fault_at(first);
            let held = self
                .package
                .relationships(source)
                .map_or_default(|part| part.name.clone());
            let element = |prefix: &Option<String>, rel: &Added| {
                let name = qualified(prefix.as_deref(), "Relationship");
                format!(
                    r#"<{name} Id="{}" Type="{}{}" Target="{}"/>"#,
                    escaped(&rel.id),
                    escaped(&self.types),
                    rel.kind,
                    escaped(&rel.target)
                )
            };
            if held.is_empty() {
                let xml: String = added.iter().map(|rel| element(&None, rel)).collect();
                parts.push(NewPart {
                    edit: first,
                    name: relationships_part(source),
                    data: format!(
                        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>{}<Relationships xmlns="{RELATIONSHIPS}">{xml}</Relationships>"#,
                        "\r\n"
                    )
                    .into_bytes(),
                });
                new_part = Some(new_part.map_or(first, |seen: usize| seen.min(first)));
                continue;
            }
            let bytes = self.package.part(&held).ok_or_else(|| {
                at(PatchFault::Part {
                    part: held.clone(),
                    why: "the package does not hold it".to_owned(),
                })
            })?;
            let doc = self.parse(&held, bytes).map_err(at)?;
            let (root, prefix) = root_and_prefix(&doc, &held).map_err(at)?;
            let xml: String = added.iter().map(|rel| element(&prefix, rel)).collect();
            let span = doc
                .span(root)
                .map_err(|error| at(part_fault(&held, &error)))?;
            let (range, xml) = insert_last(bytes, span, &xml);
            splices.push((held, Splice::new(first, range, xml)));
        }
        Ok(new_part)
    }

    /// Adds the new content types: a default for each new extension, and for a new
    /// relationships part, of the operation `new_relationships`; an override for each new part
    /// that needs one.
    fn finish_content_types(
        &self,
        splices: &mut Vec<(String, Splice)>,
        new_relationships: Option<usize>,
    ) -> Result<(), PatchError> {
        let first = self
            .defaults
            .iter()
            .map(|(edit, _, _)| *edit)
            .chain(self.overrides.iter().map(|(edit, _, _)| *edit))
            .chain(new_relationships)
            .min();
        let Some(first) = first else {
            return Ok(());
        };
        let at = fault_at(first);
        let name = self
            .package
            .part_name(CONTENT_TYPES)
            .ok_or_else(|| {
                at(PatchFault::Part {
                    part: CONTENT_TYPES.to_owned(),
                    why: "the package does not hold it".to_owned(),
                })
            })?
            .to_owned();
        let bytes = self.package.part(&name).unwrap_or_default();
        let doc = self.parse(&name, bytes).map_err(at)?;
        let (root, prefix) = root_and_prefix(&doc, &name).map_err(at)?;
        let held: Vec<String> = doc
            .child_elements(root)
            .filter_map(|node| doc.attribute(node, None, "Extension"))
            .map(str::to_ascii_lowercase)
            .collect();
        let mut defaults: Vec<(&str, &str)> = self
            .defaults
            .iter()
            .map(|(_, extension, kind)| (extension.as_str(), *kind))
            .collect();
        if new_relationships.is_some() {
            defaults.push(("rels", RELATIONSHIPS_TYPE));
        }
        let default = qualified(prefix.as_deref(), "Default");
        let mut xml = String::new();
        let mut written: Vec<&str> = Vec::new();
        for (extension, kind) in defaults
            .iter()
            .filter(|(extension, _)| !held.iter().any(|known| known == extension))
        {
            if written.contains(extension) {
                continue;
            }
            written.push(extension);
            let _ = write!(
                xml,
                r#"<{default} Extension="{}" ContentType="{kind}"/>"#,
                escaped(extension)
            );
        }
        let overriding = qualified(prefix.as_deref(), "Override");
        for (_, part, kind) in &self.overrides {
            let _ = write!(
                xml,
                r#"<{overriding} PartName="{}" ContentType="{kind}"/>"#,
                escaped(part)
            );
        }
        if xml.is_empty() {
            return Ok(());
        }
        let span = doc
            .span(root)
            .map_err(|error| at(part_fault(&name, &error)))?;
        let (range, xml) = insert_last(bytes, span, &xml);
        splices.push((name, Splice::new(first, range, xml)));
        Ok(())
    }
}

/// The splices of the other parts, each with its part's name, and the new parts.
type Changes = (Vec<(String, Splice)>, Vec<NewPart>);

/// The error of a fault for the operation `edit`, the first operation that the part changes.
fn fault_at(edit: usize) -> impl Fn(PatchFault) -> PatchError + Copy {
    move |fault| PatchError {
        edit: Some(edit),
        fault,
    }
}

/// The XML of a new comment with the prefix `w`: one paragraph with the comment's mark and its
/// text (ECMA-376 Part 1, 17.13.4.2).
fn comment_xml(w: &str, new: &NewComment) -> String {
    let comment = &new.comment;
    let text = if comment.value.is_empty() {
        String::new()
    } else {
        format!("<{w}:r>{}</{w}:r>", run_text(w, &comment.value))
    };
    let mut attributes = format!(
        r#"{w}:id="{}" {w}:author="{}""#,
        new.id,
        escaped(&comment.author)
    );
    if let Some(date) = &comment.date {
        let _ = write!(attributes, r#" {w}:date="{}""#, escaped(date));
    }
    if let Some(initials) = &comment.initials {
        let _ = write!(attributes, r#" {w}:initials="{}""#, escaped(initials));
    }
    format!(
        r"<{w}:comment {attributes}><{w}:p><{w}:r><{w}:annotationRef/></{w}:r>{text}</{w}:p></{w}:comment>"
    )
}

/// The root element of the part `name` and its prefix.
fn root_and_prefix(doc: &Document, name: &str) -> Result<(NodeId, Option<String>), PatchFault> {
    let root = doc.root().map_err(|error| part_fault(name, &error))?;
    let prefix = doc
        .element(root)
        .and_then(|element| element.name.prefix.map(str::to_owned));
    Ok((root, prefix))
}

/// The fault of the part `name` that does not read.
fn part_fault(name: &str, error: &f_office_xml::Error) -> PatchFault {
    PatchFault::Part {
        part: name.to_owned(),
        why: error.to_string(),
    }
}

/// The name `local` with `prefix`, if any.
fn qualified(prefix: Option<&str>, local: &str) -> String {
    prefix.map_or_else(|| local.to_owned(), |prefix| format!("{prefix}:{local}"))
}

/// Whether the part `name` is an XML part by its extension.
fn is_xml_name(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("xml"))
}

/// The source part of the relationships part `name`, empty for the package's: the part whose
/// name is the folder before `_rels/` and the file name without `.rels`.
fn source_of_relationships(name: &str) -> Option<String> {
    let file = name.strip_suffix(".rels")?;
    let (folder, file) = file.rsplit_once("_rels/")?;
    if folder.is_empty() && file.is_empty() {
        return Some(String::new());
    }
    Some(format!("{folder}{file}"))
}

/// Every element of `doc`.
fn elements(doc: &Document) -> Vec<NodeId> {
    let mut found = Vec::new();
    let mut stack: Vec<NodeId> = doc.root().into_iter().collect();
    while let Some(node) = stack.pop() {
        found.push(node);
        stack.extend(doc.child_elements(node));
    }
    found
}

/// The IDs of the drawings (`wp:docPr`) of `doc`.
fn drawing_ids(doc: &Document) -> impl Iterator<Item = u64> + '_ {
    elements(doc)
        .into_iter()
        .filter(|&node| doc.is(node, WP, "docPr"))
        .filter_map(|node| doc.attribute(node, None, "id"))
        .filter_map(|id| id.trim().parse::<u64>().ok())
}
