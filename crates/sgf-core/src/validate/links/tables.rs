//! The tables of a save, whose rows other places name by id.

use strum::{EnumIter, IntoEnumIterator};

use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::projections::galaxy::ProjectionError;
use crate::scan::Index;

/// A block of rows, each under its id.
#[derive(Clone, Copy, Debug, EnumIter, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Table {
    Agreement,
    AmbientObject,
    Army,
    Asset,
    Building,
    Bypass,
    /// The planet before 4.0, whose saves have no `colony` table.
    Colony,
    CouncilPosition,
    Country,
    Debris,
    Deposit,
    Design,
    District,
    Exhibit,
    Federation,
    FirstContact,
    Fleet,
    FleetTemplate,
    Focus,
    Ideology,
    Leader,
    Megastructure,
    Missile,
    Mission,
    Operation,
    OrbitalLine,
    PatronRelation,
    Planet,
    Pop,
    PopFaction,
    PopGroup,
    PopJob,
    PsionicAura,
    Queue,
    QueueItem,
    Resolution,
    Rift,
    Sector,
    Ship,
    Site,
    Situation,
    Species,
    SpyNetwork,
    Starbase,
    Storm,
    StormField,
    StrikeCraft,
    System,
    TradeRoute,
    Truce,
    War,
    WaystationNetwork,
    Wormhole,
    Zone,
    ZoneSlot,
}

impl Table {
    /// Where its rows stand: `planets/planet`.
    pub const fn path(self) -> &'static str {
        match self {
            Self::Agreement => "agreements/agreements",
            Self::AmbientObject => "ambient_object",
            Self::Army => "army",
            Self::Asset => "espionage_assets",
            Self::Building => "buildings",
            Self::Bypass => "bypasses",
            Self::Colony => "colony",
            Self::CouncilPosition => "council_positions/council_positions",
            Self::Country => "country",
            Self::Debris => "debris",
            Self::Deposit => "deposit",
            Self::Design => "ship_design",
            Self::District => "districts",
            Self::Exhibit => "exhibits",
            Self::Federation => "federation",
            Self::FirstContact => "first_contacts/contacts",
            Self::Fleet => "fleet",
            Self::FleetTemplate => "fleet_template",
            Self::Focus => "focus_cards",
            Self::Ideology => "ideologies/ideologies",
            Self::Leader => "leaders",
            Self::Megastructure => "megastructures",
            Self::Missile => "missile",
            Self::Mission => "missions",
            Self::Operation => "espionage_operations/operations",
            Self::OrbitalLine => "orbital_line",
            Self::PatronRelation => "patron_relations",
            Self::Planet => "planets/planet",
            Self::Pop => "pop",
            Self::PopFaction => "pop_factions",
            Self::PopGroup => "pop_groups",
            Self::PopJob => "pop_jobs",
            Self::PsionicAura => "psionic_auras/psionic_auras",
            Self::Queue => "construction/queue_mgr/queues",
            Self::QueueItem => "construction/item_mgr/items",
            Self::Resolution => "resolution",
            Self::Rift => "astral_rifts/rifts",
            Self::Sector => "sectors",
            Self::Ship => "ships",
            Self::Site => "archaeological_sites/sites",
            Self::Situation => "situations/situations",
            Self::Species => "species_db",
            Self::SpyNetwork => "spy_networks",
            Self::Starbase => "starbase_mgr/starbases",
            Self::Storm => "storms/storms",
            Self::StormField => "storm_influence_fields/storm_influence_fields",
            Self::StrikeCraft => "strike_craft",
            Self::System => "galactic_object",
            Self::TradeRoute => "trade_routes",
            Self::Truce => "truce",
            Self::War => "war",
            Self::WaystationNetwork => "waystation_networks",
            Self::Wormhole => "natural_wormholes",
            Self::Zone => "zones",
            Self::ZoneSlot => "zone_slots",
        }
    }

    pub fn all() -> impl Iterator<Item = Self> {
        Self::iter()
    }

    /// The top-level section its rows stand in: `planets`.
    pub(crate) fn section(self) -> &'static str {
        let path = self.path();
        path.split_once('/').map_or(path, |(section, _)| section)
    }

    /// The block its rows stand in and the one that block stands in, `("planets", "planet")`;
    /// `None` when the rows stand in a top-level section.
    pub(crate) fn inner(self) -> Option<(&'static str, &'static str)> {
        let (above, key) = self.path().rsplit_once('/')?;
        Some((above.rsplit('/').next().unwrap_or(above), key))
    }

    /// The index the rows a save was opened with stand in, and the key they stand under; `None`
    /// when the save has no block that holds them.
    pub(crate) fn loaded(
        self,
        doc: &Document,
    ) -> Result<Option<(&Index, &'static str)>, ProjectionError> {
        Ok(match self.inner() {
            None => Some((doc.index(), self.section())),
            Some((above, key)) => doc.inner_index(above)?.map(|index| (index, key)),
        })
    }

    /// The table whose rows an op writes in the top-level section `key`: of the two in
    /// `construction`, the queues.
    pub(crate) fn in_section(key: &str) -> Option<Self> {
        Self::iter().find(|table| table.section() == key)
    }

    pub(super) fn at(path: &str) -> Option<Self> {
        Self::iter().find(|table| table.path() == path)
    }

    /// Whether `path` is a block that holds a table further in.
    pub(super) fn is_above(path: &str) -> bool {
        Self::iter().any(|table| {
            (table.path().strip_prefix(path)).is_some_and(|rest| rest.starts_with('/'))
        })
    }
}

impl From<EntityKind> for Table {
    fn from(kind: EntityKind) -> Self {
        match kind {
            EntityKind::System => Self::System,
            EntityKind::Planet => Self::Planet,
            EntityKind::Colony => Self::Colony,
            EntityKind::Fleet => Self::Fleet,
            EntityKind::Ship => Self::Ship,
            EntityKind::Starbase => Self::Starbase,
            EntityKind::Megastructure => Self::Megastructure,
            EntityKind::Country => Self::Country,
            EntityKind::PopGroup => Self::PopGroup,
            EntityKind::Sector => Self::Sector,
            EntityKind::Deposit => Self::Deposit,
            EntityKind::Wormhole => Self::Wormhole,
            EntityKind::Leader => Self::Leader,
            EntityKind::Species => Self::Species,
        }
    }
}

/// Several tables, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tables(u64);

impl Tables {
    pub const ALL: Self = Self(u64::MAX);

    pub const fn of(tables: &[Table]) -> Self {
        let mut bits = 0;
        let mut at = 0;
        while at < tables.len() {
            bits |= 1 << tables[at] as u64;
            at += 1;
        }
        Self(bits)
    }

    pub const fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub const fn has(self, table: Table) -> bool {
        self.0 & (1 << table as u64) != 0
    }

    pub fn iter(self) -> impl Iterator<Item = Table> {
        Table::all().filter(move |&table| self.has(table))
    }
}
