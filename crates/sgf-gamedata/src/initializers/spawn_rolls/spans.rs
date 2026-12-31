//! How many planets and asteroids an initializer gives, told from the same placements its bodies'
//! rolls are.

use sgf_core::views::details::BodyRole;

use super::{Fit, Placement, Rolls};
use crate::GameData;
use crate::generate::summary::Span;
use crate::initializers::rolls::ClassDraw;
use crate::initializers::{Body, BodyClass, Initializer};
use crate::install::script::Range;

/// The fewest and most planets and asteroids of one initializer. Its stars and moons are neither,
/// and the planets of a companion star are planets.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BodySpans {
    pub(crate) planets: Span,
    pub(crate) asteroids: Span,
}

/// Whether a body is an asteroid; `None` when its draw may give one or not.
type Asteroid = Option<bool>;

fn agreed(asteroids: impl Iterator<Item = bool>) -> Asteroid {
    let asteroids: Vec<bool> = asteroids.collect();
    let first = *asteroids.first()?;
    asteroids.iter().all(|&a| a == first).then_some(first)
}

impl GameData {
    pub(crate) fn body_spans(&self, init: &Initializer) -> BodySpans {
        let rolls = Rolls::new(self, init);
        let (bodies, unrolled) = self.unrolled(init);
        let planets = &unrolled.planets;
        let orbits = super::draw_orbits(&bodies, planets);
        let placements = rolls.placements(&bodies, planets);
        let none = Span { min: 0, max: 0 };
        let mut spans = BodySpans {
            planets: none,
            asteroids: none,
        };
        for (i, body) in bodies.iter().enumerate() {
            if planets[i].role != BodyRole::Planet {
                continue;
            }
            let placed = &placements[i];
            let fit = match rolls.settles(body, orbits[i]) {
                true => Some(Fit::Always),
                false => placed.fit,
            };
            if fit == Some(Fit::Never) {
                continue;
            }
            let certain = body.always && fit.is_none_or(|fit| fit == Fit::Always);
            let asteroid = rolls.drawn_asteroid(body, placed, &planets[i].class);
            for (span, counted) in [(&mut spans.planets, false), (&mut spans.asteroids, true)] {
                if asteroid.is_none_or(|asteroid| asteroid == counted) {
                    span.max += 1;
                    span.min += u32::from(certain && asteroid.is_some());
                }
            }
        }
        spans
    }
}

impl Rolls<'_> {
    /// Whether `body` is a world written `random_colonizable` that spawns at every orbit of
    /// `orbit`, past the habitable bands too ([`ClassDraw::begun`]).
    fn settles(&self, body: &Body<'_>, orbit: Range) -> bool {
        body.block.class == BodyClass::Random(Some(true))
            && self.stars.as_ref().is_some_and(|stars| {
                stars.iter().all(|star| {
                    ClassDraw::of(self.gd, star, &body.block.class, false)
                        .is_some_and(|draw| !draw.begun(orbit.min).classes().is_empty())
                })
            })
    }

    fn drawn_asteroid(&self, body: &Body<'_>, placed: &Placement<'_>, class: &str) -> Asteroid {
        if let Some(drawn) = placed.known() {
            return agreed(drawn.classes.iter().map(|(class, _)| class.asteroid));
        }
        let asteroid = |key: &str| {
            self.gd
                .bodies
                .planet_classes
                .get(key)
                .is_some_and(|c| c.asteroid)
        };
        match body
            .block
            .class
            .named()
            .and_then(|key| self.gd.bodies.planet_lists.get(key))
        {
            Some(list) => agreed(list.iter().map(|key| asteroid(key))),
            None => Some(asteroid(class)),
        }
    }
}
