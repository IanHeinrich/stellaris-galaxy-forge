//! What the Add megastructure dialog offers at a spot: the types that go there, each with why its
//! add would be refused, checked against the session as it is.

use std::cell::Cell;

use serde::{Deserialize, Serialize};
use sgf_core::entity::get_planet_page;
use sgf_core::message::Message;
use sgf_core::ops::{MegastructurePlace, MegastructureRefusal, NewMegastructure, Op, OpError};
use sgf_core::session::Session;
use sgf_core::views::details::{ConstructionSite, MegastructureSummary, SiteBody};
use ts_rs::TS;

use super::{
    BODY_HAS_MEGASTRUCTURE, BODY_HAS_ORBITAL, HostMoons, Planned, RING_WORLD_NO_STAR,
    ROUND_SATELLITE, Refusal, habitat_op_at, host_moons, megastructure_op_at, places_ruins,
    ring_world_op_at,
};
#[cfg(doc)]
use super::{habitat_op, megastructure_op, ring_world_op};
use crate::GameData;
use crate::construction::habitat::habitat;
use crate::construction::ring_world::RingStage;
use crate::construction::spawned::at_host;
use crate::generate::ruin;
use crate::registries::megastructure_swaps::made_at;
use crate::registries::megastructures::{MegastructureDef, Placement, Unsupported};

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
        .structures
        .megastructures
        .iter()
        .filter(|def| goes(def, body))
        .map(|def| {
            let variant = made_at(&gd.structures.megastructures, &def.key, class, &flags);
            let made = gd.structures.megastructures.get(&variant).unwrap_or(def);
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
pub(in crate::generate) fn worded(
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
                    gd.structures
                        .megastructures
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
