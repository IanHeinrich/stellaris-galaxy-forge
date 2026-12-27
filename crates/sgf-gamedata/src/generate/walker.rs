//! What a system's walks do with each body they place: its star, its planets, a star's planets
//! and a planet's moons.

use sgf_core::ops::{BodyKind, GivenName};

use super::GenerateError;
use super::bodies::body;
use super::roller::{Orbiter, Rolled, RolledPlanet, RolledStar, Roller};
use crate::generate::layouts::star_body;
use crate::initializers::InitPlanet;
use crate::initializers::orbit_walk::{Placed, Walk, draw};
use crate::install::script::Range;
use crate::registries::star_classes::StarClass;

/// The roller walking a list of blocks, drawing each count, distance and angle from its
/// stream, with what it does with each placed body left to `P`.
pub(super) struct Walker<'r, 'g, P> {
    pub(super) roller: &'r mut Roller<'g>,
    pub(super) bodies: P,
}

/// What a [`Walker`] does with each body it places.
pub(super) trait Bodies<'g> {
    fn body(
        &mut self,
        roller: &mut Roller<'g>,
        block: &'g InitPlanet,
        placed: Placed<f64>,
    ) -> Result<(), GenerateError>;
}

impl<'g, P: Bodies<'g>> Walk<'g> for Walker<'_, 'g, P> {
    type Number = f64;
    type Error = GenerateError;

    fn count(&mut self, block: &'g InitPlanet) -> u32 {
        self.roller.count(block)
    }

    fn distance(&mut self, distance: Range) -> f64 {
        draw::distance(&mut self.roller.rng, distance)
    }

    fn angle(&mut self, angle: Range) -> f64 {
        draw::angle(&mut self.roller.rng, angle)
    }

    fn no_angle(&mut self) -> f64 {
        draw::any_angle(&mut self.roller.rng)
    }

    /// The orbit to the two decimals the game writes, without the noise of summing its steps.
    fn body(&mut self, block: &'g InitPlanet, placed: Placed<f64>) -> Result<(), GenerateError> {
        let orbit = (placed.orbit * 100.0).round() / 100.0;
        self.bodies
            .body(self.roller, block, Placed { orbit, ..placed })
    }
}

/// The system's own bodies: its star `S`, the fixed name its block gives it, and what orbits
/// the centre. The first block whose class is a star's gives the star.
pub(super) struct Planets<'g, S> {
    pub(super) star: S,
    pub(super) star_name: Option<GivenName>,
    pub(super) planets: Vec<Orbiter<'g>>,
}

impl Default for Planets<'_, Option<RolledStar<'_>>> {
    fn default() -> Self {
        Self {
            star: None,
            star_name: None,
            planets: Vec::new(),
        }
    }
}

impl<'g> Bodies<'g> for Planets<'g, Option<RolledStar<'g>>> {
    fn body(
        &mut self,
        roller: &mut Roller<'g>,
        block: &'g InitPlanet,
        placed: Placed<f64>,
    ) -> Result<(), GenerateError> {
        if star_body(roller.gd, &block.class) {
            let primary = self.star.is_none();
            let mut star = roller.star(block, placed, primary)?;
            if primary {
                self.star_name = star.spec.name.take();
                self.star = Some(star);
            } else {
                self.planets.push(Orbiter::Star(star));
            }
            return Ok(());
        }
        if roller.stars_only {
            return Ok(());
        }
        if let Some(planet) = roller.planet(block, placed)? {
            self.planets.push(Orbiter::Planet(planet));
        }
        Ok(())
    }
}

/// A star's planets, each class drawn at its orbit about the star.
pub(super) struct Satellites<'g>(pub(super) Vec<RolledPlanet<'g>>);

impl<'g> Bodies<'g> for Satellites<'g> {
    fn body(
        &mut self,
        roller: &mut Roller<'g>,
        block: &'g InitPlanet,
        placed: Placed<f64>,
    ) -> Result<(), GenerateError> {
        if let Some(planet) = roller.planet(block, placed)? {
            self.0.push(planet);
        }
        Ok(())
    }
}

/// A planet's moons, each class drawn for the planet's orbit about a star of `star`.
pub(super) struct Moons<'g> {
    pub(super) star: &'g StarClass,
    pub(super) planet_orbit: f64,
    pub(super) moons: Vec<Rolled<'g>>,
}

impl<'g> Bodies<'g> for Moons<'g> {
    fn body(
        &mut self,
        roller: &mut Roller<'g>,
        block: &'g InitPlanet,
        placed: Placed<f64>,
    ) -> Result<(), GenerateError> {
        let Some(class) = roller.class(self.star, &block.class, self.planet_orbit, true)? else {
            return Ok(());
        };
        let size = roller.size(block, class, true)?;
        let mut spec = body(class, size, placed.orbit, placed.angle, block);
        if spec.kind == BodyKind::Asteroid {
            spec.kind = BodyKind::Planet;
        }
        self.moons.push(Rolled { spec, block });
        Ok(())
    }
}
