//! Keeps the stars of a new system from standing one over the other or touching, as a layout that
//! leaves a star's angle to chance can put them. Every random or built system goes through it; one
//! asked for by its layout's name stands as the layout puts it.

use sgf_core::ops::{BodyKind, BodySpec, SystemAdd};

use super::GenerateError;
use crate::GameData;
use crate::game_data::Bodies;
use crate::rng::Rng;

/// Separates the seeds tried after a seed's own from every other draw of it.
const APART_STREAM: u64 = 0x6170_6172;
/// How many rolls are looked at, the first included.
const TRIES: usize = 32;

/// `first`, rolled from `seed`, where its stars stand clear of each other, else what `roll` gives
/// for the first of the seeds drawn from `seed` that parts them. When none does, it is the roll with
/// the widest gaps, each star that is too near moved straight out from the centre until it stands
/// clear. A system of one star is always `first`.
pub(super) fn apart(
    gd: &GameData,
    seed: u64,
    first: SystemAdd,
    roll: impl Fn(u64) -> Result<SystemAdd, GenerateError>,
) -> Result<SystemAdd, GenerateError> {
    let mut widest = first;
    let mut room = least_room(gd, &widest);
    let mut seeds = Rng::new(seed ^ APART_STREAM);
    for _ in 1..TRIES {
        if room >= 0.0 {
            return Ok(widest);
        }
        let next = roll(seeds.next_u64())?;
        let next_room = least_room(gd, &next);
        if next_room > room {
            (widest, room) = (next, next_room);
        }
    }
    if room < 0.0 {
        move_out(gd, &mut widest);
    }
    Ok(widest)
}

/// A star as the system view draws it; one of a class it has no size for is a point.
struct Disc {
    x: f64,
    y: f64,
    radius: f64,
}

/// How far apart the centres of `a` and `b` stand at the least: a gap as wide as the larger's
/// radius between them, so they look apart at any zoom.
fn clear(a: &Disc, b: &Disc) -> f64 {
    a.radius + b.radius + a.radius.max(b.radius)
}

/// How much further apart than [`clear`] asks the nearest two stars of `add` stand; under zero
/// where they are too near.
fn least_room(gd: &GameData, add: &SystemAdd) -> f64 {
    let mut discs = Vec::new();
    let about_centre = std::iter::once(&add.spec.star).chain(&add.spec.planets);
    for body in about_centre {
        star_discs(gd, body, (0.0, 0.0), &mut discs);
    }
    let mut room = f64::INFINITY;
    for (i, a) in discs.iter().enumerate() {
        for b in &discs[..i] {
            room = room.min((a.x - b.x).hypot(a.y - b.y) - clear(a, b));
        }
    }
    room
}

/// Adds `body`, where it is a star, and every star that orbits it to `discs`; `body` orbits what
/// stands at (`x`, `y`).
fn star_discs(gd: &GameData, body: &BodySpec, (x, y): (f64, f64), discs: &mut Vec<Disc>) {
    let disc = disc(gd, body, (x, y));
    let at = (disc.x, disc.y);
    if is_star(&gd.bodies, body) {
        discs.push(disc);
    }
    for moon in &body.moons {
        star_discs(gd, moon, at, discs);
    }
}

fn is_star(bodies: &Bodies, body: &BodySpec) -> bool {
    let class = bodies.planet_classes.get(&body.class);
    body.kind == BodyKind::Star || class.is_some_and(|class| class.star)
}

/// The disc of `body`, which orbits what stands at (`x`, `y`).
fn disc(gd: &GameData, body: &BodySpec, (x, y): (f64, f64)) -> Disc {
    let angle = body.angle.to_radians();
    let class = gd.bodies.planet_classes.get(&body.class);
    let scale = class.and_then(|class| gd.disc_scale(class));
    Disc {
        x: x + body.orbit * angle.cos(),
        y: y + body.orbit * angle.sin(),
        radius: scale.unwrap_or(0.0) * f64::from(body.size),
    }
}

/// Moves each star about the centre of `add` out along its own angle, with what orbits it, past
/// every star before it that it stands too near.
fn move_out(gd: &GameData, add: &mut SystemAdd) {
    let mut placed = vec![disc(gd, &add.spec.star, (0.0, 0.0))];
    for i in 0..add.spec.planets.len() {
        if !is_star(&gd.bodies, &add.spec.planets[i]) {
            continue;
        }
        let body = &mut add.spec.planets[i];
        let (sin, cos) = body.angle.to_radians().sin_cos();
        let mut star = disc(gd, body, (0.0, 0.0));
        // Each step goes just past one star's room, to the two decimals the game writes.
        while let Some(out) = placed.iter().find_map(|other| {
            let along = other.x * cos + other.y * sin;
            let aside = other.x * sin - other.y * cos;
            let half = (clear(&star, other).powi(2) - aside.powi(2))
                .max(0.0)
                .sqrt();
            let within = (body.orbit - along).abs() < half;
            within.then(|| (((along + half) * 100.0).floor() + 1.0) / 100.0)
        }) {
            body.orbit = out;
            star = disc(gd, body, (0.0, 0.0));
        }
        placed.push(star);
    }
}
