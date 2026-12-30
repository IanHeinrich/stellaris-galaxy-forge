//! What a `planets.planet` entity says about itself.
//!
//! 4.x moved pops, districts and buildings into `colony`, so the planet names its colony
//! and the pop count is read from there; everything else is on the planet.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::system::MOON_FLAG;
use crate::entity::facts::species::species_name;
use crate::entity::facts::{Sheet, count, other, reference, system, table_entry};
use crate::entity::views::{
    EntityAddr, EntityKind, PlanetPage, PlanetPageAnomaly, PlanetPageClearing, PlanetPageColony,
    PlanetPageDeposit, PlanetPageDigSite, PlanetPageDistrict, PlanetPageMoon, PlanetPageSpecies,
    PlanetPageTimedModifier,
};
use crate::format::save::dig_sites;
use crate::format::save::read::colony::colony_of;
use crate::keys;
use crate::projections::galaxy::StarClasses;
use crate::projections::name::NameTemplate;
use crate::projections::read;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct PlanetFacts {
    pub class: String,
    pub size: Option<u32>,
    pub name: NameTemplate,
    pub name_key: String,
    pub owner: Option<u32>,
    pub controller: Option<u32>,
    /// `coordinate.origin`: the system the planet orbits in.
    pub origin: Option<u32>,
    pub moon_of: Option<u32>,
    /// The colony it holds; `None` for one whose colony is gone, whatever id it kept.
    pub colony: Option<u32>,
    pub colonize_date: String,
    /// Deposit ids in save order; the caller turns them into `deposit` keys.
    pub deposits: Vec<u32>,
    pub orbitals: u32,
    pub flags: u32,
    /// `binary_flags`, zero when the entity writes none.
    pub binary_flags: u32,
    /// `anomaly`: the category of the anomaly the planet holds.
    pub anomaly: Option<String>,
    /// `entity_name`: the model the planet is drawn as, in place of its class's.
    pub entity_name: Option<String>,
    /// `surveyed_by`: the first country to survey it.
    pub surveyed_by: Option<u32>,
    /// `picture`: the landscape shown for the planet, in place of its class's.
    pub picture: Option<String>,
    /// `shipclass_orbital_station`: the mining or research station's fleet.
    pub station: Option<u32>,
}

/// The `megastructures` rows the planet names, the null id aside: one `megastructure` key up to
/// 4.5.4, a `megastructures` list from 4.6.
pub(crate) fn megastructures(node: &Node, src: &[u8]) -> Vec<u32> {
    node.find_all(keys::MEGASTRUCTURE, src)
        .filter_map(|key| key.scalar_str(src)?.parse().ok())
        .chain(read::ids(node, keys::MEGASTRUCTURES, src))
        .filter(|&id| id != NULL_ID)
        .collect()
}

/// Whether a structure is taken to have made the planet, such as a cosmogenesis world: it has
/// the planet flag `megastructure`, and not from a Galactic Hall standing on it.
pub(crate) fn made_by_structure(node: &Node, src: &[u8]) -> bool {
    read::has_flag(node, src, keys::MEGASTRUCTURE)
        && !read::has_flag(node, src, keys::HAS_GALACTIC_HALL)
}

pub(crate) fn read(doc: &Document, node: &Node, src: &[u8]) -> PlanetFacts {
    PlanetFacts {
        class: read::text(node, keys::PLANET_CLASS, src),
        size: read::scalar_u32(node, keys::PLANET_SIZE, src),
        name: read::name(node, src),
        name_key: read::name_key(node, src),
        owner: reference(node, keys::OWNER, src),
        controller: reference(node, keys::CONTROLLER, src),
        origin: read::origin(node, src),
        moon_of: reference(node, keys::MOON_OF, src),
        colony: colony_of(doc, node, src),
        colonize_date: read::text(node, keys::COLONIZE_DATE, src),
        deposits: read::ids(node, keys::DEPOSITS, src),
        orbitals: count(node, keys::PLANET_ORBITALS, src),
        flags: count(node, keys::FLAGS, src),
        binary_flags: read::scalar_u32(node, keys::BINARY_FLAGS, src).unwrap_or(0),
        anomaly: read::scalar(node, keys::ANOMALY, src).map(str::to_owned),
        entity_name: read::scalar(node, keys::ENTITY_NAME, src).map(str::to_owned),
        surveyed_by: reference(node, keys::SURVEYED_BY, src),
        picture: read::scalar(node, keys::PICTURE, src).map(str::to_owned),
        station: reference(node, keys::SHIPCLASS_ORBITAL_STATION, src),
    }
}

/// What a body is in its system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum BodyRole {
    /// The first body the system lists, which the system is centred on.
    Primary,
    /// Any other star: a companion star, or a black hole or pulsar among the planets.
    Star,
    Planet,
    /// A body with the moon bit of `binary_flags`. A planet of a companion star names that
    /// star as `moon_of` without the bit, and is a planet.
    Moon,
}

/// Whether a planet class is a star's by its name, for when no install says: every vanilla star body's class ends in `_star`,
/// and the black hole and pulsar classes are stars without it. `star` is the class an
/// initializer writes for a system's own star.
pub(crate) fn is_star_class(class: &str) -> bool {
    class.ends_with("_star") || matches!(class, "star" | "pc_black_hole" | "pc_pulsar")
}

/// Whether a planet class is an asteroid's by its name, for when no install says: most vanilla ones
/// end in `_asteroid`, and the cutholoid and junk classes are asteroids without it.
pub(crate) fn is_asteroid_class(class: &str) -> bool {
    class.ends_with("_asteroid") || matches!(class, "pc_cutholoid" | "pc_junk")
}

impl PlanetFacts {
    /// Whether the planet holds a colony.
    pub(crate) fn colonised(&self) -> bool {
        self.colony.is_some()
    }

    /// Whether the entity holds the moon bit of `binary_flags`.
    pub(crate) fn moon(&self) -> bool {
        self.binary_flags & MOON_FLAG != 0
    }

    /// The body's role, `primary` saying whether its system lists it first and `stars`
    /// which classes are stars'.
    pub(crate) fn role(&self, primary: bool, stars: &StarClasses) -> BodyRole {
        if primary {
            BodyRole::Primary
        } else if self.moon() {
            BodyRole::Moon
        } else if stars.is_star_body(&self.class) {
            BodyRole::Star
        } else {
            BodyRole::Planet
        }
    }
}

pub(crate) fn sheet(facts: &PlanetFacts, doc: &Document) -> Sheet {
    let mut sheet = Sheet::default();
    sheet.fact("core.field.class", &facts.class, &[keys::PLANET_CLASS]);
    if let Some(size) = facts.size {
        sheet.fact("core.field.size", &size.to_string(), &[keys::PLANET_SIZE]);
    }
    if let Some(owner) = facts.owner {
        sheet.reference(
            "core.field.owner",
            EntityKind::Country,
            owner,
            &[keys::OWNER],
        );
    }
    // The controller is worth a row only while an owned planet is occupied; an unowned
    // star names one too, and there it says nothing.
    if let Some(controller) = facts
        .controller
        .filter(|c| facts.owner.is_some_and(|owner| owner != *c))
    {
        sheet.reference(
            "core.field.controller",
            EntityKind::Country,
            controller,
            &[keys::CONTROLLER],
        );
    }
    if let Some(origin) = facts.origin {
        sheet.reference(
            "core.field.orbits",
            EntityKind::System,
            origin,
            &[keys::COORDINATE, keys::ORIGIN],
        );
    }
    if let Some(moon_of) = facts.moon_of {
        sheet.reference(
            "core.field.moon_of",
            EntityKind::Planet,
            moon_of,
            &[keys::MOON_OF],
        );
    }
    sheet.fact(
        "core.field.colonised",
        &facts.colonize_date,
        &[keys::COLONIZE_DATE],
    );
    if let Some(colony) = facts.colony {
        sheet.reference(
            "core.field.colony",
            EntityKind::Colony,
            colony,
            &[keys::COLONY],
        );
        if let Some(pops) = pops(doc, colony) {
            sheet.borrowed("core.field.pops", pops.to_string());
        }
    }
    let deposits = deposit_keys(doc, &facts.deposits);
    sheet.fact("core.field.deposits", &listed(&deposits), &[keys::DEPOSITS]);
    sheet.rows(
        "core.field.deposits",
        crate::as_u32(facts.deposits.len()),
        &[keys::DEPOSITS],
        Some(EntityKind::Deposit),
    );
    sheet.rows(
        "core.field.orbitals",
        facts.orbitals,
        &[keys::PLANET_ORBITALS],
        None,
    );
    sheet.rows("core.field.flags", facts.flags, &[keys::FLAGS], None);
    sheet
}

/// `colony.<id>.num_sapient_pops`: the one fact a planet keeps in another entity.
fn pops(doc: &Document, colony: u32) -> Option<u32> {
    let (node, src) = other(doc, EntityAddr::new(EntityKind::Colony, colony))?;
    read::scalar_u32(&node, keys::NUM_SAPIENT_POPS, src)
}

/// `d_energy_5 x2, d_minerals_3`: the keys as one row, so a colony's ten features do not
/// become ten rows.
fn listed(deposits: &[(String, u32)]) -> String {
    deposits
        .iter()
        .map(|(key, count)| match count {
            1 => key.clone(),
            n => format!("{key} x{n}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The planet's deposits as `type` keys with counts, in order of first appearance.
fn deposit_keys(doc: &Document, ids: &[u32]) -> Vec<(String, u32)> {
    let mut kinds: Vec<(String, u32)> = Vec::new();
    for deposit in deposits(doc, ids) {
        match kinds.iter_mut().find(|(k, _)| *k == deposit.kind) {
            Some((_, count)) => *count += 1,
            None => kinds.push((deposit.kind, 1)),
        }
    }
    kinds
}

/// Each id is one small entity of the top-level `deposit` table, and a planet holds few.
/// An id the table lacks, or one naming no `type`, is left out.
fn deposits(doc: &Document, ids: &[u32]) -> Vec<PlanetPageDeposit> {
    ids.iter()
        .filter_map(|&id| {
            let (node, src) = other(doc, EntityAddr::new(EntityKind::Deposit, id))?;
            Some(PlanetPageDeposit {
                id,
                kind: read::scalar(&node, keys::TYPE, src)?.to_owned(),
                swap_type: read::scalar(&node, keys::SWAP_TYPE, src).map(str::to_owned),
            })
        })
        .collect()
}

/// The countries that list planet `id` as surveyed, and `first`, the one it names, where that
/// one does not.
fn surveyors(doc: &Document, id: u32, first: Option<u32>) -> Vec<u32> {
    let mut surveyors = doc.surveyors(id);
    surveyors.extend(first.filter(|country| !surveyors.contains(country)));
    surveyors
}

/// Planet `id`'s own page, `node` being its `<id>=` statement in `src`.
pub(crate) fn page(doc: &Document, id: u32, node: &Node, src: &[u8]) -> PlanetPage {
    let facts = read(doc, node, src);
    let addr = EntityAddr::new(EntityKind::Planet, id);
    PlanetPage {
        id,
        label: crate::entity::label(addr, Some(&facts.name)),
        parent: parent(doc, id, &facts),
        moons: moons(doc, &read::ids(node, keys::MOONS, src)),
        deposits: deposits(doc, &facts.deposits),
        colony: facts
            .colony
            .map(|colony| colony_page(doc, colony, &facts.colonize_date)),
        orbit: read::scalar(node, keys::ORBIT, src).and_then(|o| o.parse().ok()),
        entity_name: facts.entity_name,
        landscape: facts.picture,
        planet_modifiers: node
            .find_all(keys::PLANET_MODIFIER, src)
            .filter_map(|m| Some(m.scalar_str(src)?.to_owned()))
            .collect(),
        timed_modifiers: timed_modifiers(node, src),
        surveyed_by: facts.surveyed_by,
        surveyors: surveyors(doc, id, facts.surveyed_by),
        station: facts.station,
        name: facts.name,
        name_key: facts.name_key,
        class: facts.class,
        size: facts.size,
        system: facts.origin,
        owner: facts.owner,
        controller: facts.controller,
        flags: facts.flags,
        anomaly: facts.anomaly.map(|category| PlanetPageAnomaly {
            category,
            found_by: doc.anomaly_finders(id),
        }),
        terraforming: node.find(keys::TERRAFORM_PROCESS, src).is_some(),
        clearing: facts
            .deposits
            .iter()
            .filter_map(|&deposit| {
                Some(PlanetPageClearing {
                    deposit,
                    cost: doc.clearing_cost(deposit)?.to_vec(),
                })
            })
            .collect(),
        dig_site: dig_site(doc, id),
        class_losses: Vec::new(),
    }
}

/// The site on planet `id`; `None` too when the sites cannot be read.
fn dig_site(doc: &Document, id: u32) -> Option<PlanetPageDigSite> {
    let site = dig_sites::on_planet(doc, id).ok()??;
    Some(PlanetPageDigSite {
        id: site.id,
        kind: site.kind,
        stages_done: site.index,
        clues: site.clues,
        excavating: site.excavating,
    })
}

/// A moon names the body it orbits; anything else orbits the system's primary body, the
/// first `planet=` the system lists.
fn parent(doc: &Document, id: u32, facts: &PlanetFacts) -> Option<u32> {
    facts.moon_of.or_else(|| {
        let (node, src) = other(doc, EntityAddr::new(EntityKind::System, facts.origin?))?;
        let primary = *system::read(&node, src).planets.first()?;
        (primary != id).then_some(primary)
    })
}

fn moons(doc: &Document, ids: &[u32]) -> Vec<PlanetPageMoon> {
    ids.iter()
        .filter_map(|&id| {
            let (node, src) = other(doc, EntityAddr::new(EntityKind::Planet, id))?;
            let moon = read(doc, &node, src);
            Some(PlanetPageMoon {
                id,
                name: moon.name,
                name_key: moon.name_key,
                class: moon.class,
                size: moon.size,
            })
        })
        .collect()
}

/// `timed_modifier={ items={ { modifier=... days=... } } }`.
fn timed_modifiers(node: &Node, src: &[u8]) -> Vec<PlanetPageTimedModifier> {
    let Some(items) = node
        .find(keys::TIMED_MODIFIER, src)
        .and_then(|t| t.find(keys::ITEMS, src))
    else {
        return Vec::new();
    };
    items
        .children()
        .iter()
        .filter_map(|item| {
            Some(PlanetPageTimedModifier {
                modifier: read::scalar(item, keys::MODIFIER, src)?.to_owned(),
                days: read::scalar(item, keys::DAYS, src)?.parse().ok()?,
            })
        })
        .collect()
}

/// What `colony.<id>` says; only the id and the planet's date when the table lacks it.
fn colony_page(doc: &Document, id: u32, colonize_date: &str) -> PlanetPageColony {
    let mut colony = PlanetPageColony {
        id,
        colonised: (!colonize_date.is_empty()).then(|| colonize_date.to_owned()),
        final_designation: None,
        designation: None,
        pops: 0,
        species: Vec::new(),
        districts: Vec::new(),
        zones: Vec::new(),
        buildings: Vec::new(),
    };
    let Some((node, src)) = other(doc, EntityAddr::new(EntityKind::Colony, id)) else {
        return colony;
    };
    let owned = |key: &str| read::scalar(&node, key, src).map(str::to_owned);
    colony.final_designation = owned(keys::FINAL_DESIGNATION);
    colony.designation = owned(keys::DESIGNATION);
    colony.pops = read::scalar_u32(&node, keys::NUM_SAPIENT_POPS, src).unwrap_or(0);
    colony.species = node
        .find(keys::SPECIES_INFORMATION, src)
        .map(|info| {
            info.children()
                .iter()
                .filter_map(|entry| {
                    let species = entry.key_str(src)?.parse().ok()?;
                    Some(PlanetPageSpecies {
                        id: species,
                        name: species_name(doc, species),
                        pops: read::scalar_u32(entry, keys::NUM_POPS, src).unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    districts(doc, &read::ids(&node, keys::DISTRICTS, src), &mut colony);
    colony
}

/// The colony's districts, summed by type, and the zones and buildings they hold. Each is an
/// entity of its own top-level table.
fn districts(doc: &Document, ids: &[u32], colony: &mut PlanetPageColony) {
    for &id in ids {
        let Some((node, src)) = table_entry(doc, keys::DISTRICTS, id) else {
            continue;
        };
        let Some(kind) = read::scalar(&node, keys::TYPE, src) else {
            continue;
        };
        let level = read::scalar_u32(&node, keys::LEVEL, src).unwrap_or(0);
        match colony.districts.iter_mut().find(|d| d.kind == kind) {
            Some(built) => built.level += level,
            None => colony.districts.push(PlanetPageDistrict {
                kind: kind.to_owned(),
                level,
            }),
        }
        for zone in zones(doc, &node, src) {
            let Some((zone, src)) = table_entry(doc, keys::ZONES, zone) else {
                continue;
            };
            colony
                .zones
                .extend(read::scalar(&zone, keys::TYPE, src).map(str::to_owned));
            for building in read::ids(&zone, keys::BUILDINGS, src) {
                let Some((building, src)) = table_entry(doc, keys::BUILDINGS, building) else {
                    continue;
                };
                colony
                    .buildings
                    .extend(read::scalar(&building, keys::TYPE, src).map(str::to_owned));
            }
        }
    }
}

/// The zones a district holds: through its `zone_slots` from 4.6, where an empty slot names no
/// zone, and in its own list before that.
fn zones(doc: &Document, district: &Node, src: &[u8]) -> Vec<u32> {
    if district.find(keys::ZONE_SLOTS, src).is_none() {
        return read::ids(district, keys::ZONES, src);
    }
    read::ids(district, keys::ZONE_SLOTS, src)
        .into_iter()
        .filter_map(|slot| {
            let (slot, src) = table_entry(doc, keys::ZONE_SLOTS, slot)?;
            read::scalar_u32(&slot, keys::ZONE, src)
        })
        .collect()
}
