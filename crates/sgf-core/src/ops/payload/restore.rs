//! The save tables a refusal names.

use crate::message::Message;

/// A save's tables of entities by id, and the sections an op writes whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SavedTable {
    System,
    Planet,
    Country,
    Colony,
    PopGroup,
    PopJob,
    District,
    /// `zone_slots`, which a district names its zones through from 4.6.
    ZoneSlot,
    Zone,
    Building,
    Army,
    Starbase,
    Fleet,
    Ship,
    /// `construction.queue_mgr.queues`.
    ConstructionQueue,
    /// `construction.item_mgr.items`.
    ConstructionItem,
    Megastructure,
    /// `leaders`.
    Leader,
    /// `council_positions.council_positions`.
    CouncilPosition,
    /// `situations.situations`.
    Situation,
    /// `spy_networks`.
    SpyNetwork,
    /// `archaeological_sites.sites`.
    DigSite,
    /// `storms.storms`.
    Storm,
    /// `psionic_auras.psionic_auras`.
    PsionicAura,
    /// `astral_rifts.rifts`.
    AstralRift,
    /// `waystation_networks`.
    WaystationNetwork,
    /// `fleet_template`.
    FleetTemplate,
    /// `federation`.
    Federation,
    /// `first_contacts.contacts`.
    FirstContact,
    /// `patron_relations`.
    PatronRelation,
    /// The whole top-level `galactic_community` statement, with id 0.
    GalacticCommunity,
    /// The whole top-level `saved_leaders` statement, with id 0.
    SavedLeaders,
    /// `ideologies.ideologies`.
    Ideology,
    /// `species_db`.
    Species,
}

impl SavedTable {
    /// What a refusal calls entity `id` of this table: `planet 42`, or for one the player never
    /// meets, its id and the table's name.
    pub(crate) fn message(self, id: u32) -> Message {
        let key = match self {
            Self::System => "core.entity.system",
            Self::Planet => "core.entity.planet",
            Self::Country => "core.entity.country",
            Self::Colony => "core.entity.colony",
            Self::PopGroup => "core.entity.pop_group",
            Self::Starbase => "core.entity.starbase",
            Self::Fleet => "core.entity.fleet",
            Self::Ship => "core.entity.ship",
            Self::Megastructure => "core.entity.megastructure",
            Self::Leader => "core.entity.leader",
            _ => {
                return Message::new("errors.what_found.table_entry")
                    .arg("table", format!("{self:?}"))
                    .arg("id", id.to_string());
            }
        };
        Message::new(key).arg("id", id.to_string())
    }
}
