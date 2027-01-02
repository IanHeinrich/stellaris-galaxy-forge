//! A scenario system as one roll of its initializer gives it.

use sgf_core::format::save::details::DetailsResolver;
use sgf_core::ops::BodySpec;
use sgf_core::projections::geometry::point;
use sgf_core::views::details::{AmbientPlace, Bounds, PlanetSummary, SystemDetails};

use super::{Initializer, planet_id, star_class_of, system_resources};
use crate::GameData;
use crate::generate::example::{RolledLayout, roll_layout, with_homes};
use crate::scripts::ScenarioOwners;
use crate::views::{RolledBody, RolledStructure, SystemRoll};

/// One roll of a system the game rolls when it starts the galaxy.
pub(crate) struct ExampleSystem {
    pub(crate) star_class: String,
    pub(crate) details: SystemDetails,
    pub(crate) roll: SystemRoll,
}

impl GameData {
    /// System `id` of the initializer `key` as the roll `seed` gives it: the bodies that roll
    /// spawns, each of the class, size and ring it draws, an empire's home on a class one can
    /// start on. What the roll cannot build is shown as
    /// [`Self::scenario_system_details`] and [`Self::system_roll`] show it. `None` when the
    /// install does not define the initializer.
    pub(crate) fn example_system(
        &self,
        id: u32,
        key: &str,
        owners: Option<&ScenarioOwners>,
        seed: u64,
    ) -> Option<ExampleSystem> {
        let init = &with_homes(self, self.initializers.get(key)?, seed);
        let details = self.details_of(id, init, owners, &[]);
        if let Ok(rolled) = roll_layout(self, init, seed)
            && rolled.bodies.len() == details.planets.len()
        {
            return Some(self.rolled_example(init, details, rolled, owners));
        }
        let star_class = star_class_of(Some(init)).to_owned();
        let roll = self.system_roll(id, key, &star_class, seed as u32, f64::INFINITY);
        Some(ExampleSystem {
            star_class,
            details,
            roll: SystemRoll { roll: 0, ..roll },
        })
    }

    fn rolled_example(
        &self,
        init: &Initializer,
        mut details: SystemDetails,
        rolled: RolledLayout,
        owners: Option<&ScenarioOwners>,
    ) -> ExampleSystem {
        let RolledLayout {
            star_class,
            belts,
            bodies,
        } = rolled;
        let mut roll = SystemRoll::none(details.id, 0);
        let mut points: Vec<(f64, f64)> = Vec::with_capacity(bodies.len());
        for (planet, spec) in details.planets.iter_mut().zip(&bodies) {
            let centre = planet
                .parent
                .and_then(|parent| (0..points.len()).find(|&i| planet_id(i) == parent))
                .map_or((0.0, 0.0), |i| points[i]);
            let Some(spec) = spec else {
                points.push(centre);
                continue;
            };
            points.push(point(centre, spec.orbit, spec.angle));
            self.settle(planet, spec, &star_class);
            roll.bodies.push(RolledBody {
                id: planet.id,
                orbit: spec.orbit,
                angle: spec.angle,
                base: spec.orbit,
                from: 0.0,
            });
        }
        let inner_radius = details.spawn.as_ref().and_then(|spawn| spawn.inner_radius);
        let structures = self.structures(
            details.id,
            init,
            &details.planets,
            &points,
            inner_radius,
            owners,
            &[],
        );
        let spawned = |i: usize| bodies[i].is_some();
        let absent = |body: u32| (0..bodies.len()).any(|i| planet_id(i) == body && !spawned(i));
        details.megastructures = structures.megastructures;
        details.megastructures.retain(|row| {
            let at_absent = |&(id, body): &(u32, usize)| id == row.id && !spawned(body);
            !row.planet.is_some_and(absent) && !structures.anchored.iter().any(at_absent)
        });
        roll.structures = structures
            .anchored
            .iter()
            .filter(|&&(_, body)| spawned(body))
            .map(|&(id, body)| RolledStructure {
                id,
                at: points[body],
            })
            .collect();
        details.starbase = structures.starbase;
        details.sites.retain(|site| !absent(site.planet));
        details.planets.retain(|planet| !absent(planet.id));
        details.resources = system_resources(details.planets.iter());
        details.belts = belts;
        if let Some(spawn) = &mut details.spawn {
            spawn.ambient_objects.retain(
                |object| !matches!(object.place, AmbientPlace::Body { body } if absent(body)),
            );
        }
        ExampleSystem {
            star_class,
            details,
            roll,
        }
    }

    /// Makes `planet` the body `spec` rolled, in a system of star class `star_class`, or the one
    /// the effects of its block turn that into.
    fn settle(&self, planet: &mut PlanetSummary, spec: &BodySpec, star_class: &str) {
        let (class, size) = match planet.spawn.take() {
            Some(spawn) => (spawn.changed_class, spawn.changed_size),
            None => (None, None),
        };
        let class = class
            .filter(|key| self.bodies.planet_classes.get(key).is_some())
            .unwrap_or_else(|| spec.class.clone());
        let size = size.unwrap_or(spec.size);
        planet.size = Some(size);
        planet.ring = Some(spec.ring);
        planet.habitable = self.planet_habitable(&class);
        planet.star_class = self.drawn_star_class(&class, star_class);
        planet.own_line |= self.own_orbit_line(&class);
        planet.drawn = false;
        planet.class = class;
        if let Some(layout) = &mut planet.layout {
            layout.size = Some(Bounds::fixed(f64::from(size)));
            layout.orbit = Some(Bounds::fixed(spec.orbit));
        }
    }
}
