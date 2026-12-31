//! Which systems are special (leviathan lairs, enclaves, landmarks …) and
//! why. The save's flags are ground truth; game data adds what the
//! initializer and the countries it spawns say, and supplies display names.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sgf_core::export::policy::{Flagged, is_generic_initializer};
use sgf_core::format::save::details::DetailsProjection;
use sgf_core::projections::galaxy::{CountryNode, GalaxyGraph, SystemNode, display_name};
use sgf_core::projections::name::NameTemplate;
use sgf_core::session::Session;
use ts_rs::TS;

use crate::GameData;
use crate::generate::star_pick_layouts;
use crate::initializers::{FlagIcon, Initializer, SpawnedCountry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SpecialKind {
    Leviathan,
    Enclave,
    Marauder,
    HolyWorld,
    FallenEmpire,
    Landmark,
    Unique,
    Contingency,
    HorizonSignal,
    Cutholoid,
}

/// The `usage` of the initializers an empire starts on: the game's random starts, the
/// prescripted empires' and the origins'.
const HOME_START_USAGES: [&str; 3] = ["empire_init", "custom_empire", "origin"];
/// The `usage` of a fallen empire's initializer.
const FALLEN_EMPIRE_USAGE: &str = "fallen_empire_init";

/// What a system is by its initializer's `usage` and star flags and by its own star flags,
/// before the countries the initializer spawns. Prepare's rows and the special-system list
/// both read it. The system's own flags count as much as the initializer's, though a
/// scenario's systems carry none today.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InitializerCategory {
    /// An empire starts on it: by `usage`, or by the home flag a prescripted empire's start
    /// carries under the ordinary usage.
    pub home_start: bool,
    pub fallen_empire: bool,
    pub flagged: Flagged,
}

pub fn category(init: Option<&Initializer>, system_flags: &[String]) -> InitializerCategory {
    let init_flags = init.into_iter().flat_map(|init| &init.flags);
    let flagged = Flagged::read(init_flags.chain(system_flags).map(String::as_str));
    let usage = init.and_then(|init| init.usage.as_deref());
    InitializerCategory {
        home_start: flagged.home || usage.is_some_and(|usage| HOME_START_USAGES.contains(&usage)),
        fallen_empire: usage == Some(FALLEN_EMPIRE_USAGE),
        flagged,
    }
}

/// Precedence: a system's primary kind is the first of these it matches. A holy world comes
/// before its fallen empire, whose systems the map shows as territory rather than badges, and a
/// scripted system stays `Unique` whatever hidden content it holds.
pub const KIND_ORDER: [SpecialKind; 10] = [
    SpecialKind::Leviathan,
    SpecialKind::Enclave,
    SpecialKind::Marauder,
    SpecialKind::HolyWorld,
    SpecialKind::FallenEmpire,
    SpecialKind::Landmark,
    SpecialKind::Unique,
    SpecialKind::Contingency,
    SpecialKind::HorizonSignal,
    SpecialKind::Cutholoid,
];

/// Content galaxy generation places that waits for something to trigger it.
const HIDDEN_CONTENT: [SpecialKind; 3] = [
    SpecialKind::Contingency,
    SpecialKind::HorizonSignal,
    SpecialKind::Cutholoid,
];

impl SpecialKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Leviathan => "leviathan",
            Self::Enclave => "enclave",
            Self::Marauder => "marauder",
            Self::HolyWorld => "holy_world",
            Self::FallenEmpire => "fallen_empire",
            Self::Landmark => "landmark",
            Self::Contingency => "contingency",
            Self::HorizonSignal => "horizon_signal",
            Self::Cutholoid => "cutholoid",
            Self::Unique => "unique",
        }
    }

    /// The message key of the name the app's chips and rows give the kind
    /// (`app/src/lib/special.ts`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Leviathan => "edits.special.leviathan.label",
            Self::Enclave => "edits.special.enclave.label",
            Self::Marauder => "edits.special.marauder.label",
            Self::HolyWorld => "edits.special.holy_world.label",
            Self::FallenEmpire => "edits.special.fallen_empire.label",
            Self::Landmark => "edits.special.landmark.label",
            Self::Contingency => "edits.special.contingency.label",
            Self::HorizonSignal => "edits.special.horizon_signal.label",
            Self::Cutholoid => "edits.special.cutholoid.label",
            Self::Unique => "edits.special.unique.label",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CountryRef {
    /// The save's country, when one stands in the system or carries the same name key.
    pub id: Option<u32>,
    pub name_key: String,
    /// Localised, when game data is present and knows the key.
    pub name: Option<String>,
    pub country_type: String,
    pub icon: Option<FlagIcon>,
    /// `name` was built from a template with variables (a procedurally assembled empire
    /// name), not a fixed key or literal: a caller that wants a stable label should prefer
    /// something else, such as [`SpecialSystem::label_is_generated_name`].
    pub generated_name: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpecialSystem {
    pub id: u32,
    pub primary: SpecialKind,
    /// Every kind matched, in [`KIND_ORDER`].
    pub kinds: Vec<SpecialKind>,
    pub initializer: String,
    /// The initializer exists in the loaded game data.
    pub initializer_known: bool,
    /// The file (name only, no directory) the initializer was defined in.
    pub source_file: Option<String>,
    pub flags: Vec<String>,
    /// Countries the initializer (or one that spawned it) creates; when it creates none,
    /// the countries the save itself puts in the system.
    pub countries: Vec<CountryRef>,
    pub label: String,
    /// `label` came from a present country's procedurally generated name (a spawned
    /// enclave's own randomly-assembled name, say), not a fixed one: a caller that wants
    /// a stable label, such as a map badge, should prefer the initializer's name instead.
    pub label_is_generated_name: bool,
}

/// A country the save puts in a system: the owner of a fleet or starbase standing there.
/// Mercenary, shroudwalker and salvager enclaves and some leviathans are spawned by an
/// event, so the save is the only place their country appears.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentCountry {
    pub id: u32,
    pub name_key: String,
    pub name: NameTemplate,
    pub country_type: String,
    pub icon: Option<FlagIcon>,
}

/// System id → the countries present in it, in the save's order.
pub type PresentCountries = HashMap<u32, Vec<PresentCountry>>;

/// The countries each system's fleets and starbases belong to, its own owner aside.
/// Cheap: it reads the already-built details projection.
pub fn present_countries(graph: &GalaxyGraph, details: &DetailsProjection) -> PresentCountries {
    let by_id: HashMap<u32, &CountryNode> = graph.countries.iter().map(|c| (c.id, c)).collect();
    graph
        .systems
        .values()
        .filter_map(|node| {
            let raw = details.raw(node.id)?;
            let owners = raw
                .starbases
                .iter()
                .filter_map(|s| s.owner)
                .chain(raw.fleets.iter().filter_map(|f| f.owner));
            let mut present: Vec<PresentCountry> = Vec::new();
            let mut seen: Vec<u32> = Vec::new();
            for owner in owners {
                if Some(owner) == node.owner || seen.contains(&owner) {
                    continue;
                }
                seen.push(owner);
                present.extend(by_id.get(&owner).map(|c| PresentCountry {
                    id: c.id,
                    name_key: c.name_key.clone(),
                    name: c.name.clone(),
                    country_type: c.country_type.clone(),
                    icon: c.flag_icon.as_ref().map(|f| FlagIcon {
                        category: f.category.clone(),
                        file: f.file.clone(),
                    }),
                }));
            }
            (!present.is_empty()).then_some((node.id, present))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KindCount {
    pub kind: SpecialKind,
    /// Systems whose `kinds` include this one.
    pub count: u32,
    /// Systems whose primary kind this is.
    pub primary_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpecialSystems {
    /// In the save's system order.
    pub systems: Vec<SpecialSystem>,
    /// One entry per kind in [`KIND_ORDER`], zeros included.
    pub counts: Vec<KindCount>,
    pub with_game_data: bool,
}

/// Classify an open session's systems, building its details projection so that a system
/// whose initializer creates no country is still named after the country standing in it.
pub fn classify_session(session: &Session, gd: Option<&GameData>) -> SpecialSystems {
    let present = session
        .details()
        .map(|details| present_countries(session.graph(), &details))
        .unwrap_or_default();
    classify_with_countries(session.graph(), gd, &present)
}

/// Classify every system of `graph`; `gd` enriches the flag-only rules and
/// supplies names.
pub fn classify(graph: &GalaxyGraph, gd: Option<&GameData>) -> SpecialSystems {
    classify_with_countries(graph, gd, &PresentCountries::default())
}

/// [`classify`], naming a system after the country standing in it when no initializer
/// creates one; see [`present_countries`].
pub fn classify_with_countries(
    graph: &GalaxyGraph,
    gd: Option<&GameData>,
    present: &PresentCountries,
) -> SpecialSystems {
    let mut by_name_key: HashMap<&str, u32> = HashMap::new();
    for country in &graph.countries {
        by_name_key
            .entry(country.name_key.as_str())
            .or_insert(country.id);
    }
    let drawn: HashSet<&str> = gd
        .map(|gd| {
            star_pick_layouts(gd)
                .into_iter()
                .map(|init| init.name.as_str())
                .collect()
        })
        .unwrap_or_default();
    let systems: Vec<SpecialSystem> = graph
        .order
        .iter()
        .filter_map(|id| graph.systems.get(id))
        .filter_map(|node| {
            let here = present.get(&node.id).map_or(&[][..], Vec::as_slice);
            classify_one(node, gd, here, &by_name_key, &drawn)
        })
        .collect();
    let counts = KIND_ORDER
        .iter()
        .map(|&kind| KindCount {
            kind,
            count: tally(&systems, |s| s.kinds.contains(&kind)),
            primary_count: tally(&systems, |s| s.primary == kind),
        })
        .collect();
    SpecialSystems {
        systems,
        counts,
        with_game_data: gd.is_some(),
    }
}

fn tally(systems: &[SpecialSystem], pred: impl Fn(&SpecialSystem) -> bool) -> u32 {
    u32::try_from(systems.iter().filter(|s| pred(s)).count()).unwrap_or(u32::MAX)
}

/// What game data adds to one system's classification.
#[derive(Default)]
struct Enrichment<'a> {
    known: bool,
    source_file: Option<String>,
    leviathan: bool,
    enclave: bool,
    fallen_empire: bool,
    countries: Vec<&'a SpawnedCountry>,
}

fn enrich<'a>(node: &SystemNode, gd: Option<&'a GameData>) -> Enrichment<'a> {
    let Some(gd) = gd else {
        return Enrichment::default();
    };
    let own = gd.initializers.get(&node.initializer);
    let chain: Vec<&Initializer> = own
        .into_iter()
        .chain(gd.initializers.ancestors(&node.initializer))
        .collect();
    let countries: Vec<&SpawnedCountry> = chain.iter().flat_map(|i| &i.countries).collect();
    let country_type = |c: &&SpawnedCountry| gd.empires.country_types.get(&c.country_type);
    Enrichment {
        known: own.is_some(),
        source_file: own
            .and_then(|i| i.source.file_name())
            .map(|f| f.to_string_lossy().into_owned()),
        leviathan: countries
            .iter()
            .filter_map(country_type)
            .any(|t| t.is_leviathan()),
        enclave: countries
            .iter()
            .filter_map(country_type)
            .any(|t| t.is_enclave),
        fallen_empire: chain.iter().any(|i| category(Some(i), &[]).fallen_empire)
            || countries
                .iter()
                .filter_map(country_type)
                .any(|t| t.fallen_empire),
        countries,
    }
}

fn classify_one(
    node: &SystemNode,
    gd: Option<&GameData>,
    present: &[PresentCountry],
    by_name_key: &HashMap<&str, u32>,
    drawn: &HashSet<&str>,
) -> Option<SpecialSystem> {
    let extra = enrich(node, gd);
    let kinds = kinds_of(node, &extra, drawn);
    let primary = *kinds.first()?;
    let countries: Vec<CountryRef> = if extra.countries.is_empty() {
        present_refs(gd, present, primary)
    } else {
        extra
            .countries
            .iter()
            .map(|c| CountryRef {
                id: by_name_key.get(c.name_key.as_str()).copied(),
                name_key: c.name_key.clone(),
                name: gd.and_then(|gd| gd.loc.get(&c.name_key)),
                country_type: c.country_type.clone(),
                icon: c.icon.clone(),
                generated_name: false,
            })
            .collect()
    };
    let label_country = countries.iter().find(|c| c.name.is_some());
    let label = label_country
        .and_then(|c| c.name.clone())
        .or_else(|| gd.map(|gd| gd.loc.resolve_template(&node.name)))
        .unwrap_or_else(|| node.display_name());
    let label_is_generated_name = label_country.is_some_and(|c| c.generated_name);
    Some(SpecialSystem {
        id: node.id,
        primary,
        kinds,
        initializer: node.initializer.clone(),
        initializer_known: extra.known,
        source_file: extra.source_file.clone(),
        flags: node.flag_names(),
        countries,
        label,
        label_is_generated_name,
    })
}

/// The countries standing in the system, the one whose type fits `primary` first. A
/// country the game names outright resolves through its own template (a spawned
/// enclave's country has no fixed loc key, only the save's own name); where localisation
/// has no entry at all, the save's own text stands in.
fn present_refs(
    gd: Option<&GameData>,
    present: &[PresentCountry],
    primary: SpecialKind,
) -> Vec<CountryRef> {
    let mut ordered: Vec<&PresentCountry> = present.iter().collect();
    ordered.sort_by_key(|c| !fits_kind(gd, c, primary));
    ordered
        .into_iter()
        .map(|c| CountryRef {
            id: Some(c.id),
            name_key: c.name_key.clone(),
            name: Some(match gd {
                Some(gd) => gd.loc.resolve_template(&c.name),
                None => display_name(&c.name_key),
            }),
            country_type: c.country_type.clone(),
            icon: c.icon.clone(),
            generated_name: !c.name.variables.is_empty(),
        })
        .collect()
}

fn fits_kind(gd: Option<&GameData>, country: &PresentCountry, kind: SpecialKind) -> bool {
    let Some(country_type) = gd.and_then(|gd| gd.empires.country_types.get(&country.country_type))
    else {
        return false;
    };
    match kind {
        SpecialKind::Leviathan => country_type.is_leviathan(),
        SpecialKind::Enclave => country_type.is_enclave,
        SpecialKind::HolyWorld | SpecialKind::FallenEmpire => country_type.fallen_empire,
        _ => false,
    }
}

/// Every kind the system matches, in [`KIND_ORDER`]; `Unique` only when nothing but hidden
/// content matched. A Contingency hub is never `Unique`: its initializer is what places the hub.
fn kinds_of(node: &SystemNode, extra: &Enrichment<'_>, drawn: &HashSet<&str>) -> Vec<SpecialKind> {
    let matched: Vec<SpecialKind> = KIND_ORDER
        .into_iter()
        .filter(|&kind| kind != SpecialKind::Unique && matches(node, extra, kind))
        .collect();
    let unique = matched.iter().all(|kind| HIDDEN_CONTENT.contains(kind))
        && !matched.contains(&SpecialKind::Contingency)
        && is_unique_initializer(&node.initializer, drawn);
    KIND_ORDER
        .into_iter()
        .filter(|kind| matched.contains(kind) || (unique && *kind == SpecialKind::Unique))
        .collect()
}

/// `holy_system_1` to `_4`, which the Holy Guardians' `fallen_holy_0N` initializers set.
const HOLY_SYSTEM_PREFIX: &str = "holy_system_";

fn matches(node: &SystemNode, extra: &Enrichment<'_>, kind: SpecialKind) -> bool {
    let has = |flag: &str| node.has_flag(flag);
    // The save's flags alone: they are ground truth, and game data only adds to them.
    let flagged = category(None, &node.flag_names()).flagged;
    match kind {
        SpecialKind::Leviathan => flagged.guardian || extra.leviathan,
        SpecialKind::Enclave => flagged.enclave || extra.enclave,
        SpecialKind::Marauder => flagged.marauder,
        SpecialKind::FallenEmpire => node.initializer.starts_with("fallen_") || extra.fallen_empire,
        SpecialKind::Landmark => flagged.landmark,
        SpecialKind::HolyWorld => node
            .flags
            .iter()
            .any(|f| f.name.starts_with(HOLY_SYSTEM_PREFIX)),
        SpecialKind::Contingency => has("AI_hub"),
        SpecialKind::HorizonSignal => has("horizonsignal_spawn"),
        SpecialKind::Cutholoid => has("hidden_cutholoid"),
        SpecialKind::Unique => false,
    }
}

/// A layout neither the game's standard ones (without game data, the only ones known) nor
/// one of the install's the generator draws for Random or a star pick, the set `drawn`.
fn is_unique_initializer(initializer: &str, drawn: &HashSet<&str>) -> bool {
    !initializer.is_empty() && !is_generic_initializer(initializer) && !drawn.contains(initializer)
}
