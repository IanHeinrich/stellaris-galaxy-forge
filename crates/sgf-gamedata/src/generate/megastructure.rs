//! The save's side of an added megastructure: the op that adds a finished row of any type the
//! install defines, the habitat a type finishes as, or a whole ring world to a system of a
//! save. Each is owned by the system's owner and drawn in that owner's graphical culture, or
//! in [`unowned_culture`]'s where nobody owns the system. The add dialog asks
//! [`megastructure_fits`] which types go at a spot, and why the save would refuse each.

use std::borrow::Cow;
use std::cell::Cell;

use serde::{Deserialize, Serialize};
use sgf_core::entity::{EntityError, get_planet_page};
use sgf_core::message::Message;
use sgf_core::ops::{
    MegastructureConstruction, MegastructurePlace, MegastructureRefusal, NewBypass,
    NewMegastructure, NewMegastructurePlace, NewRingWorld, Op, OpError, RingQuadrant, SpecBody,
    SpecMegastructure, SpecMegastructurePlace,
};
use sgf_core::placements::editor_angle;
use sgf_core::session::{SaveQueries, Session};
use sgf_core::views::details::{ConstructionSite, MegastructureSummary, SiteBody};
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
use crate::registries::megastructure_swaps::made_at;
use crate::registries::megastructures::{MegastructureDef, Placement, Unsupported};

use super::ruin;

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

/// Where in a system the Add megastructure dialog was opened.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AddSpot {
    /// On a body of the system.
    Body { body: u32 },
    /// At a point in empty space, about the star.
    Space { x: f64, y: f64 },
}

/// One type the add dialog offers at a spot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MegastructureFit {
    pub kind: String,
    /// The type Add writes: the one the game swaps a finished row of `kind` for at the spot,
    /// else `kind`.
    pub variant: String,
    /// Where a row of `variant` stands: on the body, or at the point pressed.
    pub place: MegastructurePlace,
    /// Why the save would refuse `variant` there, as the add would say it; `None` when it goes.
    pub refusal: Option<Message>,
    /// What the add can do with the moons of the body, which `variant`'s build removes.
    pub host_moons: HostMoonsFit,
    /// The habitat `variant` finishes as comes with its orbital: the body takes one.
    pub with_orbital: bool,
}

/// Whether an add's [`HostMoons::Remove`] would delete the moons of the body it stands on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum HostMoonsFit {
    /// The type removes no moons, or the body has none: the moons stay whatever is asked.
    Kept,
    /// The body's `count` moons can be deleted.
    Removable { count: usize },
    /// A moon cannot be deleted: `reason` names it and says why, as [`moons_fit`] words it.
    Refused { reason: Message },
}

/// Each type the install defines that goes at `spot` of system `system` of `session`'s save,
/// in the install's order. In empty space, one placed at a point of its own goes; on a star,
/// one placed on a body that is not kept off stars and does not change its planet, a ring world
/// and a whole structure; on a planet, one not built only round a star. A type whose build
/// changes its planet in a way the editor cannot tell, or makes it a class it gives no planet,
/// goes on any body. A bypass the editor has not tried and a type that becomes a starbase go
/// nowhere. Each one's variant is the type the game makes of it at the body's class with the
/// save's global flags, and its refusal is the add's own: the op [`megastructure_op`],
/// [`habitat_op`] or [`ring_world_op`] builds, a ring world with every quadrant finished and
/// the system kept, checked against the session without applying it. A refusal the core gives
/// is worded for the player from the reason it names: a second bypass of its kind, a body that
/// has a megastructure, a habitat round a body that orbits a planet, a ring world in a system of
/// other than one star or over another ring. A body that is not in the system is refused.
///
/// In a document that places ruins, a scenario, the types are the ruins its add offers, as
/// [`ruin::ruin_fits`] answers.
pub fn megastructure_fits(
    gd: &GameData,
    session: &Session,
    system: u32,
    spot: AddSpot,
) -> Result<Vec<MegastructureFit>, Refusal> {
    if places_ruins(session) {
        return ruin::ruin_fits(gd, session, system, spot);
    }
    let site = session
        .save("errors.doing.add_megastructure")?
        .construction_site(system)?;
    let body = match spot {
        AddSpot::Body { body } => Some(
            site.bodies
                .iter()
                .find(|b| b.id == body)
                .ok_or(Refusal::NotInSystem { body, system })?,
        ),
        AddSpot::Space { .. } => None,
    };
    let flags: Vec<String> = session
        .graph()
        .global_flags
        .iter()
        .map(|flag| flag.name.clone())
        .collect();
    let class = body.map(|b| b.class.as_str());
    let raw = session.details().ok();
    let raw = raw.as_ref().and_then(|details| details.raw(system));
    let rows = raw.map_or(&[][..], |raw| raw.megastructures.as_slice());
    let checks = AddChecks::new(session);
    Ok(gd
        .megastructures
        .iter()
        .filter(|def| goes(def, body))
        .map(|def| {
            let variant = made_at(&gd.megastructures, &def.key, class, &flags);
            let made = gd.megastructures.get(&variant).unwrap_or(def);
            let place = place_at(spot);
            MegastructureFit {
                kind: def.key.clone(),
                refusal: fit_refusal(gd, &checks, system, &site, made, place, rows),
                host_moons: moons_fit(gd, session, made, body, rows),
                with_orbital: with_orbital(gd, session, made, body),
                variant,
                place,
            }
        })
        .collect())
}

/// Whether a type goes at `body`, or in empty space for none.
fn goes(def: &MegastructureDef, body: Option<&SiteBody>) -> bool {
    let Some(body) = body else {
        return matches!(def.placement, Placement::Free { .. });
    };
    match &def.placement {
        Placement::Free { .. } => false,
        Placement::Body { .. } if body.star => !def.planet_only && def.planet_change.is_none(),
        Placement::Body { star_only } => !star_only,
        Placement::Unsupported { why } => match why {
            Unsupported::ChangesBody | Unsupported::FixedClass { .. } => true,
            Unsupported::WholeStructure { star_only } => !star_only || body.star,
            Unsupported::RingWorld => body.star,
            Unsupported::Bypass { .. } | Unsupported::BecomesStarbase => false,
        },
    }
}

/// Whether the habitat an add of `def` on `body` makes comes with its orbital: the type's
/// habitat has one and the body takes it, as the core says.
fn with_orbital(
    gd: &GameData,
    session: &Session,
    def: &MegastructureDef,
    body: Option<&SiteBody>,
) -> bool {
    let Some(body) = body else {
        return false;
    };
    let orbital = habitat(gd, &def.key, body.star, None).is_some_and(|h| h.orbital.is_some());
    orbital
        && session
            .save("errors.doing.add_habitat")
            .and_then(|save| save.takes_orbital(body.id))
            .unwrap_or(false)
}

/// What an add of `def` on `body` can do with the body's moons, each checked for the deletion
/// against the session as it is, in a system whose rows are `rows`. The first moon the core
/// refuses to delete is named in the reason, as [`moon_kept`] words it.
fn moons_fit(
    gd: &GameData,
    session: &Session,
    def: &MegastructureDef,
    body: Option<&SiteBody>,
    rows: &[MegastructureSummary],
) -> HostMoonsFit {
    let Some(body) = body else {
        return HostMoonsFit::Kept;
    };
    let removes = matches!(def.placement, Placement::Body { .. })
        && at_host(gd, &def.key, None).removes_moons;
    if !removes {
        return HostMoonsFit::Kept;
    }
    let moons = match host_moons(session, body.id) {
        Ok(moons) => moons,
        Err(refused) => {
            return HostMoonsFit::Refused {
                reason: refused.message(),
            };
        }
    };
    if moons.is_empty() {
        return HostMoonsFit::Kept;
    }
    let refused = moons
        .iter()
        .find_map(|&moon| Some((moon, session.refusal(&Op::DeleteBody { body: moon })?)));
    match refused {
        Some((moon, refused)) => HostMoonsFit::Refused {
            reason: moon_kept(gd, session, moon, &refused, rows),
        },
        None => HostMoonsFit::Removable { count: moons.len() },
    }
}

/// `refused`, the core's refusal to delete moon `moon` of a system whose rows are `rows`, in
/// the player's words, naming the moon: "Kel has a megastructure." for a row on it, and
/// "Kel can't be removed, because a starbase orbits it." for another reason the core gives.
/// A refusal of any other kind keeps the core's text.
fn moon_kept(
    gd: &GameData,
    session: &Session,
    moon: u32,
    refused: &OpError,
    rows: &[MegastructureSummary],
) -> Message {
    let (OpError::PlanetKept { reason, .. } | OpError::ColonyKept { reason, .. }) = refused else {
        return refused.message();
    };
    let name = get_planet_page(session.doc(), moon)
        .map(|page| gd.loc.resolve_template(&page.name))
        .ok()
        .filter(|name| !name.is_empty())
        .map_or_else(
            || Message::new("errors.megastructure.moon_unnamed").arg("id", moon.to_string()),
            Message::text,
        );
    if rows.iter().any(|row| row.planet == Some(moon)) {
        return Message::new("errors.megastructure.moon_has_megastructure").arg("name", name);
    }
    Message::new("errors.megastructure.moon_kept")
        .arg("name", name)
        .arg("reason", reason)
}

/// Where a row added at `spot` stands: at the body, or at the clicked point.
fn place_at(spot: AddSpot) -> MegastructurePlace {
    match spot {
        AddSpot::Body { body } => MegastructurePlace::Body { body },
        AddSpot::Space { x, y } => MegastructurePlace::Free { x, y },
    }
}

/// The checks of many adds against one session. An add writes in its owner's country entry, the
/// largest a save holds, and takes most of a check's time to read, while what an owner can be
/// refused for is the same for each: so once one add of an owner's goes through, the others are
/// checked without it.
struct AddChecks<'a> {
    session: &'a Session,
    /// An owner an add has gone through with.
    sound: Cell<Option<u32>>,
}

impl<'a> AddChecks<'a> {
    fn new(session: &'a Session) -> Self {
        Self {
            session,
            sound: Cell::new(None),
        }
    }

    /// [`Session::refusal`] of `op`.
    fn refusal(&self, op: &Op) -> Option<OpError> {
        let Op::AddMegastructure { system, spec } = op else {
            return self.session.refusal(op);
        };
        // A variable is raised on the owner, so an add that raises one is checked with it.
        let raises = (spec.construction.as_ref()).is_some_and(|built| !built.variables.is_empty());
        if spec.owner.is_none() || raises {
            return self.session.refusal(op);
        }
        if self.sound.get() == spec.owner {
            return self.session.refusal(&Op::AddMegastructure {
                system: *system,
                spec: NewMegastructure {
                    owner: None,
                    ..spec.clone()
                },
            });
        }
        let refused = self.session.refusal(op);
        if refused.is_none() {
            self.sound.set(spec.owner);
        }
        refused
    }
}

/// Why the add of `def` at `place` would be refused, in system `system`, whose construction
/// site is `site` and whose rows are `rows`, the body's moons kept: [`moons_fit`] says whether
/// they can go. Each op of a planet-change batch is checked against the planet as it is, not as
/// the batch's class and size ops leave it. The core decides whether an add is refused, and
/// [`worded`] says why.
fn fit_refusal(
    gd: &GameData,
    checks: &AddChecks,
    system: u32,
    site: &ConstructionSite,
    def: &MegastructureDef,
    place: MegastructurePlace,
    rows: &[MegastructureSummary],
) -> Option<Message> {
    let session = checks.session;
    let (key, site) = (&def.key, Some(site));
    let planned = match place {
        _ if is_ring_world(def) => {
            let finished = &[RingStage::Finished; 4];
            ring_world_op_at(gd, session, system, site, key, finished, false)
        }
        MegastructurePlace::Body { body } if habitat(gd, key, true, None).is_some() => {
            habitat_op_at(gd, session, system, site, body, key)
        }
        _ => megastructure_op_at(
            gd,
            session,
            system,
            site,
            key,
            place,
            false,
            HostMoons::Keep,
        ),
    };
    let refused = match planned {
        Err(refused) => return Some(refused.message()),
        Ok(Planned {
            op: Op::Batch { ops, .. },
            ..
        }) => ops.iter().find_map(|op| checks.refusal(op)),
        Ok(planned) => checks.refusal(&planned.op),
    }?;
    Some(worded(gd, def, &refused, rows))
}

fn is_ring_world(def: &MegastructureDef) -> bool {
    matches!(
        def.placement,
        Placement::Unsupported {
            why: Unsupported::RingWorld
        }
    )
}

/// `refused`, the core's refusal of an add of `def` in a system whose rows are `rows`, in the
/// player's words: a bypass already there named by the type of the row that stands for it, as the
/// game names it. A reason the core names no part for keeps the core's text.
pub(super) fn worded(
    gd: &GameData,
    def: &MegastructureDef,
    refused: &OpError,
    rows: &[MegastructureSummary],
) -> Message {
    let OpError::MegastructureRefused { reason, .. } = refused else {
        return refused.message();
    };
    match &**reason {
        MegastructureRefusal::BypassPresent { kind, .. } => {
            let held = rows
                .iter()
                .find(|row| {
                    gd.megastructures
                        .get(&row.kind)
                        .is_some_and(|other| other.bypass_type.as_deref() == Some(kind))
                })
                .map_or(&def.key, |row| &row.kind);
            Message::new("errors.megastructure.bypass_present")
                .arg("name", gd.loc.name_or_readable(held))
        }
        MegastructureRefusal::HoldsMegastructure { .. } => Message::new(BODY_HAS_MEGASTRUCTURE),
        MegastructureRefusal::HoldsOrbital { .. } => Message::new(BODY_HAS_ORBITAL),
        MegastructureRefusal::RoundSatellite { .. } => Message::new(ROUND_SATELLITE),
        MegastructureRefusal::NoStar { .. } => Message::new(RING_WORLD_NO_STAR),
        MegastructureRefusal::ManyStars { count, .. } => match count {
            2 => Message::new("errors.megastructure.ring_world_binary"),
            3 => Message::new("errors.megastructure.ring_world_trinary"),
            _ => Message::new("errors.megastructure.ring_world_stars").count(*count),
        },
        MegastructureRefusal::RingOverlap { orbit, .. } => {
            Message::new("errors.megastructure.ring_overlap")
                .arg("orbit", orbit.round().to_string())
        }
        MegastructureRefusal::Other(_) => refused.message(),
    }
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
    gd.megastructures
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
    let entity = gd.megastructures.get(kind)?.entity.as_deref()?;
    let cultures = gd.graphical_cultures.iter().map(|c| c.key.as_str());
    let needed = gd.models.unowned_culture(cultures, entity)?;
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
        active: def.activates_gateway || gd.bypasses.get(kind).is_some_and(|b| b.always_active),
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
