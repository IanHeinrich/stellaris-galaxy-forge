//! Vanilla plus the loaded mods, in load order, and the file-level
//! override rules (`docs/game-data-notes.md`, "Override semantics").

#[cfg(test)]
use std::cell::RefCell;
use std::collections::BTreeMap;
#[cfg(test)]
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use sgf_core::library::UserDir;
use sgf_core::paths::Case;
use walkdir::WalkDir;

use crate::install::mods::{ModInfo, ModStatus};

/// The name of the base game's layer, the first of every [`Layout`].
pub const VANILLA: &str = "vanilla";

#[cfg(test)]
thread_local! {
    static WALKED: RefCell<Option<BTreeSet<String>>> = const { RefCell::new(None) };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub name: String,
    pub root: PathBuf,
    pub replace_paths: Vec<String>,
}

/// A file [`Layout::winners_in`] finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Winner {
    /// Into [`Layout::layers`].
    pub layer: usize,
    /// Below the layer root, with forward slashes.
    pub rel: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layout {
    pub install: PathBuf,
    /// The user folder the playset was read from, and where it came from.
    pub user_dir: Option<UserDir>,
    /// Vanilla first, then every `Loaded` mod in load order.
    pub layers: Vec<Layer>,
}

impl Layout {
    pub(crate) fn new(install: PathBuf, user_dir: Option<UserDir>, mods: &[ModInfo]) -> Self {
        let vanilla = Layer {
            name: VANILLA.to_owned(),
            root: install.clone(),
            replace_paths: Vec::new(),
        };
        let loaded = mods.iter().filter_map(|m| match (&m.dir, m.status) {
            (Some(dir), ModStatus::Loaded) => Some(Layer {
                name: m.name.clone(),
                root: dir.clone(),
                replace_paths: m.replace_paths.iter().map(|p| normalize(p)).collect(),
            }),
            _ => None,
        });
        let layers = std::iter::once(vanilla).chain(loaded).collect();
        Self {
            install,
            user_dir,
            layers,
        }
    }

    /// The `.txt` files of `rel_dir` in the game's own install, those a mod replaced included.
    pub(crate) fn vanilla_files_in(&self, rel_dir: &str) -> Vec<PathBuf> {
        let rel_dir = normalize(rel_dir);
        record(|| format!("{rel_dir}/probe.txt"));
        let dir = rel_dir
            .split('/')
            .fold(self.install.clone(), |p, part| p.join(part));
        txt_files(&dir)
    }

    /// Whether `file` lies under one of the roots these layers were read from:
    /// the install, the user directory, or a loaded mod. Both sides are
    /// canonicalised, so a sibling whose name merely starts with a root's
    /// (`Stellaris-evil` beside `Stellaris`) is not under it.
    pub fn contains(&self, file: &Path) -> bool {
        let Ok(file) = file.canonicalize() else {
            return false;
        };
        let roots = std::iter::once(&self.install)
            .chain(self.user_dir.iter().map(|dir| &dir.path))
            .chain(self.layers.iter().map(|l| &l.root));
        roots
            .filter_map(|root| root.canonicalize().ok())
            .any(|root| file.starts_with(root))
    }

    /// The layer `path` was read from, and the path below its root with forward slashes:
    /// the deepest root that holds it, and the later layer of two alike. Roots are the same
    /// by this machine's case rule.
    pub fn layer_of(&self, path: &Path) -> Option<(&Layer, String)> {
        self.layer_of_by(path, Case::HERE)
    }

    /// [`Self::layer_of`] by `case`.
    pub fn layer_of_by(&self, path: &Path, case: Case) -> Option<(&Layer, String)> {
        let path = path.to_string_lossy().replace('\\', "/");
        let parts: Vec<&str> = path.split('/').collect();
        self.layers
            .iter()
            .rev()
            .filter_map(|layer| {
                let root = layer.root.to_string_lossy().replace('\\', "/");
                let root_parts: Vec<&str> = root.trim_end_matches('/').split('/').collect();
                let rest = parts.get(root_parts.len()..)?;
                let held = root_parts
                    .iter()
                    .zip(&parts)
                    .all(|(r, p)| case.same_name(OsStr::new(r), OsStr::new(p)));
                (held && !rest.is_empty()).then(|| (layer, rest.join("/")))
            })
            .min_by_key(|(_, rel)| rel.len())
    }

    /// The name of the mod `path` was read from; `None` for the base game.
    pub(crate) fn mod_of(&self, path: &Path) -> Option<String> {
        let (layer, _) = self.layer_of(path)?;
        (layer.name != VANILLA).then(|| layer.name.clone())
    }

    /// The winning `.txt` file per path below `rel_dir` (`common/star_classes`), subfolders
    /// included, sorted by that path. A later layer's file of the same path replaces an
    /// earlier one; a layer whose `replace_path` names a folder discards the files directly
    /// in it from the layers before, not those in its subfolders.
    pub fn files_in(&self, rel_dir: &str) -> Vec<PathBuf> {
        self.winners_in(rel_dir)
            .into_iter()
            .map(|winner| winner.path)
            .collect()
    }

    /// [`Self::files_in`], each file with the layer it won from.
    pub(crate) fn winners_in(&self, rel_dir: &str) -> Vec<Winner> {
        let rel_dir = normalize(rel_dir);
        record(|| format!("{rel_dir}/probe.txt"));
        let mut winners: BTreeMap<String, (usize, PathBuf)> = BTreeMap::new();
        for (index, layer) in self.layers.iter().enumerate() {
            winners.retain(|rel, _| !replaced(&layer.replace_paths, &rel_dir, rel));
            let dir = rel_dir
                .split('/')
                .fold(layer.root.clone(), |p, part| p.join(part));
            for path in txt_files(&dir) {
                if let Ok(rel) = path.strip_prefix(&dir) {
                    winners.insert(normalize(&rel.to_string_lossy()), (index, path));
                }
            }
        }
        winners
            .into_iter()
            .map(|(rel, (layer, path))| Winner {
                layer,
                rel: format!("{rel_dir}/{rel}"),
                path,
            })
            .collect()
    }

    /// `run`, with a path for each walk through this layout on this thread meanwhile: where a
    /// file the walk reads could be.
    #[cfg(test)]
    pub(crate) fn record_walks<R>(run: impl FnOnce() -> R) -> (R, BTreeSet<String>) {
        WALKED.set(Some(BTreeSet::new()));
        let result = run();
        (result, WALKED.take().unwrap_or_default())
    }

    /// The winning file of extension `ext` (matched case-insensitively, so
    /// `.DDS` is found too) per filename directly under `rel_dir`
    /// (`flags/aquatic`; subfolders not walked, so a category's own
    /// `small/` and `map/` size variants are left out), with the layer it
    /// came from (`None` for vanilla's). Same override rules as
    /// [`Layout::files_in`].
    pub(crate) fn files_with_ext_in(
        &self,
        rel_dir: &str,
        ext: &str,
    ) -> Vec<(PathBuf, Option<String>)> {
        let rel_dir = normalize(rel_dir);
        let ext = ext.to_ascii_lowercase();
        record(|| format!("{rel_dir}/probe.{ext}"));
        let mut winners: BTreeMap<String, (PathBuf, Option<String>)> = BTreeMap::new();
        for layer in &self.layers {
            winners.retain(|name, _| !replaced(&layer.replace_paths, &rel_dir, name));
            let dir = rel_dir
                .split('/')
                .fold(layer.root.clone(), |p, part| p.join(part));
            let source = (layer.name != VANILLA).then(|| layer.name.clone());
            for path in direct_files(&dir, &ext) {
                if let Some(name) = path.file_name() {
                    winners.insert(name.to_string_lossy().into_owned(), (path, source.clone()));
                }
            }
        }
        winners.into_values().collect()
    }

    /// The subdirectory names directly under `rel_dir` (`flags`), across
    /// every layer, merged case-insensitively: a mod's `flags/Pointy`
    /// beside vanilla's `flags/pointy` is one category, kept under
    /// whichever layer's spelling was seen first. No `replace_path` hides a subdirectory,
    /// because one discards only the files directly in the folder it names.
    pub(crate) fn subdirs_in(&self, rel_dir: &str) -> Vec<String> {
        let rel_dir = normalize(rel_dir);
        record(|| format!("{rel_dir}/probe"));
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        for layer in &self.layers {
            let dir = rel_dir
                .split('/')
                .fold(layer.root.clone(), |p, part| p.join(part));
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|t| t.is_dir()) {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    names.entry(name.to_ascii_lowercase()).or_insert(name);
                }
            }
        }
        names.into_values().collect()
    }

    /// Every file below `rel_dir` (`gfx/models`), subfolders included, whose extension is one
    /// of `exts` (matched case-insensitively), with its folder relative to its layer root. A
    /// later layer's file of the same path, case aside, replaces the earlier one. In layer
    /// order, then folder and path order. No `replace_path` is applied.
    pub(crate) fn files_under(&self, rel_dir: &str, exts: &[&str]) -> Vec<(String, PathBuf)> {
        let mut files: BTreeMap<String, (usize, String, PathBuf)> = BTreeMap::new();
        for (index, rel, path) in self.walk_under(rel_dir, exts) {
            let dir = rel.rsplit_once('/').map_or("", |(dir, _)| dir).to_owned();
            files.insert(rel.to_ascii_lowercase(), (index, dir, path));
        }
        let mut ordered: Vec<(usize, String, PathBuf)> = files.into_values().collect();
        ordered.sort();
        ordered
            .into_iter()
            .map(|(_, dir, path)| (dir, path))
            .collect()
    }

    /// Every file below `rel_dir` (`interface`), subfolders included, whose extension is one
    /// of `exts` (matched case-insensitively), from every layer, in layer order then the order
    /// of a walk sorted by file name. No file replaces another, and no `replace_path` is applied.
    pub(crate) fn every_file_under(&self, rel_dir: &str, exts: &[&str]) -> Vec<PathBuf> {
        self.walk_under(rel_dir, exts)
            .into_iter()
            .map(|(_, _, path)| path)
            .collect()
    }

    /// Each file [`Self::every_file_under`] finds, with its layer's place and its path below
    /// the layer root.
    fn walk_under(&self, rel_dir: &str, exts: &[&str]) -> Vec<(usize, String, PathBuf)> {
        let rel_dir = normalize(rel_dir);
        for ext in exts {
            record(|| format!("{rel_dir}/probe.{ext}"));
        }
        let mut files = Vec::new();
        for (index, layer) in self.layers.iter().enumerate() {
            let root = rel_dir
                .split('/')
                .fold(layer.root.clone(), |p, part| p.join(part));
            for entry in WalkDir::new(&root)
                .sort_by_file_name()
                .into_iter()
                .flatten()
            {
                let wanted = entry
                    .path()
                    .extension()
                    .is_some_and(|e| exts.iter().any(|k| e.eq_ignore_ascii_case(k)))
                    && (entry.file_type().is_file() || entry.path().is_file());
                if !wanted {
                    continue;
                }
                let path = entry.into_path();
                let Ok(rel) = path.strip_prefix(&layer.root) else {
                    continue;
                };
                let rel = rel.to_string_lossy().replace('\\', "/");
                files.push((index, rel, path));
            }
        }
        files
    }

    /// The winning file called `name` directly under `rel_dir`
    /// (`common/defines/00_defines.txt`).
    pub fn file_in(&self, rel_dir: &str, name: &str) -> Option<PathBuf> {
        self.files_in(rel_dir)
            .into_iter()
            .find(|p| p.file_name().is_some_and(|f| f == name))
    }

    /// The last layer's copy of `rel` (`gfx/map/star_classes/g_star.dds`).
    pub fn resolve_file(&self, rel: &str) -> Option<PathBuf> {
        let rel = normalize(rel);
        self.layers
            .iter()
            .rev()
            .map(|layer| {
                rel.split('/')
                    .fold(layer.root.clone(), |p, part| p.join(part))
            })
            .find(|path| path.is_file())
    }

    /// Every `.yml` under each layer's `localisation/` whose header names
    /// `lang` (`l_<lang>:`; the `_l_<lang>.yml` file name is only a
    /// convention mods break), in layer order then path order: those outside
    /// a `replace` folder first, those inside one second (applied last,
    /// winning over everything).
    pub fn localisation_files(&self, lang: &str) -> (Vec<PathBuf>, Vec<PathBuf>) {
        record(|| "localisation/probe.yml".to_owned());
        let header = format!("l_{lang}:");
        let (mut normal, mut replace) = (Vec::new(), Vec::new());
        for layer in &self.layers {
            let base = layer.root.join("localisation");
            for path in yml_files(&base, &header) {
                if under_replace(&base, &path) {
                    replace.push(path);
                } else {
                    normal.push(path);
                }
            }
        }
        (normal, replace)
    }
}

/// Notes `probe` for [`Layout::record_walks`].
#[cfg(test)]
fn record(probe: impl FnOnce() -> String) {
    WALKED.with_borrow_mut(|walked| {
        if let Some(walked) = walked {
            walked.insert(probe());
        }
    });
}

#[cfg(not(test))]
fn record(_: impl FnOnce() -> String) {}

fn normalize(rel: &str) -> String {
    rel.replace('\\', "/").trim_matches('/').to_owned()
}

/// Whether one of `replace_paths` discards the file `rel` below `rel_dir` (both already
/// normalized): it names the folder the file is directly in. A `replace_path` of
/// `common/random_names` drops that folder's files but not `common/random_names/base/`'s.
fn replaced(replace_paths: &[String], rel_dir: &str, rel: &str) -> bool {
    match rel.rsplit_once('/') {
        None => replace_paths.iter().any(|p| p == rel_dir),
        Some((sub, _)) => replace_paths.iter().any(|p| {
            p.strip_prefix(rel_dir)
                .and_then(|rest| rest.strip_prefix('/'))
                .is_some_and(|rest| rest == sub)
        }),
    }
}

/// Every `.txt` below `dir`, subfolders included: the game reads a definition folder as a tree.
fn txt_files(dir: &Path) -> Vec<PathBuf> {
    WalkDir::new(dir)
        .sort_by_file_name()
        .into_iter()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "txt"))
        .filter(|e| e.file_type().is_file() || (e.path_is_symlink() && e.path().is_file()))
        .map(|e| e.into_path())
        .collect()
}

/// Every file directly under `dir` (subfolders not walked) with extension `ext`
/// (already lowercase), matched case-insensitively.
fn direct_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .is_some_and(|e| e.to_string_lossy().to_ascii_lowercase() == ext)
        })
        .collect();
    files.sort();
    files
}

fn yml_files(base: &Path, header: &str) -> Vec<PathBuf> {
    let lang = header.trim_end_matches(':');
    WalkDir::new(base)
        .sort_by_file_name()
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .filter(|p| p.extension().is_some_and(|e| e == "yml"))
        .filter(|p| match name_language(p) {
            Some(named) => named == lang,
            None => has_header(p, header),
        })
        .collect()
}

/// The `l_<lang>` a file name ends with, when it follows the convention; opening thousands
/// of files to read their header is slow, so only unconventional names are opened.
fn name_language(path: &Path) -> Option<&str> {
    let stem = path.file_stem()?.to_str()?;
    let at = stem.rfind("_l_")?;
    let lang = &stem[at + 1..];
    lang[2..]
        .chars()
        .all(|c| c.is_ascii_lowercase() || c == '_')
        .then_some(lang)
}

/// Whether the file's first line, past any BOM, is `header`.
fn has_header(path: &Path, header: &str) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 64];
    let Ok(n) = file.read(&mut head) else {
        return false;
    };
    let text = String::from_utf8_lossy(&head[..n]);
    text.trim_start_matches('\u{feff}')
        .lines()
        .next()
        .is_some_and(|line| line.trim() == header)
}

fn under_replace(base: &Path, path: &Path) -> bool {
    path.strip_prefix(base)
        .map(|rel| rel.components().any(|c| c.as_os_str() == "replace"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, rel: &str, content: &[u8]) {
        let file = dir.join(rel);
        fs::create_dir_all(file.parent().expect("a directory")).expect("the tree");
        fs::write(file, content).expect("a file");
    }

    /// A vanilla layer and one mod layer over a temp directory tree, the mod's
    /// `replace_paths` as given.
    fn two_layers(replace_paths: &[&str]) -> (tempfile::TempDir, Layout) {
        let dir = tempfile::tempdir().expect("a temp dir");
        let vanilla_root = dir.path().join("vanilla");
        let mod_root = dir.path().join("mod");
        let layout = Layout {
            install: vanilla_root.clone(),
            user_dir: None,
            layers: vec![
                Layer {
                    name: VANILLA.to_owned(),
                    root: vanilla_root,
                    replace_paths: Vec::new(),
                },
                Layer {
                    name: "a mod".to_owned(),
                    root: mod_root,
                    replace_paths: replace_paths.iter().map(|p| normalize(p)).collect(),
                },
            ],
        };
        (dir, layout)
    }

    #[test]
    fn files_with_ext_in_matches_the_extension_case_insensitively() {
        let (dir, layout) = two_layers(&[]);
        write(
            dir.path(),
            "vanilla/flags/pointy/flag_pointy_1.DDS",
            b"vanilla",
        );
        let files = layout.files_with_ext_in("flags/pointy", "dds");
        assert_eq!(files.len(), 1, "{files:?}");
        assert_eq!(
            files[0].0.file_name().unwrap().to_str().unwrap(),
            "flag_pointy_1.DDS"
        );
    }

    #[test]
    fn a_replace_path_discards_the_files_directly_in_its_folder_and_keeps_its_subfolders() {
        let (dir, layout) = two_layers(&["common/random_names"]);
        write(
            dir.path(),
            "vanilla/common/random_names/00_empire.txt",
            b"v",
        );
        write(
            dir.path(),
            "vanilla/common/random_names/base/00_stars.txt",
            b"v",
        );
        write(dir.path(), "mod/common/random_names/01_mod.txt", b"m");
        assert_eq!(
            layout.files_in("common/random_names"),
            [
                dir.path().join("mod/common/random_names/01_mod.txt"),
                dir.path()
                    .join("vanilla/common/random_names/base/00_stars.txt"),
            ]
        );

        let (dir, layout) = two_layers(&["flags"]);
        write(dir.path(), "vanilla/flags/colors.dds", b"v");
        write(dir.path(), "vanilla/flags/pointy/flag_pointy_1.dds", b"v");
        assert!(layout.files_with_ext_in("flags", "dds").is_empty());
        assert_eq!(layout.files_with_ext_in("flags/pointy", "dds").len(), 1);
        assert_eq!(layout.subdirs_in("flags"), ["pointy"]);
    }

    #[test]
    fn files_with_ext_in_keeps_an_unrelated_replace_path() {
        let (dir, layout) = two_layers(&["flags_backgrounds"]);
        write(
            dir.path(),
            "vanilla/flags/pointy/flag_pointy_1.dds",
            b"vanilla",
        );
        let files = layout.files_with_ext_in("flags/pointy", "dds");
        assert_eq!(
            files.len(),
            1,
            "a replace_path naming a sibling folder must not clear this one: {files:?}"
        );
    }

    #[test]
    fn subdirs_in_merges_categories_of_different_case_into_one() {
        let (dir, layout) = two_layers(&[]);
        write(dir.path(), "vanilla/flags/pointy/flag_pointy_1.dds", b"v");
        write(dir.path(), "mod/flags/Pointy/flag_pointy_2.dds", b"m");
        let mut names = layout.subdirs_in("flags");
        names.sort();
        assert_eq!(names, vec!["pointy".to_owned()], "{names:?}");
    }
}
