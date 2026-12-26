//! The bodies of one system, rolled where its layout's walk places them.

use sgf_core::ops::{BodyKind, BodySpec, GivenName};

use super::GenerateError;
use super::bodies::body;
use crate::GameData;
use crate::generate::layouts::star_body;
use crate::generate::multi_star::own_class;
use crate::initializers::orbit_walk::{self, Placed, Walk, draw};
use crate::initializers::rolls::{ClassDraw, RingRoll, list_members, ring_roll};
use crate::initializers::{BodyClass, InitPlanet, body_size};
use crate::install::script::Range;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::star_classes::StarClass;
use crate::rng::Rng;

/// Rolls an initializer's bodies along [`orbit_walk::walk`], drawing each range and each
/// count as [`InitPlanet::count`] gives it, so `class = star` spawns once. Each block whose
/// class is a star's gives a star: the first the system's own, each later one a companion.
/// The kth `class = star` block takes the kth star of the star class; one written as a class
/// (`class = pc_f_star`) keeps that class, and as the system's own star is named after the
/// system unless it has a fixed name. A star's planets walk about it as the planets walk about
/// the centre, and a planet's moons walk as the planets do. Approximated where the engine's code decides: the turn of a body whose block gives
/// no angle is drawn at random; a drawn class is any with odds whose
/// `min/max_distance_from_sun` holds the orbit (a moon's, its planet's orbit, with classes
/// marked `can_be_moon = no` left out), weighted by `spawn_odds` times the star's factor
/// for it; and a planet list draws each of its classes alike, wherever the body lands. A
/// random body no class fits is not spawned, as the game's own files say of a failed draw,
/// and nor are its moons ([`ClassDraw`]).
pub(super) struct Roller<'g> {
    pub(super) gd: &'g GameData,
    pub(super) star_class: &'g StarClass,
    /// The planet class of each `class = star` block, in order, when they are chosen rather
    /// than the star class's.
    pub(super) stars: Option<Vec<String>>,
    /// Only the star bodies are placed: no planets, moons or belts.
    pub(super) stars_only: bool,
    /// Each star placed so far with its share of the planets, when the stars are chosen.
    pub(super) shares: Option<Vec<Share<'g>>>,
    /// The star of `shares` whose planets the walk is at: the system's own about the centre.
    pub(super) about: usize,
    pub(super) rng: Rng,
    /// Each planet's ring, drawn apart so the bodies a seed gives stay as they were.
    pub(super) rings: Rng,
    /// The `class = star` blocks placed so far.
    pub(super) star_blocks: usize,
    pub(super) star_named_by_class: bool,
}

/// A chosen star's planets: its own class, or the system's when it has none, whose odds they
/// are drawn at, and how many more of the layout's places for them it keeps, drawn from that
/// class's `num_planets`. The system's own star takes the planets about the centre with its
/// own, a companion its own alone, each the first the walk reaches.
pub(super) struct Share<'g> {
    pub(super) class: &'g StarClass,
    pub(super) left: u32,
}

/// A body just rolled, beside the block it came from, so [`Deposits`] can roll its deposits
/// and effects without assuming where in the walk it fell.
pub(super) struct Rolled<'g> {
    pub(super) spec: BodySpec,
    pub(super) block: &'g InitPlanet,
}

/// A rolled planet, beside its own block and its moons, each still beside its own.
pub(super) struct RolledPlanet<'g> {
    pub(super) spec: BodySpec,
    pub(super) block: &'g InitPlanet,
    pub(super) moons: Vec<Rolled<'g>>,
}

/// A rolled star, beside its own block and its planets, each still beside its own.
pub(super) struct RolledStar<'g> {
    pub(super) spec: BodySpec,
    pub(super) block: &'g InitPlanet,
    pub(super) planets: Vec<RolledPlanet<'g>>,
}

/// A rolled body about the centre: a planet, or a companion star.
pub(super) enum Orbiter<'g> {
    Planet(RolledPlanet<'g>),
    Star(RolledStar<'g>),
}

impl<'g> Roller<'g> {
    pub(super) fn bodies(
        &mut self,
        blocks: &'g [InitPlanet],
    ) -> Result<Planets<'g, RolledStar<'g>>, GenerateError> {
        let mut walk = Walker {
            roller: self,
            bodies: Planets::default(),
        };
        orbit_walk::walk(blocks, &mut walk)?;
        let Planets {
            star,
            star_name,
            planets,
        } = walk.bodies;
        let star = star.ok_or_else(|| GenerateError::NoStarBody(self.star_class.key.clone()))?;
        Ok(Planets {
            star,
            star_name,
            planets,
        })
    }

    /// A star of `block` with its planets; the system's own when `primary`. No star, the
    /// system's own or a companion, draws a ring.
    pub(super) fn star(
        &mut self,
        block: &'g InitPlanet,
        placed: Placed<f64>,
        primary: bool,
    ) -> Result<RolledStar<'g>, GenerateError> {
        let key = match &block.class {
            BodyClass::Named(key) => {
                self.star_named_by_class |= primary;
                key.clone()
            }
            _ => {
                let chosen = self
                    .stars
                    .as_ref()
                    .map(|stars| stars.get(self.star_blocks).cloned());
                let key = match chosen {
                    Some(chosen) => chosen,
                    None => self
                        .star_class
                        .planet_keys()
                        .nth(self.star_blocks)
                        .map(str::to_owned),
                }
                .ok_or_else(|| GenerateError::NoStarBody(self.star_class.key.clone()))?;
                self.star_blocks += 1;
                key
            }
        };
        let class = self
            .gd
            .planet_classes
            .get(&key)
            .ok_or_else(|| GenerateError::UnknownPlanetClass(key.clone()))?;
        let size = self.size(block, class, false)?;
        let spec = BodySpec {
            kind: BodyKind::Star,
            ..body(class, size, placed.orbit, placed.angle, block)
        };
        let about = self.about;
        if let Some(share) = self.share(&key) {
            self.about = share;
        }
        let mut walk = Walker {
            roller: self,
            bodies: Satellites(Vec::new()),
        };
        if !walk.roller.stars_only {
            orbit_walk::walk(&block.moons, &mut walk)?;
        }
        let planets = walk.bodies.0;
        self.about = about;
        Ok(RolledStar {
            spec,
            block,
            planets,
        })
    }

    /// For a chosen star `key` of a system with planets, its [`Share`], drawn from the roll's
    /// stream, and its place among the shares.
    pub(super) fn share(&mut self, key: &str) -> Option<usize> {
        if self.stars_only || self.shares.is_none() {
            return None;
        }
        let class = own_class(self.gd, key).unwrap_or(self.star_class);
        let left = match class.num_planets {
            Some(range) => {
                let drawn = self
                    .rng
                    .int(range.min.round() as i64, range.max.round() as i64);
                u32::try_from(drawn).unwrap_or(0)
            }
            None => u32::MAX,
        };
        let shares = self.shares.as_mut()?;
        shares.push(Share { class, left });
        Some(shares.len() - 1)
    }

    /// The star class a planet where the walk is now is drawn at: its star's [`Share`], which it
    /// takes a place of, else the system's. `None` when that share is used up.
    fn planet_star(&mut self) -> Option<&'g StarClass> {
        let Some(share) = self.shares.as_mut().and_then(|s| s.get_mut(self.about)) else {
            return Some(self.star_class);
        };
        share.left = share.left.checked_sub(1)?;
        Some(share.class)
    }

    /// A planet of `block` where the walk placed it about the centre or a star, its class
    /// drawn at that orbit, with its moons; `None` when no class fits there, or its star keeps
    /// no more planets.
    pub(super) fn planet(
        &mut self,
        block: &'g InitPlanet,
        placed: Placed<f64>,
    ) -> Result<Option<RolledPlanet<'g>>, GenerateError> {
        let Placed { orbit, angle, .. } = placed;
        let Some(star) = self.planet_star() else {
            return Ok(None);
        };
        let Some(class) = self.class(star, &block.class, orbit, false)? else {
            return Ok(None);
        };
        let size = self.size(block, class, false)?;
        let moons = self.moons(star, &block.moons, orbit)?;
        let ring = self.ring(block, class);
        Ok(Some(RolledPlanet {
            spec: BodySpec {
                ring,
                ..body(class, size, orbit, angle, block)
            },
            block,
            moons,
        }))
    }

    pub(super) fn moons(
        &mut self,
        star: &'g StarClass,
        blocks: &'g [InitPlanet],
        planet_orbit: f64,
    ) -> Result<Vec<Rolled<'g>>, GenerateError> {
        let mut walk = Walker {
            roller: self,
            bodies: Moons {
                star,
                planet_orbit,
                moons: Vec::new(),
            },
        };
        orbit_walk::walk(blocks, &mut walk)?;
        Ok(walk.bodies.moons)
    }

    pub(super) fn ring(&mut self, block: &InitPlanet, class: &PlanetClassDef) -> bool {
        draw_ring(&mut self.rings, Some(block), class)
    }

    /// The class of a body written as `class` at `orbit` from a star of `star`: one drawn alike
    /// among a planet list's, a class of the install, or one drawn there; `None` when no class
    /// a random draw can give fits the orbit.
    pub(super) fn class(
        &mut self,
        star: &StarClass,
        class: &BodyClass,
        orbit: f64,
        moon: bool,
    ) -> Result<Option<&'g PlanetClassDef>, GenerateError> {
        let unknown = || GenerateError::UnknownPlanetClass(class.written().to_owned());
        if let Some(key) = class.named() {
            if let Some(listed) = list_members(self.gd, key, moon) {
                return self
                    .rng
                    .pick(&listed)
                    .copied()
                    .map(Some)
                    .ok_or_else(unknown);
            }
            if let Some(fixed) = self.gd.planet_classes.get(key) {
                return Ok(Some(fixed));
            }
        }
        let draw = ClassDraw::of(self.gd, star, class, moon).ok_or_else(unknown)?;
        let mut weighted = draw.at(orbit).0;
        // Both samples' orbital ring systems hold their random_colonizable world at 125, past
        // the habitable classes' 60 to 100, while example.txt says one too near the star fails.
        // A moon no class fits is still not spawned.
        let colonizable = *class == BodyClass::Random(Some(true)) && !moon;
        if colonizable && weighted.iter().all(|(_, w)| *w <= 0.0) {
            weighted = draw
                .0
                .into_iter()
                .filter(|(c, _)| c.distance_from_sun.is_none_or(|band| band.min <= orbit))
                .collect();
        }
        Ok(self.rng.weighted(&weighted).copied())
    }

    pub(super) fn size(
        &mut self,
        block: &InitPlanet,
        class: &PlanetClassDef,
        moon: bool,
    ) -> Result<u32, GenerateError> {
        draw_size(&mut self.rng, Some(block), class, moon)
    }

    /// Drawn from the block's [`InitPlanet::count`].
    pub(super) fn count(&mut self, block: &InitPlanet) -> u32 {
        let count = block.count();
        let drawn = self
            .rng
            .int(count.min.round() as i64, count.max.round() as i64);
        u32::try_from(drawn).unwrap_or(0)
    }
}

/// The classes a random body about a star of `star` is drawn among at `orbit`, or at any
/// orbit when none spawns there: a body added to a save goes where the player puts it.
pub(super) fn drawable_at<'g>(
    gd: &'g GameData,
    star: &StarClass,
    moon: bool,
    orbit: f64,
) -> Vec<(&'g PlanetClassDef, f64)> {
    let Some(draw) = ClassDraw::of(gd, star, &BodyClass::Random(None), moon) else {
        return Vec::new();
    };
    let banded = draw.at(orbit).0;
    let any = draw.0;
    match banded.iter().any(|(_, weight)| *weight > 0.0) {
        true => banded,
        false => any,
    }
}

/// A body's size, drawn from [`body_size`].
pub(super) fn draw_size(
    rng: &mut Rng,
    block: Option<&InitPlanet>,
    class: &PlanetClassDef,
    moon: bool,
) -> Result<u32, GenerateError> {
    let range = body_size(block, Some(class), moon)
        .ok_or_else(|| GenerateError::NoSize(class.key.clone()))?;
    let size = rng.int(range.min.round() as i64, range.max.round() as i64);
    Ok(u32::try_from(size).unwrap_or(0))
}

/// Whether a planet has a ring: the layout's `has_ring` when it says, else a roll against the
/// class's `chance_of_ring`, drawn from `rings` either way. A `has_ring` written in a shape the
/// reader does not take (`No`) is left to the roll, where a scenario's details call the ring
/// unknown.
pub(super) fn draw_ring(
    rings: &mut Rng,
    block: Option<&InitPlanet>,
    class: &PlanetClassDef,
) -> bool {
    let roll = rings.unit();
    match ring_roll(block.and_then(|b| b.has_ring), class) {
        RingRoll::Fixed(ring) => ring,
        RingRoll::Chance(chance) => roll < chance,
    }
}

/// The roller walking a list of blocks, drawing each count, distance and angle from its
/// stream, with what it does with each placed body left to `P`.
struct Walker<'r, 'g, P> {
    pub(super) roller: &'r mut Roller<'g>,
    pub(super) bodies: P,
}

/// What a [`Walker`] does with each body it places.
trait Bodies<'g> {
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
struct Satellites<'g>(pub(super) Vec<RolledPlanet<'g>>);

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
    planet_orbit: f64,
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
