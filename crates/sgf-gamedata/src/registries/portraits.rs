//! `gfx/portraits`: each portrait's entity and textures, the portraits each group picks a face
//! from, what the asset selectors dress them in, and the frame the game draws them in.

use std::collections::BTreeMap;
use std::sync::Arc;

use sgf_core::cst::Node;

use crate::Diagnostic;
use crate::condition::Condition;
use crate::install::layers::Layout;
use crate::install::script::{self, Def, ParsedDir, Variables, last_scalar};

pub(crate) const DIR: &str = "gfx/portraits/portraits";
pub(crate) const SELECTORS_DIR: &str = "gfx/portraits/asset_selectors";

#[derive(Debug, Clone, Default)]
pub struct Portraits {
    portraits: BTreeMap<String, PortraitDef>,
    groups: BTreeMap<String, PortraitGroup>,
    selectors: BTreeMap<String, AssetSelector>,
    pub(crate) frame: Frame,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PortraitDef {
    /// `None` for a portrait that is a flat sprite.
    pub entity: Option<String>,
    pub character_textures: Vec<String>,
    pub clothes_selector: Option<String>,
    pub attachment_selector: Option<String>,
    /// It has a `portrait_evolution`: decals or another entity for a leader with implants or
    /// psionic powers, say, which are not drawn. The one `portrait_evolution` for every portrait
    /// draws nothing on those without their own, its decal being clear.
    pub evolves: bool,
    /// How far the leader card's mid close-up moves and scales it.
    pub(crate) close_up: CloseUp,
}

/// `custom_mid_close_up_position_offset` and `custom_mid_close_up_scale`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CloseUp {
    /// In pixels of the frame, right and down.
    pub(crate) offset: [f32; 2],
    pub(crate) scale: f32,
}

impl Default for CloseUp {
    fn default() -> Self {
        Self {
            offset: [0.0; 2],
            scale: 1.0,
        }
    }
}

/// `character`: the picture the game draws every portrait into, and where in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frame {
    pub(crate) size: [f32; 2],
    /// Where the entity's origin falls, from the middle of the lower edge, right and up.
    pub(crate) position: [f32; 2],
    /// Pixels to a unit of the entity.
    pub(crate) scale: f32,
}

/// The base game's, for an install whose files give none.
impl Default for Frame {
    fn default() -> Self {
        Self {
            size: [575.0, 380.0],
            position: [0.0, -20.0],
            scale: 24.0,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PortraitGroup {
    /// The portrait of a leader whom none of the triggers allows another.
    pub default: Option<String>,
    leader: Vec<Members>,
    ruler: Vec<Members>,
    /// Every portrait any of its blocks lists, `default` first.
    all: Vec<String>,
}

impl PortraitGroup {
    /// What picks the portrait of a leader, or of one who rules, for whom a group with no
    /// `ruler` block uses its `leader` one.
    pub(crate) fn members(&self, ruler: bool) -> &[Members] {
        match ruler && !self.ruler.is_empty() {
            true => &self.ruler,
            false => &self.leader,
        }
    }
}

/// An `add` or a `set` of a group: the portraits a leader who meets `when` can have.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Members {
    /// `set`, which takes out what the blocks before it added.
    pub(crate) alone: bool,
    pub(crate) when: Condition,
    pub(crate) portraits: Vec<String>,
}

/// An asset selector: the textures it offers, and which of them a leader wears.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssetSelector {
    /// Its own `default` first, then every texture its scopes name as a default, an option or
    /// a random pick, in file order, each once. A save's `clothes` and `attachment` count here.
    pub textures: Vec<String>,
    leader: Wardrobe,
    ruler: Wardrobe,
}

impl AssetSelector {
    pub(crate) fn wardrobe(&self, ruler: bool) -> &Wardrobe {
        match ruler {
            true => &self.ruler,
            false => &self.leader,
        }
    }
}

/// The `leader` or `ruler` block of a selector, its textures by their place in
/// [`AssetSelector::textures`].
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Wardrobe {
    pub(crate) default: usize,
    pub(crate) options: Vec<Outfit>,
}

/// What a leader who meets `when` wears: one of `textures`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Outfit {
    pub(crate) when: Condition,
    pub(crate) textures: Vec<usize>,
}

impl Portraits {
    /// The winning files of [`DIR`], a later definition of a name replacing an earlier one, with
    /// the selectors of `selectors`, the definitions of [`SELECTORS_DIR`].
    pub(crate) fn load(
        layout: &Layout,
        selectors: &BTreeMap<String, Def>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let mut read = Self {
            selectors: selectors
                .iter()
                .map(|(name, def)| (name.clone(), selector(&def.node, &def.src)))
                .collect(),
            ..Self::default()
        };
        for (root, src) in ParsedDir::load(layout, DIR, diagnostics).roots() {
            for top in root.children().iter().filter(|n| is_block(n)) {
                match top.key_str(src) {
                    Some("character") => read.frame = frame(top, src),
                    Some("portraits") => {
                        read.portraits.extend(named(top, src, portrait));
                    }
                    Some("portrait_groups") => read.groups.extend(named(top, src, group)),
                    _ => {}
                }
            }
        }
        read
    }

    pub fn get(&self, name: &str) -> Option<&PortraitDef> {
        self.portraits.get(name)
    }

    pub fn group(&self, name: &str) -> Option<&PortraitGroup> {
        self.groups.get(name)
    }

    /// Every portrait's name.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.portraits.keys().map(String::as_str)
    }

    /// The portrait `name` names, or the first portrait of the group of that name.
    pub(crate) fn drawn<'a>(&'a self, name: &'a str) -> Option<(&'a str, &'a PortraitDef)> {
        let named = |name: &'a str| Some((name, self.get(name)?));
        named(name).or_else(|| named(self.group(name)?.all.first()?))
    }

    pub(crate) fn selector(&self, name: Option<&str>) -> Option<&AssetSelector> {
        self.selectors.get(name?)
    }
}

/// The definitions of [`SELECTORS_DIR`], which dress a leader and pick what stands behind them.
pub(crate) fn selectors(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeMap<String, Def> {
    // Vanilla repeats its clothes and hair selectors, which is no one's mistake to report.
    let mut parsing = Vec::new();
    let selectors = script::parse_dir(layout, SELECTORS_DIR, globals, &mut parsing);
    diagnostics.extend(
        parsing
            .into_iter()
            .filter(|d| !matches!(d, Diagnostic::Override { .. })),
    );
    selectors
}

fn is_block(node: &Node) -> bool {
    node.scalar_span().is_none()
}

/// Each keyed block of `node` as `read` reads it.
fn named<T>(
    node: &Node,
    src: &[u8],
    read: fn(&Node, &[u8]) -> T,
) -> impl Iterator<Item = (String, T)> {
    node.children()
        .iter()
        .filter(|n| is_block(n))
        .filter_map(move |n| Some((n.key_str(src)?.to_owned(), read(n, src))))
}

fn number(node: &Node, key: &str, src: &[u8]) -> Option<f32> {
    last_scalar(node, key, src)?.parse().ok()
}

/// `key = { x = … y = … }`, a missing side 0.
fn point(node: &Node, key: &str, src: &[u8]) -> Option<[f32; 2]> {
    let at = node.find(key, src)?;
    Some(["x", "y"].map(|side| number(at, side, src).unwrap_or_default()))
}

fn frame(node: &Node, src: &[u8]) -> Frame {
    let base = Frame::default();
    let entity = node.find("entity", src);
    Frame {
        size: point(node, "size", src)
            .filter(|size| size.iter().all(|side| *side > 0.0))
            .unwrap_or(base.size),
        position: entity
            .and_then(|e| point(e, "position", src))
            .unwrap_or(base.position),
        scale: entity
            .and_then(|e| number(e, "scale", src))
            .filter(|scale| *scale > 0.0)
            .unwrap_or(base.scale),
    }
}

fn portrait(node: &Node, src: &[u8]) -> PortraitDef {
    let text = |key: &str| last_scalar(node, key, src).map(str::to_owned);
    PortraitDef {
        entity: text("entity"),
        character_textures: node
            .find_all("character_textures", src)
            .last()
            .map(|list| character_textures(list, src))
            .unwrap_or_default(),
        clothes_selector: text("clothes_selector"),
        attachment_selector: text("attachment_selector"),
        evolves: node.find("portrait_evolution", src).is_some(),
        close_up: CloseUp {
            offset: point(node, "custom_mid_close_up_position_offset", src).unwrap_or_default(),
            scale: number(node, "custom_mid_close_up_scale", src)
                .filter(|scale| *scale > 0.0)
                .unwrap_or(1.0),
        },
    }
}

/// Each texture of a `character_textures` list: a path, or a block that ties one to how the
/// portrait changes, as `tied_texture = { texture = … evolution_variants = { … } }`.
fn character_textures(list: &Node, src: &[u8]) -> Vec<String> {
    list.children()
        .iter()
        .filter_map(|item| match item.scalar_str(src) {
            Some(path) => Some(path),
            None => last_scalar(item, "texture", src),
        })
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The scalars a list holds.
fn words(list: &Node, src: &[u8]) -> Vec<String> {
    list.children()
        .iter()
        .filter_map(|c| c.scalar_str(src).filter(|s| !s.is_empty()))
        .map(str::to_owned)
        .collect()
}

fn group(node: &Node, src: &[u8]) -> PortraitGroup {
    let default = last_scalar(node, "default", src).map(str::to_owned);
    let mut all: Vec<String> = default.clone().into_iter().collect();
    let mut read = |scope: &Node| -> Vec<Members> {
        scope
            .children()
            .iter()
            .filter_map(|block| {
                let alone = match block.key_str(src)? {
                    "add" => false,
                    "set" => true,
                    _ => return None,
                };
                let portraits = words(block.find("portraits", src)?, src);
                for name in &portraits {
                    if !all.contains(name) {
                        all.push(name.clone());
                    }
                }
                Some(Members {
                    alone,
                    when: trigger(block, src),
                    portraits,
                })
            })
            .collect()
    };
    let (mut leader, mut ruler) = (Vec::new(), Vec::new());
    for scope in node.children().iter().filter(|n| is_block(n)) {
        let members = read(scope);
        match scope.key_str(src) {
            Some("leader") => leader = members,
            Some("ruler") => ruler = members,
            _ => {}
        }
    }
    PortraitGroup {
        default,
        leader,
        ruler,
        all,
    }
}

/// `block`'s `trigger`, which always holds when it has none.
fn trigger(block: &Node, src: &[u8]) -> Condition {
    block
        .find("trigger", src)
        .map_or(Condition::Always(true), |t| Condition::compile(t, src))
}

fn selector(node: &Node, src: &[u8]) -> AssetSelector {
    let mut textures = Vec::new();
    let mut place = |path: &str| -> Option<usize> {
        if !is_texture(path) {
            return None;
        }
        Some(textures.iter().position(|t| t == path).unwrap_or_else(|| {
            textures.push(path.to_owned());
            textures.len() - 1
        }))
    };
    if let Some(default) = last_scalar(node, "default", src) {
        place(default);
    }
    let (mut leader, mut ruler) = (Wardrobe::default(), Wardrobe::default());
    for scope in node.children().iter().filter(|n| is_block(n)) {
        let wardrobe = wardrobe(scope, src, &mut place);
        match scope.key_str(src) {
            Some("leader") => leader = wardrobe,
            Some("ruler") => ruler = wardrobe,
            _ => {}
        }
    }
    AssetSelector {
        textures,
        leader,
        ruler,
    }
}

/// One scope of a selector; `place` numbers each texture it names.
fn wardrobe(scope: &Node, src: &[u8], place: &mut impl FnMut(&str) -> Option<usize>) -> Wardrobe {
    let mut read = Wardrobe::default();
    for node in scope.children() {
        match node.key_str(src) {
            Some("default") => {
                if let Some(at) = node.scalar_str(src).and_then(&mut *place) {
                    read.default = at;
                }
            }
            Some("random") => {
                let list = node.find("list", src).map(|list| words(list, src));
                read.options.push(Outfit {
                    when: trigger(node, src),
                    textures: list
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|path| place(path))
                        .collect(),
                });
            }
            Some(path) if is_block(node) => {
                if let Some(at) = place(path) {
                    read.options.push(Outfit {
                        when: Condition::compile(node, src),
                        textures: vec![at],
                    });
                }
            }
            _ => {}
        }
    }
    read
}

fn is_texture(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".dds")
}
