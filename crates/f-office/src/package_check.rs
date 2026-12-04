//! The package check of a DOCX file (**Package check**): the faults that it finds in the file,
//! each a finding (**Finding**) with its part, the path of its element, its kind, its severity
//! and a message that says how to fix it. The check reads the package, the XML of each part
//! against the schemas of ECMA-376 Transitional, and the references between the parts. The
//! severity of a finding is what the target's Word does with a file that has the fault.

pub use f_office_docx::package_check::{
    Finding, FindingKind, PackageFindingKind, ReferenceFindingKind, SchemaFindingKind, Severity,
};

use f_office_docx::package_check::PackageCheck;

use crate::{Error, Limits, Target};

/// The findings of the package check of the DOCX file `docx` for `target`, read within
/// `limits`: those of the package layer, then those of the schema layer, then those of the
/// reference layer, each in the order of the parts and of their elements. A file without a
/// finding has none of the faults that the layers look for.
///
/// # Errors
///
/// Returns [`Error::Configuration`] when the target's profile does not read, and
/// [`Error::Package`] when the bytes are not a ZIP package, or when a part that the check reads
/// does not decompress or breaks a limit.
pub fn check(docx: &[u8], target: Target, limits: &Limits) -> Result<Vec<Finding>, Error> {
    PackageCheck::of(target)
        .map_err(Error::Configuration)?
        .check(docx, limits)
        .map_err(Error::Package)
}
