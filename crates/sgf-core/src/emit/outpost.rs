//! An outpost as the game writes one: its `starbase_mgr.starbases` row, the `ships` row that
//! is its station, the `fleet` row holding that ship and the construction queue its upgrades
//! go in. The game works out the greatest hull, shields and armour on load, so the ship writes
//! none.

use crate::NULL_ID;
use crate::emit::{Lines, NULL_DATE, coord, quoted};
use crate::keys;
use crate::projections::name::{self, NameTemplate};

/// The outpost's `level` in `starbase_mgr`.
pub(crate) const OUTPOST_LEVEL: &str = "starbase_level_outpost";

const FLEET_NAME: &str = "shipclass_starbase_name";
const SHIP_NAME: &str = "STARBASE_STATION_NAME_FORMAT_NON_PRIMARY";
/// The name variable both formats fill with the star's name.
const PLANET: &str = "PLANET";
/// The `index` of an outpost's first weapon.
const FIRST_WEAPON: usize = 2;
/// The way every starbase's station faces.
const FACING: &str = "0.78519";
const FORWARD: (&str, &str) = ("-0.70696", "0.70726");

const CENTRE: (f64, f64) = (0.0, 0.0);

/// A section of the station's design, with what it writes of its components.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Section {
    pub template: String,
    pub slot: String,
    /// The `(template, slot)` of each component the station writes as a weapon.
    pub weapons: Vec<(String, String)>,
}

/// The state a new station takes from another of its empire's outposts, each as written.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Condition {
    pub hitpoints: String,
    pub shield: Option<String>,
    pub armor: Option<String>,
    /// The fleet's `military_power` and `diplomacy_weight`.
    pub power: Option<(String, String)>,
}

/// What an outpost's four rows say.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Outpost<'a> {
    pub starbase: u32,
    pub ship: u32,
    pub fleet: u32,
    pub queue: u32,
    pub owner: u32,
    pub design: u32,
    pub culture: Option<&'a str>,
    pub sections: &'a [Section],
    /// The `design_required_components` of a save that writes it.
    pub required_components: Option<usize>,
    pub system: u32,
    pub star: u32,
    pub star_name: &'a NameTemplate,
    /// Relative to the system's centre.
    pub at: (f64, f64),
    pub condition: &'a Condition,
    /// The day it was built, `2200.01.01`.
    pub built: &'a str,
    /// Whether the save ends a coordinate with `randomized=no`.
    pub randomized: bool,
    /// The block of the fleet holding what kind of fleet it is.
    pub properties: &'static str,
}

impl Outpost<'_> {
    pub(crate) fn starbase_row(&self, indent: &[u8]) -> Vec<u8> {
        let mut w = Lines::new(indent);
        w.open(0, &self.starbase.to_string());
        w.pair(1, keys::LEVEL, &quoted(OUTPOST_LEVEL));
        w.pair(1, keys::BUILD_QUEUE, &self.queue.to_string());
        w.pair(1, keys::SHIPYARD_BUILD_QUEUE, &NULL_ID.to_string());
        self.implementation(&mut w);
        if let Some(required) = self.required_components {
            w.pair(1, keys::DESIGN_REQUIRED_COMPONENTS, &required.to_string());
        }
        w.pair(1, keys::STATION, &self.ship.to_string());
        w.open(1, keys::ORBITALS);
        w.close(1);
        w.close(0);
        w.into_bytes()
    }

    pub(crate) fn queue_row(&self, indent: &[u8]) -> Vec<u8> {
        let mut w = Lines::new(indent);
        w.open(0, &self.queue.to_string());
        w.pair(1, keys::OWNER, &self.owner.to_string());
        w.open(1, keys::LOCATION);
        w.pair(2, keys::TYPE, "0");
        w.pair(2, keys::ID, &self.ship.to_string());
        w.close(1);
        w.pair(1, keys::SIMULTANEOUS, "1");
        w.pair(1, keys::TYPE, "starbase");
        w.close(0);
        w.into_bytes()
    }

    pub(crate) fn ship_row(&self, indent: &[u8]) -> Vec<u8> {
        let mut w = Lines::new(indent);
        w.open(0, &self.ship.to_string());
        w.pair(1, keys::FLEET, &self.fleet.to_string());
        self.name(&mut w, SHIP_NAME);
        w.pair(1, keys::RESERVE, "0");
        self.implementation(&mut w);
        if let Some(culture) = self.culture {
            w.pair(1, keys::GRAPHICAL_CULTURE, &quoted(culture));
        }
        let mut index = FIRST_WEAPON;
        for section in self.sections {
            w.open(1, keys::SECTION);
            w.pair(2, keys::DESIGN, &quoted(&section.template));
            w.pair(2, keys::SLOT, &quoted(&section.slot));
            for (template, slot) in &section.weapons {
                w.open(2, keys::WEAPON);
                w.pair(3, keys::INDEX, &index.to_string());
                w.pair(3, keys::TEMPLATE, &quoted(template));
                w.pair(3, keys::COMPONENT_SLOT, &quoted(slot));
                w.open(3, keys::TARGETING_MODULE);
                w.close(3);
                w.close(2);
                index += 1;
            }
            w.close(1);
        }
        self.point(&mut w, 1, keys::COORDINATE, self.at, self.system);
        self.point(&mut w, 1, keys::TARGET_COORDINATE, self.at, self.system);
        w.pair(1, keys::POST_MOVE_ANGLE, FACING);
        w.pair(1, keys::HITPOINTS, &self.condition.hitpoints);
        for (key, value) in [
            (keys::SHIELD_HITPOINTS, &self.condition.shield),
            (keys::ARMOR_HITPOINTS, &self.condition.armor),
        ] {
            if let Some(value) = value {
                w.pair(1, key, value);
            }
        }
        w.pair(1, keys::ROTATION, FACING);
        w.pair(1, keys::FORWARD_X, FORWARD.0);
        w.pair(1, keys::FORWARD_Y, FORWARD.1);
        w.pair(1, keys::UPGRADE_PROGRESS, "0");
        w.pair(1, keys::NEXT_WEAPON_INDEX, &index.to_string());
        w.pair(1, keys::CREATED_THIS_UPDATE, "no");
        w.open(1, keys::TARGETING_MODULE);
        w.close(1);
        w.pair(1, keys::COMBAT_ACTION, "1");
        w.pair(1, keys::DISABLE_AT_HEALTH, "0");
        w.pair(1, keys::ENABLE_AT_HEALTH, "0.05");
        w.date(1, keys::CONSTRUCTION_DATE, &quoted(self.built));
        w.date(1, keys::MATURATION_DATE, NULL_DATE);
        w.close(0);
        w.into_bytes()
    }

    pub(crate) fn fleet_row(&self, indent: &[u8]) -> Vec<u8> {
        let null = NULL_ID.to_string();
        let mut w = Lines::new(indent);
        w.open(0, &self.fleet.to_string());
        self.name(&mut w, FLEET_NAME);
        w.list(1, keys::SHIPS, &[self.ship]);

        w.open(1, keys::COMBAT);
        self.point(&mut w, 2, keys::COORDINATE, CENTRE, self.system);
        w.open(2, keys::FORMATION_POS);
        for key in [
            keys::X,
            keys::Y,
            keys::SPEED,
            keys::ROTATION,
            keys::FORWARD_X,
            keys::FORWARD_Y,
        ] {
            w.pair(3, key, "0");
        }
        w.close(2);
        w.open(2, keys::FORMATION);
        w.pair(3, keys::ROOT, "-1");
        w.close(2);
        self.point(&mut w, 2, keys::START_COORDINATE, CENTRE, NULL_ID);
        w.date(2, keys::START_DATE, NULL_DATE);
        w.close(1);

        w.open(1, keys::FLEET_STATS);
        w.open(2, keys::COMBAT_STATS);
        w.open(3, keys::FLEET);
        w.close(3);
        w.date(3, keys::DATE, NULL_DATE);
        w.close(2);
        w.close(1);

        w.pair(1, keys::GROUND_SUPPORT_STANCE, &quoted("selective"));
        w.pair(1, keys::SHIP_CLASS, "shipclass_starbase");
        w.pair(1, keys::SPACE_FAUNA_GROWTH_STANCE, "excessive");
        self.point(&mut w, 1, keys::MIA_FROM, CENTRE, NULL_ID);

        w.open(1, keys::MOVEMENT_MANAGER);
        w.open(2, keys::FORMATION);
        w.pair(3, keys::SCALE, "1");
        w.pair(3, keys::ANGLE, FACING);
        w.pair(3, keys::TYPE, "circle");
        w.close(2);
        self.point(&mut w, 2, keys::COORDINATE, self.at, self.system);
        w.open(2, keys::TARGET);
        self.point(&mut w, 3, keys::COORDINATE, CENTRE, NULL_ID);
        w.close(2);
        self.point(&mut w, 2, keys::TARGET_COORDINATE, CENTRE, NULL_ID);
        w.pair(2, keys::STATE, "move_idle");
        w.open(2, keys::PATH);
        w.date(3, keys::DATE, NULL_DATE);
        w.close(2);
        w.open(2, keys::ORBIT);
        w.open(3, keys::ORBITABLE);
        w.pair(4, keys::PLANET, &self.star.to_string());
        w.close(3);
        w.pair(3, keys::INDEX, "-1");
        w.close(2);
        w.open(2, keys::LAST_FTL_JUMP);
        self.point(&mut w, 3, keys::FROM, CENTRE, NULL_ID);
        w.pair(3, keys::FLEET, &null);
        w.pair(3, keys::JUMP_METHOD, "jump_count");
        w.pair(3, keys::BYPASS_FROM, &null);
        w.pair(3, keys::BYPASS_TO, &null);
        w.close(2);
        w.close(1);

        w.open(1, self.properties);
        for key in [
            keys::STATION,
            keys::WEAPON,
            keys::VALID_FOR_COMBAT,
            keys::ORBITAL_STATION,
        ] {
            w.pair(2, key, "yes");
        }
        w.close(1);
        let hull: f64 = self.condition.hitpoints.parse().unwrap_or_default();
        w.pair(1, keys::HIT_POINTS, &format!("{hull:.5}"));
        if let Some((military, diplomacy)) = &self.condition.power {
            w.pair(1, keys::MILITARY_POWER, military);
            w.pair(1, keys::DIPLOMACY_WEIGHT, diplomacy);
        }
        for key in [
            keys::CACHED_KILLED_SHIPS,
            keys::CACHED_DISABLED_SHIPS,
            keys::CACHED_DISENGAGED_SHIPS,
            keys::CACHED_COMBINED_REMOVED_SHIPS,
        ] {
            w.pair(1, key, "0");
        }
        w.pair(1, keys::COMMANDING_ARMADA, "none");
        w.close(0);
        w.into_bytes()
    }

    fn implementation(&self, w: &mut Lines) {
        w.open(1, keys::SHIP_DESIGN_IMPLEMENTATION);
        w.pair(2, keys::DESIGN, &self.design.to_string());
        w.pair(2, keys::UPGRADE, &NULL_ID.to_string());
        w.pair(2, keys::GROWTH_STAGE, "0");
        w.close(1);
    }

    fn name(&self, w: &mut Lines, key: &str) {
        w.line(1, &format!("{}=", keys::NAME));
        w.name(
            1,
            &name::format(key, vec![(PLANET, self.star_name.clone())]),
        );
    }

    fn point(&self, w: &mut Lines, depth: usize, key: &str, (x, y): (f64, f64), origin: u32) {
        w.open(depth, key);
        w.pair(depth + 1, keys::X, &coord(x));
        w.pair(depth + 1, keys::Y, &coord(y));
        w.pair(depth + 1, keys::ORIGIN, &origin.to_string());
        if self.randomized {
            w.pair(depth + 1, keys::RANDOMIZED, "no");
        }
        w.close(depth);
    }
}
