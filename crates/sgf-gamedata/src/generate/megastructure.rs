//! The save's side of an added megastructure: the op that adds a finished row of any type the
//! install defines, the habitat a type finishes as, or a whole ring world to a system of a
//! save. Each is owned by the system's owner and drawn in that owner's graphical culture, or
//! in [`unowned_culture`]'s where nobody owns the system. The add dialog asks
//! [`megastructure_fits`] which types go at a spot, and why the save would refuse each.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use sgf_core::entity::{EntityError, get_planet_page};
use sgf_core::message::Message;
use sgf_core::ops::{
    MegastructureConstruction, MegastructurePlace, NewBypass, NewMegastructure,
    NewMegastructurePlace, NewRingWorld, Op, OpError, RingQuadrant, SpecBody, SpecMegastructure,
    SpecMegastructurePlace,
};
use sgf_core::placements::editor_angle;
use sgf_core::session::{SaveQueries, Session};
use sgf_core::views::details::ConstructionSite;
use sgf_core::views::{Capabilities, ErrorKind, MegastructureAdds, SgfError};
use ts_rs::TS;

use crate::GameData;
use crate::construction::PlanetChange;
use crate::construction::body_marks::body_flags;
use crate::construction::habitat::{habitat, orbital_name};
use crate::construction::ring_world::{RingStage, ring_world};
use crate::construction::spawned::{AtHost, at_host, spawns_beside};
use crate::generate::layouts::Unsupported as LayoutRefusal;
use crate::initializers::structure_spawns::WrittenPlace;
use crate::initializers::{self, Body, Initializer};
use crate::registries::megastructures::{MegastructureDef, Placement, Unsupported};

use super::ruin;

mod fits;

pub(super) use fits::worded;
pub use fits::{AddSpot, HostMoonsFit, MegastructureFit, megastructure_fits};

/// An add's op, with what the type's construction does that the op leaves out.
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub op: Op,
    /// Each effect the editor could not tell applies, or where.
    pub unsure: Vec<String>,
    /// Each effect that applies but that the editor does not write, such as a modifier the
    /// construction removes.
    pub unwritten: Vec<String>,
}

impl Planned {
    pub(super) fn whole(op: Op) -> Self {
        Self {
            op,
            unsure: Vec::new(),
            unwritten: Vec::new(),
        }
    }
}

/// Why an add could not be built, in the player's words: a type and a planet class are named
/// as the game names them.
#[derive(Debug, thiserror::Error)]
pub enum Refusal {
    NoType(String),
    /// The editor does not add type `kind`, or not at the place asked; `reason` says why.
    NotAdded {
        kind: String,
        reason: Message,
    },
    NoHabitat(String),
    NotInSystem {
        body: u32,
        system: u32,
    },
    NoRingWorld {
        name: String,
        reason: Message,
    },
    NoClass(String),
    Planet(#[from] EntityError),
    Op(#[from] OpError),
}

impl Refusal {
    /// The refusal as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoType(kind) => Message::new("errors.megastructure.no_type").arg("kind", kind),
            Self::NotAdded { reason, .. } => reason.clone(),
            Self::NoHabitat(name) => {
                Message::new("errors.megastructure.no_habitat").arg("name", name)
            }
            Self::NotInSystem { body, system } => Message::new("errors.op.not_a_body")
                .arg("body", body.to_string())
                .arg("system", system.to_string()),
            Self::NoRingWorld { name, reason } => {
                Message::new("errors.megastructure.no_ring_world")
                    .arg("name", name)
                    .arg("reason", reason)
            }
            Self::NoClass(class) => Message::new("errors.no_planet_class").arg("class", class),
            Self::Planet(e) => e.message(),
            Self::Op(e) => e.message(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl From<Refusal> for SgfError {
    fn from(e: Refusal) -> Self {
        match e {
            Refusal::Op(e) => e.into(),
            e => Self::new(ErrorKind::Op, e.message()),
        }
    }
}

/// What an add does with the moons of the planet its row stands on, when its build chain
/// removes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HostMoons {
    Keep,
    /// Delete them, as the game's build does.
    Remove,
}

/// The op that adds a finished megastructure of type `kind` to system `system` of `session`'s
/// save at `place`, as the game makes it on load: one `AddMegastructure`, with what its build
/// chain adds in that system. A gateway, relay or L-Gate gets its bypass, open when the type
/// opens it or its kind is always open, a type whose build marks its planet marks it, and an
/// Orbital Ring ruin flags its planet. A type whose chain spawns a planet round the body it
/// stands on, its row left standing, writes that planet with no owner, and what the planet's
/// own spawn does beyond it is listed as unwritten, in place of what the construction's walk
/// could not follow in the spawn. A type whose chain changes the class or size of its planet
/// changes the planet too, in the same edit, unless `keep_planet`, and one whose chain removes
/// the planet's moons deletes them first when `moons` is [`HostMoons::Remove`]. A type the
/// install does not define, one the editor does not add, one whose placement `place` does not
/// match and one whose spawned planet the editor cannot write are refused with the reason.
/// In a document that places ruins, a scenario, it is the ruin [`ruin::ruin_op`] writes, and
/// `keep_planet` and `moons` are not read.
pub fn megastructure_op(
    gd: &GameData,
    session: &Session,
    system: u32,
    kind: &str,
    place: MegastructurePlace,
    keep_planet: bool,
    moons: HostMoons,
) -> Result<Planned, Refusal> {
    if places_ruins(session) {
        return ruin::ruin_op(gd, system, kind, place);
    }
    megastructure_op_at(gd, session, system, None, kind, place, keep_planet, moons)
}

/// [`megastructure_op`] in a system whose construction site is `site`, read when `None`.
#[allow(clippy::too_many_arguments)]
fn megastructure_op_at(
    gd: &GameData,
    session: &Session,
    system: u32,
    site: Option<&ConstructionSite>,
    kind: &str,
    place: MegastructurePlace,
    keep_planet: bool,
    moons: HostMoons,
) -> Result<Planned, Refusal> {
    let def = defined(gd, kind)?;
    check_place(gd, def, place)?;
    let save = session.save("errors.doing.add_megastructure")?;
    let host = match place {
        MegastructurePlace::Body { body } | MegastructurePlace::Beside { body, .. } => Some(body),
        MegastructurePlace::Free { .. } => None,
    };
    let change = match (host, &def.planet_change) {
        (Some(_), Some(change)) if !keep_planet => Some(change),
        _ => None,
    };
    let owner = owner(session, system);
    let culture = culture(session, owner);
    let at_host = match host {
        Some(_) => at_host(gd, kind, culture.as_deref()),
        None => AtHost::default(),
    };
    if is_part(gd, kind, &at_host) {
        return Err(Refusal::NotAdded {
            kind: def.key.clone(),
            reason: Message::new(WHOLE_STRUCTURE),
        });
    }
    let site = site_or_read(save, system, site)?;
    let construction = match &at_host.planet {
        Some(_) => Cow::Owned(def.construction.without_spawned()),
        None => Cow::Borrowed(&def.construction),
    };
    let built = match change {
        Some(_) => construction.replay_changing_planet(gd, &site, host, owner.is_some()),
        None => construction.replay(gd, &site, host, owner.is_some()),
    };
    let mut unwritten = built.unwritten;
    unwritten.extend(at_host.unwritten);
    let left_out = built.unsure.len() + unwritten.len();
    let mut add = add_op(gd, def, system, place, owner, built.construction, left_out);
    if let Op::AddMegastructure { spec, .. } = &mut add {
        spec.planet = at_host.planet;
        if let Some(body) = host.filter(|_| def.completes.orbital()) {
            spec.name = orbital_name(gd, get_planet_page(session.doc(), body)?.name);
        }
    }
    let op = match host {
        Some(body) => {
            let moons = match moons {
                HostMoons::Remove if at_host.removes_moons => host_moons(session, body)?,
                _ => Vec::new(),
            };
            with_host_edits(session, save, gd, kind, body, change, &moons, add)?
        }
        None => add,
    };
    Ok(Planned {
        op,
        unsure: built.unsure,
        unwritten,
    })
}

/// Whether the open document's add writes a ruin into a system's `effect` block, as a
/// scenario's does, rather than a save's row.
fn places_ruins(session: &Session) -> bool {
    Capabilities::of(session.doc()).add_megastructures == MegastructureAdds::Ruins
}

/// The moons of planet `body`, in the order it lists them.
fn host_moons(session: &Session, body: u32) -> Result<Vec<u32>, Refusal> {
    let planet = get_planet_page(session.doc(), body)?;
    Ok(planet.moons.iter().map(|moon| moon.id).collect())
}

/// The op that adds the habitat finishing a megastructure of type `kind` at body `body` of
/// system `system` leaves: one `AddHabitat`, a planet round the body placed as the install's
/// habitat effect places one round a star or round any other body, with no owner. The orbital
/// a restored complex leaves is owned by the system's owner. A type whose finished stage is
/// not a habitat, and one the install does not define, are refused.
pub fn habitat_op(
    gd: &GameData,
    session: &Session,
    system: u32,
    body: u32,
    kind: &str,
) -> Result<Planned, Refusal> {
    habitat_op_at(gd, session, system, None, body, kind)
}

/// [`habitat_op`] in a system whose construction site is `site`, read when `None`.
fn habitat_op_at(
    gd: &GameData,
    session: &Session,
    system: u32,
    site: Option<&ConstructionSite>,
    body: u32,
    kind: &str,
) -> Result<Planned, Refusal> {
    defined(gd, kind)?;
    let site = site_or_read(session.save("errors.doing.add_habitat")?, system, site)?;
    let host = site
        .bodies
        .iter()
        .find(|b| b.id == body)
        .ok_or(Refusal::NotInSystem { body, system })?;
    let owner = owner(session, system);
    let culture = culture(session, owner);
    let mut habitat = habitat(gd, kind, host.star, culture.as_deref())
        .ok_or_else(|| Refusal::NoHabitat(gd.loc.name_or_readable(kind)))?;
    if let Some(orbital) = &mut habitat.orbital {
        orbital.owner = owner;
        orbital.culture = own_culture(gd, &orbital.kind, owner);
    }
    Ok(Planned::whole(Op::AddHabitat { body, habitat }))
}

/// The op that adds the ring world of megastructure type `kind`, any stage of its chain,
/// round the star of system `system`, each quadrant at its stage in `stages`, in the order the
/// chain spawns them; its habitable sections are named on from the system's flags. With
/// `clear`, every body that is not a star and every belt go first, in the same edit, as the
/// game's frame clears the system. A type the install does not define, a chain that lays out
/// no ring of as many quadrants as `stages` holds, and a clearing that would delete a planet a
/// starbase orbits are refused.
pub fn ring_world_op(
    gd: &GameData,
    session: &Session,
    system: u32,
    kind: &str,
    stages: &[RingStage],
    clear: bool,
) -> Result<Planned, Refusal> {
    ring_world_op_at(gd, session, system, None, kind, stages, clear)
}

/// [`ring_world_op`] in a system whose construction site is `site`, read when `None`.
fn ring_world_op_at(
    gd: &GameData,
    session: &Session,
    system: u32,
    site: Option<&ConstructionSite>,
    kind: &str,
    stages: &[RingStage],
    clear: bool,
) -> Result<Planned, Refusal> {
    defined(gd, kind)?;
    let save = session.save("errors.doing.add_ring_world")?;
    let owner = owner(session, system);
    let culture = culture(session, owner);
    let site = site_or_read(save, system, site)?;
    let mut ring =
        ring_world(gd, kind, stages, culture.as_deref(), &site.flags).map_err(|reason| {
            Refusal::NoRingWorld {
                name: gd.loc.name_or_readable(kind),
                reason,
            }
        })?;
    culture_unowned_rows(gd, &mut ring, owner);
    Ok(Planned::whole(
        save.ring_world_op(system, owner, ring, clear)?,
    ))
}

/// `site`, or the construction site of system `system` read from `save` when it is `None`.
fn site_or_read<'s>(
    save: SaveQueries<'_>,
    system: u32,
    site: Option<&'s ConstructionSite>,
) -> Result<Cow<'s, ConstructionSite>, Refusal> {
    Ok(match site {
        Some(site) => Cow::Borrowed(site),
        None => Cow::Owned(save.construction_site(system)?),
    })
}

pub(super) fn defined<'g>(gd: &'g GameData, kind: &str) -> Result<&'g MegastructureDef, Refusal> {
    gd.structures
        .megastructures
        .get(kind)
        .ok_or_else(|| Refusal::NoType(kind.to_owned()))
}

/// Who an added structure in system `system` goes to: the system's owner.
pub(super) fn owner(session: &Session, system: u32) -> Option<u32> {
    session
        .graph()
        .systems
        .get(&system)
        .and_then(|node| node.owner)
}

/// The graphical culture of `owner`, which an added structure's models are drawn in.
pub(super) fn culture(session: &Session, owner: Option<u32>) -> Option<String> {
    let owner = owner?;
    session
        .graph()
        .countries
        .iter()
        .find(|c| c.id == owner)
        .and_then(|country| country.graphical_culture.clone())
}

/// The graphical culture a row of type `kind` that nobody owns names. The game gives such a
/// row no culture of its own, and draws black a model only defined per culture, so it takes
/// `named`, the culture a script gives it, or failing that the culture the game's own scripts
/// give one. `None` for a type whose model the game draws with no culture.
fn unowned_culture(gd: &GameData, kind: &str, named: Option<&str>) -> Option<String> {
    let entity = gd.structures.megastructures.get(kind)?.entity.as_deref()?;
    let cultures = gd
        .structures
        .graphical_cultures
        .iter()
        .map(|c| c.key.as_str());
    let needed = gd.drawing.models.unowned_culture(cultures, entity)?;
    Some(named.unwrap_or(needed).to_owned())
}

/// The graphical culture a row of type `kind` names in place of `owner`'s: none when it has an
/// owner, else its [`unowned_culture`].
fn own_culture(gd: &GameData, kind: &str, owner: Option<u32>) -> Option<String> {
    match owner {
        Some(_) => None,
        None => unowned_culture(gd, kind, None),
    }
}

/// Give each row of `ring`, a ring world of country `owner`, that takes no owner its
/// [`unowned_culture`].
fn culture_unowned_rows(gd: &GameData, ring: &mut NewRingWorld, owner: Option<u32>) {
    for quadrant in &mut ring.quadrants {
        if let RingQuadrant::Frame { row } | RingQuadrant::Ruined { row } = quadrant
            && !(row.owned && owner.is_some())
        {
            row.culture = unowned_culture(gd, &row.kind, row.culture.as_deref());
        }
    }
}

/// `add` with planet `body` given the class and size `change` names and its moons `moons`
/// deleted, as one edit. The class and size go first: the core changes no class of a planet
/// that has a megastructure, and the planet ends the same either way. The moons go before the
/// row, as the game removes them before the stage that spawns its planet. A class or size the
/// planet has already is left out, and so is the batch when nothing else is left.
#[allow(clippy::too_many_arguments)]
fn with_host_edits(
    session: &Session,
    save: SaveQueries<'_>,
    gd: &GameData,
    kind: &str,
    body: u32,
    change: Option<&PlanetChange>,
    moons: &[u32],
    add: Op,
) -> Result<Op, Refusal> {
    let mut ops = Vec::new();
    let mut class = None;
    let mut size = None;
    if let Some(change) = change {
        let planet = get_planet_page(session.doc(), body)?;
        let rule = |class: &str| {
            gd.planet_class_rule(class)
                .ok_or_else(|| Refusal::NoClass(class.to_owned()))
        };
        class = change
            .class
            .as_deref()
            .filter(|&class| class != planet.class);
        if let Some(class) = class {
            ops.push(Op::SetBodyClass {
                body,
                from: rule(&planet.class)?,
                to: rule(class)?,
                districts: Vec::new(),
                model: None,
            });
        }
        size = change.size.filter(|&size| planet.size != Some(size));
        if let Some(size) = size {
            ops.push(Op::SetBodySize { body, size });
        }
    }
    ops.extend(moons.iter().map(|&moon| Op::DeleteBody { body: moon }));
    if ops.is_empty() {
        return Ok(add);
    }
    ops.push(add);
    let class_name = class.map(|class| gd.loc.name_or_readable(class));
    let description = save.megastructure_planet_change_description(
        &gd.loc.name_or_readable(kind),
        body,
        class_name.as_deref(),
        size,
        moons.len(),
    )?;
    Ok(Op::Batch { description, ops })
}

/// Refuse a type the editor does not add, or one whose placement `place` does not match.
fn check_place(
    gd: &GameData,
    def: &MegastructureDef,
    place: MegastructurePlace,
) -> Result<(), Refusal> {
    let name = gd.loc.name_or_readable(&def.key);
    let reason = match (&def.placement, place) {
        (Placement::Unsupported { why }, _) => unsupported(gd, &name, why),
        (Placement::Body { .. }, MegastructurePlace::Free { .. }) => {
            Message::new("errors.megastructure.goes_on_a_body").arg("name", name)
        }
        (
            Placement::Free { .. },
            MegastructurePlace::Body { .. } | MegastructurePlace::Beside { .. },
        ) => Message::new("errors.megastructure.goes_in_space").arg("name", name),
        _ => return Ok(()),
    };
    Err(Refusal::NotAdded {
        kind: def.key.clone(),
        reason,
    })
}

/// Whether type `kind`, which leaves `at_host` at its body, spawns a planet beside its row that the
/// editor cannot write, so that the row is only a part of it.
fn is_part(gd: &GameData, kind: &str, at_host: &AtHost) -> bool {
    at_host.planet.is_none() && spawns_beside(gd, kind)
}

/// Whether an add writes a finished row of type `def` alone, wherever one goes: the type is not one
/// [`check_place`] refuses at every place, a ring world's, or one added as the habitat it ends as.
pub(crate) fn adds_row(gd: &GameData, def: &MegastructureDef) -> bool {
    !matches!(def.placement, Placement::Unsupported { .. })
        && !def.ring_world
        && habitat(gd, &def.key, true, None).is_none()
        && !is_part(gd, &def.key, &at_host(gd, &def.key, None))
}

/// Whether a kept system has its rows of type `def`: those [`adds_row`] adds, and a ring world's,
/// which an add otherwise writes as a whole ring.
pub(crate) fn keeps_row(gd: &GameData, def: &MegastructureDef) -> bool {
    def.ring_world || adds_row(gd, def)
}

/// The op that adds a row of type `def` at `place`, with what its construction adds and how
/// many of its effects were left out. Its bypass is open when the type opens it or the
/// bypass's own kind is always open.
fn add_op(
    gd: &GameData,
    def: &MegastructureDef,
    system: u32,
    place: MegastructurePlace,
    owner: Option<u32>,
    construction: MegastructureConstruction,
    left_out: usize,
) -> Op {
    let bypass = def.bypass_type.as_ref().map(|kind| NewBypass {
        kind: kind.clone(),
        active: def.activates_gateway
            || gd
                .structures
                .bypasses
                .get(kind)
                .is_some_and(|b| b.always_active),
    });
    let (body_flags, star_only) = (body_flags(def), star_only(def));
    let at = match place {
        MegastructurePlace::Body { body } => NewMegastructurePlace::Body {
            body,
            body_flags,
            star_only,
        },
        MegastructurePlace::Beside { body, x, y } => NewMegastructurePlace::Beside {
            body,
            x,
            y,
            body_flags,
            star_only,
        },
        MegastructurePlace::Free { x, y } => NewMegastructurePlace::Free { x, y },
    };
    Op::AddMegastructure {
        system,
        spec: NewMegastructure {
            kind: def.key.clone(),
            name: None,
            built_name: None,
            at,
            owner,
            culture: own_culture(gd, &def.key, owner),
            bypass,
            construction: (!construction.is_empty()).then_some(construction),
            planet: None,
            left_out: u32::try_from(left_out).unwrap_or(u32::MAX),
        },
    }
}

/// The row a layout's `spawn_megastructure` of type `def` leaves on `body` of the spec, or at
/// the centre for none, with the body flags and star rule [`add_op`] gives a row of that type,
/// in the [`unowned_culture`] for `culture`, the one the spawn names.
pub(crate) fn spawned_row(
    gd: &GameData,
    def: &MegastructureDef,
    body: Option<SpecBody>,
    culture: Option<&str>,
) -> SpecMegastructure {
    let at = match body {
        Some(body) => SpecMegastructurePlace::Body {
            body,
            body_flags: body_flags(def),
            star_only: star_only(def),
        },
        None => SpecMegastructurePlace::Free { x: 0.0, y: 0.0 },
    };
    SpecMegastructure {
        kind: def.key.clone(),
        name: None,
        at,
        culture: unowned_culture(gd, &def.key, culture),
        bypass: None,
        system_modifiers: Vec::new(),
    }
}

/// A row of type `def` stands only on a star.
fn star_only(def: &MegastructureDef) -> bool {
    matches!(def.placement, Placement::Body { star_only: true })
}

/// Why the editor does not add type `name`.
fn unsupported(gd: &GameData, name: &str, why: &Unsupported) -> Message {
    match why {
        Unsupported::Bypass { .. } => {
            Message::new("errors.megastructure.bypass_untested").arg("name", name)
        }
        Unsupported::RingWorld => {
            Message::new("errors.megastructure.ring_world_stage").arg("name", name)
        }
        Unsupported::BecomesStarbase => {
            Message::new("errors.megastructure.becomes_starbase").arg("name", name)
        }
        Unsupported::ChangesBody => Message::new(CHANGES_BODY),
        Unsupported::FixedClass { class } => Message::new("errors.megastructure.fixed_class")
            .arg("class", gd.loc.name_or_readable(class)),
        Unsupported::WholeStructure { .. } => Message::new(WHOLE_STRUCTURE),
    }
}

const CHANGES_BODY: &str = "errors.megastructure.changes_body";
const WHOLE_STRUCTURE: &str = "errors.megastructure.whole_structure";
pub(super) const BODY_HAS_MEGASTRUCTURE: &str = "errors.megastructure.body_has_megastructure";
const BODY_HAS_ORBITAL: &str = "errors.megastructure.body_has_orbital";
const ROUND_SATELLITE: &str = "errors.megastructure.round_satellite";
const RING_WORLD_NO_STAR: &str = "errors.megastructure.ring_world_no_star";

/// Where a row a layout's script spawns stands, as the script places it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpawnedAt<'i> {
    /// On the system's star.
    Star,
    /// On the last body whose block saves this event target.
    Saved(&'i str),
    /// At the system's centre, tied to no body, as the game writes a spawn that names no place.
    Centre,
}

/// One row a layout's script spawns.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SpawnedRow<'g, 'i> {
    pub def: &'g MegastructureDef,
    pub at: SpawnedAt<'i>,
    /// The graphical culture the spawn names.
    pub culture: Option<&'i str>,
}

/// The megastructures a layout's script spawns, as an add writes them.
#[derive(Debug, Default)]
pub(crate) struct LayoutStructures<'g, 'i> {
    pub rows: Vec<SpawnedRow<'g, 'i>>,
    /// The ring world its rows round the star make, with the type of those rows.
    pub ring: Option<(&'g MegastructureDef, NewRingWorld)>,
}

impl<'g> LayoutStructures<'g, '_> {
    /// The type of each row, in the order the script spawns them, the ring's last.
    pub(crate) fn types(&self) -> impl Iterator<Item = &'g MegastructureDef> + '_ {
        let ring = self.ring.iter().map(|(def, _)| *def);
        self.rows.iter().map(|row| row.def).chain(ring)
    }
}

/// What `init`'s script spawns, as an add writes it: each `spawn_megastructure` of its own
/// `init_effect` that runs whatever happens, of a type the install defines that stands for
/// no bypass, placed on the star, on a body the layout always places and saves as the event
/// target the spawn names, or at the centre, and the ruined ring world [`ruined_ring`] makes
/// of its ring world rows. Refused with the reason for any other spawn, and for one written
/// in a body's block.
pub(crate) fn layout_structures<'g, 'i>(
    gd: &'g GameData,
    init: &'i Initializer,
) -> Result<LayoutStructures<'g, 'i>, LayoutRefusal> {
    let bodies: Vec<Body<'i>> = initializers::expand(&init.planets).collect();
    if bodies.iter().any(|b| !b.block.megastructures.is_empty()) {
        return Err(LayoutRefusal::Megastructure);
    }
    let mut out = LayoutStructures::default();
    let mut ring_rows = Vec::new();
    for spawn in &init.megastructures {
        let def = gd
            .structures
            .megastructures
            .get(&spawn.kind)
            .filter(|_| spawn.always)
            .ok_or(LayoutRefusal::Megastructure)?;
        if def.bypass_type.is_some() {
            return Err(LayoutRefusal::Bypass);
        }
        if def.ring_world {
            ring_rows.push((def, &spawn.place));
            continue;
        }
        let at = match &spawn.place {
            WrittenPlace::Centre => SpawnedAt::Centre,
            WrittenPlace::Planet(target) if target == "star" => SpawnedAt::Star,
            WrittenPlace::Planet(target) => {
                let token = target
                    .strip_prefix("event_target:")
                    .ok_or(LayoutRefusal::Megastructure)?;
                initializers::saved_body(&bodies, target, None)
                    .filter(|&i| bodies[i].always)
                    .ok_or(LayoutRefusal::Megastructure)?;
                SpawnedAt::Saved(token)
            }
            _ => return Err(LayoutRefusal::Megastructure),
        };
        out.rows.push(SpawnedRow {
            def,
            at,
            culture: spawn.culture.as_deref(),
        });
    }
    if let Some(&(def, _)) = ring_rows.first() {
        let ring = ruined_ring(gd, def, &ring_rows).ok_or(LayoutRefusal::Megastructure)?;
        out.ring = Some((def, ring));
    }
    Ok(out)
}

/// The ring world that `rows`, spawns at their written orbits, make: the one `def`'s chain
/// lays out with every quadrant ruined, when every row is of `def`'s type and stands where a
/// ruined quadrant of that type does, a written angle turning on 180 degrees as the game's
/// spawn turns it. It has none of the flags or variables the chain leaves, since a spawn runs
/// no chain. `None` for any other rows.
fn ruined_ring(
    gd: &GameData,
    def: &MegastructureDef,
    rows: &[(&MegastructureDef, &WrittenPlace)],
) -> Option<NewRingWorld> {
    let stages = vec![RingStage::Ruined; rows.len()];
    let mut ring = ring_world(gd, &def.key, &stages, None, &[]).ok()?;
    let mut written: Vec<(f64, f64)> = rows
        .iter()
        .map(|(row, place)| match place {
            WrittenPlace::Orbit { distance, angle }
                if row.key == def.key && distance.min == distance.max && angle.min == angle.max =>
            {
                Some((distance.min, editor_angle(angle.min)))
            }
            _ => None,
        })
        .collect::<Option<_>>()?;
    let mut laid: Vec<(f64, f64)> = ring
        .quadrants
        .iter()
        .map(|quadrant| match quadrant {
            RingQuadrant::Ruined { row } if row.kind == def.key => {
                Some((row.at.radius, row.at.angle.rem_euclid(360.0)))
            }
            _ => None,
        })
        .collect::<Option<_>>()?;
    written.sort_by(|a, b| a.1.total_cmp(&b.1));
    laid.sort_by(|a, b| a.1.total_cmp(&b.1));
    let same = written.len() == laid.len()
        && written
            .iter()
            .zip(&laid)
            .all(|(a, b)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
    if !same {
        return None;
    }
    ring.system_flags.clear();
    ring.system_variables.clear();
    ring.star_flags.clear();
    culture_unowned_rows(gd, &mut ring, None);
    Some(ring)
}
