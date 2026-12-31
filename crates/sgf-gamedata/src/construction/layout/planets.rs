//! The planets a layout's run spawns, clears and marks.

use sgf_core::cst::Node;

use super::effects::{Walk, is_silent};
use super::run::{Scope, State};
use super::{Around, IdOf, LaidFlag, LaidModel, LaidPlanet, Orbit};
use crate::condition::Condition;
use crate::install::script::whole;
use crate::registries::megastructures::is_ruin;
use crate::scripts::scope::{FlagVerb, planet_flag};

/// Effects on a planet that leave nothing behind when the same `every_system_planet`
/// removes it.
pub const CLEARING_NOOPS: [&str; 1] = ["clear_consecration_effect"];

/// The keys of `spawn_planet` the walk reads.
const PLANET_KEYS: [&str; 10] = [
    "class",
    "location",
    "orbit_location",
    "orbit_angle",
    "orbit_angle_offset",
    "orbit_distance",
    "orbit_distance_offset",
    "size",
    "has_ring",
    "init_effect",
];

impl<'w, 's> Walk<'w, 's> {
    pub(super) fn spawn_planet(&self, st: &mut State<'_>, node: &Node) {
        self.unread(st, "spawn_planet", node, &PLANET_KEYS);
        let Some(class) = self.field(node, "class") else {
            return self.note(st, "spawn_planet with no class");
        };
        let spawn = format!("spawn_planet of {class}");
        let numbers = self.numbers(
            node,
            [
                "orbit_angle",
                "orbit_angle_offset",
                "orbit_distance",
                "orbit_distance_offset",
                "size",
            ],
        );
        let [angle, angle_offset, distance, distance_offset, size] = match numbers {
            Ok(numbers) => numbers,
            Err(written) => return self.note(st, &format!("{spawn} with {written}")),
        };
        let location = self
            .field(node, "location")
            .and_then(|l| self.scope_of(st, &l));
        let orbits = self.field(node, "orbit_location").as_deref() == Some("yes");
        let at = match (location, orbits) {
            // Round its location the offsets are from game angle 0 and from the location
            // itself: every habitat in a 4.5 save stands 135 degrees round, whatever its
            // host's own angle.
            (Some(Scope::Host), true) => {
                for (pair, both) in [
                    (
                        "orbit_angle and orbit_angle_offset",
                        angle.zip(angle_offset),
                    ),
                    (
                        "orbit_distance and orbit_distance_offset",
                        distance.zip(distance_offset),
                    ),
                ] {
                    if both.is_some() {
                        self.note(st, &format!("{spawn} with both {pair} round its location"));
                    }
                }
                Some(Orbit::new(
                    Around::Host,
                    angle.or(angle_offset).unwrap_or(0.0),
                    distance.or(distance_offset).unwrap_or(0.0),
                ))
            }
            (Some(location), false) => st
                .position(location)
                .filter(|base| base.around == Around::Centre)
                .map(|base| {
                    Orbit::new(
                        Around::Centre,
                        angle.unwrap_or(base.angle + angle_offset.unwrap_or(0.0)),
                        distance.unwrap_or(base.distance + distance_offset.unwrap_or(0.0)),
                    )
                }),
            _ => None,
        };
        let Some(at) = at else {
            return self.note(st, &format!("{spawn} at a place the walk cannot set"));
        };
        if self.field(node, "has_ring").as_deref() == Some("yes") {
            self.note(st, &format!("{spawn} with a ring"));
        }
        let size = size.map(whole).or_else(|| {
            let fixed = st.gd.bodies.planet_classes.get(&class)?.planet_size?;
            (fixed.min == fixed.max).then(|| whole(fixed.min))
        });
        let planet = st.planets.len();
        st.planets.push(LaidPlanet {
            class,
            size,
            at,
            section: st.section,
            name: None,
            model: None,
            flags: Vec::new(),
            megastructure_icon: false,
            modifiers: Vec::new(),
            unfollowed: Vec::new(),
        });
        if let Some(init) = node.find("init_effect", self.src()) {
            let mut at = self.within(Scope::Planet(planet));
            at.spawning = Some(planet);
            self.on(&at).block(st, init);
        }
    }

    /// `every_system_planet`: kept only when it removes every planet that is not a star.
    pub(super) fn every_planet(&self, st: &mut State<'_>, node: &Node) {
        let src = self.src();
        let removes = node.children().iter().any(|child| {
            child.key_str(src) == Some("remove_planet") && child.scalar_str(src) == Some("yes")
        });
        let limit = node
            .find("limit", src)
            .map(|l| Condition::in_walk(l, self.script));
        match limit {
            Some(Condition::All(items)) if removes && items == [Condition::Star(false)] => {
                st.cleared = true;
                for child in node.children() {
                    if let Some(key) = child.key_str(src)
                        && key != "remove_planet"
                        && !is_silent(key)
                        && !CLEARING_NOOPS.contains(&key)
                    {
                        self.note(st, &format!("every_system_planet's {key}"));
                    }
                }
            }
            _ if removes => self.note(
                st,
                "every_system_planet removing planets the walk cannot tell",
            ),
            _ => self.note(st, "every_system_planet"),
        }
    }

    /// Whether block `node` holds `remove_planet = yes` and nothing else, not even a `limit`.
    pub(super) fn removes_only(&self, node: &Node) -> bool {
        let src = self.src();
        matches!(
            node.children(),
            [only] if only.key_str(src) == Some("remove_planet") && only.scalar_str(src) == Some("yes")
        )
    }

    pub(super) fn planet_flag(
        &self,
        st: &mut State<'_>,
        key: &str,
        verb: FlagVerb,
        value: Option<String>,
    ) {
        let Some(value) = value else {
            return self.note(st, &format!("{key} with no plain value"));
        };
        let (flag, id_of) = match value.split_once('@') {
            Some((flag, scope)) => match self.scope_of(st, scope) {
                Some(Scope::Planet(planet)) => (flag, Some(IdOf::Planet(planet))),
                Some(Scope::Owner) => (flag, Some(IdOf::Owner)),
                _ => return self.note(st, &format!("{key} = {value}")),
            },
            None => (value.as_str(), None),
        };
        let flag = LaidFlag {
            flag: flag.to_owned(),
            id_of,
        };
        let flags = match self.this() {
            Scope::Planet(planet) => &mut st.planets[planet].flags,
            Scope::Host => &mut st.host_flags,
            _ => return self.note(st, &format!("{key} on {}", self.scope_name())),
        };
        if verb == FlagVerb::Remove {
            flags.retain(|f| f.flag != flag.flag);
        } else if !flags.contains(&flag) {
            flags.push(flag);
        }
    }

    /// Whether `random_system_planet` block `node` picks the body the structure stands at:
    /// a stage that restores a ruin picks the ruin's body by the one planet flag its limit
    /// tests, which the ruin's spawn set there. Mods test it as a carrier flag.
    pub(super) fn picks_ruin_body(&self, st: &State<'_>, node: &Node) -> bool {
        let src = self.src();
        let restores = st
            .gd
            .structures
            .megastructures
            .get(&self.at.origin)
            .is_some_and(|def| def.upgrade_from.iter().any(|from| is_ruin(from)));
        let flagged = node.find("limit", src).is_some_and(|limit| {
            matches!(
                limit.children(),
                [test] if test.key_str(src).and_then(planet_flag) == Some(FlagVerb::Has)
            )
        });
        restores && flagged && self.this() == Scope::System && self.at.frame[2] == Scope::Row(0)
    }

    pub(super) fn model(&self, st: &mut State<'_>, node: &Node) {
        let Some(entity) = self.field(node, "entity") else {
            return self.note(st, "set_planet_entity with no entity");
        };
        let cultured = self
            .resolved(st, node, "graphical_culture", "set_planet_entity")
            .is_some_and(|scope| st.cultured(scope));
        match self.this() {
            Scope::Planet(planet) => {
                st.planets[planet].model = Some(LaidModel { entity, cultured });
            }
            _ => self.note(st, &format!("set_planet_entity on {}", self.scope_name())),
        }
    }
}
