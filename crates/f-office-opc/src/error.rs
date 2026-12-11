//! Why a package could not be read.

use std::fmt;

/// Why a package could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes are not a readable ZIP file.
    Zip(ZipFault),
    /// The bytes are an OLE compound file, which is no ZIP file: the form in which Word saves a
    /// document that is encrypted with a password, and a Word 97-2003 document.
    CompoundFile(CompoundFile),
    /// A limit in [`crate::Limits`] was broken.
    Limit(Limit),
    /// A relationships part is not valid XML.
    Xml(f_office_xml::Error),
    /// The content types part is not XML within the limits.
    ContentTypes(f_office_xml::Error),
    /// The package has no main document relationship.
    NoMainDocument,
}

/// The step of reading the ZIP file that failed. The ZIP reader's own error stays inside the
/// crate, so that no type of another crate reaches the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ZipFault {
    /// The bytes do not start as a ZIP file does.
    NotZip,
    /// The bytes start as a ZIP file, but the end of the archive or its central directory
    /// does not read, as in a file that is cut short.
    Archive,
    /// An entry of the central directory does not read.
    Entry,
    /// The name of an entry does not read.
    Name,
    /// The data of an entry does not read or does not decompress.
    Read,
}

/// What an OLE compound file holds, by the names of its streams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CompoundFile {
    /// A document that is encrypted with a password: the streams `EncryptionInfo` and
    /// `EncryptedPackage`, which hold the package encrypted.
    Encrypted,
    /// A Word 97-2003 document: the stream `WordDocument`.
    WordBinary,
    /// A compound file whose streams are neither.
    Other,
    /// A compound file whose header, allocation table or directory does not read.
    Corrupt,
}

/// A limit of [`crate::Limits`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Limit {
    /// The number of entries, [`crate::Limits::max_entries`].
    Entries,
    /// The size of a part, [`crate::Limits::max_part_size`].
    PartSize,
    /// The total size of the parts, [`crate::Limits::max_total_size`].
    TotalSize,
    /// The compression ratio of a large part, [`crate::Limits::max_ratio`].
    Ratio,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zip(ZipFault::NotZip) => f.write_str("not a ZIP package"),
            Self::Zip(fault) => write!(f, "corrupt ZIP package: {fault}"),
            Self::CompoundFile(kind) => write!(f, "{kind}"),
            Self::Limit(limit) => write!(f, "package breaks the limit on {limit}"),
            Self::Xml(_) => f.write_str("bad relationships part"),
            Self::ContentTypes(error) => write!(f, "bad content types part: {error}"),
            Self::NoMainDocument => f.write_str("package has no main document"),
        }
    }
}

impl fmt::Display for ZipFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotZip => "it does not start as a ZIP file",
            Self::Archive => "its central directory does not read, as when the file is cut short",
            Self::Entry => "an entry of its central directory does not read",
            Self::Name => "the name of an entry does not read",
            Self::Read => "the data of an entry does not read",
        })
    }
}

impl fmt::Display for CompoundFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Encrypted => {
                "the document is encrypted with a password (an OLE compound file that holds the \
                 encrypted package)"
            }
            Self::WordBinary => "a Word 97-2003 document (an OLE compound file), not a ZIP package",
            Self::Other => "an OLE compound file that holds no Word document, not a ZIP package",
            Self::Corrupt => "corrupt OLE compound file: its directory does not read",
        })
    }
}

impl fmt::Display for Limit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Entries => "the number of entries",
            Self::PartSize => "the size of a part",
            Self::TotalSize => "the total size",
            Self::Ratio => "the compression ratio",
        })
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Xml(error) | Self::ContentTypes(error) => Some(error),
            Self::Zip(_) | Self::CompoundFile(_) | Self::Limit(_) | Self::NoMainDocument => None,
        }
    }
}
