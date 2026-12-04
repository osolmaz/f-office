//! The schema layer of the package check: the faults of an XML part of an Office Open XML
//! package against the XML schemas of ECMA-376 Transitional, with markup compatibility
//! applied (ECMA-376 Part 3).
//!
//! [`check()`] reads one parsed part from its root element down. It checks the order and the
//! number of each element's children by the content model of its type, the elements and
//! attributes of the schemas' namespaces that a type does not declare, the attributes that it
//! requires, and the values of attributes and of text by their simple types. An element or
//! attribute of a namespace that the part declares ignorable, or of Word's own extensions, is
//! passed over, and `mc:AlternateContent` counts as the content of its `mc:Fallback`. A part
//! whose root element the schemas do not declare, such as a part of a Strict document or of
//! custom XML, has no findings.

mod automaton;
mod check;
mod model;
mod pattern;
#[rustfmt::skip]
mod tables;
mod values;

pub use check::check;

/// One fault of an XML part against the schemas.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct SchemaFinding {
    /// The path of the element where the fault lies, such as `w:document/w:body/w:p[3]/w:pPr`:
    /// the steps from the part's root element, each a name as the part writes it with `[N]`,
    /// from 1, when siblings share the name.
    pub path: String,
    /// What the fault is about.
    pub kind: SchemaFindingKind,
    /// What the rule that the fault breaks is about, in the usual prefixes of the namespaces
    /// whatever prefixes the part uses: for a child, the parent and the child, such as
    /// `w:pPr/w:jc`; for an attribute or its value, the element and the attribute, such as
    /// `w:jc/@w:val`; for the text of an element, the element; for an unknown namespace, its
    /// URI. Two findings of one kind and subject break the same rule.
    pub subject: String,
    /// What is wrong and how to fix it, in plain words.
    pub message: String,
}

/// What a fault of the schema layer is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum SchemaFindingKind {
    /// An element lacks a child that its content model requires.
    ChildMissing,
    /// A child stands after a sibling that its content model puts after it.
    ChildOrder,
    /// A child occurs more often than its content model allows.
    ChildRepeated,
    /// An element of the schemas' namespaces where the content model has no place for it.
    ChildUnexpected,
    /// Text in an element whose content does not allow text.
    TextUnexpected,
    /// An element lacks an attribute that its type requires.
    AttributeMissing,
    /// An attribute that the element's type does not declare, also one of a namespace that is
    /// neither one of the schemas nor ignorable.
    AttributeUnknown,
    /// A value of an attribute or of an element's text that its simple type does not allow.
    ValueInvalid,
    /// An element of a namespace that is neither one of the schemas nor ignorable, or such a
    /// namespace in the list of `mc:MustUnderstand`.
    NamespaceUnknown,
    /// A prefix in a list of markup compatibility, such as `mc:Ignorable`, that no namespace
    /// declaration binds.
    PrefixUndeclared,
    /// `mc:AlternateContent`, `mc:Choice` or `mc:Fallback` out of the form or the place that
    /// markup compatibility gives them.
    AlternateContent,
}

impl SchemaFindingKind {
    /// The kind's name, which stays the same across versions, such as `child-order`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ChildMissing => "child-missing",
            Self::ChildOrder => "child-order",
            Self::ChildRepeated => "child-repeated",
            Self::ChildUnexpected => "child-unexpected",
            Self::TextUnexpected => "text-unexpected",
            Self::AttributeMissing => "attribute-missing",
            Self::AttributeUnknown => "attribute-unknown",
            Self::ValueInvalid => "value-invalid",
            Self::NamespaceUnknown => "namespace-unknown",
            Self::PrefixUndeclared => "prefix-undeclared",
            Self::AlternateContent => "alternate-content",
        }
    }
}

#[cfg(test)]
mod tests;
