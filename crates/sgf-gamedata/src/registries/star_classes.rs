//! `common/star_classes`: how a `galactic_object.star_class` is drawn, and the weighted
//! lists (`randomizers`) an initializer draws one from.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use sgf_core::cst::Node;

use crate::GameData;
use crate::install::layers::{Layout, VANILLA};
use crate::install::script::{self, Def, ParsedDir, Range};
use crate::registries::registry::{self, FromDef, Registry};

pub type StarClasses = Registry<StarClass>;
pub type StarLists = Registry<StarList>;

#[derive(Debug, Clone, PartialEq)]
pub struct StarClass {
    pub key: String,
    /// The file the winning definition was read from.
    pub source: PathBuf,
    pub class: String,
    pub icon: Option<String>,
    pub icon_scale: f64,
    /// Each `planet = { key = pc_… class = … }`: the planet class of each star body, with the
    /// `class` it is lit as, which names its `gfx/worldgfx` settings; an entry without one
    /// takes the system's own `class`.
    pub planets: Vec<StarPlanet>,
    /// The class the game swaps this one for during a crisis, when it has one.
    pub crisis_star_class: Option<String>,
    /// The weight a fresh galaxy draws this class with; `0` when the definition omits it, as
    /// crisis variants and classes set only by events do.
    pub spawn_odds: f64,
    /// How many planets a system of this class spawns when its initializer leaves it open.
    pub num_planets: Option<Range>,
    /// `pc_… = { spawn_odds = n }`: what a random draw multiplies that planet class's own
    /// odds by around this star.
    pub planet_odds: Vec<(String, f64)>,
    /// The keys of its `modifier` block: the effects a system of it has on what is in it, a
    /// black hole's, a pulsar's. Empty for most classes.
    pub modifiers: Vec<String>,
    /// Its definition writes only a `class` and zero `spawn_odds`: a key kept valid for the
    /// scripts that name it, with no star body, planet count or anything else a system uses.
    pub placeholder: bool,
    /// It is never rolled and lists more star bodies than any class the base game's own files
    /// define, so the list holds the stars a system of it may have rather than one entry per
    /// star.
    pub alternatives: bool,
    /// The base game's own files define a class of this key, whether or not a mod replaced it.
    pub base_game: bool,
    /// Where its definition starts in its file.
    pub offset: usize,
    /// Its place in the order the game reads the definitions: by file in load order, then
    /// within its file. A tie between classes goes to the earlier.
    pub order: usize,
}

/// One `planet = { key = pc_… class = … }` of a [`StarClass`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarPlanet {
    pub key: String,
    pub lighting: String,
}

impl StarClass {
    /// Its `modifier` block is not empty.
    pub fn effects(&self) -> bool {
        !self.modifiers.is_empty()
    }

    /// A class of the base game that a galaxy rolls, of one star or several: the ones a short list
    /// offers, whatever mods are on.
    pub fn regular(&self) -> bool {
        self.base_game && !self.planets.is_empty() && self.spawn_odds > 0.0
    }

    pub fn texture_icon(&self) -> &str {
        self.icon.as_deref().unwrap_or(&self.class)
    }

    /// Each `planet = { key = pc_… }` in order: the planet class of each star body, two or
    /// three of them for a binary or trinary system.
    pub fn planet_keys(&self) -> impl Iterator<Item = &str> {
        self.planets.iter().map(|p| p.key.as_str())
    }

    /// The factor this star puts on `planet_class`'s odds; `1` unless it names the class.
    pub fn planet_odds(&self, planet_class: &str) -> f64 {
        self.planet_odds
            .iter()
            .find(|(key, _)| key == planet_class)
            .map_or(1.0, |(_, odds)| *odds)
    }
}

impl StarLists {
    /// The lists written under their own key in `defs`, and `named`, the `random_list` ones. A
    /// `random_list` wins over a keyed list of the same name, wherever each is written.
    pub(crate) fn read(defs: &BTreeMap<String, Def>, named: BTreeMap<String, Vec<String>>) -> Self {
        let mut lists: Self = registry::from_defs(defs);
        for (key, stars) in named {
            lists.insert(key.clone(), StarList { key, stars });
        }
        lists
    }
}

impl StarClasses {
    /// These classes, each never rolled marked [`StarClass::alternatives`] against `most`, the
    /// most star bodies a base-game class has ([`base_game_bodies`]), and each of `base_game`'s
    /// keys marked [`StarClass::base_game`]. Each takes its [`StarClass::order`] from `files`,
    /// the directory's files in load order.
    pub(crate) fn marked(
        &self,
        most: usize,
        base_game: &BTreeSet<String>,
        files: &[PathBuf],
    ) -> Self {
        let mut read: Vec<(usize, usize, &str)> = self
            .iter()
            .map(|c| {
                let file = files.iter().position(|f| *f == c.source);
                (file.unwrap_or(usize::MAX), c.offset, c.key.as_str())
            })
            .collect();
        read.sort_unstable();
        let order = |key: &str| read.iter().position(|(_, _, held)| *held == key);
        self.iter()
            .map(|class| {
                let class = StarClass {
                    alternatives: class.spawn_odds == 0.0 && class.planets.len() > most,
                    base_game: base_game.contains(&class.key),
                    order: order(&class.key).unwrap_or(usize::MAX),
                    ..class.clone()
                };
                (class.key.clone(), class)
            })
            .collect()
    }
}

/// The most star bodies a class in the install's own files of `dir` lists, or one when none
/// lists any. Read from those files even where a mod's file of the same name replaced them,
/// so no mod moves the count.
pub(crate) fn base_game_bodies(dir: &ParsedDir, layout: &Layout) -> usize {
    let mut most = 1;
    dir.vanilla_roots(layout, |root, src| {
        for def in root.children() {
            if let Some(class) = def.find("class", src).and_then(|c| c.scalar_str(src)) {
                most = most.max(planets(def, src, class).len());
            }
        }
    });
    most
}

/// Each `planet = { key = pc_… class = … }` of the class `def`, lit as `class` unless it
/// names its own.
fn planets(def: &Node, src: &[u8], class: &str) -> Vec<StarPlanet> {
    def.find_all("planet", src)
        .filter_map(|p| {
            let key = p.find("key", src)?.scalar_str(src)?.to_owned();
            let lighting = p
                .find("class", src)
                .and_then(|c| c.scalar_str(src))
                .unwrap_or(class)
                .to_owned();
            Some(StarPlanet { key, lighting })
        })
        .collect()
}

impl GameData {
    /// The mod star class `class` comes from, by its name, when this install knows it; `None`
    /// for the base game.
    pub fn star_class_source(&self, class: &str) -> Option<String> {
        let def = self.bodies.star_classes.get(class)?;
        let (layer, _) = self.layout.layer_of(&def.source)?;
        (layer.name != VANILLA).then(|| layer.name.clone())
    }
}

impl FromDef for StarClass {
    const DIR: &'static str = "common/star_classes";

    /// The weighted lists beside the classes (`rl_binary_stars = { stars = { … } }`) have no
    /// `class`; a placeholder class with no bodies still has one.
    fn skip(def: &Def) -> bool {
        def.scalar("class").is_none()
    }

    fn read(key: String, def: &Def) -> Self {
        let class = def.scalar("class").unwrap_or_default().to_owned();
        let planets = planets(&def.node, &def.src, &class);
        let planet_odds = def
            .node
            .children()
            .iter()
            .filter_map(|child| {
                let class = child.key_str(&def.src)?.strip_prefix("pc_")?;
                Some((format!("pc_{class}"), def.number_in(child, "spawn_odds")?))
            })
            .collect();
        let spawn_odds = def.number("spawn_odds").unwrap_or(0.0);
        let only_named = def
            .node
            .children()
            .iter()
            .all(|child| matches!(child.key_str(&def.src), Some("class" | "spawn_odds")));
        Self {
            key,
            source: def.file.clone(),
            class,
            icon: def.scalar("icon").map(str::to_owned),
            icon_scale: def.number("icon_scale").unwrap_or(1.0),
            planets,
            crisis_star_class: def.scalar("crisis_star_class").map(str::to_owned),
            spawn_odds,
            num_planets: def.range("num_planets"),
            planet_odds,
            modifiers: def
                .node
                .find_all("modifier", &def.src)
                .flat_map(|modifier| modifier.children())
                .filter_map(|child| child.key_str(&def.src).map(str::to_owned))
                .collect(),
            placeholder: only_named && spawn_odds == 0.0,
            alternatives: false,
            base_game: false,
            offset: def.node.key.map_or(0, |key| key.start),
            order: 0,
        }
    }
}

/// `rl_… = { stars = { sc_… } }` or `random_list = { name = rl_… stars = { sc_… } }`: the
/// star classes an initializer's `class` draws from, each weighted by its own `spawn_odds`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarList {
    pub key: String,
    pub stars: Vec<String>,
}

impl FromDef for StarList {
    const DIR: &'static str = "common/star_classes";

    fn skip(def: &Def) -> bool {
        def.node.key_str(&def.src) == Some(script::RANDOM_LIST)
            || def.node.find("stars", &def.src).is_none()
    }

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            stars: script::list_items(&def.node, "stars", &def.src),
        }
    }
}
