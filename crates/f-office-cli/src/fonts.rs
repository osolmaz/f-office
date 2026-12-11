//! The fonts of a command: the files of the `--fonts` folders first, then those of the
//! system's font folders, each folder with its subfolders, within named limits, then the open
//! fonts of the families that they lack, in a build that carries them.

use std::ffi::OsString;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;

use f_office::FontDatabase;
#[cfg(not(target_arch = "wasm32"))]
use f_office_fonts::is_font_file;

use crate::failure::{ErrorKind, Failure};
use crate::output::Notes;

/// The deepest subfolder of a font folder that is searched, counted from the folder itself at
/// 0. Font folders of systems nest a few levels; the limit ends a walk through a loop of
/// folders that links did not make.
pub(crate) const FOLDER_DEPTH_LIMIT: usize = 16;

/// The most font files that one command adds from all its folders. A system holds a few
/// thousand at most; the limit bounds the work of a folder that holds far more.
pub(crate) const FONT_FILE_LIMIT: usize = 50_000;

/// The font folders of the system, in the order in which their fonts are added, of the
/// variables that `var` gives: the user's folders first, so that a font that the user added
/// comes before the system's copy of it.
pub(crate) fn system_folders(var: &dyn Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let home = var("HOME").map(PathBuf::from);
    let mut folders = Vec::new();
    if cfg!(target_os = "macos") {
        folders.extend(home.iter().map(|home| home.join("Library/Fonts")));
        folders.push(PathBuf::from("/Library/Fonts"));
        folders.push(PathBuf::from("/System/Library/Fonts"));
    } else if cfg!(windows) {
        if let Some(local) = var("LOCALAPPDATA") {
            folders.push(PathBuf::from(local).join("Microsoft/Windows/Fonts"));
        }
        if let Some(windows) = var("WINDIR") {
            folders.push(PathBuf::from(windows).join("Fonts"));
        }
    } else {
        let data = var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|home| home.join(".local/share")));
        folders.extend(data.map(|data| data.join("fonts")));
        folders.extend(home.iter().map(|home| home.join(".fonts")));
        folders.push(PathBuf::from("/usr/local/share/fonts"));
        folders.push(PathBuf::from("/usr/share/fonts"));
    }
    folders
}

/// A WebAssembly build reads no font folder: its host gives the fonts of the layout.
///
/// # Errors
///
/// Always: a failure of [`ErrorKind::FontFolder`].
#[cfg(target_arch = "wasm32")]
pub(crate) fn load(
    _given: &[PathBuf],
    _system: &[PathBuf],
    _out: &mut dyn Notes,
) -> Result<FontDatabase, Failure> {
    Err(Failure::new(
        ErrorKind::FontFolder,
        "a WebAssembly build reads no font folder: its host gives the fonts of the layout",
    ))
}

/// The fonts of the `given` folders, then of the `system` folders, then the open fonts of the
/// families that they lack, with a warning on `out` for each file that does not load and for
/// each limit that a walk reached.
///
/// # Errors
///
/// When a given folder cannot be read, and when no font loads at all.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load(
    given: &[PathBuf],
    system: &[PathBuf],
    out: &mut dyn Notes,
) -> Result<FontDatabase, Failure> {
    let mut walk = Walk::default();
    for folder in given {
        if let Err(error) = std::fs::read_dir(folder) {
            return Err(Failure::new(
                ErrorKind::FontFolder,
                format!(
                    "the font folder {} cannot be read: {error}: name a folder of font files \
                     with --fonts",
                    folder.display()
                ),
            ));
        }
        walk.folder(folder, out);
    }
    // A system folder that does not exist is one that this system does not have.
    for folder in system.iter().filter(|folder| folder.is_dir()) {
        walk.folder(folder, out);
    }
    let mut fonts = FontDatabase::new();
    let mut faces = 0;
    for file in &walk.files {
        match fonts.add_files(std::slice::from_ref(file)) {
            Ok(ids) => faces += ids.len(),
            Err(not_added) => out.warning("font-file-not-added", &not_added, 1),
        }
    }
    faces += open_fonts(&mut fonts, out);
    if faces == 0 {
        return Err(Failure::new(
            ErrorKind::NoFonts,
            "no font file loads from the font folders: pass --fonts DIR with the target's \
             fonts (ttf, otf, ttc or otc files)",
        ));
    }
    Ok(fonts)
}

/// The font files that the walks of the folders found, in the order of their folders and, in
/// each folder, of their names.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Walk {
    files: Vec<PathBuf>,
    /// Whether the walks stopped at [`FONT_FILE_LIMIT`].
    full: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl Walk {
    /// Adds the font files of `root` and its subfolders, depth first in the order of the names.
    fn folder(&mut self, root: &Path, out: &mut dyn Notes) {
        let mut stack = vec![(root.to_owned(), 0)];
        let mut too_deep = false;
        while let Some((folder, depth)) = stack.pop() {
            let Ok(listing) = std::fs::read_dir(&folder) else {
                out.warning(
                    "font-folder-not-read",
                    &format!("the font folder {} cannot be read", folder.display()),
                    1,
                );
                continue;
            };
            let mut entries: Vec<_> = listing.filter_map(Result::ok).collect();
            entries.sort_by_key(std::fs::DirEntry::file_name);
            let mut subfolders = Vec::new();
            for entry in entries {
                let path = entry.path();
                // A link to a folder is not followed, so that no loop of links walks forever.
                let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
                if is_folder {
                    if depth < FOLDER_DEPTH_LIMIT {
                        subfolders.push((path, depth + 1));
                    } else {
                        too_deep = true;
                    }
                } else if is_font_file(&path) && path.is_file() {
                    if self.files.len() >= FONT_FILE_LIMIT {
                        self.warn_full(out);
                        return;
                    }
                    self.files.push(path);
                }
            }
            // The stack takes the last first, so the subfolders go on in reverse.
            stack.extend(subfolders.into_iter().rev());
        }
        if too_deep {
            out.warning(
                "font-folder-depth-limit",
                &format!(
                    "the font folder {} has subfolders deeper than {FOLDER_DEPTH_LIMIT} levels, \
                     whose fonts are not added",
                    root.display()
                ),
                1,
            );
        }
    }

    /// Warns once that the walks stopped at [`FONT_FILE_LIMIT`].
    fn warn_full(&mut self, out: &mut dyn Notes) {
        if !self.full {
            self.full = true;
            out.warning(
                "font-file-limit",
                &format!(
                    "the font folders hold more than {FONT_FILE_LIMIT} font files; the rest are \
                     not added: pass --no-system-fonts and --fonts with fewer files"
                ),
                1,
            );
        }
    }
}

/// Adds to `fonts` the open fonts of this build whose families `fonts` lacks (such as Arimo CF and
/// Intos CF, which draw Arial and Aptos), and returns the number of faces that it added, with a
/// warning on `out` when they do not load.
#[cfg(feature = "open-fonts")]
fn open_fonts(fonts: &mut FontDatabase, out: &mut dyn Notes) -> usize {
    match f_office_fonts::open_fonts::add_missing(fonts) {
        Ok(added) => added.iter().map(|font| font.files.len()).sum(),
        Err(error) => {
            out.warning("open-fonts-not-added", &error, 1);
            0
        }
    }
}

/// A build without the open fonts adds none.
#[cfg(not(feature = "open-fonts"))]
fn open_fonts(_fonts: &mut FontDatabase, _out: &mut dyn Notes) -> usize {
    0
}
