//! What a scenario system shows in place of the save's details projection: everything its
//! initializer statically defines, in the [`SystemDetails`] shape a save answers with.
//!
//! A scripted effect the system's own effects call is read one level deep, and only when it
//! takes no parameters, for the megastructures and starbase it creates
//! (`create_fe_citadel = yes`). Anything else an effect hides (`spawn_dreadnought = yes`) is
//! not resolved, so a system shows what its initializer file writes out and little more.

mod example;
mod save;

use std::convert::Infallible;

use sgf_core::emit;
use sgf_core::format::save::details::DetailsResolver;
use sgf_core::format::scenario::placed::{self, PLANET_BASE, SITE_BASE};
use sgf_core::message::Message;
use sgf_core::ops::{BodyKind, BodySpec};
use sgf_core::placements::{Amount, Statement, point_at};
use sgf_core::projections::geometry::point;
use sgf_core::projections::name::NameTemplate;
use sgf_core::views::details::{
    AmbientObject, AmbientPlace, AnomalyPrevention, ArchaeologySite, BodyLayout, BodyRole,
    BodySpawn, Bounds, ClassPool, ClassRolls, CountRange, DepositCount, DepositReplacement,
    DepositStep, EffectModifier, FleetPresence, ListMember, NeighborSystem, OrbitFit,
    PlanetSummary, RawStatement, ResourceAmount, RowOrigin, SpawnClass, SpawnStar, StatedAnomalies,
    StatedFeatures, SystemDetails, SystemSpawn, UnknownClass,
};
use sgf_core::views::{ErrorKind, SgfError};

use crate::GameData;
use crate::generate::layouts::{StarSource, star_body, star_source};
use crate::generate::{belt, generate};
use crate::initializers::orbit_walk::{self, Placed, Walk, draw};
use crate::initializers::rolls::RANDOM_ASTEROID;
use crate::initializers::spawn_rolls::Rolls;
use crate::initializers::stated::StatedDeposit;
use crate::initializers::structure_spawns::EffectCall;
use crate::initializers::{self, Body, BodyClass, InitPlanet, Initializer, body_size};
use crate::install::script::Range;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::star_classes::StarClass;
use crate::rng::Rng;
use crate::scripts::ScenarioOwners;
use crate::views::{PlaceholderBody, RolledBody, RolledStructure, SystemRoll};

/// The planets and moons one initializer spawns, with the dig sites they carry and the
/// ambient objects their effects create.
#[derive(Debug, Default)]
pub(super) struct Bodies {
    pub(super) planets: Vec<PlanetSummary>,
    sites: Vec<ArchaeologySite>,
    ambient_objects: Vec<AmbientObject>,
}

/// Why what a body rolls as one class could not be worked out.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ClassRollsError {
    NoInitializer(String),
    NoBody(u32),
    Unknown(u32),
    NotRolled { body: u32, class: String },
}

impl ClassRollsError {
    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoInitializer(key) => {
                Message::new("errors.class_rolls.no_initializer").arg("initializer", key)
            }
            Self::NoBody(body) => {
                Message::new("errors.class_rolls.no_body").arg("body", body.to_string())
            }
            Self::Unknown(body) => {
                Message::new("errors.class_rolls.unknown").arg("body", body.to_string())
            }
            Self::NotRolled { body, class } => Message::new("errors.class_rolls.not_rolled")
                .arg("body", body.to_string())
                .arg("class", class),
        }
    }
}

impl std::fmt::Display for ClassRollsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl From<ClassRollsError> for SgfError {
    fn from(e: ClassRollsError) -> Self {
        match e {
            ClassRollsError::NoInitializer(ref key) => Self::not_found(
                Message::new("errors.what_found.initializer").arg("initializer", key),
            ),
            ClassRollsError::NoBody(body) => Self::not_found(
                Message::new("errors.what_found.body").arg("body", body.to_string()),
            ),
            e => Self::new(ErrorKind::Op, e.message()),
        }
    }
}

/// The classes an empire at the root of the initializer tree decides.
pub(crate) const IDEAL: [&str; 3] = [
    "ideal_planet_class",
    "ideal_design_class",
    "random_non_ideal",
];

/// How many planets, moons and asteroids an initializer spawns at fewest and most.
#[derive(Debug, Clone, Copy)]
struct Counts {
    planets: CountRange,
    moons: CountRange,
    asteroids: CountRange,
}

impl GameData {
    /// System `id`'s details as the initializer `key` defines them, every list empty when it
    /// places nothing; `None` when the install does not define it, as for `random` or none.
    ///
    /// `owners` names the bodies the scripts colonise and the territory each joins, which
    /// only a pass over every system can tell.
    pub fn initializer_details(
        &self,
        id: u32,
        key: &str,
        owners: Option<&ScenarioOwners>,
    ) -> Option<SystemDetails> {
        self.scenario_system_details(id, key, owners, &[])
    }

    /// [`Self::initializer_details`], with the ruins, ambient objects and modifiers the
    /// scenario's own `effect` block places, `effect` as
    /// [`Session::scenario_system_placements`] reads it, listed after the initializer's. Each
    /// carries whether the editor edits it, and a ruin or an ambient object its id.
    ///
    /// [`Session::scenario_system_placements`]: sgf_core::session::Session::scenario_system_placements
    pub fn scenario_system_details(
        &self,
        id: u32,
        key: &str,
        owners: Option<&ScenarioOwners>,
        effect: &[placed::Placed],
    ) -> Option<SystemDetails> {
        let init = self.initializers.get(key)?;
        Some(self.details_of(id, init, owners, effect))
    }

    fn details_of(
        &self,
        id: u32,
        init: &Initializer,
        owners: Option<&ScenarioOwners>,
        effect: &[placed::Placed],
    ) -> SystemDetails {
        let Bodies {
            mut planets,
            sites,
            ambient_objects,
        } = self.bodies(init);
        for colony in owners.iter().flat_map(|o| &o.colonies) {
            if colony.system != id {
                continue;
            }
            if let Some(planet) = usize::try_from(colony.planet_index)
                .ok()
                .and_then(|i| planets.get_mut(i))
            {
                planet.colonised = true;
                planet.owner = Some(colony.territory);
            }
        }
        let inner_radius = Rolls::new(self, init).inner_radius(init);
        let (_, points) = example(&init.planets, roll_seed(id, 0));
        let structures = self.structures(id, init, &planets, &points, inner_radius, owners, effect);
        let mut spawn = SystemSpawn {
            inner_radius,
            belt_radii: Some(
                init.asteroid_belts
                    .iter()
                    .filter(|b| belt(b).is_some())
                    .filter_map(|b| b.radius.map(bounds))
                    .collect(),
            ),
            ..self.system_spawn(init, ambient_objects)
        };
        for call in &structures.modelled_calls {
            modelled(&mut spawn.script, call);
        }
        spawn
            .ambient_objects
            .extend(effect.iter().filter_map(effect_ambient_object));
        spawn.modifiers = effect.iter().filter_map(effect_modifier).collect();
        let resources = system_resources(planets.iter().filter(|p| certain(p)));
        SystemDetails {
            id,
            resources,
            planets,
            starbase: structures.starbase,
            other_starbases: Vec::new(),
            fleets: FleetPresence::default(),
            fleets_present: Vec::new(),
            megastructures: structures.megastructures,
            sites,
            with_game_data: true,
            belts: init.asteroid_belts.iter().filter_map(belt).collect(),
            inner_radius: None,
            wormholes: Vec::new(),
            orbit_lines: Vec::new(),
            spawn: Some(spawn),
        }
    }

    /// What `init` states of its system beyond a save's fields, `ambient_objects` those its
    /// bodies' effects create.
    fn system_spawn(&self, init: &Initializer, ambient_objects: Vec<AmbientObject>) -> SystemSpawn {
        let stated = &init.stated;
        let counts = (!init.inline_script).then(|| self.counts(&init.planets, None, (1, 1)));
        let mut flags = init.flags.clone();
        flags.extend(stated.flags.iter().cloned());
        let own_objects = stated.ambient_objects.iter().map(|kind| AmbientObject {
            kind: kind.clone(),
            place: AmbientPlace::Random,
            origin: RowOrigin::Initializer,
        });
        SystemSpawn {
            star: self.spawn_star(init),
            planets: counts.map(|c| c.planets),
            moons: counts.map(|c| c.moons),
            asteroids: counts.map(|c| c.asteroids),
            from_script: stated.from_script.clone(),
            flags,
            namelist: stated.namelist.clone(),
            prevent_anomalies: stated.prevent_anomalies,
            primitive_system: stated.primitive_system,
            inner_radius_offset: stated.inner_radius_offset,
            outer_radius_offset: stated.outer_radius_offset,
            sites: init.sites.clone(),
            ambient_objects: own_objects.chain(ambient_objects).collect(),
            modifiers: Vec::new(),
            usage: init.usage.clone(),
            usage_odds: stated.usage_odds.clone(),
            spawn_chance: stated.spawn_chance,
            scaled_spawn_chance: stated.scaled_spawn_chance,
            max_instances: init.max_instances,
            neighbors: stated
                .neighbors
                .iter()
                .map(|n| NeighborSystem {
                    initializer: n.initializer.clone(),
                    distance: n.distance.map(bounds),
                    hyperlane_jumps: n.hyperlane_jumps.map(bounds),
                })
                .collect(),
            other_keys: stated.other_keys.clone(),
            script: stated.script.clone(),
            inline_scripts: stated.inline_scripts.clone(),
            variables: stated.variables.clone(),
            inner_radius: None,
            belt_radii: None,
        }
    }

    /// How the game decides `init`'s star class.
    fn spawn_star(&self, init: &Initializer) -> SpawnStar {
        match star_source(self, init) {
            StarSource::Fixed(class) => SpawnStar::Fixed {
                class: class.key.clone(),
            },
            StarSource::List(list) => SpawnStar::Rolled {
                list: list.key.clone(),
                members: list
                    .stars
                    .iter()
                    .map(|key| ListMember {
                        key: key.clone(),
                        weight: self.bodies.star_classes.get(key).map(|c| c.spawn_odds),
                    })
                    .collect(),
            },
            StarSource::Unknown => SpawnStar::Unknown {
                written: init.class.clone(),
            },
        }
    }

    /// The planets, moons and asteroids `blocks` spawn at fewest and most, each block of them
    /// spawned `times` as often, around a body of class `parent` when they are its moons.
    fn counts(
        &self,
        blocks: &[InitPlanet],
        parent: Option<&BodyClass>,
        times: (u32, u32),
    ) -> Counts {
        let none = CountRange { min: 0, max: 0 };
        let mut out = Counts {
            planets: none,
            moons: none,
            asteroids: none,
        };
        for block in blocks.iter().filter(|b| !b.spacer()) {
            let copies = block.copies();
            let spawned = (
                times.0.saturating_mul(copies.min),
                times.1.saturating_mul(copies.max),
            );
            let tally = if self.star_block(&block.class) {
                None
            } else if self.asteroid_block(&block.class) {
                Some(&mut out.asteroids)
            } else if parent.is_some_and(|p| !self.star_block(p)) {
                Some(&mut out.moons)
            } else {
                Some(&mut out.planets)
            };
            if let Some(tally) = tally {
                add_count(tally, spawned);
            }
            let inner = self.counts(&block.moons, Some(&block.class), spawned);
            add_count(&mut out.planets, (inner.planets.min, inner.planets.max));
            add_count(&mut out.moons, (inner.moons.min, inner.moons.max));
            add_count(
                &mut out.asteroids,
                (inner.asteroids.min, inner.asteroids.max),
            );
        }
        out
    }

    /// A block written as a star: the bare `star`, a star's planet class or a star class.
    fn star_block(&self, class: &BodyClass) -> bool {
        star_body(&self.bodies, class)
            || class
                .named()
                .is_some_and(|key| self.bodies.star_classes.get(key).is_some())
    }

    /// A block of an asteroid class, or drawn as one.
    fn asteroid_block(&self, class: &BodyClass) -> bool {
        class.named().is_some_and(|key| {
            key == RANDOM_ASTEROID
                || self
                    .bodies
                    .planet_classes
                    .get(key)
                    .is_some_and(|c| c.asteroid)
        })
    }

    /// What `body`'s block states of it beyond a save's fields, in a system of `init` whose
    /// star `class` resolves to.
    fn body_spawn(&self, body: Body<'_>, init: &Initializer, class: &str) -> BodySpawn {
        let block = body.block;
        let stated = &block.stated;
        let prevented = match (stated.prevent_anomaly, init.stated.prevent_anomalies) {
            (true, _) => Some(AnomalyPrevention::Body),
            (false, true) => Some(AnomalyPrevention::System),
            (false, false) => None,
        };
        BodySpawn {
            always: body.always,
            copy: body.copy,
            count: block.copies(),
            class: self.spawn_class(block, init, class),
            changed_class: stated.changed_class.clone(),
            changed_size: stated.changed_size,
            deposits: stated
                .deposits
                .iter()
                .map(|d| self.deposit_step(d))
                .collect(),
            no_blockers: stated.no_blockers,
            features: StatedFeatures {
                modifier: stated.modifier.clone(),
                none: stated.no_modifiers,
                cleared: stated.clears_modifiers,
                added: stated.added_modifiers.clone(),
            },
            anomalies: StatedAnomalies {
                categories: stated.anomalies.clone(),
                prevented,
            },
            entity: stated.set_entity.clone().or_else(|| stated.entity.clone()),
            name: stated.set_name.clone(),
            flags: stated.flags.clone(),
            starting_planet: stated.starting_planet,
            home_planet: stated.home_planet,
            other_keys: stated.other_keys.clone(),
            script: stated.script.clone(),
            from_script: stated.from_script.clone(),
            variables: stated.variables.clone(),
            orbit_fit: None,
            ring: None,
            rolled_deposits: None,
            rolled_features: None,
            naming: None,
            at: stated.at.clone(),
        }
    }

    /// How the game decides the class of a body of `block` in a system of `init`, `resolved`
    /// the class a star body takes from the system's star class.
    fn spawn_class(&self, block: &InitPlanet, init: &Initializer, resolved: &str) -> SpawnClass {
        let written = block.class.written();
        let unknown = |reason| SpawnClass::Unknown {
            written: written.to_owned(),
            reason,
        };
        if block.stated.class_by_script {
            return unknown(UnknownClass::Script);
        }
        let fixed = |class: &str| SpawnClass::Fixed {
            class: class.to_owned(),
        };
        let random = || SpawnClass::Rolled {
            pool: ClassPool::Random {
                draw: written.to_owned(),
                at_orbit: None,
            },
        };
        let key = match &block.class {
            BodyClass::Star => {
                return match star_source(self, init) {
                    StarSource::Fixed(_) => fixed(resolved),
                    StarSource::List(list) => SpawnClass::Rolled {
                        pool: ClassPool::StarList {
                            list: list.key.clone(),
                        },
                    },
                    StarSource::Unknown => unknown(UnknownClass::Undefined),
                };
            }
            BodyClass::Random(_) => return random(),
            BodyClass::Named(key) => key.as_str(),
        };
        if key == RANDOM_ASTEROID {
            return random();
        }
        if IDEAL.contains(&key) {
            return unknown(UnknownClass::Ideal);
        }
        if self.bodies.planet_classes.get(key).is_some() {
            return fixed(key);
        }
        if self.bodies.star_classes.get(key).is_some() {
            return fixed(resolved);
        }
        match self.bodies.planet_lists.get(key) {
            Some(list) => SpawnClass::Rolled {
                pool: ClassPool::PlanetList {
                    list: key.to_owned(),
                    members: list
                        .iter()
                        .map(|member| ListMember {
                            key: member.clone(),
                            weight: None,
                        })
                        .collect(),
                    at_orbit: None,
                },
            },
            None => unknown(UnknownClass::Undefined),
        }
    }

    fn deposit_step(&self, step: &StatedDeposit) -> DepositStep {
        match step {
            StatedDeposit::Add(deposit) => DepositStep::Add {
                deposit: deposit.clone(),
            },
            StatedDeposit::Set(deposit) => DepositStep::Set {
                deposit: deposit.clone(),
                category: self
                    .bodies
                    .deposits
                    .get(deposit)
                    .and_then(|d| d.category.clone()),
                replaces: DepositReplacement::Unknown,
            },
            StatedDeposit::Clear(category) => DepositStep::Clear {
                category: category.clone(),
            },
            StatedDeposit::AddBlocker(deposit) => DepositStep::AddBlocker {
                deposit: deposit.clone(),
            },
            StatedDeposit::ClearBlockers => DepositStep::ClearBlockers,
        }
    }

    /// The deposits a body's block states, the steps run in order. Which deposits a
    /// `set_deposit` replaces is not known ([`DepositReplacement::Unknown`]), so it adds its
    /// own and the ones stated before it stay listed.
    fn stated_deposits(&self, steps: &[StatedDeposit]) -> Vec<String> {
        let mut held: Vec<String> = Vec::new();
        for step in steps {
            match step {
                StatedDeposit::Add(key)
                | StatedDeposit::AddBlocker(key)
                | StatedDeposit::Set(key) => held.push(key.clone()),
                StatedDeposit::Clear(None) => held.clear(),
                StatedDeposit::Clear(Some(category)) => held.retain(|key| {
                    self.bodies
                        .deposits
                        .get(key)
                        .and_then(|d| d.category.as_deref())
                        != Some(category.as_str())
                }),
                StatedDeposit::ClearBlockers => held.retain(|key| !self.is_blocker(key)),
            }
        }
        held
    }

    /// The star class a scenario system with `initializer` is drawn as: the initializer's
    /// own class, else [`RANDOM_STAR_CLASS`] when it draws from a random list, names none or
    /// is not in the install, since the game picks that star only when it generates the
    /// galaxy.
    pub fn scenario_star_class(&self, initializer: &str) -> &str {
        star_class_of(self.initializers.get(initializer))
    }

    /// Each body's planet class, in source order, in a system of star class `system`. A body
    /// written as the bare `star`, or as a star class, takes that class's planet key for the
    /// nth such body, as the game spawns a binary's two stars, and its first once they run
    /// out. Any other body, and a star whose class the install does not define, keeps the
    /// class it is written as.
    pub fn star_body_classes<'a>(
        &self,
        system: &str,
        written: impl IntoIterator<Item = &'a str>,
    ) -> Vec<String> {
        let mut nth = 0;
        written
            .into_iter()
            .map(|class| {
                let star = if BodyClass::of(class) == BodyClass::Star {
                    system
                } else if self.bodies.star_classes.get(class).is_some()
                    && self.bodies.planet_classes.get(class).is_none()
                {
                    class
                } else {
                    return class.to_owned();
                };
                let star = self.bodies.star_classes.get(star);
                let key = star
                    .and_then(|c| c.planet_keys().nth(nth))
                    .or_else(|| star.and_then(|c| c.planet_keys().next()));
                nth += 1;
                key.unwrap_or(class).to_owned()
            })
            .collect()
    }

    /// One example roll, `roll`, of scenario system `id` of `initializer`: where each body
    /// its details list lands, and each megastructure that stands at one, the same for the
    /// same system and roll. Roll 0 is the one the details' own points are taken from. When
    /// the game rolls the
    /// system's planets, placeholder planets the generator rolls for star class `star_class`
    /// (or [`RANDOM_STAR_CLASS`] without one), their orbits drawn in to fit inside `within`.
    pub fn system_roll(
        &self,
        id: u32,
        initializer: &str,
        star_class: &str,
        roll: u32,
        within: f64,
    ) -> SystemRoll {
        let seed = roll_seed(id, roll);
        if self.rolls_planets(initializer) {
            let star_class = match star_class {
                "" => RANDOM_STAR_CLASS,
                class => class,
            };
            return SystemRoll {
                rolls_planets: true,
                placeholders: self.placeholders(seed, star_class, within),
                ..SystemRoll::none(id, roll)
            };
        }
        let Some(init) = self.initializers.get(initializer) else {
            return SystemRoll::none(id, roll);
        };
        let (bodies, points) = example(&init.planets, seed);
        let (_, unrolled) = self.unrolled(init);
        let structures = self
            .structures(id, init, &unrolled.planets, &points, None, None, &[])
            .anchored
            .into_iter()
            .map(|(id, body)| RolledStructure {
                id,
                at: points[body],
            })
            .collect();
        SystemRoll {
            bodies,
            structures,
            ..SystemRoll::none(id, roll)
        }
    }

    /// Whether the game places planets the details of a scenario system with `initializer`
    /// cannot list: it is `random`, empty or not defined by the install, or it places its
    /// bodies only through an `inline_script` the install has no text for.
    pub fn rolls_planets(&self, initializer: &str) -> bool {
        self.initializers
            .get(initializer)
            .is_none_or(|init| init.inline_script && init.planets.is_empty())
    }

    /// The planets [`generate`] rolls about the centre for `star_class`, or for any class when
    /// none of the install's layouts makes it, drawn in until the outermost lies
    /// [`PLACEHOLDER_MARGIN`] inside `within`. No star is one, the system's own or a
    /// companion, and a companion's planets go with it.
    fn placeholders(&self, seed: u64, star_class: &str, within: f64) -> Vec<PlaceholderBody> {
        let roll = |class| generate(self, seed, "", (0.0, 0.0), class, 1.0);
        let Ok(spec) = roll(Some(star_class)).or_else(|_| roll(None)) else {
            return Vec::new();
        };
        let planets: Vec<&BodySpec> = spec
            .planets
            .iter()
            .filter(|p| p.kind != BodyKind::Star)
            .collect();
        let outermost = planets.iter().map(|p| p.orbit).fold(0.0, f64::max);
        let fit = match outermost > 0.0 {
            true => ((within - PLACEHOLDER_MARGIN) / outermost).clamp(0.0, 1.0),
            false => 1.0,
        };
        planets
            .iter()
            .map(|p| PlaceholderBody {
                class: p.class.clone(),
                size: p.size,
                orbit: p.orbit * fit,
                angle: p.angle.rem_euclid(360.0),
            })
            .collect()
    }

    /// What body `body` of the initializer `key` rolls once the game gives it `class`, worked
    /// out as for a body whose block names that class. Refused when the install does not
    /// define the initializer, the initializer places no body `body`, what the body can be
    /// cannot be told, or `class` is not one of those.
    pub fn class_rolls(
        &self,
        key: &str,
        body: u32,
        class: &str,
    ) -> Result<ClassRolls, ClassRollsError> {
        let init = self
            .initializers
            .get(key)
            .ok_or_else(|| ClassRollsError::NoInitializer(key.to_owned()))?;
        let (walked, bodies) = self.unrolled(init);
        let index = bodies
            .planets
            .iter()
            .position(|p| p.id == body)
            .ok_or(ClassRollsError::NoBody(body))?;
        Rolls::new(self, init).class_rolls(&walked, &bodies.planets, index, class)
    }

    fn bodies(&self, init: &Initializer) -> Bodies {
        let (walked, mut out) = self.unrolled(init);
        Rolls::new(self, init).fill(&walked, &mut out.planets);
        out
    }

    /// The bodies `init` places, each with what its block states, before what the game can
    /// roll for them is filled in; and the bodies they were expanded from, in the same order.
    pub(super) fn unrolled<'i>(&self, init: &'i Initializer) -> (Vec<Body<'i>>, Bodies) {
        let mut out = Bodies::default();
        let system = star_class_of(Some(init));
        let expanded: Vec<Body<'_>> = initializers::expand(&init.planets).collect();
        let classes =
            self.star_body_classes(system, expanded.iter().map(|b| b.block.class.written()));
        let roles: Vec<BodyRole> = expanded
            .iter()
            .zip(&classes)
            .enumerate()
            .map(|(i, (b, class))| {
                if i == 0 {
                    BodyRole::Primary
                } else if b.parent.is_some_and(|p| !self.is_star_body(&classes[p])) {
                    BodyRole::Moon
                } else if self.is_star_body(class) {
                    BodyRole::Star
                } else {
                    BodyRole::Planet
                }
            })
            .collect();
        let layouts = Layouts::of(&init.planets);
        let walked = expanded.clone();
        let bodies = expanded.into_iter().zip(layouts).zip(classes).zip(roles);
        for (((body, layout), class), role) in bodies {
            let id = planet_id(out.planets.len());
            out.ambient_objects
                .extend(
                    body.block
                        .stated
                        .ambient_objects
                        .iter()
                        .map(|kind| AmbientObject {
                            kind: kind.clone(),
                            place: AmbientPlace::Body { body: id },
                            origin: RowOrigin::Initializer,
                        }),
                );
            let mut summary = self.summary(body, class, id, layout, role, system);
            summary.spawn = Some(self.body_spawn(body, init, &summary.class));
            out.planets.push(summary);
            for kind in &body.block.sites {
                out.sites.push(ArchaeologySite {
                    id: SITE_BASE + index(out.sites.len()),
                    kind: kind.clone(),
                    planet: id,
                });
            }
        }
        (walked, out)
    }

    /// `class` is the body's planet class, a star's resolved by [`Self::star_body_classes`];
    /// `role` what it is in its system, the first body being the primary; its size and ring follow the
    /// block it is written in, as the generator draws them. `system` is the system's star class.
    fn summary(
        &self,
        expanded: Body<'_>,
        class: String,
        id: u32,
        mut layout: BodyLayout,
        role: BodyRole,
        system: &str,
    ) -> PlanetSummary {
        let body = expanded.block;
        layout.size = body_size(
            Some(body),
            self.bodies.planet_classes.get(&class),
            expanded.moon,
        )
        .map(bounds);
        let name_key = body.name.clone().unwrap_or_default();
        let habitable = self.planet_habitable(&class);
        let deposits = self.stated_deposits(&body.stated.deposits);
        PlanetSummary {
            id,
            name: if name_key.is_empty() {
                NameTemplate::default()
            } else {
                NameTemplate::plain(&name_key)
            },
            name_key,
            colonised: body.colonised,
            // A pre-FTL world the empire starts beside is never that empire's capital.
            capital: body.home_planet && !body.pre_ftl,
            habitable,
            owner: None,
            moon: role == BodyRole::Moon,
            role,
            pre_ftl: body.pre_ftl,
            size: layout
                .size
                .filter(|size| size.min == size.max)
                .map(|size| size.min.round() as u32),
            orbit: None,
            deposits: self.deposit_rows(&deposits),
            deposit_keys: deposit_counts(&deposits),
            pops: 0,
            parent: expanded.parent.map(planet_id),
            layout: Some(layout),
            ring: self.ring(body, expanded.moon),
            // A scenario lists no lines of its own: the initializer's line is drawn as the body's.
            own_line: body.orbital_line || self.own_orbit_line(&class),
            kept_line: None,
            star_class: self.drawn_star_class(&class, system),
            drawn: self.drawn(&class),
            permanent_modifiers: None,
            anomaly: None,
            flags: None,
            entity: None,
            entity_name: None,
            culture: None,
            spawn: None,
            class,
        }
    }

    /// A star's body: the bare `star`, or a planet class the install makes a star.
    fn is_star_body(&self, class: &str) -> bool {
        star_body(&self.bodies, &BodyClass::of(class))
    }

    /// The star class a star body of `class` is drawn as, in a system of star class
    /// `system`: the class whose only star it is, preferring one a new galaxy rolls, else the
    /// system's.
    fn drawn_star_class(&self, class: &str, system: &str) -> Option<String> {
        if !self.is_star_body(class) {
            return None;
        }
        let mut single: Option<&StarClass> = None;
        for star in self
            .bodies
            .star_classes
            .iter()
            .filter(|s| s.planet_keys().eq([class]))
        {
            if single.is_none_or(|held| held.spawn_odds == 0.0 && star.spawn_odds > 0.0) {
                single = Some(star);
            }
        }
        match single {
            Some(star) => Some(star.key.clone()),
            None => (!system.is_empty()).then(|| system.to_owned()),
        }
    }

    /// Whether the game draws a body written as `class`, as [`PlanetSummary::drawn`] says.
    fn drawn(&self, class: &str) -> bool {
        match BodyClass::of(class) {
            BodyClass::Star => false,
            BodyClass::Random(_) => true,
            BodyClass::Named(key) => {
                self.bodies.planet_classes.get(&key).is_none()
                    && self.bodies.star_classes.get(&key).is_none()
            }
        }
    }

    /// As the generator decides it: a moon and the star never have a ring, a written
    /// `has_ring` wins, and otherwise the body is left to a draw (`None`) only when its class,
    /// or one its list or draw could give, has a `chance_of_ring`.
    pub(crate) fn ring(&self, body: &InitPlanet, moon: bool) -> Option<bool> {
        if moon || body.class == BodyClass::Star {
            return Some(false);
        }
        match body.has_ring {
            Some(stated) => Some(stated),
            None if self.could_ring(&body.class) => None,
            None => Some(false),
        }
    }

    fn could_ring(&self, class: &BodyClass) -> bool {
        let rolls = |c: &PlanetClassDef| !c.star && c.chance_of_ring > 0.0;
        match class {
            BodyClass::Star => false,
            BodyClass::Random(colonizable) => {
                self.bodies.planet_classes.drawable(*colonizable).any(rolls)
            }
            BodyClass::Named(key) => match self.bodies.planet_lists.get(key) {
                Some(list) => list
                    .iter()
                    .filter_map(|k| self.bodies.planet_classes.get(k))
                    .any(rolls),
                None => self.bodies.planet_classes.get(key).is_some_and(rolls),
            },
        }
    }

    fn deposit_rows(&self, keys: &[String]) -> Vec<ResourceAmount> {
        let mut rows = Vec::new();
        for produced in keys.iter().filter_map(|k| self.deposit_produces(k)) {
            for (resource, amount) in produced {
                add(&mut rows, &resource, amount);
            }
        }
        rows
    }
}

/// Each body's layout in the order [`initializers::expand`] gives the bodies, each range
/// kept as the bounds a draw could give.
struct Layouts {
    bodies: Vec<BodyLayout>,
    /// The id of the body last placed at this level, which the next one turns from.
    previous: Option<u32>,
}

impl Layouts {
    fn of(planets: &[InitPlanet]) -> Vec<BodyLayout> {
        let mut layouts = Self {
            bodies: Vec::new(),
            previous: None,
        };
        let Ok(()) = orbit_walk::walk(planets, &mut layouts);
        layouts.bodies
    }
}

impl<'p> Walk<'p> for Layouts {
    type Number = Bounds;
    type Error = Infallible;

    /// The same count [`initializers::expand`] gives, so each layout meets its body.
    fn count(&mut self, block: &'p InitPlanet) -> u32 {
        block.copies().max
    }

    fn distance(&mut self, distance: Range) -> Bounds {
        bounds(distance)
    }

    fn angle(&mut self, angle: Range) -> Bounds {
        bounds(angle)
    }

    /// A body with no angle may be anywhere on its orbit.
    fn body(&mut self, block: &'p InitPlanet, placed: Placed<Bounds>) -> Result<(), Infallible> {
        let id = planet_id(self.bodies.len());
        let turns_from = self.previous.replace(id);
        self.bodies.push(BodyLayout {
            orbit: Some(placed.orbit),
            at: None,
            size: None,
            orbit_step: Some(placed.step),
            angle_step: block.orbit_angle.map(bounds),
            turns_from,
        });
        let before = self.previous.take();
        let moons = orbit_walk::walk(&block.moons, self);
        self.previous = before;
        moons
    }
}

/// One roll of an initializer's walk, each distance and angle drawn as the add-system roller
/// draws it. A block's count is not drawn: every roll spawns the most it can, as
/// [`initializers::expand`] does, so each body meets its details by id.
struct Example {
    rng: Rng,
    bodies: Vec<RolledBody>,
}

impl<'p> Walk<'p> for Example {
    type Number = f64;
    type Error = Infallible;

    fn count(&mut self, block: &'p InitPlanet) -> u32 {
        block.copies().max
    }

    fn distance(&mut self, distance: Range) -> f64 {
        draw::distance(&mut self.rng, distance)
    }

    fn angle(&mut self, angle: Range) -> f64 {
        draw::angle(&mut self.rng, angle)
    }

    fn no_angle(&mut self) -> f64 {
        draw::any_angle(&mut self.rng)
    }

    fn body(&mut self, block: &'p InitPlanet, placed: Placed<f64>) -> Result<(), Infallible> {
        self.bodies.push(RolledBody {
            id: planet_id(self.bodies.len()),
            orbit: placed.orbit,
            angle: placed.angle.rem_euclid(360.0),
            base: placed.base,
            from: placed.from.rem_euclid(360.0),
        });
        orbit_walk::walk(&block.moons, self)
    }
}

/// Roll `seed` of `planets`: each body where it lands about its parent, and its point about the
/// system's centre, in the order [`initializers::expand`] gives them.
fn example(planets: &[InitPlanet], seed: u64) -> (Vec<RolledBody>, Vec<(f64, f64)>) {
    let mut example = Example {
        rng: Rng::new(seed),
        bodies: Vec::new(),
    };
    let Ok(()) = orbit_walk::walk(planets, &mut example);
    let mut points: Vec<(f64, f64)> = Vec::with_capacity(example.bodies.len());
    for (body, expanded) in example.bodies.iter().zip(initializers::expand(planets)) {
        let centre = expanded.parent.map_or((0.0, 0.0), |p| points[p]);
        points.push(point(centre, body.orbit, body.angle));
    }
    (example.bodies, points)
}

/// Counts `call` as modelled among the system's unmodelled `script` statements: drops the
/// statement it is, or adds one to the wrapper it is written in.
fn modelled(script: &mut Vec<RawStatement>, call: &EffectCall) {
    let at = |statement: &RawStatement| {
        statement
            .at
            .as_ref()
            .filter(|at| at.file == call.line.file)
            .map(|at| at.line)
    };
    if let Some(i) = script
        .iter()
        .position(|s| s.key == call.key && at(s) == Some(call.line.line))
    {
        script.remove(i);
        return;
    }
    let holds = |s: &RawStatement| {
        at(s).is_some_and(|first| {
            let last = first + index(s.text.lines().count().saturating_sub(1));
            (first..=last).contains(&call.line.line)
        })
    };
    if let Some(wrapper) = script.iter_mut().find(|s| holds(s)) {
        wrapper.modelled += 1;
    }
}

/// How far inside the radius they must fit the outermost placeholder planet stays.
const PLACEHOLDER_MARGIN: f64 = 20.0;

/// Where the row of `statement`, of the scenario's own `effect` block, comes from: `id`, and
/// whether the editor edits it.
pub(crate) fn origin(statement: &placed::Placed, id: u32) -> RowOrigin {
    RowOrigin::Effect {
        id,
        editable: statement.adopted,
    }
}

/// The ambient object `placed` creates in the scenario's own `effect` block; `None` for any
/// other statement and an object with no id.
fn effect_ambient_object(statement: &placed::Placed) -> Option<AmbientObject> {
    let (Statement::AmbientObject(object), Some(id)) = (&statement.statement, statement.id) else {
        return None;
    };
    let place = match &object.at {
        Some(at) => {
            let (x, y) = point_at((0.0, 0.0), at.distance, at.angle);
            AmbientPlace::Point {
                x: emit::rounded(x) + 0.0,
                y: emit::rounded(y) + 0.0,
            }
        }
        None => AmbientPlace::Random,
    };
    Some(AmbientObject {
        kind: object.kind.clone(),
        place,
        origin: origin(statement, id),
    })
}

/// The modifier `statement` adds in the scenario's own `effect` block; `None` for any other
/// statement.
fn effect_modifier(statement: &placed::Placed) -> Option<EffectModifier> {
    let Statement::SystemModifier(modifier) = &statement.statement else {
        return None;
    };
    Some(EffectModifier {
        modifier: modifier.modifier.clone(),
        days: modifier.days.as_ref().and_then(Amount::number),
        editable: statement.adopted,
    })
}

/// The seed of roll `roll` of system `id`.
fn roll_seed(id: u32, roll: u32) -> u64 {
    (u64::from(id) << 32) | u64::from(roll)
}

pub(crate) fn bounds(range: Range) -> Bounds {
    Bounds {
        min: range.min,
        max: range.max,
    }
}

/// Whether the game surely spawns `planet`: every copy its block's count allows, around a body
/// it surely spawns, with a class that fits its orbit wherever it lands.
fn certain(planet: &PlanetSummary) -> bool {
    planet.spawn.as_ref().is_none_or(|spawn| {
        spawn.always && spawn.orbit_fit.is_none_or(|fit| fit == OrbitFit::Always)
    })
}

fn system_resources<'p>(planets: impl Iterator<Item = &'p PlanetSummary>) -> Vec<ResourceAmount> {
    let mut rows = Vec::new();
    for row in planets.flat_map(|p| &p.deposits) {
        add(&mut rows, &row.resource, row.amount);
    }
    rows
}

fn add(rows: &mut Vec<ResourceAmount>, resource: &str, amount: f64) {
    match rows.iter_mut().find(|r| r.resource == resource) {
        Some(row) => row.amount += amount,
        None => rows.push(ResourceAmount {
            resource: resource.to_owned(),
            amount,
        }),
    }
}

fn add_count(tally: &mut CountRange, (min, max): (u32, u32)) {
    tally.min = tally.min.saturating_add(min);
    tally.max = tally.max.saturating_add(max);
}

/// Each deposit key with how often the initializer places it, in first-seen order.
fn deposit_counts(keys: &[String]) -> Vec<DepositCount> {
    let mut counts: Vec<DepositCount> = Vec::new();
    for key in keys {
        match counts.iter_mut().find(|d| d.key == *key) {
            Some(d) => d.count += 1,
            None => counts.push(DepositCount {
                key: key.clone(),
                count: 1,
            }),
        }
    }
    counts
}

/// The synthetic id of the `n`th body [`initializers::expand`] gives.
fn planet_id(n: usize) -> u32 {
    PLANET_BASE + index(n)
}

/// What a scenario draws a system's star as while the game has yet to pick it.
pub const RANDOM_STAR_CLASS: &str = "sc_g";

pub(crate) fn star_class_of(init: Option<&Initializer>) -> &str {
    init.and_then(|init| init.class.as_deref())
        .filter(|class| class.starts_with("sc_"))
        .unwrap_or(RANDOM_STAR_CLASS)
}

/// Never [`u32::MAX`]: the format's null id.
pub(crate) fn index(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX - 1)
}
