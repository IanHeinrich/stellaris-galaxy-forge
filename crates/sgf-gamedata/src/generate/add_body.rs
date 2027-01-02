//! A planet or moon added to a save's system: what is asked of it, the op that adds it, and the
//! system with it, read from a copy of the document before anything is written.

use serde::{Deserialize, Serialize};
use sgf_core::ops::{BodyName, BodyNaming, GivenName, NewBody, Op, OpError};
use sgf_core::session::Session;
use sgf_core::views::OrbitPlacement;
use ts_rs::TS;

use super::bodies::named_from_pool;
use super::placing::PlacedSystem;
use super::save::ForSaveError;
use super::{BodyRoll, roll_body};
use crate::GameData;
use crate::rng::Rng;

/// Separates the draw of a body's model from the rolls of the body itself.
const MODEL_STREAM: u64 = 0x6D6F_6465;

/// A body asked of a save's system: what is fixed of it, the rest drawn by the roll.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyAsk {
    pub system: u32,
    /// The planet it is a moon of; a planet when `None`.
    pub parent: Option<u32>,
    /// Drawn at its orbit when `None`.
    pub class: Option<String>,
    /// Drawn from its class's range when `None`.
    pub size: Option<u32>,
    /// Where it stands from what it orbits.
    pub at: OrbitPlacement,
    /// Named as the game names a new body when `None`.
    pub name: Option<String>,
    /// The ring as rolled, the class's first model and its own landscape when `None`.
    pub look: Option<BodyLook>,
}

/// How a body asked of a save looks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BodyLook {
    /// The model in place of the class's own; one of the class's drawn at random when `None`.
    pub model: Option<String>,
    /// The landscape in place of the class's own.
    pub landscape: Option<String>,
    /// Drawn by the class's chance when `None`.
    pub ring: Option<bool>,
}

/// A body as it would stand once added, for a picture of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlacedBody {
    /// The system it joins, with it.
    pub system: PlacedSystem,
    /// Its id among the system's planets.
    pub body: u32,
}

/// The `AddBody` that adds `ask` to `session`'s save, rolled from `seed` as [`roll_body`]
/// rolls a body about the system's star at the save's Resource Abundance: a moon banded by how
/// far its planet stands from the star, else a planet banded by its own radius.
pub fn body_for_save(
    gd: &GameData,
    session: &Session,
    seed: u64,
    ask: BodyAsk,
) -> Result<Op, ForSaveError> {
    let node = session
        .system(ask.system)
        .ok_or(ForSaveError::NoSystem(ask.system))?;
    let radius = ask.at.radius;
    let orbit = match ask.parent {
        Some(parent) => standing(session, ask.system, parent).unwrap_or(radius),
        None => radius,
    };
    let roll = BodyRoll {
        star_class: &node.star_class,
        class: ask.class.as_deref(),
        size: ask.size,
        moon: ask.parent.is_some(),
        orbit,
        abundance: gd
            .bodies
            .deposit_defines
            .abundance(session.resource_abundance()),
    };
    let body = roll_body(gd, seed, &roll)?;
    let class = gd.bodies.planet_classes.get(&body.class);
    let pooled =
        class.is_some_and(|class| named_from_pool(class, ask.name.is_some(), ask.parent.is_some()));
    let mut spec = NewBody {
        class: body.class,
        size: body.size,
        moon_of: ask.parent,
        naming: match ask.name {
            Some(name) => BodyNaming::Named(GivenName {
                name: BodyName::Typed(name),
                fixed: false,
            }),
            None if pooled => BodyNaming::Asteroid,
            None => BodyNaming::Numbered,
        },
        deposits: body.deposits,
        ring: body.ring,
        ..NewBody::default()
    };
    if let Some(look) = ask.look {
        spec.ring = look.ring.unwrap_or(spec.ring);
        spec.picture = look.landscape;
        spec.entity = match look.model {
            Some(_) => None,
            None => random_model(gd, seed, &spec.class),
        };
        spec.entity_name = look.model;
    }
    Ok(Op::AddBody {
        system: ask.system,
        spec,
        at: ask.at,
    })
}

/// The system with the body [`body_for_save`] adds from the same arguments, as the save shows
/// it once the body is added. Nothing is written.
pub fn body_shown(
    gd: &GameData,
    session: &Session,
    seed: u64,
    ask: BodyAsk,
) -> Result<PlacedBody, ForSaveError> {
    let system = ask.system;
    let trial = session.trial(body_for_save(gd, session, seed, ask)?)?;
    let details = trial.system_details(system)?;
    let shown = PlacedSystem::of_save(gd, trial.session(), &details, system);
    let (Some(system), Some(&body)) = (shown, trial.planets().first()) else {
        return Err(OpError::UnknownSystem(system).into());
    };
    Ok(PlacedBody { system, body })
}

/// One of the models the install numbers for `class`; `None` when it numbers none.
fn random_model(gd: &GameData, seed: u64, class: &str) -> Option<u32> {
    let models = gd.class_models(class);
    (models > 0).then(|| Rng::new(seed ^ MODEL_STREAM).int(0, i64::from(models) - 1) as u32)
}

/// How far planet `id` of `system` stands from the system's centre.
fn standing(session: &Session, system: u32, id: u32) -> Option<f64> {
    let details = session.details().ok()?;
    let planet = details.raw(system)?.planets.iter().find(|p| p.id == id)?;
    planet.at.map(|(x, y)| x.hypot(y)).or(planet.orbit)
}
