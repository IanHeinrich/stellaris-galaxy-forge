//! What the Data tab knows about a kind's keys: label, control and reference.
//!
//! The schema decides how a key is drawn, never which keys appear: a key with no entry
//! renders raw and read-only, so a modded save hides nothing. It lives in core because
//! Tier 1 validation and the paths a `SetScalar` may name come from the same table.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::entity::views::EntityKind;
use crate::keys;
use crate::message::Message;

/// A kind's known keys, in the order the Data tab prefers when it sorts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EntitySchema {
    pub kind: EntityKind,
    pub fields: Vec<FieldSchema>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FieldSchema {
    pub key: String,
    pub label: Message,
    pub ty: FieldType,
    /// No field is editable in v1; Tier 1 flips this per key.
    pub editable: bool,
    /// The game recomputes this: the UI shows a lock and says so.
    pub derived: bool,
    /// The kind this key's id drills to.
    pub reference: Option<EntityKind>,
    /// The game-data vocabulary an enum draws from: `planet_class`, `star_class`.
    pub enum_source: Option<String>,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum FieldType {
    Number,
    Text,
    Bool,
    Date,
    Enum,
    Reference,
    List,
    Block,
}

/// The schema for `kind`; kinds with no table yet come back empty, which the Data tab
/// renders raw.
pub(crate) fn of(kind: EntityKind) -> EntitySchema {
    let fields = match kind {
        EntityKind::System => SYSTEM,
        EntityKind::Planet => PLANET,
        EntityKind::Fleet => FLEET,
        EntityKind::Starbase => STARBASE,
        EntityKind::Megastructure => MEGASTRUCTURE,
        EntityKind::Wormhole => WORMHOLE,
        _ => &[],
    };
    EntitySchema {
        kind,
        fields: fields.iter().map(Field::schema).collect(),
    }
}

/// One row of a kind's table, written as a const so a typo is a compile error.
struct Field {
    key: &'static str,
    /// The key of its label's message.
    label: &'static str,
    ty: FieldType,
    derived: bool,
    reference: Option<EntityKind>,
    enum_source: Option<&'static str>,
    unit: Option<&'static str>,
}

impl Field {
    const fn new(key: &'static str, label: &'static str, ty: FieldType) -> Self {
        Self {
            key,
            label,
            ty,
            derived: false,
            reference: None,
            enum_source: None,
            unit: None,
        }
    }

    const fn refers(mut self, kind: EntityKind) -> Self {
        self.reference = Some(kind);
        self
    }

    const fn vocabulary(mut self, source: &'static str) -> Self {
        self.enum_source = Some(source);
        self
    }

    const fn units(mut self, unit: &'static str) -> Self {
        self.unit = Some(unit);
        self
    }

    /// The game recomputes this value; editing it would be overwritten.
    const fn computed(mut self) -> Self {
        self.derived = true;
        self
    }

    fn schema(&self) -> FieldSchema {
        FieldSchema {
            key: self.key.to_owned(),
            label: Message::new(self.label),
            ty: self.ty,
            editable: false,
            derived: self.derived,
            reference: self.reference,
            enum_source: self.enum_source.map(str::to_owned),
            unit: self.unit.map(str::to_owned),
        }
    }
}

const fn number(key: &'static str, label: &'static str) -> Field {
    Field::new(key, label, FieldType::Number)
}

const fn text(key: &'static str, label: &'static str) -> Field {
    Field::new(key, label, FieldType::Text)
}

const fn date(key: &'static str, label: &'static str) -> Field {
    Field::new(key, label, FieldType::Date)
}

const fn enumeration(key: &'static str, label: &'static str, source: &'static str) -> Field {
    Field::new(key, label, FieldType::Enum).vocabulary(source)
}

const fn reference(key: &'static str, label: &'static str, kind: EntityKind) -> Field {
    Field::new(key, label, FieldType::Reference).refers(kind)
}

const fn list(key: &'static str, label: &'static str) -> Field {
    Field::new(key, label, FieldType::List)
}

const fn block(key: &'static str, label: &'static str) -> Field {
    Field::new(key, label, FieldType::Block)
}

const SYSTEM: &[Field] = &[
    block(keys::NAME, "core.field.name"),
    block(keys::COORDINATE, "core.field.position"),
    enumeration(keys::STAR_CLASS, "core.field.star_class", "star_class"),
    enumeration(keys::INITIALIZER, "core.field.initializer", "initializer"),
    reference(keys::PLANET, "core.field.primary_body", EntityKind::Planet),
    reference(
        keys::INIT_PARENT,
        "core.field.initialised_from",
        EntityKind::System,
    ),
    reference(keys::SECTOR, "core.field.sector", EntityKind::Sector),
    list(keys::HYPERLANE, "core.field.hyperlanes"),
    list(keys::STARBASES, "core.field.starbases").refers(EntityKind::Starbase),
    list(keys::MEGASTRUCTURES, "core.field.megastructures").refers(EntityKind::Megastructure),
    list(keys::FLEET_PRESENCE, "core.field.fleets_present").refers(EntityKind::Fleet),
    list(keys::AMBIENT_OBJECT, "core.field.ambient_objects"),
    block(keys::FLAGS, "core.field.flags"),
    number(keys::INNER_RADIUS, "core.field.inner_radius"),
    number(keys::OUTER_RADIUS, "core.field.outer_radius"),
    number(keys::INDEX, "core.field.index").computed(),
    number(keys::STORM, "core.field.storm").computed(),
];

const PLANET: &[Field] = &[
    block(keys::NAME, "core.field.name"),
    enumeration(keys::PLANET_CLASS, "core.field.class", "planet_class"),
    number(keys::PLANET_SIZE, "core.field.size"),
    block(keys::COORDINATE, "core.field.position"),
    number(keys::ORBIT, "core.field.orbit"),
    reference(keys::OWNER, "core.field.owner", EntityKind::Country),
    reference(
        keys::CONTROLLER,
        "core.field.controller",
        EntityKind::Country,
    ),
    reference(keys::COLONY, "core.field.colony", EntityKind::Colony),
    reference(keys::MOON_OF, "core.field.moon_of", EntityKind::Planet),
    reference(
        keys::SURVEYED_BY,
        "core.field.surveyed_by",
        EntityKind::Country,
    ),
    reference(
        keys::SHIPCLASS_ORBITAL_STATION,
        "core.field.orbital_station",
        EntityKind::Fleet,
    ),
    date(keys::COLONIZE_DATE, "core.field.colonised"),
    date(keys::LAST_BOMBARDMENT, "core.field.last_bombardment").computed(),
    list(keys::DEPOSITS, "core.field.deposits").refers(EntityKind::Deposit),
    list(keys::PLANET_ORBITALS, "core.field.orbitals"),
    block(keys::TIMED_MODIFIER, "core.field.timed_modifier"),
    block(keys::FLAGS, "core.field.flags"),
    number(keys::BUILD_QUEUE, "core.field.build_queue").computed(),
    number(keys::ENTITY, "core.field.entity").computed(),
];

const FLEET: &[Field] = &[
    block(keys::NAME, "core.field.name"),
    list(keys::SHIPS, "core.field.ships").refers(EntityKind::Ship),
    enumeration(keys::SHIP_CLASS, "core.field.ship_class", "ship_size"),
    number(keys::MILITARY_POWER, "core.field.military_power").computed(),
    number(keys::HIT_POINTS, "core.field.hit_points").computed(),
    text(keys::FLEET_STANCE, "core.field.stance"),
    text(keys::GROUND_SUPPORT_STANCE, "core.field.ground_support"),
    block(keys::CURRENT_ORDER, "core.field.order"),
    block(keys::MIA_FROM, "core.field.missing_in_action_from"),
    block(keys::COMBAT, "core.field.combat"),
    block(keys::MOVEMENT_MANAGER, "core.field.movement"),
    number(keys::CACHED_DISABLED_SHIPS, "core.field.disabled_ships").computed(),
    block(keys::FLAGS, "core.field.flags"),
];

const STARBASE: &[Field] = &[
    enumeration(keys::LEVEL, "core.field.level", "starbase_level"),
    enumeration(keys::TYPE, "core.field.type", "starbase_type"),
    reference(keys::STATION, "core.field.station", EntityKind::Ship),
    reference(keys::OWNER, "core.field.owner", EntityKind::Country),
    block(keys::MODULES, "core.field.modules"),
    block(keys::BUILDINGS, "core.field.buildings"),
    block(keys::ORBITALS, "core.field.orbitals"),
    block(keys::SHIP_DESIGN_IMPLEMENTATION, "core.field.design"),
    text(keys::CONSTRUCTION_TYPE, "core.field.construction"),
    number(keys::BUILD_QUEUE, "core.field.build_queue").computed(),
    number(keys::SHIPYARD_BUILD_QUEUE, "core.field.shipyard_queue").computed(),
];

const MEGASTRUCTURE: &[Field] = &[
    enumeration(keys::TYPE, "core.field.type", "megastructure"),
    block(keys::COORDINATE, "core.field.position"),
    reference(keys::OWNER, "core.field.owner", EntityKind::Country),
    reference(keys::PLANET, "core.field.orbits", EntityKind::Planet),
    number(keys::BYPASS, "core.field.bypass"),
    block(keys::ORBITALS, "core.field.orbitals"),
    number(keys::DISMANTLE_PROGRESS, "core.field.dismantle_progress")
        .computed()
        .units("%"),
    date(keys::DISMANTLE_FINISH_DATE, "core.field.dismantled_on").computed(),
    number(keys::BUILD_QUEUE, "core.field.build_queue").computed(),
];

const WORMHOLE: &[Field] = &[
    block(keys::COORDINATE, "core.field.position"),
    number(keys::BYPASS, "core.field.bypass"),
];
