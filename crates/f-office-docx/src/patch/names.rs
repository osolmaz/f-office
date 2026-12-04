//! The path of an element of an XML part (**Path**), from the part's root element, in the
//! form that a [`super::Path`] reads: each step a qualified name with a prefix that the root
//! element declares, and `[N]` only where the parent holds more than one element of that name.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use f_office_xml::{Document, Name, NodeId};

/// The paths of the elements of one XML part, with the place of each child element among its
/// siblings of the same name found once for each parent, so that the paths of many elements of
/// one part cost one walk of each parent's children.
#[non_exhaustive]
pub struct ElementPaths<'d> {
    /// The part.
    xml: &'d Document,
    /// Its root element.
    root: NodeId,
    /// The parents whose children have their places.
    parents: HashSet<NodeId>,
    /// Each child element of those parents, with its number from 1 among its siblings of the
    /// same name, and how many siblings have that name.
    of: HashMap<NodeId, (usize, usize)>,
}

impl<'d> ElementPaths<'d> {
    /// The paths of the elements of `xml`, whose root element is `root`.
    #[must_use]
    pub fn new(xml: &'d Document, root: NodeId) -> Self {
        Self {
            xml,
            root,
            parents: HashSet::new(),
            of: HashMap::new(),
        }
    }

    /// The path of the element at the end of `steps`, the elements below the root element down
    /// to it as [`Document::steps_to`] gives them, from the root element, such as
    /// `w:document/w:body/w:p[12]`. `None` for an element whose namespace the root element
    /// declares no prefix for.
    #[must_use]
    pub fn path(&mut self, steps: &[NodeId]) -> Option<String> {
        let (xml, root) = (self.xml, self.root);
        let mut path = step_name(xml, root, &xml.element(root)?.name)?;
        let mut parent = root;
        for &step in steps {
            let name = step_name(xml, root, &xml.element(step)?.name)?;
            let (number, count) = self.place(parent, step)?;
            path.push('/');
            path.push_str(&name);
            if count > 1 {
                // Writing to a String does not fail.
                let _ = write!(path, "[{number}]");
            }
            parent = step;
        }
        Some(path)
    }

    /// The number of `child` among the child elements of `parent` with its name, and how many
    /// have that name.
    fn place(&mut self, parent: NodeId, child: NodeId) -> Option<(usize, usize)> {
        let xml = self.xml;
        if self.parents.insert(parent) {
            let key = |id: NodeId| {
                xml.element(id).map(|element| {
                    let uri = element.name.namespace.map(|ns| xml.namespace_uri(ns));
                    (uri, element.name.local)
                })
            };
            let mut counts: HashMap<(Option<&str>, &str), usize> = HashMap::new();
            let mut numbered = Vec::new();
            for id in xml.child_elements(parent) {
                if let Some(key) = key(id) {
                    let count = counts.entry(key).or_default();
                    *count += 1;
                    numbered.push((id, key, *count));
                }
            }
            for (id, key, number) in numbered {
                let count = counts.get(&key).copied().unwrap_or(number);
                self.of.insert(id, (number, count));
            }
        }
        self.of.get(&child).copied()
    }
}

/// The name of a step to an element named `name`, as a path below `root` resolves it: with the
/// element's own prefix when the root element binds it to the element's namespace, else with
/// another prefix that the root element binds to it, and without a prefix for the root
/// element's default namespace, or for no namespace where the root element declares no default
/// namespace. `None` when no name fits.
fn step_name(xml: &Document, root: NodeId, name: &Name<'_>) -> Option<String> {
    let declared = |prefix: &str| xml.prefix_namespace(root, prefix);
    let uri = name.namespace.map(|ns| xml.namespace_uri(ns));
    let prefix = match (name.prefix, uri) {
        (_, None) => declared("").is_none().then(String::new)?,
        (Some(own), Some(uri)) if declared(own) == Some(uri) => own.to_owned(),
        (_, Some(uri)) if declared("") == Some(uri) => String::new(),
        (_, Some(uri)) => xml
            .namespaces_in_scope(root)
            .into_iter()
            .find(|(prefix, bound)| !prefix.is_empty() && bound == uri)
            .map(|(prefix, _)| prefix)?,
    };
    Some(if prefix.is_empty() {
        name.local.to_owned()
    } else {
        format!("{prefix}:{}", name.local)
    })
}
