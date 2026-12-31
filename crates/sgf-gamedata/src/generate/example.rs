//! One roll of an initializer's bodies, for a picture of what the game may make of it.

use sgf_core::ops::{BeltSpec, BodySpec};

use super::bodies::rolled_belt;
use super::choose::{layouts_for, roll_star};
use super::roller::{Orbiter, RolledPlanet, Roller};
use super::walker::Planets;
use super::{BELT_STREAM, GenerateError};
use crate::GameData;
use crate::initializers::details::IDEAL;
use crate::initializers::{Body, BodyClass, InitPlanet, Initializer, expand};
use crate::rng::Rng;

/// Keeps the layout a seed draws apart from what the same seed then rolls of it.
const LAYOUT_STREAM: u64 = 0x6C61_796F;
/// Keeps the class of an empire's world apart from the other rolls of the same seed.
const IDEAL_STREAM: u64 = 0x6964_6561;

/// A roll of an initializer: its star class, its belts and its bodies.
pub(crate) struct RolledLayout {
    pub(crate) star_class: String,
    pub(crate) belts: Vec<BeltSpec>,
    /// Each body [`expand`] gives as this roll makes it, `None` for one it does not spawn.
    pub(crate) bodies: Vec<Option<BodySpec>>,
}

/// `init` with a class drawn from `seed` for each world whose class an empire's species decides,
/// since no empire is known.
pub(crate) fn with_homes(gd: &GameData, init: &Initializer, seed: u64) -> Initializer {
    let mut init = init.clone();
    settle_ideal(gd, &mut init.planets, &mut Rng::new(seed ^ IDEAL_STREAM));
    init
}

/// `init` rolled from `seed` by the roller an added system's bodies come from.
pub(crate) fn roll_layout(
    gd: &GameData,
    init: &Initializer,
    seed: u64,
) -> Result<RolledLayout, GenerateError> {
    let mut rng = Rng::new(seed);
    let star_class = roll_star(gd, init, &mut rng)?;
    let blocks = &init.planets;
    let mut roller = Roller::new(gd, star_class, rng, seed);
    let Planets { star, planets, .. } = roller.bodies(blocks)?;
    let mut slots = Slots::of(blocks);
    slots.star(star.block, star.spec, star.planets);
    for orbiter in planets {
        match orbiter {
            Orbiter::Star(star) => slots.star(star.block, star.spec, star.planets),
            Orbiter::Planet(planet) => slots.planet(None, planet),
        }
    }
    let mut radii = Rng::new(seed ^ BELT_STREAM);
    Ok(RolledLayout {
        star_class: star_class.key.clone(),
        belts: init
            .asteroid_belts
            .iter()
            .filter_map(|b| rolled_belt(b, &mut radii))
            .collect(),
        bodies: slots.rolled,
    })
}

/// The layout a system with no initializer takes from `seed`: a plain one, drawn at its odds.
pub(super) fn any_layout(gd: &GameData, seed: u64) -> Option<&Initializer> {
    Rng::new(seed ^ LAYOUT_STREAM)
        .weighted(&layouts_for(gd, None))
        .copied()
}

/// Names a class an empire can start on for each world of `blocks` an empire decides, wherever it
/// orbits: any colonizable one where the install marks none.
fn settle_ideal(gd: &GameData, blocks: &mut [InitPlanet], rng: &mut Rng) {
    for block in blocks {
        if block.class.named().is_some_and(|key| IDEAL.contains(&key)) {
            let mut classes: Vec<_> = gd.bodies.planet_classes.drawable(Some(true)).collect();
            if classes.iter().any(|class| class.initial) {
                classes.retain(|class| class.initial);
            }
            if let Some(class) = rng.pick(&classes) {
                block.class = BodyClass::Named(class.key.clone());
            }
        }
        settle_ideal(gd, &mut block.moons, rng);
    }
}

/// The bodies a system's blocks expand to, each filled by the rolled body that took its place.
struct Slots<'b> {
    bodies: Vec<Body<'b>>,
    rolled: Vec<Option<BodySpec>>,
}

impl<'b> Slots<'b> {
    fn of(blocks: &'b [InitPlanet]) -> Self {
        let bodies: Vec<Body<'b>> = expand(blocks).collect();
        Self {
            rolled: vec![None; bodies.len()],
            bodies,
        }
    }

    /// Puts `spec` in the first free place of `block` under the body `parent`.
    fn fill(&mut self, parent: Option<usize>, block: &InitPlanet, spec: BodySpec) -> Option<usize> {
        let place = (0..self.bodies.len()).find(|&i| {
            let body = &self.bodies[i];
            self.rolled[i].is_none() && body.parent == parent && std::ptr::eq(body.block, block)
        })?;
        self.rolled[place] = Some(spec);
        Some(place)
    }

    fn star(&mut self, block: &InitPlanet, spec: BodySpec, planets: Vec<RolledPlanet<'_>>) {
        if let Some(star) = self.fill(None, block, spec) {
            for planet in planets {
                self.planet(Some(star), planet);
            }
        }
    }

    fn planet(&mut self, parent: Option<usize>, planet: RolledPlanet<'_>) {
        if let Some(at) = self.fill(parent, planet.block, planet.spec) {
            for moon in planet.moons {
                self.fill(Some(at), moon.block, moon.spec);
            }
        }
    }
}
