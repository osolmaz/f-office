//! Tests of the package check: the findings of the layers, in order, with the severities that
//! each target's open outcomes give them.

use std::collections::BTreeMap;

use crate::configuration::Target;
use crate::profile::{OpenOutcome, OpenOutcomes};
use crate::testing::{Builder, CONTENT_TYPES, CONTENT_TYPES_PART, DOCUMENT, WordParts as _, docx};
use f_office_opc::Limits;

use super::{
    Finding, FindingKind, PackageCheck, PackageFindingKind, ReferenceFindingKind,
    SchemaFindingKind, Severity, severity,
};

/// A document whose paragraph has the style `style`, with a styles part that defines
/// `Heading1`, and the content types part when `typed`.
fn document(style: &str, typed: bool) -> Builder {
    let body = format!(r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr></w:p>"#);
    let builder = docx(&body).word_part(
        "s",
        "styles",
        "styles.xml",
        "styles",
        r#"<w:style w:type="paragraph" w:styleId="Heading1"/>"#,
    );
    if typed {
        builder.part(CONTENT_TYPES_PART, CONTENT_TYPES)
    } else {
        builder
    }
}

/// The findings of the package check of `builder`'s package for `target`.
fn findings(builder: Builder, target: Target) -> Vec<Finding> {
    let check = PackageCheck::of(target).unwrap();
    check
        .check(&builder.zip().unwrap(), &Limits::default())
        .unwrap()
}

#[test]
fn a_valid_document_has_no_finding() {
    for target in Target::all() {
        assert_eq!(findings(document("Heading1", true), target), [], "{target}");
    }
}

#[test]
fn gives_the_findings_of_the_package_layer_then_those_of_the_reference_layer() {
    for target in Target::all() {
        let found = findings(document("Missing", false), target);
        let kinds: Vec<(FindingKind, Severity)> = (found.iter())
            .map(|finding| (finding.kind, finding.severity))
            .collect();
        assert_eq!(
            kinds,
            [
                (
                    FindingKind::Package(PackageFindingKind::ContentTypesMissing),
                    Severity::Error
                ),
                (
                    FindingKind::Reference(ReferenceFindingKind::NoSuchStyle),
                    Severity::Warning
                ),
            ],
            "{target}"
        );
        let style = found.last().unwrap();
        assert_eq!(style.part, DOCUMENT);
        assert_eq!(
            style.path.as_deref(),
            Some("w:document/w:body/w:p/w:pPr/w:pStyle")
        );
        assert_eq!(
            style.to_string(),
            format!(
                "warning[no-such-style] {DOCUMENT} w:document/w:body/w:p/w:pPr/w:pStyle: {}",
                style.message
            )
        );
        assert!(
            style.message.starts_with(
                "w:pStyle names the style Missing, which word/styles.xml does not define: "
            ),
            "{}",
            style.message
        );
    }
}

#[test]
fn gives_a_finding_the_outcome_of_its_subject_else_that_of_its_kind() {
    let outcomes = OpenOutcomes {
        kinds: BTreeMap::from([
            ("child-order".to_owned(), OpenOutcome::Opens),
            ("target-missing".to_owned(), OpenOutcome::Refuses),
        ]),
        subjects: BTreeMap::from([(
            "child-order".to_owned(),
            BTreeMap::from([("w:pPr/w:jc".to_owned(), OpenOutcome::Refuses)]),
        )]),
    };
    let order = FindingKind::Schema(SchemaFindingKind::ChildOrder);
    let missing = FindingKind::Package(PackageFindingKind::TargetMissing);
    let style = FindingKind::Reference(ReferenceFindingKind::NoSuchStyle);
    let cases = [
        (order, Some("w:pPr/w:jc"), Severity::Error),
        (order, Some("w:pPr/w:spacing"), Severity::Warning),
        (order, None, Severity::Warning),
        (missing, Some("thumbnail"), Severity::Error),
        (style, None, Severity::Error),
    ];
    for (kind, subject, expected) in cases {
        assert_eq!(
            severity(&outcomes, kind, subject),
            expected,
            "{kind:?} {subject:?}"
        );
    }
    assert_eq!(Severity::Warning.name(), "warning");
    assert_eq!(order.name(), "child-order");
}

#[test]
fn the_open_outcomes_of_each_target_name_kinds_of_the_check() {
    let package = [
        PackageFindingKind::ContentTypesMissing,
        PackageFindingKind::NotXml,
        PackageFindingKind::NoContentType,
        PackageFindingKind::DuplicateContentType,
        PackageFindingKind::NoMainDocument,
        PackageFindingKind::TargetMissing,
        PackageFindingKind::DuplicateRelationshipId,
        PackageFindingKind::TargetTypeMismatch,
    ]
    .map(FindingKind::Package);
    let schema = [
        SchemaFindingKind::ChildMissing,
        SchemaFindingKind::ChildOrder,
        SchemaFindingKind::ChildRepeated,
        SchemaFindingKind::ChildUnexpected,
        SchemaFindingKind::TextUnexpected,
        SchemaFindingKind::AttributeMissing,
        SchemaFindingKind::AttributeUnknown,
        SchemaFindingKind::ValueInvalid,
        SchemaFindingKind::NamespaceUnknown,
        SchemaFindingKind::PrefixUndeclared,
        SchemaFindingKind::AlternateContent,
    ]
    .map(FindingKind::Schema);
    let reference = [
        ReferenceFindingKind::NotXml,
        ReferenceFindingKind::NoSuchRelationship,
        ReferenceFindingKind::RelationshipTypeMismatch,
        ReferenceFindingKind::NoSuchComment,
        ReferenceFindingKind::CommentRangeUnpaired,
        ReferenceFindingKind::NoSuchNumbering,
        ReferenceFindingKind::NoSuchStyle,
        ReferenceFindingKind::DuplicateDrawingId,
        ReferenceFindingKind::DuplicateBookmarkId,
    ]
    .map(FindingKind::Reference);
    let names: Vec<&str> = (package.iter().chain(&schema).chain(&reference))
        .map(|kind| kind.name())
        .collect();
    for target in Target::all() {
        let outcomes = crate::profile::open_outcomes(target).unwrap();
        for kind in outcomes.kinds.keys().chain(outcomes.subjects.keys()) {
            assert!(names.contains(&kind.as_str()), "{target}: {kind}");
        }
    }
}

#[test]
fn fails_on_bytes_that_are_no_package() {
    for target in Target::all() {
        let check = PackageCheck::of(target).unwrap();
        let failed = check.check(b"not a package", &Limits::default());
        assert!(failed.is_err(), "{target}: {failed:?}");
    }
}
