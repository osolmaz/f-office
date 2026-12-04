//! The form of the table of the schemas ([`crate::tables`]): the namespaces, the global
//! elements, the complex types and the simple types, which a generator writes from the schemas
//! and the check reads.

/// A namespace of the table, by its place in [`crate::tables::NAMESPACES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Ns(pub(crate) u8);

/// A namespace of the schemas: its URI and the prefix by which the check names its elements
/// and attributes in a finding's subject.
#[derive(Debug)]
pub(crate) struct Namespace {
    /// The namespace URI.
    pub(crate) uri: &'static str,
    /// The usual prefix of the namespace, such as `w`.
    pub(crate) prefix: &'static str,
}

/// A place in [`crate::tables::COMPLEX`].
pub(crate) type ComplexId = u16;

/// A place in [`crate::tables::SIMPLE`].
pub(crate) type SimpleId = u16;

/// The most times that a particle occurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Max {
    /// At most this many times.
    Bounded(u16),
    /// Any number of times.
    Unbounded,
}

/// A particle of a content model with the least and the most times that it occurs.
#[derive(Debug)]
pub(crate) struct Term {
    /// The particle.
    pub(crate) particle: Particle,
    /// The least times that it occurs.
    pub(crate) min: u16,
    /// The most times that it occurs.
    pub(crate) max: Max,
}

impl Term {
    /// The term of the element `local` of `ns` of the type `ty`, which occurs from `min` to
    /// `max` times.
    pub(crate) const fn el(
        ns: Option<Ns>,
        local: &'static str,
        ty: TypeRef,
        min: u16,
        max: Max,
    ) -> Self {
        let particle = Particle::Element(Decl { ns, local, ty });
        Self { particle, min, max }
    }

    /// The term of the sequence of `terms`.
    pub(crate) const fn seq(terms: &'static [Self], min: u16, max: Max) -> Self {
        let particle = Particle::Sequence(terms);
        Self { particle, min, max }
    }

    /// The term of the choice of `terms`.
    pub(crate) const fn choice(terms: &'static [Self], min: u16, max: Max) -> Self {
        let particle = Particle::Choice(terms);
        Self { particle, min, max }
    }

    /// The term of the all group of `terms`.
    pub(crate) const fn all(terms: &'static [Self], min: u16, max: Max) -> Self {
        let particle = Particle::All(terms);
        Self { particle, min, max }
    }

    /// The term of a wildcard of `namespaces`, read as `process` says.
    pub(crate) const fn any(namespaces: Namespaces, process: Process, min: u16, max: Max) -> Self {
        let particle = Particle::Any(Wildcard {
            namespaces,
            process,
        });
        Self { particle, min, max }
    }
}

/// A particle of a content model.
#[derive(Debug)]
pub(crate) enum Particle {
    /// One element.
    Element(Decl),
    /// Any element of the wildcard's namespaces.
    Any(Wildcard),
    /// The terms in their order.
    Sequence(&'static [Term]),
    /// One of the terms.
    Choice(&'static [Term]),
    /// The terms in any order, each at most once; only the whole content of a type.
    All(&'static [Term]),
}

/// An element declaration: the element's name and its type.
#[derive(Debug)]
pub(crate) struct Decl {
    /// The element's namespace: none for an element of no namespace.
    pub(crate) ns: Option<Ns>,
    /// The element's local name.
    pub(crate) local: &'static str,
    /// The element's type.
    pub(crate) ty: TypeRef,
}

/// The type of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeRef {
    /// A complex type: attributes and content.
    Complex(ComplexId),
    /// A simple type: text with no attributes.
    Simple(SimpleId),
    /// A type that the check does not read: any attributes and any content, such as the
    /// elements of Dublin Core, whose schemas the table lacks.
    Unchecked,
}

/// A wildcard of a content model.
#[derive(Debug)]
pub(crate) struct Wildcard {
    /// The namespaces of the elements that it allows.
    pub(crate) namespaces: Namespaces,
    /// How the check reads an element that it allows.
    pub(crate) process: Process,
}

/// The namespaces of a wildcard.
#[derive(Debug)]
pub(crate) enum Namespaces {
    /// Any namespace, or none.
    Any,
    /// These namespace URIs, where the empty URI stands for no namespace.
    Listed(&'static [&'static str]),
}

/// How the check reads an element that a wildcard allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Process {
    /// By its global declaration, which must exist.
    Strict,
    /// By its global declaration when one exists, else not at all.
    Lax,
    /// Not at all.
    Skip,
}

/// A complex type. The table names each in a comment: its name in the schemas, or for a type
/// without a name the name of the type or element that holds it and the element's name, such
/// as `CT_Foo/bar`.
#[derive(Debug)]
pub(crate) struct Complex {
    /// The attributes that the type declares, with those of its base type.
    pub(crate) attributes: &'static [Attr],
    /// What the type holds.
    pub(crate) content: Content,
}

/// What a complex type holds.
#[derive(Debug)]
pub(crate) enum Content {
    /// Neither elements nor text.
    Empty,
    /// Text of a simple type, and no elements.
    Text(SimpleId),
    /// Elements by a content model, and no text but white space.
    Elements(Term),
    /// Elements by a content model, with text between them.
    Mixed(Term),
}

/// An attribute declaration.
#[derive(Debug)]
pub(crate) struct Attr {
    /// The attribute's namespace: none for an attribute of no namespace.
    pub(crate) ns: Option<Ns>,
    /// The attribute's local name.
    pub(crate) local: &'static str,
    /// The attribute's type.
    pub(crate) ty: SimpleId,
    /// Whether an element of the type must have the attribute.
    pub(crate) required: bool,
}

impl Attr {
    /// The declaration of the optional attribute `local` of `ns` of the type `ty`.
    pub(crate) const fn optional(ns: Option<Ns>, local: &'static str, ty: SimpleId) -> Self {
        Self {
            ns,
            local,
            ty,
            required: false,
        }
    }

    /// The declaration of the required attribute `local` of `ns` of the type `ty`.
    pub(crate) const fn required(ns: Option<Ns>, local: &'static str, ty: SimpleId) -> Self {
        Self {
            ns,
            local,
            ty,
            required: true,
        }
    }
}

/// A simple type.
#[derive(Debug)]
pub(crate) struct Simple {
    /// The type's name in the schemas, such as `ST_Jc` or `xsd:boolean`, or for a type without
    /// a name the name of the type or attribute that holds it.
    pub(crate) name: &'static str,
    /// How the type is made.
    pub(crate) form: SimpleForm,
}

/// How a simple type is made.
#[derive(Debug)]
pub(crate) enum SimpleForm {
    /// A type of XML Schema itself.
    Builtin(Builtin),
    /// The values of the base type that the facets allow.
    Restriction {
        /// The base type.
        base: SimpleId,
        /// The facets.
        facets: &'static [Facet],
    },
    /// The values of any of the member types.
    Union(&'static [SimpleId]),
    /// A list of values of the item type, separated by white space.
    List(SimpleId),
}

/// A facet of a restriction.
#[derive(Debug)]
pub(crate) enum Facet {
    /// The value is one of these.
    Enumeration(&'static [&'static str]),
    /// The value matches one of these patterns, in the regular expressions of XML Schema.
    Pattern(&'static [&'static str]),
    /// The value is at least this.
    MinInclusive(Limit),
    /// The value is at most this.
    MaxInclusive(Limit),
    /// The value is more than this.
    MinExclusive(Limit),
    /// The value is less than this.
    MaxExclusive(Limit),
    /// The value has this length: characters for text, bytes for binary data and items for a
    /// list.
    Length(u32),
    /// The value has at least this length.
    MinLength(u32),
    /// The value has at most this length.
    MaxLength(u32),
}

/// The number of a facet that bounds a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Limit {
    /// A whole number.
    Integer(i64),
    /// A decimal or floating-point number.
    Decimal(f64),
}

/// A simple type of XML Schema itself that the schemas use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Builtin {
    /// Any text: `anySimpleType`, and the type of an attribute that names none.
    AnySimple,
    /// `string`.
    String,
    /// `token`.
    Token,
    /// `NCName`.
    NcName,
    /// `ID`.
    Id,
    /// `anyURI`.
    AnyUri,
    /// `language`, the type of `xml:lang`.
    Language,
    /// `boolean`.
    Boolean,
    /// `integer`.
    Integer,
    /// `nonNegativeInteger`.
    NonNegativeInteger,
    /// `positiveInteger`.
    PositiveInteger,
    /// `long`.
    Long,
    /// `int`.
    Int,
    /// `short`.
    Short,
    /// `byte`.
    Byte,
    /// `unsignedLong`.
    UnsignedLong,
    /// `unsignedInt`.
    UnsignedInt,
    /// `unsignedShort`.
    UnsignedShort,
    /// `unsignedByte`.
    UnsignedByte,
    /// `decimal`.
    Decimal,
    /// `double`.
    Double,
    /// `float`.
    Float,
    /// `hexBinary`.
    HexBinary,
    /// `base64Binary`.
    Base64Binary,
    /// `dateTime`.
    DateTime,
}
