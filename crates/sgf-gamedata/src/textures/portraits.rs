//! What `gfx/portraits` says about portraits: each portrait's entity, character textures and
//! the asset selectors its clothes and attachment come from, each portrait group's portraits,
//! and the textures a selector offers.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use sgf_core::cst::Node;

use crate::GameData;
use crate::install::layers::Layout;
use crate::install::script::{last_scalar, parse_file};

const PORTRAITS_DIR: &str = "gfx/portraits/portraits";
const SELECTORS_DIR: &str = "gfx/portraits/asset_selectors";

#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Portrait {
    pub(super) entity: Option<String>,
    pub(super) character_textures: Vec<String>,
    pub(super) clothes_selector: Option<String>,
    pub(super) attachment_selector: Option<String>,
}

#[derive(Debug, Default)]
struct Portraits {
    portraits: BTreeMap<String, Portrait>,
    /// Each group's portraits: its `default`, then every portrait its blocks list, in file order.
    groups: BTreeMap<String, Vec<String>>,
}

impl Portraits {
    /// The portraits and groups of the winning files of `gfx/portraits/portraits`; with `only`,
    /// of the files that mention it alone. A later definition of a name replaces an earlier one.
    fn read(layout: &Layout, only: Option<&str>) -> Self {
        let mut read = Self::default();
        for (root, src) in parsed(layout, PORTRAITS_DIR, only) {
            for top in root.children() {
                match top.key_str(&src) {
                    Some("portraits") => {
                        for node in top.children() {
                            if let (Some(name), true) = (node.key_str(&src), is_block(node)) {
                                read.portraits.insert(name.to_owned(), portrait(node, &src));
                            }
                        }
                    }
                    Some("portrait_groups") => {
                        for node in top.children() {
                            if let (Some(name), true) = (node.key_str(&src), is_block(node)) {
                                read.groups.insert(name.to_owned(), group(node, &src));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        read
    }
}

/// The portrait `name` names, or the first portrait of the group of that name: its own name and
/// definition. `None` when neither is defined.
pub(super) fn find(layout: &Layout, name: &str) -> Option<(String, Portrait)> {
    let read = Portraits::read(layout, Some(name));
    if let Some(portrait) = read.portraits.get(name) {
        return Some((name.to_owned(), portrait.clone()));
    }
    let first = read.groups.get(name)?.first()?;
    let portrait = Portraits::read(layout, Some(first))
        .portraits
        .remove(first)?;
    Some((first.clone(), portrait))
}

/// The textures selector `name` offers: its own `default` first, then every texture its scopes
/// name as a default, an option or a random pick, in file order, each once. Empty when no file
/// of `gfx/portraits/asset_selectors` defines it.
pub(super) fn selector_options(layout: &Layout, name: &str) -> Vec<String> {
    let mut found = None;
    for (root, src) in parsed(layout, SELECTORS_DIR, Some(name)) {
        if let Some(node) = root.find_all(name, &src).filter(|n| is_block(n)).last() {
            found = Some((node.clone(), src));
        }
    }
    let Some((node, src)) = found else {
        return Vec::new();
    };
    let mut options: Vec<String> = last_scalar(&node, "default", &src)
        .map(str::to_owned)
        .into_iter()
        .collect();
    textures_in(&node, &src, &mut options);
    options
}

/// Every texture path under `node`, skipping triggers.
fn textures_in(node: &Node, src: &[u8], out: &mut Vec<String>) {
    let push = |out: &mut Vec<String>, path: &str| {
        if is_texture(path) && !out.iter().any(|o| o == path) {
            out.push(path.to_owned());
        }
    };
    for child in node.children() {
        let key = child.key_str(src);
        match key {
            Some(key) if is_texture(key) => push(out, key),
            Some("trigger") => {}
            _ if is_block(child) => textures_in(child, src, out),
            _ => {
                if let Some(value) = child.scalar_str(src) {
                    push(out, value);
                }
            }
        }
    }
}

fn is_texture(text: &str) -> bool {
    text.to_ascii_lowercase().ends_with(".dds")
}

fn is_block(node: &Node) -> bool {
    node.scalar_span().is_none()
}

fn portrait(node: &Node, src: &[u8]) -> Portrait {
    let text = |key: &str| last_scalar(node, key, src).map(str::to_owned);
    Portrait {
        entity: text("entity"),
        character_textures: node
            .find_all("character_textures", src)
            .last()
            .map(|list| {
                list.children()
                    .iter()
                    .filter_map(|c| c.scalar_str(src).filter(|s| !s.is_empty()))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        clothes_selector: text("clothes_selector"),
        attachment_selector: text("attachment_selector"),
    }
}

fn group(node: &Node, src: &[u8]) -> Vec<String> {
    let mut names: Vec<String> = last_scalar(node, "default", src)
        .map(str::to_owned)
        .into_iter()
        .collect();
    listed(node, src, &mut names);
    names
}

/// Every name the `portraits = { … }` lists under `node` hold, skipping triggers.
fn listed(node: &Node, src: &[u8], out: &mut Vec<String>) {
    for child in node.children().iter().filter(|c| is_block(c)) {
        match child.key_str(src) {
            Some("trigger") => {}
            Some("portraits") => {
                for item in child.children() {
                    let name = item.scalar_str(src).filter(|s| !s.is_empty());
                    if let Some(name) = name.filter(|n| !out.iter().any(|o| o == n)) {
                        out.push(name.to_owned());
                    }
                }
            }
            _ => listed(child, src, out),
        }
    }
}

/// The winning files under `dir` parsed, in path order; with `only`, those that mention it.
fn parsed(
    layout: &Layout,
    dir: &str,
    only: Option<&str>,
) -> impl Iterator<Item = (Node, std::sync::Arc<[u8]>)> {
    let mentions = move |path: &PathBuf| {
        only.is_none_or(|name| {
            fs::read(path).is_ok_and(|bytes| {
                bytes
                    .windows(name.len().max(1))
                    .any(|w| w == name.as_bytes())
            })
        })
    };
    let files: Vec<PathBuf> = layout.files_in(dir).into_iter().filter(mentions).collect();
    files
        .into_iter()
        .filter_map(|file| parse_file(&file, &mut Vec::new()))
}

impl GameData {
    /// Every portrait the `gfx/portraits/portraits` files define, by name.
    pub fn portrait_names(&self) -> Vec<String> {
        Portraits::read(&self.layout, None)
            .portraits
            .into_keys()
            .collect()
    }
}
