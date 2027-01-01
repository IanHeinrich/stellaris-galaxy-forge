//! `common/technology`: the technologies an empire can research, in definition order, and from
//! its `tier` folder what opens each tier.

use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::cst::Node;
use sgf_core::ops::ResearchArea;

use crate::Diagnostic;
use crate::condition::Condition;
use crate::install::layers::Layout;
use crate::install::script::{self, Def, ParsedDir, Variables};
use crate::registries::registry::{self, FromDef, InOrder, Registry};
use crate::weight::Weight;

pub type Technologies = InOrder<TechnologyDef>;
pub type TechnologyTiers = Registry<TierDef>;
pub type TechnologyCategories = Registry<CategoryDef>;

/// The folder the technologies, their categories and their tiers are in.
pub(crate) const DIR: &str = "common/technology";
const TIERS: &str = "common/technology/tier";
const CATEGORIES: &str = "common/technology/category";
/// The folders of [`DIR`] that hold something other than technologies.
const NOT_TECHNOLOGIES: [&str; 2] = ["category", "tier"];

#[derive(Debug, Clone, PartialEq)]
pub struct TechnologyDef {
    pub key: String,
    pub area: ResearchArea,
    /// The category it is filed under, by key; the game's own technologies have one each.
    pub category: Option<String>,
    pub tier: u32,
    /// The points it takes before the galaxy's settings and the empire's size change them; `None`
    /// where the file works it out while the game runs.
    pub cost: Option<f64>,
    /// How often it can be researched, for one that can be more than once.
    pub repeats: Option<Repeats>,
    /// Which empires start with it; `None` for one that none does.
    pub start: Option<Condition>,
    pub rare: bool,
    pub dangerous: bool,
    /// Whether the debris of ships that use it can give it.
    pub from_debris: bool,
    /// A `GFX_` sprite or the name of another technology's icon; `None` for its own.
    pub icon: Option<String>,
    /// What it needs: of each group, any one.
    pub requires: Vec<Vec<String>>,
    /// Which empires it can be offered to.
    pub potential: Condition,
    /// How likely it is to be offered; `None` for one the game never deals by itself.
    pub weight: Option<Weight>,
    /// The modifiers it gives, by key, and how much of each.
    pub effects: Vec<(String, f64)>,
    /// The localisation keys of what its tooltip says it unlocks.
    pub unlock_titles: Vec<String>,
    /// What it is to some empires instead: the first whose condition holds.
    pub swaps: Vec<TechnologySwap>,
    /// The definition file it was read from.
    pub source: PathBuf,
}

/// Another technology that one stands as, to the empires `when` holds for.
#[derive(Debug, Clone, PartialEq)]
pub struct TechnologySwap {
    /// The key its name, description and icon are under.
    pub name: String,
    pub own_icon: bool,
    /// `None` where it keeps those of the technology.
    pub area: Option<ResearchArea>,
    pub category: Option<String>,
    pub when: Condition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeats {
    Forever,
    UpTo(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TierDef {
    /// How many technologies of the tier below, in the same area, open it.
    pub needs: u32,
    pub weight: TierWeight,
}

/// What the weight of each technology of a tier is times.
#[derive(Debug, Clone, PartialEq)]
pub struct TierWeight {
    pub base: f64,
    /// What each technology of a kind the empire has researched adds.
    pub each: Vec<(Counted, f64)>,
}

/// The technologies a [`TierWeight`] counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counted {
    OfTier(u32),
    Repeatable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CategoryDef {
    /// The path of its icon.
    pub icon: Option<String>,
}

impl FromDef for CategoryDef {
    const DIR: &'static str = CATEGORIES;

    fn read(_key: String, def: &Def) -> Self {
        Self {
            icon: def.scalar("icon").map(str::to_owned),
        }
    }
}

impl FromDef for TierDef {
    const DIR: &'static str = TIERS;

    fn read(_key: String, def: &Def) -> Self {
        let needs = def.number("previously_unlocked").unwrap_or(0.0);
        Self {
            needs: script::whole(needs),
            weight: TierWeight::read(def),
        }
    }
}

impl TierWeight {
    /// The `weight_modifier` of the tier `def`. What it adds by anything but a count of
    /// technologies is left out.
    fn read(def: &Def) -> Self {
        let src = &def.src;
        let block = def.node.find("weight_modifier", src);
        let each = |rule: &Node| {
            let scalar = |key| rule.find(key, src)?.scalar_str(src);
            let counted = match scalar("trigger")? {
                "num_researched_techs_of_tier" => {
                    let tier = def.number_in(rule.find("parameters", src)?, "tier")?;
                    Counted::OfTier(script::whole(tier))
                }
                "num_repeatable_techs" => Counted::Repeatable,
                _ => return None,
            };
            let times = def.number_in(rule, "mult").unwrap_or(1.0);
            (scalar("mode") == Some("add")).then_some((counted, times))
        };
        Self {
            base: (block.and_then(|block| def.number_in(block, "base"))).unwrap_or(1.0),
            each: (block.iter())
                .flat_map(|block| block.find_all("complex_trigger_modifier", src))
                .filter_map(each)
                .collect(),
        }
    }
}

impl TechnologyDef {
    /// `None` for a block that names no area, which is no technology.
    fn read(key: String, def: &Def) -> Option<Self> {
        let (node, src) = (&def.node, &def.src);
        let area = area_named(def.scalar("area"))?;
        let mut unlock_titles = Vec::new();
        if let Some(said) = node.find("prereqfor_desc", src) {
            let mut titles = Vec::new();
            script::find_deep(said, "title", src, &mut titles);
            unlock_titles.extend(
                titles
                    .iter()
                    .filter_map(|t| t.scalar_str(src))
                    .map(str::to_owned),
            );
        }
        let condition = |node: &Node, key| {
            (node.find(key, src)).map_or(Condition::Always(true), |block| {
                Condition::of_def(block, def)
            })
        };
        Some(Self {
            area,
            category: script::list_items(node, "category", src).into_iter().next(),
            tier: script::whole(def.number("tier").unwrap_or(0.0)),
            cost: def.number("cost"),
            repeats: def.number("levels").map(|levels| match levels {
                levels if levels < 0.0 => Repeats::Forever,
                levels => Repeats::UpTo(script::whole(levels)),
            }),
            start: (def.flag("start_tech")).then(|| condition(node, "starting_potential")),
            rare: def.flag("is_rare"),
            dangerous: def.flag("is_dangerous"),
            from_debris: def.flag("is_reverse_engineerable"),
            icon: def.scalar("icon").map(str::to_owned),
            requires: groups(node, src),
            potential: condition(node, "potential"),
            weight: weight(def).filter(Weight::ever_positive),
            effects: (node.find("modifier", src))
                .map(|block| def.numbers(block))
                .unwrap_or_default(),
            unlock_titles,
            swaps: (node.find_all("technology_swap", src))
                .filter_map(|swap| {
                    let scalar = |key| swap.find(key, src)?.scalar_str(src);
                    Some(TechnologySwap {
                        name: scalar("name")?.to_owned(),
                        own_icon: scalar("inherit_icon") == Some("no"),
                        area: area_named(scalar("area")),
                        category: script::list_items(swap, "category", src).into_iter().next(),
                        when: condition(swap, "trigger"),
                    })
                })
                .collect(),
            source: def.file.clone(),
            key,
        })
    }
}

fn area_named(key: Option<&str>) -> Option<ResearchArea> {
    (ResearchArea::ALL.into_iter()).find(|area| key == Some(area.key()))
}

/// The `prerequisites` of `node`: each technology alone, and each `OR` of several as one group.
pub(crate) fn groups(node: &Node, src: &[u8]) -> Vec<Vec<String>> {
    let scalar = |item: &Node| item.scalar_str(src).map(str::to_owned);
    (node.find_all("prerequisites", src))
        .flat_map(|block| block.children())
        .map(|item| match item.scalar_span() {
            Some(_) => scalar(item).into_iter().collect(),
            None => item.children().iter().filter_map(scalar).collect(),
        })
        .filter(|group: &Vec<String>| !group.is_empty())
        .collect()
}

/// Its `weight` as its `weight_modifier` changes it. A weight the game works out while it runs
/// counts as one.
fn weight(def: &Def) -> Option<Weight> {
    def.node.find("weight", &def.src)?;
    let base = def.number("weight").unwrap_or(1.0);
    Some(Weight::read(&def.node, "weight_modifier", def, base).unwrap_or(Weight::fixed(base)))
}

pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> (Technologies, TechnologyTiers, TechnologyCategories) {
    let files = (layout.winners_in(DIR).into_iter())
        .filter(|won| {
            let below = won.rel.get(DIR.len() + 1..).unwrap_or_default();
            !(NOT_TECHNOLOGIES.iter()).any(|dir| {
                below
                    .split_once('/')
                    .is_some_and(|(first, _)| first.eq_ignore_ascii_case(dir))
            })
        })
        .map(|won| won.path)
        .collect();
    let technologies = ParsedDir::read(DIR, files, diagnostics, &mut crate::meter::Meter::silent())
        .into_defs_in_order(globals, diagnostics)
        .into_iter()
        .filter_map(|(key, def)| Some((key.clone(), TechnologyDef::read(key, &def)?)))
        .collect();
    let tiers = registry::load(layout, globals, diagnostics);
    let categories = registry::load(layout, globals, diagnostics);
    (technologies, tiers, categories)
}
