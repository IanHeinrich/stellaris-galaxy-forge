//! Whether a layout leaves anything to the roll that a player sees of its system.

use crate::GameData;
use crate::generate::layouts::{layout_stars, star_body};
use crate::initializers::rolls::{RingRoll, can_be, list_members, ring_roll};
use crate::initializers::{BodyClass, InitPlanet, Initializer, body_size};
use crate::install::script::Range;
use crate::registries::planet_classes::PlanetClassDef;

/// Whether two seeds can give `init` another name or star, or a body another class, size, place
/// or ring, or a belt another place. The deposits every body rolls don't count.
pub(super) fn varies(gd: &GameData, init: &Initializer) -> bool {
    init.display_name.is_none() || looks_vary(gd, init)
}

/// Whether two seeds can give `init` another look: all [`varies`] counts but the name.
pub(crate) fn looks_vary(gd: &GameData, init: &Initializer) -> bool {
    layout_stars(gd, init).len() > 1
        || init
            .asteroid_belts
            .iter()
            .any(|belt| belt.radius.is_some_and(ranged))
        || walked(gd, init, &init.planets, false)
}

fn ranged(range: Range) -> bool {
    range.min != range.max
}

/// Whether a walk over `blocks`, about a planet when they are its `moons`, has anything to draw. A
/// turn left to the roll moves the first body off the centre and all after it.
fn walked(gd: &GameData, init: &Initializer, blocks: &[InitPlanet], moons: bool) -> bool {
    let mut turned = false;
    let mut centred = true;
    blocks.iter().any(|block| {
        centred &= block.change_orbit == Range::fixed(0.0);
        if ranged(block.change_orbit)
            || ranged(block.count())
            || block.orbit_distance.is_none_or(ranged)
        {
            return true;
        }
        centred &= block.orbit_distance == Some(Range::fixed(0.0));
        if block.spacer() || block.count().max < 1.0 {
            return false;
        }
        turned |= block.orbit_angle.is_none_or(ranged);
        let star = !moons && star_body(&gd.bodies, &block.class);
        (turned && !centred)
            || drawn(gd, init, block, moons, star)
            || walked(gd, init, &block.moons, !star)
    })
}

/// Whether the class, the size or the ring of a body of `block` is drawn.
fn drawn(gd: &GameData, init: &Initializer, block: &InitPlanet, moon: bool, star: bool) -> bool {
    let classes: Vec<&PlanetClassDef> = match &block.class {
        BodyClass::Random(colonizable) => gd
            .bodies
            .planet_classes
            .drawable(*colonizable)
            .filter(|class| can_be(class, moon))
            .collect(),
        BodyClass::Star => layout_stars(gd, init)
            .iter()
            .flat_map(|star| star.planet_keys())
            .filter_map(|key| gd.bodies.planet_classes.get(key))
            .collect(),
        BodyClass::Named(key) => list_members(gd, key, moon)
            .unwrap_or_else(|| gd.bodies.planet_classes.get(key).into_iter().collect()),
    };
    let ring = |class: &PlanetClassDef| match ring_roll(block.has_ring, class) {
        RingRoll::Fixed(_) => false,
        RingRoll::Chance(chance) => chance > 0.0 && chance < 1.0,
    };
    (!star && classes.len() != 1)
        || classes.iter().any(|class| {
            body_size(Some(block), Some(class), moon).is_some_and(ranged)
                || (!star && !moon && ring(class))
        })
}
