//! The file store of the base tools (**File store**): where a call reads its input files and
//! writes its output files, named by paths. The command line and its MCP server use
//! [`LocalFiles`], the local file system under the `--allow` folders; a host without a file
//! system, such as a page in a browser, gives the files of a call by their paths in
//! [`MemoryFiles`] and takes the files that the call wrote from it (**Tool host**).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::OsString;
use std::fmt;
use std::fs::File;
use std::io::{self, BufWriter, Read as _, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use f_office::RandomAccessRead;

use crate::failure::{ErrorKind, Failure};
use crate::files::temporary_path;

/// Where the base tools read and write files.
pub(crate) trait FileStore: Send + Sync + fmt::Debug {
    /// `path` as the store names it, which the calls use and their replies give: for the local
    /// file system, absolute against the working folder.
    ///
    /// # Errors
    ///
    /// A usage failure when `path` names no place of the store.
    fn resolve(&self, path: &Path) -> Result<PathBuf, Failure>;

    /// Checks that a call may read or write `path`.
    ///
    /// # Errors
    ///
    /// A failure of [`ErrorKind::PathNotAllowed`] when it may not.
    fn check_allowed(&self, path: &Path) -> Result<(), Failure>;

    /// Whether a file or a folder is at `path`.
    fn exists(&self, path: &Path) -> bool;

    /// Whether a folder is at `path`.
    fn is_folder(&self, path: &Path) -> bool;

    /// The files and the folders in the folder `path`, each by its name, in no set order. The
    /// local file system leaves out links and what is neither a file nor a folder.
    ///
    /// # Errors
    ///
    /// When no folder is at `path`, or it cannot be read.
    fn list(&self, path: &Path) -> io::Result<Vec<FolderEntry>>;

    /// Whether `first` and `second` name one file that exists, so that writing one replaces the
    /// other.
    fn same_file(&self, first: &Path, second: &Path) -> bool;

    /// The file `path` as a source that a document opens without reading all of it.
    ///
    /// # Errors
    ///
    /// When no file is at `path`, it is a folder, or it cannot be read.
    fn source(&self, path: &Path) -> io::Result<Arc<dyn RandomAccessRead>>;

    /// The bytes of the file `path`, but at most one byte more than `limit_bytes`, so that a
    /// caller can refuse a larger file without reading all of it.
    ///
    /// # Errors
    ///
    /// When no file is at `path`, it is a folder, or it cannot be read.
    fn read_capped(&self, path: &Path, limit_bytes: u64) -> io::Result<Vec<u8>>;

    /// Makes the folder `path` and the folders above it, when they do not exist.
    ///
    /// # Errors
    ///
    /// When a folder cannot be made.
    fn create_folder(&self, path: &Path) -> io::Result<()>;

    /// A new stage for the files that one call writes.
    fn stage(&self) -> Box<dyn Stage + '_>;
}

/// The files that one call writes, which appear at their paths together when the call commits
/// them: a stage that is dropped without its commit leaves no file of its own.
pub(crate) trait Stage {
    /// A writer of the new file `path`, which the commit makes appear. The caller flushes it.
    ///
    /// # Errors
    ///
    /// When the file cannot be made.
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn Write + '_>>;

    /// Makes each file of the stage appear at its path.
    ///
    /// # Errors
    ///
    /// The path of the file that could not appear, with the cause; the files not yet committed
    /// then leave nothing.
    fn commit(self: Box<Self>) -> Result<(), (PathBuf, io::Error)>;
}

/// A file or a folder in a folder, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FolderEntry {
    /// The name, without the folder's path.
    pub(crate) name: OsString,
    /// Whether it is a folder; else it is a file.
    pub(crate) folder: bool,
}

/// Writes `bytes` as the new file `path` of `stage`.
///
/// # Errors
///
/// When the file cannot be made or written.
pub(crate) fn stage_bytes(stage: &mut dyn Stage, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut writer = stage.create(path)?;
    writer.write_all(bytes)?;
    writer.flush()
}

/// The local file system, under the `--allow` folders when there are any.
#[derive(Debug)]
pub(crate) struct LocalFiles {
    /// The `--allow` folders, each resolved through its links.
    allowed: Vec<PathBuf>,
}

impl LocalFiles {
    /// The local file system under `folders`, or all of it when there are none.
    ///
    /// # Errors
    ///
    /// A usage failure when a folder does not exist or is not a folder.
    pub(crate) fn new(folders: &[PathBuf]) -> Result<Self, Failure> {
        let allowed = (folders.iter())
            .map(|folder| {
                std::fs::canonicalize(folder)
                    .ok()
                    .filter(|resolved| resolved.is_dir())
                    .ok_or_else(|| {
                        Failure::new(
                            ErrorKind::Usage,
                            format!(
                                "--allow {}: not a folder that exists: name a folder that the \
                                 calls may read and write in",
                                folder.display()
                            ),
                        )
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { allowed })
    }
}

impl FileStore for LocalFiles {
    fn resolve(&self, path: &Path) -> Result<PathBuf, Failure> {
        std::path::absolute(path).map_err(|error| {
            Failure::new(
                ErrorKind::Usage,
                format!("{}: not a path: {error}", path.display()),
            )
        })
    }

    /// A path that exists counts where its links lead; a path that does not exist yet counts
    /// through its nearest folder that exists, and the rest of it may hold no `..`.
    fn check_allowed(&self, path: &Path) -> Result<(), Failure> {
        if self.allowed.is_empty() {
            return Ok(());
        }
        let inside = resolved(path)
            .is_some_and(|path| self.allowed.iter().any(|folder| path.starts_with(folder)));
        if inside {
            return Ok(());
        }
        let folders: Vec<String> = (self.allowed.iter())
            .map(|folder| folder.display().to_string())
            .collect();
        Err(Failure::new(
            ErrorKind::PathNotAllowed,
            format!(
                "{} lies outside the folders that the calls may use: {}: name a path in one of \
                 them",
                path.display(),
                folders.join(", ")
            ),
        ))
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn is_folder(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn list(&self, path: &Path) -> io::Result<Vec<FolderEntry>> {
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() || !(kind.is_dir() || kind.is_file()) {
                continue;
            }
            entries.push(FolderEntry {
                name: entry.file_name(),
                folder: kind.is_dir(),
            });
        }
        Ok(entries)
    }

    fn same_file(&self, first: &Path, second: &Path) -> bool {
        match (std::fs::canonicalize(first), std::fs::canonicalize(second)) {
            (Ok(first), Ok(second)) => first == second,
            _ => false,
        }
    }

    fn source(&self, path: &Path) -> io::Result<Arc<dyn RandomAccessRead>> {
        let file = File::open(path)?;
        let metadata = file.metadata()?;
        if metadata.is_dir() {
            return Err(io::Error::other("is a directory"));
        }
        Ok(Arc::new(FileSource {
            file: Mutex::new(file),
            len: metadata.len(),
        }))
    }

    fn read_capped(&self, path: &Path, limit_bytes: u64) -> io::Result<Vec<u8>> {
        let file = File::open(path)?;
        if file.metadata()?.is_dir() {
            return Err(io::Error::other("is a directory"));
        }
        let mut bytes = Vec::new();
        file.take(limit_bytes.saturating_add(1))
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn create_folder(&self, path: &Path) -> io::Result<()> {
        std::fs::create_dir_all(path)
    }

    fn stage(&self) -> Box<dyn Stage + '_> {
        Box::new(LocalStage::default())
    }
}

/// A local file that a document reads lazily, by a seek and a read under a lock.
struct FileSource {
    /// The open file.
    file: Mutex<File>,
    /// Its length in bytes when it was opened.
    len: u64,
}

impl RandomAccessRead for FileSource {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        use std::io::{Seek as _, SeekFrom};
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        file.seek(SeekFrom::Start(offset))?;
        let mut read = 0;
        while read < buf.len() {
            let Some(rest) = buf.get_mut(read..) else {
                break;
            };
            match file.read(rest)? {
                0 => break,
                count => read += count,
            }
        }
        Ok(read)
    }
}

/// The local stage: each file is written under a temporary name in its folder and renamed to
/// its name at the commit, so that a call that fails or is cancelled leaves no file of its own.
#[derive(Debug, Default)]
struct LocalStage {
    /// Each temporary file with the name that the commit gives it.
    files: VecDeque<(PathBuf, PathBuf)>,
}

impl Stage for LocalStage {
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn Write + '_>> {
        let temporary = temporary_path(path);
        let file = File::create(&temporary)?;
        self.files.push_back((temporary, path.to_path_buf()));
        Ok(Box::new(SyncedFile(BufWriter::new(file))))
    }

    fn commit(mut self: Box<Self>) -> Result<(), (PathBuf, io::Error)> {
        while let Some((temporary, path)) = self.files.pop_front() {
            if let Err(error) = std::fs::rename(&temporary, &path) {
                // The rename failed, so the temporary file may still exist.
                let _ = std::fs::remove_file(&temporary);
                return Err((path, error));
            }
        }
        Ok(())
    }
}

impl Drop for LocalStage {
    fn drop(&mut self) {
        for (temporary, _) in self.files.drain(..) {
            // A temporary file that was never made has nothing to remove.
            let _ = std::fs::remove_file(&temporary);
        }
    }
}

/// A buffered local file whose flush also syncs it to the disk, so that the rename of the commit
/// never shows a part of it.
struct SyncedFile(BufWriter<File>);

impl Write for SyncedFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()?;
        self.0.get_ref().sync_all()
    }
}

/// The files of one call of a host without a file system: the files that the call reads, which
/// the host gives by their paths, the folders that the call reads, the other paths that the
/// host's store holds, and the files that the call writes, which the host takes after the call. A
/// path is relative, from the root of the host's store. A folder is a path that the host gives
/// as a folder, or a part of a path that it gives; the files in a folder are the files under it
/// that the host gives.
#[derive(Debug, Default)]
pub(crate) struct MemoryFiles {
    /// The files that the call may read, by path.
    files: BTreeMap<PathBuf, Arc<[u8]>>,
    /// The folders that the call reads, which the host gives with the files under them that the
    /// call reads, so that a folder without such a file is a folder too.
    folders: BTreeSet<PathBuf>,
    /// The other paths that the host's store holds, which a call without its overwrite refuses
    /// to write.
    taken: BTreeSet<PathBuf>,
    /// The files that the call wrote, in the order of their commits, each path once.
    written: Mutex<Vec<(PathBuf, Vec<u8>)>>,
}

impl MemoryFiles {
    /// Adds the file `path` with `bytes`, which the call may read.
    ///
    /// # Errors
    ///
    /// A usage failure when `path` names no place of the store.
    pub(crate) fn add_file(&mut self, path: &Path, bytes: Vec<u8>) -> Result<(), Failure> {
        self.files.insert(store_path(path)?, bytes.into());
        Ok(())
    }

    /// Adds the folder `path`, which the call reads: the host gives the files under it that the
    /// call reads with [`MemoryFiles::add_file`].
    ///
    /// # Errors
    ///
    /// A usage failure when `path` names no place of the store.
    pub(crate) fn add_folder(&mut self, path: &Path) -> Result<(), Failure> {
        self.folders.insert(store_path(path)?);
        Ok(())
    }

    /// Adds `path`, which the host's store holds and the call does not read.
    ///
    /// # Errors
    ///
    /// A usage failure when `path` names no place of the store.
    pub(crate) fn add_taken(&mut self, path: &Path) -> Result<(), Failure> {
        self.taken.insert(store_path(path)?);
        Ok(())
    }

    /// The files that the call wrote, in the order of their commits.
    pub(crate) fn take_written(&self) -> Vec<(PathBuf, Vec<u8>)> {
        std::mem::take(&mut *self.written.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The bytes of the file `path`: one that the call wrote, else one that the host gave.
    fn bytes(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        let written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, bytes)) = written.iter().find(|(own, _)| own == path) {
            return Ok(bytes.as_slice().into());
        }
        drop(written);
        (self.files.get(path).cloned()).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "the host gave no file at this path",
            )
        })
    }
}

impl FileStore for MemoryFiles {
    fn resolve(&self, path: &Path) -> Result<PathBuf, Failure> {
        store_path(path)
    }

    fn check_allowed(&self, _path: &Path) -> Result<(), Failure> {
        // Every path of the store is the user's own, and `resolve` takes no `..`.
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        let written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        self.files.contains_key(path)
            || self.taken.contains(path)
            || written.iter().any(|(own, _)| own == path)
            || self.is_folder(path)
    }

    /// A folder that the host gave, or a part of a path of a file or a taken path that it gave.
    fn is_folder(&self, path: &Path) -> bool {
        let under = |own: &PathBuf| own.starts_with(path) && own.as_path() != path;
        self.folders.contains(path) || self.files.keys().chain(&self.taken).any(under)
    }

    /// The files that the host gave in the folder, and the folders in it that hold such a file or
    /// that the host gave.
    fn list(&self, path: &Path) -> io::Result<Vec<FolderEntry>> {
        if !self.is_folder(path) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the host gave no folder at this path",
            ));
        }
        let mut entries: BTreeMap<OsString, bool> = BTreeMap::new();
        for own in self.files.keys().chain(&self.folders) {
            let Ok(rest) = own.strip_prefix(path) else {
                continue;
            };
            let mut parts = rest.components();
            let Some(Component::Normal(name)) = parts.next() else {
                continue;
            };
            let folder = parts.next().is_some() || self.folders.contains(own);
            *entries.entry(name.to_owned()).or_default() |= folder;
        }
        Ok((entries.into_iter())
            .map(|(name, folder)| FolderEntry { name, folder })
            .collect())
    }

    fn same_file(&self, first: &Path, second: &Path) -> bool {
        first == second && self.exists(first)
    }

    fn source(&self, path: &Path) -> io::Result<Arc<dyn RandomAccessRead>> {
        Ok(Arc::new(MemorySource(self.bytes(path)?)))
    }

    fn read_capped(&self, path: &Path, limit_bytes: u64) -> io::Result<Vec<u8>> {
        let bytes = self.bytes(path)?;
        let kept = usize::try_from(limit_bytes.saturating_add(1)).unwrap_or(usize::MAX);
        Ok(bytes.iter().take(kept).copied().collect())
    }

    fn create_folder(&self, _path: &Path) -> io::Result<()> {
        Ok(())
    }

    fn stage(&self) -> Box<dyn Stage + '_> {
        Box::new(MemoryStage {
            store: self,
            files: Vec::new(),
        })
    }
}

/// `path` as a path of a host's store: relative, from its root, with no `.` and no `..`. A path
/// that starts at the root counts from the store's root.
pub(crate) fn store_path(path: &Path) -> Result<PathBuf, Failure> {
    let mut own = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => own.push(name),
            Component::RootDir | Component::Prefix(_) | Component::CurDir => {}
            Component::ParentDir => {
                return Err(Failure::new(
                    ErrorKind::Usage,
                    format!(
                        "{}: a path of the store holds no \"..\": name the file by its path from \
                         the root of the store",
                        path.display()
                    ),
                ));
            }
        }
    }
    if own.as_os_str().is_empty() {
        return Err(Failure::new(
            ErrorKind::Usage,
            format!(
                "\"{}\" names no file: name the file by its path from the root of the store",
                path.display()
            ),
        ));
    }
    Ok(own)
}

/// The bytes of a file that a host gave, which a document reads in parts.
struct MemorySource(Arc<[u8]>);

impl RandomAccessRead for MemorySource {
    fn len(&self) -> u64 {
        u64::try_from(self.0.len()).unwrap_or(u64::MAX)
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        let rest = usize::try_from(offset)
            .ok()
            .and_then(|start| self.0.get(start..))
            .unwrap_or_default();
        let count = rest.len().min(buf.len());
        for (target, byte) in buf.iter_mut().zip(rest) {
            *target = *byte;
        }
        Ok(count)
    }
}

/// The stage of a host's store: the files that one call writes, which its commit adds to the
/// store's written files.
struct MemoryStage<'store> {
    /// The store.
    store: &'store MemoryFiles,
    /// Each file of the stage with its bytes.
    files: Vec<(PathBuf, Vec<u8>)>,
}

impl Stage for MemoryStage<'_> {
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn Write + '_>> {
        self.files.retain(|(own, _)| own != path);
        self.files.push((path.to_path_buf(), Vec::new()));
        match self.files.last_mut() {
            Some((_, bytes)) => Ok(Box::new(bytes)),
            None => Err(io::Error::other("the stage lost its file")),
        }
    }

    fn commit(self: Box<Self>) -> Result<(), (PathBuf, io::Error)> {
        let mut written = (self.store.written.lock()).unwrap_or_else(PoisonError::into_inner);
        for (path, bytes) in self.files {
            written.retain(|(own, _)| *own != path);
            written.push((path, bytes));
        }
        Ok(())
    }
}

/// `path` made absolute against the working folder and resolved through its links: its longest
/// start that exists, resolved, with the rest of the path, whose parts must all be names (no `..`
/// and no `.`); none when no start of it exists or the rest holds another part.
fn resolved(path: &Path) -> Option<PathBuf> {
    let absolute = std::path::absolute(path).ok()?;
    let parts: Vec<Component<'_>> = absolute.components().collect();
    for split in (0..=parts.len()).rev() {
        let (start, rest) = (parts.get(..split)?, parts.get(split..)?);
        let Ok(resolved) = std::fs::canonicalize(start.iter().collect::<PathBuf>()) else {
            continue;
        };
        if !rest.iter().all(|part| matches!(part, Component::Normal(_))) {
            return None;
        }
        return Some(rest.iter().fold(resolved, |path, part| path.join(part)));
    }
    None
}
