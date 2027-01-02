//! The specs of rolled bodies and belts, with the deposits a body is given, and one body rolled
//! on its own.

use sgf_core::ops::{BeltSpec, BodyKind, BodySpec, GivenName, SpecBody, SpecStar};

use super::roller::{Orbiter, Rolled, RolledPlanet, RolledStar, draw_ring, draw_size, drawable_at};
use super::{DEPOSIT_STREAM, GenerateError, RING_STREAM};
use crate::GameData;
use crate::generate::body_effects::{self, Planted};
use crate::generate::deposit_roll::{self, Kind, RollBody};
use crate::generate::layouts::{Dlc, SaveFacts, star_body};
use crate::initializers::orbit_walk::draw;
use crate::initializers::rolls::{can_be, fixed_name};
use crate::initializers::{InitAsteroidBelt, InitPlanet};
use crate::registries::planet_classes::PlanetClassDef;
use crate::rng::Rng;

/// The classes the game never spawns, each with the scripted effect that sets its deposits
/// wherever the game makes one (`common/scripted_effects/archaeology_event_effects.txt`). A
/// class of no spawn odds that is not listed gets no deposits.
pub const DEPOSIT_EFFECTS: [(&str, &str); 1] = [("pc_relic", "relic_world_deposits")];

/// A belt as the details list it: its `radius` is the `inner_radius`, a ranged one its
/// midpoint, as a ranged count is shown.
pub(crate) fn belt(belt: &InitAsteroidBelt) -> Option<BeltSpec> {
    (!belt.kind.is_empty()).then_some(())?;
    Some(BeltSpec {
        kind: belt.kind.clone(),
        inner_radius: belt.radius?.midpoint(),
    })
}

/// A belt as the save writes it, a ranged `radius` drawn from `rng` as an orbit distance is
/// (assumed: no game file says how the game draws it).
pub(super) fn rolled_belt(belt: &InitAsteroidBelt, rng: &mut Rng) -> Option<BeltSpec> {
    (!belt.kind.is_empty()).then_some(())?;
    let radius = belt.radius?;
    Some(BeltSpec {
        kind: belt.kind.clone(),
        inner_radius: match radius.min == radius.max {
            true => radius.min,
            false => draw::distance(rng, radius),
        },
    })
}

/// The classes a body added to a save may be, as a moon or as a planet, by key: every class a
/// random draw can give one and every class a planet's class could be changed to, each with a
/// size for one. An asteroid is no moon.
pub fn body_classes(gd: &GameData, moon: bool) -> Vec<&PlanetClassDef> {
    let offered =
        |c: &PlanetClassDef| c.can_be_drawn() || !(c.change().is_fixed() || (moon && c.asteroid));
    gd.bodies
        .planet_classes
        .iter()
        .filter(|c| offered(c) && can_be(c, moon))
        .collect()
}

/// What [`roll_body`] rolls a lone body from.
#[derive(Debug, Clone, Copy)]
pub struct BodyRoll<'a> {
    /// The star class of the system it joins, which weighs a drawn class.
    pub star_class: &'a str,
    /// Drawn at random when `None`.
    pub class: Option<&'a str>,
    /// Drawn from the class's range when `None`.
    pub size: Option<u32>,
    pub moon: bool,
    /// How far from the star it orbits, a moon its planet's, which bands a drawn class.
    pub orbit: f64,
    /// The save's Resource Abundance.
    pub abundance: f64,
}

/// One planet or moon rolled from `seed` as the game's roll gives a body of a new system: a
/// class drawn at its orbit when none is given, or anywhere when none spawns there, a size
/// drawn from the class's range when none is given, a planet's ring, and its deposits. Where
/// it stands is the caller's, so its orbit and angle are 0.
pub fn roll_body(gd: &GameData, seed: u64, roll: &BodyRoll<'_>) -> Result<BodySpec, GenerateError> {
    let mut rng = Rng::new(seed);
    let class = match roll.class {
        Some(key) => gd
            .bodies
            .planet_classes
            .get(key)
            .ok_or_else(|| GenerateError::UnknownPlanetClass(key.to_owned()))?,
        None => {
            let star = gd
                .bodies
                .star_classes
                .get(roll.star_class)
                .ok_or_else(|| GenerateError::UnknownStar(roll.star_class.to_owned()))?;
            let weighted = drawable_at(gd, star, roll.moon, roll.orbit);
            rng.weighted(&weighted)
                .copied()
                .ok_or(GenerateError::NoPlanetClass(roll.orbit))?
        }
    };
    let size = match roll.size {
        Some(size) => size,
        None => draw_size(&mut rng, None, class, roll.moon)?,
    };
    let ring = !roll.moon && draw_ring(&mut Rng::new(seed ^ RING_STREAM), None, class);
    let rolled = RollBody {
        class: &class.key,
        size,
        kind: match roll.moon {
            true => Kind::Moon,
            false => Kind::Planet,
        },
    };
    let mut spec = BodySpec {
        class: class.key.clone(),
        size,
        ring,
        ..BodySpec::default()
    };
    if class.spawn_odds > 0.0 {
        let mut deposits = Rng::new(seed ^ DEPOSIT_STREAM);
        spec.deposits = deposit_roll::roll(gd, &rolled, roll.abundance, &mut deposits, true);
    } else if let Some(effect) = deposit_effect(gd, &class.key) {
        body_effects::apply(
            gd,
            &effect,
            &mut spec,
            rolled.kind,
            &Dlc::of(gd, None),
            &mut Rng::new(seed ^ DEPOSIT_STREAM),
            &mut Planted::default(),
        );
    }
    Ok(spec)
}

/// What the install's scripted effect for a class the game never spawns runs on its body.
fn deposit_effect(gd: &GameData, class: &str) -> Option<Vec<body_effects::BodyEffect>> {
    let (_, effect) = DEPOSIT_EFFECTS.iter().find(|(key, _)| *key == class)?;
    gd.scripts.effect(effect).map(body_effects::read_effect)
}

/// Rolls each body's deposits from a stream of its own, so the bodies a seed gives stay
/// the same whatever the abundance, then runs the effects of its block, with the save's
/// DLC, when there is one, answering their `if`s, and keeps what they plant on each body.
pub(super) struct Deposits<'g> {
    pub(super) gd: &'g GameData,
    pub(super) abundance: f64,
    pub(super) rng: Rng,
    pub(super) save: Option<&'g SaveFacts>,
    /// Each body that planted something, whether its block is a star's, and what it planted.
    pub(super) planted: Vec<(SpecBody, bool, Planted)>,
    /// Each body whose block saves event targets, and their names.
    pub(super) saved: Vec<(SpecBody, Vec<String>)>,
}

impl Deposits<'_> {
    /// Finishes every star, planet and moon of a roll, each beside the block it was rolled
    /// from, in the order the game lists them: each body before what orbits it.
    pub(super) fn give(
        &mut self,
        star: RolledStar<'_>,
        planets: Vec<Orbiter<'_>>,
    ) -> (BodySpec, Vec<BodySpec>) {
        let star = self.star(SpecStar::Primary, star);
        let planets = planets
            .into_iter()
            .enumerate()
            .map(|(index, orbiter)| match orbiter {
                Orbiter::Planet(planet) => {
                    self.planet(SpecBody::Planet { index }, planet, |moon| SpecBody::Moon {
                        of: index,
                        index: moon,
                    })
                }
                Orbiter::Star(star) => self.star(SpecStar::Companion(index), star),
            })
            .collect();
        (star, planets)
    }

    /// A star and its planets. Every star rolls its deposits as a star, the system's own or
    /// not: each star body of the 4.5 sample's multi-star systems holds one star deposit.
    pub(super) fn star(&mut self, at: SpecStar, star: RolledStar<'_>) -> BodySpec {
        let RolledStar {
            mut spec,
            block,
            planets,
        } = star;
        let body = match at {
            SpecStar::Primary => SpecBody::Star,
            SpecStar::Companion(index) => SpecBody::Planet { index },
        };
        self.roll(&mut spec, block, Kind::Star, body);
        spec.moons = planets
            .into_iter()
            .enumerate()
            .map(|(index, planet)| {
                self.planet(SpecBody::Satellite { star: at, index }, planet, |moon| {
                    SpecBody::SatelliteMoon {
                        star: at,
                        satellite: index,
                        index: moon,
                    }
                })
            })
            .collect();
        spec
    }

    /// A planet at `at` and its moons, the `index`th at `moon_at(index)`.
    pub(super) fn planet(
        &mut self,
        at: SpecBody,
        planet: RolledPlanet<'_>,
        moon_at: impl Fn(usize) -> SpecBody,
    ) -> BodySpec {
        let RolledPlanet {
            mut spec,
            block,
            moons,
        } = planet;
        self.roll(&mut spec, block, Kind::Planet, at);
        spec.moons = moons
            .into_iter()
            .enumerate()
            .map(|(moon, rolled)| self.moon(moon_at(moon), rolled))
            .collect();
        spec
    }

    pub(super) fn moon(&mut self, at: SpecBody, moon: Rolled<'_>) -> BodySpec {
        let Rolled { mut spec, block } = moon;
        self.roll(&mut spec, block, Kind::Moon, at);
        spec
    }

    pub(super) fn roll(
        &mut self,
        body: &mut BodySpec,
        block: &InitPlanet,
        kind: Kind,
        at: SpecBody,
    ) {
        let rolled = RollBody {
            class: &body.class,
            size: body.size,
            kind,
        };
        body.deposits = deposit_roll::roll(
            self.gd,
            &rolled,
            self.abundance,
            &mut self.rng,
            block.blockers,
        );
        if !block.saves_target.is_empty() {
            self.saved.push((at, block.saves_target.clone()));
        }
        let mut planted = Planted::default();
        let dlc = Dlc::of(self.gd, self.save);
        body_effects::apply(
            self.gd,
            &block.effects,
            body,
            kind,
            &dlc,
            &mut self.rng,
            &mut planted,
        );
        if planted != Planted::default() {
            self.planted
                .push((at, star_body(&self.gd.bodies, &block.class), planted));
        }
    }
}

/// Whether a body of `class` takes its name from the save's pool of asteroid names: an asteroid
/// with no name of its own, unless it is a moon, which is lettered after its planet.
pub(super) fn named_from_pool(class: &PlanetClassDef, named: bool, moon: bool) -> bool {
    class.asteroid && !named && !moon
}

/// A body of `class`, a `moon` or not, as `block` writes it: its fixed name and model, whether
/// the install makes its class a star, and whether it is [`named_from_pool`].
pub(super) fn body(
    class: &PlanetClassDef,
    size: u32,
    orbit: f64,
    angle: f64,
    block: &InitPlanet,
    moon: bool,
) -> BodySpec {
    let name = fixed_name(block).map(GivenName::fixed);
    BodySpec {
        class: class.key.clone(),
        size,
        orbit,
        angle: (angle.rem_euclid(360.0) * 100.0).round() / 100.0,
        entity: 0,
        kind: match (class.star, named_from_pool(class, name.is_some(), moon)) {
            (true, _) => BodyKind::Star,
            (false, true) => BodyKind::Asteroid,
            (false, false) => BodyKind::Planet,
        },
        name,
        entity_name: block.entity.clone(),
        ..Default::default()
    }
}
