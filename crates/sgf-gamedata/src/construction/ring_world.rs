//! The ring world a megastructure type's completion lays out, read from its [`layout`]: a
//! type whose completion spawns rows round the system's centre, each of which is taken to
//! the stage the player picks for its quadrant. The editor adds it whole, with
//! [`sgf_core::ops::Op::AddRingWorld`]. Which types make up a ring world, and the flags each
//! chain's ring leaves, are read here too, for the session and a ring world delete.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use sgf_core::format::save::ring_world::RingWorldTypes;
use sgf_core::message::Message;
use sgf_core::ops::{NewRingWorld, RingFlags, RingQuadrant, RingRow, RingSegment, ScriptVariable};
use sgf_core::views::OrbitPlacement;
use ts_rs::TS;

use super::layout::{self, Around, LaidPlanet, LaidRow, Plan, SectionStage, SystemLayout};
use super::spawned::new_planet;
use crate::GameData;
use crate::registries::megastructure_families::closure;
use crate::registries::megastructures::{MegastructureDef, Placement, Unsupported, is_ruin};

/// The name the game's initializers give a damaged segment, which
/// `set_ruined_megastructure` spawns with none of its own.
const DAMAGED_NAME: &str = "NAME_Ring_Section";

/// The stage a quadrant of a ring world is added at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RingStage {
    /// Built: its tech, seam and habitable sections.
    Finished,
    /// A frame section waiting to be built.
    Frame,
    /// A ruined section.
    Ruined,
    /// Ruined as the game's `set_ruined_megastructure` ruins one: damaged sections.
    Damaged,
    /// A ruin built again: its sections laid out mirrored.
    Restored,
}

impl RingStage {
    fn section(self) -> SectionStage {
        match self {
            Self::Finished => SectionStage::Built,
            Self::Frame => SectionStage::Spawned,
            Self::Ruined => SectionStage::Ruined,
            Self::Damaged => SectionStage::Damaged,
            Self::Restored => SectionStage::Restored,
        }
    }

    /// The message key of the stage's name, as the ring world dialog lists it.
    fn label(self) -> &'static str {
        match self {
            Self::Finished => "edits.ring_world.stage_finished",
            Self::Frame => "edits.ring_world.stage_frame",
            Self::Ruined => "edits.ring_world.stage_ruined",
            Self::Damaged => "edits.ring_world.stage_damaged",
            Self::Restored => "edits.ring_world.stage_restored",
        }
    }
}

/// The ring world of type `key`'s chain, any stage of it, its site, its frame, a quadrant or
/// a ruin, with its quadrants at `stages` in the order they are spawned and its models drawn
/// in `culture`: what finishing the stage that spawns the quadrants leaves round a star of a
/// system that holds the flags `held_flags` already, whose habitable sections are named on
/// from those a ring standing there took.
/// Refused, with the reason, when no type joined to `key` spawns as many rows round the
/// system's centre as `stages` holds, or the ring leaves something the op does not write:
/// its own row, a star flag naming an id, a planet the walk cannot size, name or give the
/// model its spawn sets, a stage that leaves neither a row nor planets, a ruined or restored
/// quadrant of a chain with no ruined type, and a damaged one the game's ruin leaves as it
/// is.
pub fn ring_world(
    gd: &GameData,
    key: &str,
    stages: &[RingStage],
    culture: Option<&str>,
    held_flags: &[String],
) -> Result<NewRingWorld, Message> {
    let plan = Plan {
        on_star: true,
        sections: stages.iter().map(|stage| stage.section()).collect(),
        culture: culture.map(str::to_owned),
        held_flags: held_flags.to_vec(),
    };
    let mut refused = None;
    for def in joined(gd, key)
        .into_iter()
        .filter(|def| def.completes.spawns_rows > 1)
    {
        let Some(laid) = layout::lay_out(gd, &def.key, &plan) else {
            continue;
        };
        match of_layout(&laid, stages, culture) {
            Ok(ring) => return Ok(ring),
            Err(Some(reason)) => refused = refused.or(Some(reason)),
            Err(None) => {}
        }
    }
    Err(refused.unwrap_or_else(|| Message::new("errors.ring_world.no_chain").count(stages.len())))
}

/// How many quadrants the ring of `key`'s chain has: the rows the stage that spawns them
/// spawns. `None` when no type joined to `key` spawns more than one row.
pub fn quadrants(gd: &GameData, key: &str) -> Option<usize> {
    joined(gd, key)
        .into_iter()
        .map(|def| def.completes.spawns_rows)
        .filter(|&rows| rows > 1)
        .max()
}

/// The install's word on megastructure types, for the session: every type it defines, with the
/// registry's [`MegastructureDef::ring_world`], those whose construction
/// [`reaches its system`](crate::construction::Construction::reaches_system), and the bypass
/// types that are gateways, with where each leads.
pub fn ring_world_types(gd: &GameData) -> RingWorldTypes {
    RingWorldTypes::new(
        gd.structures
            .megastructures
            .iter()
            .map(|def| (def.key.clone(), def.ring_world)),
    )
    .with_system_wide(
        gd.structures
            .megastructures
            .iter()
            .filter(|def| def.construction.reaches_system())
            .map(|def| def.key.clone()),
    )
    .with_gateways(
        gd.structures
            .bypasses
            .iter()
            .filter_map(|def| Some((def.key.clone(), def.gateway?))),
    )
}

impl GameData {
    /// The rings the install's ring world chains lay out with every quadrant finished, for
    /// [`sgf_core::ops::Op::DeleteRingWorld`], worked out once for these registries. Each
    /// chain is laid out once, nearest the star first, on a system holding the section flags
    /// the rings before it took, as when a ring is built beside the base game's.
    pub fn ring_flags(&self) -> &[RingFlags] {
        self.structures
            .ring_flags
            .get_or_init(|| lay_out_rings(self))
    }
}

/// The ring of `key`'s chain with every quadrant finished, as [`ring_world`] gives it.
fn finished(gd: &GameData, key: &str, held: &[String]) -> Option<NewRingWorld> {
    let count = quadrants(gd, key).unwrap_or(4);
    ring_world(gd, key, &vec![RingStage::Finished; count], None, held).ok()
}

/// A type of each ring world chain the install has, nearest the star first, with the radius its
/// ring is laid out at.
pub(super) fn chains(gd: &GameData) -> Vec<(f64, &str)> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut chains: Vec<(f64, &str)> = Vec::new();
    for def in gd.structures.megastructures.iter() {
        let ring_type = matches!(
            def.placement,
            Placement::Unsupported {
                why: Unsupported::RingWorld
            }
        );
        if !ring_type || seen.contains(def.key.as_str()) {
            continue;
        }
        let Some(radius) = finished(gd, &def.key, &[]).as_ref().and_then(radius) else {
            continue;
        };
        seen.extend(joined(gd, &def.key).into_iter().map(|d| d.key.as_str()));
        chains.push((radius, &def.key));
    }
    chains.sort_by(|a, b| a.0.total_cmp(&b.0));
    chains
}

fn lay_out_rings(gd: &GameData) -> Vec<RingFlags> {
    let mut held: Vec<String> = Vec::new();
    let mut rings = Vec::new();
    for (radius, key) in chains(gd) {
        let Some(ring) = finished(gd, key, &held) else {
            continue;
        };
        let holding_it: Vec<String> = held.iter().chain(&ring.system_flags).cloned().collect();
        let next = finished(gd, key, &holding_it).map(|next| next.system_flags);
        let taken: Vec<String> = ring
            .system_flags
            .iter()
            .filter(|flag| next.as_ref().is_some_and(|next| !next.contains(flag)))
            .cloned()
            .collect();
        let mut sections: Vec<String> = Vec::new();
        for prefix in taken.iter().filter_map(|flag| section_prefix(flag)) {
            if !sections.iter().any(|known| known == prefix) {
                sections.push(prefix.to_owned());
            }
        }
        held.extend(taken);
        rings.push(RingFlags {
            radius,
            flags: ring.system_flags,
            sections,
        });
    }
    rings
}

/// The radius `ring`'s first finished segment stands at.
fn radius(ring: &NewRingWorld) -> Option<f64> {
    ring.quadrants.iter().find_map(|quadrant| match quadrant {
        RingQuadrant::Finished { segments } => segments.first().map(|s| s.planet.at.radius),
        _ => None,
    })
}

/// `flag` less the digits it ends with, when it ends with some: `ring_` of `ring_05`.
pub(super) fn section_prefix(flag: &str) -> Option<&str> {
    let prefix = flag.trim_end_matches(|c: char| c.is_ascii_digit());
    (prefix.len() < flag.len() && !prefix.is_empty()).then_some(prefix)
}

/// Every type joined to `key`, itself first: by `upgrade_from` either way, by a type its
/// completion spawns either way, and by being a variant of one. It reaches past the types
/// the registry marks [`MegastructureDef::ring_world`], whose segments are the game's ring
/// world classes: a mod's ring can be made of classes of its own.
fn joined<'g>(gd: &'g GameData, key: &str) -> Vec<&'g MegastructureDef> {
    let types = &gd.structures.megastructures;
    let Some(own) = types.get(key) else {
        return Vec::new();
    };
    let linked = |key: &str| -> Vec<&'g str> {
        let Some(def) = types.get(key) else {
            return Vec::new();
        };
        types
            .iter()
            .filter(|other| {
                def.upgrade_from.contains(&other.key)
                    || other.upgrade_from.contains(&def.key)
                    || def.completes.spawned.contains(&other.key)
                    || other.completes.spawned.contains(&def.key)
                    || def.variant_of.as_ref() == Some(&other.key)
                    || other.variant_of.as_ref() == Some(&def.key)
            })
            .map(|other| other.key.as_str())
            .collect()
    };
    closure([own.key.as_str()], linked)
        .into_iter()
        .filter_map(|key| types.get(key))
        .collect()
}

/// The ring `laid` is, or why it cannot be written: `None` when it is no ring of
/// `stages.len()` quadrants round the system's centre.
fn of_layout(
    laid: &SystemLayout,
    stages: &[RingStage],
    culture: Option<&str>,
) -> Result<NewRingWorld, Option<Message>> {
    let ring = !laid.sections.is_empty()
        && laid.sections.len() == stages.len()
        && laid.sections.iter().all(|s| s.at.around == Around::Centre);
    if !ring {
        return Err(None);
    }
    if let Some(row) = &laid.row {
        return Err(Some(
            Message::new("errors.ring_world.own_row").arg("kind", &row.kind),
        ));
    }
    if let Some(flag) = laid.host_flags.iter().find(|flag| flag.id_of.is_some()) {
        return Err(Some(
            Message::new("errors.ring_world.star_flag_id").arg("flag", &flag.flag),
        ));
    }
    let mut quadrants = Vec::with_capacity(stages.len());
    for (index, (section, &stage)) in laid.sections.iter().zip(stages).enumerate() {
        let segments: Vec<&LaidPlanet> = laid
            .planets
            .iter()
            .filter(|planet| planet.section == Some(index))
            .collect();
        let quadrant = match (stage, &section.row) {
            (RingStage::Frame, Some(row)) if segments.is_empty() => RingQuadrant::Frame {
                row: ring_row(row, culture),
            },
            (RingStage::Ruined, Some(row)) if segments.is_empty() && is_ruin(&row.kind) => {
                RingQuadrant::Ruined {
                    row: ring_row(row, culture),
                }
            }
            (RingStage::Ruined | RingStage::Restored, Some(row)) if segments.is_empty() => {
                return Err(Some(
                    Message::new("errors.ring_world.no_ruined_type").arg("kind", &row.kind),
                ));
            }
            (RingStage::Damaged, Some(row)) if segments.is_empty() => {
                return Err(Some(
                    Message::new("errors.ring_world.ruin_leaves_row").arg("kind", &row.kind),
                ));
            }
            (RingStage::Finished | RingStage::Restored | RingStage::Damaged, None)
                if !segments.is_empty() =>
            {
                let segments = segments
                    .into_iter()
                    .map(|planet| segment(planet, culture))
                    .collect::<Result<Vec<_>, Message>>()
                    .map_err(Some)?;
                match stage {
                    RingStage::Finished => RingQuadrant::Finished { segments },
                    RingStage::Restored => RingQuadrant::Restored { segments },
                    _ => RingQuadrant::Damaged { segments },
                }
            }
            _ => {
                return Err(Some(
                    Message::new("errors.ring_world.empty_quadrant")
                        .arg("quadrant", (index + 1).to_string())
                        .arg("stage", Message::new(stage.label())),
                ));
            }
        };
        quadrants.push(quadrant);
    }
    Ok(NewRingWorld {
        quadrants,
        system_flags: laid.system_flags.clone(),
        system_variables: laid
            .system_variables
            .iter()
            .map(|(name, value)| ScriptVariable {
                name: name.clone(),
                value: *value,
            })
            .collect(),
        star_flags: laid
            .host_flags
            .iter()
            .map(|flag| flag.flag.clone())
            .collect(),
        sections: Vec::new(),
    })
}

fn ring_row(row: &LaidRow, culture: Option<&str>) -> RingRow {
    RingRow {
        kind: row.kind.clone(),
        at: OrbitPlacement {
            radius: row.at.distance,
            angle: row.at.save_angle(),
        },
        name: row.name.clone(),
        owned: row.owned,
        culture: row
            .culture
            .clone()
            .or_else(|| culture.filter(|_| row.cultured).map(str::to_owned)),
    }
}

fn segment(planet: &LaidPlanet, culture: Option<&str>) -> Result<RingSegment, Message> {
    let class = &planet.class;
    if planet.at.around != Around::Centre {
        return Err(Message::new("errors.ring_world.orbits_a_body").arg("class", class));
    }
    if let Some(flag) = planet.flags.iter().find(|f| f.id_of.is_some()) {
        return Err(Message::new("errors.ring_world.planet_flag_id")
            .arg("class", class)
            .arg("flag", &flag.flag));
    }
    if planet.model.is_none() && !planet.unfollowed.is_empty() {
        return Err(Message::new("errors.ring_world.model_unfollowed")
            .arg("class", class)
            .arg("lines", planet.unfollowed.join("; ")));
    }
    let name = match &planet.name {
        Some(name) if name.variables.is_empty() => name.key.clone(),
        Some(name) => {
            return Err(Message::new("errors.ring_world.name_filled_in")
                .arg("class", class)
                .arg("name", &name.key));
        }
        None => DAMAGED_NAME.to_owned(),
    };
    let size = planet
        .size
        .ok_or_else(|| Message::new("errors.ring_world.rolled_size").arg("class", class))?;
    Ok(RingSegment {
        planet: new_planet(planet, name, size, culture),
        megastructure_icon: planet.megastructure_icon,
    })
}
