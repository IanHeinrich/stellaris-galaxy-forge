//! Keeps the stars of a built system from standing one over the other, as a layout that leaves a
//! star's angle to chance can put them.

use sgf_core::ops::{BodyKind, BodySpec, SystemAdd};

use super::GenerateError;
use crate::GameData;
use crate::rng::Rng;

/// Separates the seeds tried after a seed's own from every other draw of it.
const APART_STREAM: u64 = 0x6170_6172;
/// How many seeds are tried, the first included.
const TRIES: usize = 32;

/// What `roll` gives from `seed` where its stars stand clear of each other, else from the first of
/// the seeds drawn from it that parts them; `seed`'s own when none does.
pub(super) fn apart(
    gd: &GameData,
    seed: u64,
    roll: impl Fn(u64) -> Result<SystemAdd, GenerateError>,
) -> Result<SystemAdd, GenerateError> {
    let first = roll(seed)?;
    if stand_apart(gd, &first) {
        return Ok(first);
    }
    let mut seeds = Rng::new(seed ^ APART_STREAM);
    for _ in 1..TRIES {
        let next = roll(seeds.next_u64())?;
        if stand_apart(gd, &next) {
            return Ok(next);
        }
    }
    Ok(first)
}

/// Whether no two stars of `add` overlap as the system view draws them. A star of a class it has
/// no size for counts as a point.
fn stand_apart(gd: &GameData, add: &SystemAdd) -> bool {
    let mut discs = Vec::new();
    let about_centre = std::iter::once(&add.spec.star).chain(&add.spec.planets);
    for body in about_centre {
        star_discs(gd, body, (0.0, 0.0), &mut discs);
    }
    discs.iter().enumerate().all(|(i, a)| {
        discs[..i]
            .iter()
            .all(|b| (a.x - b.x).hypot(a.y - b.y) >= a.radius + b.radius)
    })
}

struct Disc {
    x: f64,
    y: f64,
    radius: f64,
}

/// Adds `body`, where it is a star, and every star that orbits it to `discs`; `body` orbits what
/// stands at (`x`, `y`).
fn star_discs(gd: &GameData, body: &BodySpec, (x, y): (f64, f64), discs: &mut Vec<Disc>) {
    let angle = body.angle.to_radians();
    let (x, y) = (x + body.orbit * angle.cos(), y + body.orbit * angle.sin());
    let class = gd.planet_classes.get(&body.class);
    if body.kind == BodyKind::Star || class.is_some_and(|class| class.star) {
        let scale = class.and_then(|class| gd.disc_scale(class));
        let radius = scale.unwrap_or(0.0) * f64::from(body.size);
        discs.push(Disc { x, y, radius });
    }
    for moon in &body.moons {
        star_discs(gd, moon, (x, y), discs);
    }
}
