//! What the open document supports.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::document::Document;
use crate::format;
use crate::ops::FlagHolder;

/// What the open document supports, so the app shows only the layers, tabs and ops it
/// can answer for. Each format fills it, and the app reads these flags, not the kind. The
/// default supports nothing, so a format names only what it has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Capabilities {
    /// Countries: the owners layer, the empire colouring and the owner fields.
    pub empires: bool,
    /// Planets, stations and fleets: the details projection and the inspector's tabs.
    pub details: bool,
    /// The pages of systems and planets show colonies and their pops, which bodies are moons,
    /// rings, and which fleets are military. A save from before 4.0 has them, and they aren't
    /// read.
    pub colonies: bool,
    /// Lanes carry a `length`, so the length ops and the stale-lane marks apply.
    pub lane_lengths: bool,
    pub nebulae: bool,
    /// A nebula's members can be made turbulent or calm.
    pub nebula_turbulence: bool,
    pub bypasses: bool,
    /// Points of interest: initializers, flags and the countries standing in a system.
    pub special: bool,
    /// Systems carry the precursor flags galaxy generation sets: the precursors layer.
    pub precursors: bool,
    /// The scenario's system statements: any system added, removed, named and given an
    /// initializer, so the paint and erase brushes, spawn points, marauder clans and the
    /// day-one layers. The game runs those systems' initializers itself when it makes the
    /// galaxy, their `spawn_system`s among them, so a system goes in as a statement naming
    /// its initializer.
    pub create_systems: bool,
    /// Waystations and the waylines the game derives between them.
    pub waylines: bool,
    /// Systems can be added to the save, and the ones added this session rerolled, renamed
    /// and deleted.
    pub added_systems: bool,
    /// A system the document held when it was opened can be deleted.
    pub delete_systems: bool,
    /// An owned system can be handed to another empire.
    pub set_system_owner: bool,
    /// The date can be moved, and every dated value with it.
    pub set_date: bool,
    /// A fleet can be moved, within its system or to another, and deleted.
    pub edit_fleets: bool,
    /// An empire's leaders can be hired, added, dismissed and moved to another empire.
    pub leader_roster: bool,
    /// A pre-FTL civilisation can be moved to another age.
    pub pre_ftl_ages: bool,
    /// A pre-FTL civilisation can be taken out of the galaxy.
    pub remove_pre_ftl: bool,
    /// Systems can be added many at once, a shape's as one step: a scenario's as statements,
    /// a 4.x save's rolled together.
    pub bulk_add_systems: bool,
    /// A body's star class, planet size, name and landscape can be changed.
    pub bodies: bool,
    /// A planet's deposits can be added and removed.
    pub deposits: bool,
    /// A body's orbit, what it orbits and its ring, a system's belts and its inner radius can
    /// be changed.
    pub geometry: bool,
    /// An empire's map colours can be changed.
    pub map_colors: bool,
    /// The L-Gate's outcome can be read and set.
    pub lgate: bool,
    /// An edit can be mirrored across the galaxy's centre.
    pub symmetry: bool,
    /// A natural wormhole pair can be added between two systems and taken out.
    pub wormhole_pairs: bool,
    /// A system's height above or below the galactic plane can be changed.
    pub system_heights: bool,
    /// Planets can be selected in the system view and moved into another system.
    pub planet_moves: bool,
    /// A system's bodies are rolled from its initializer, not read from the document: the
    /// system view rolls them and a body opens the rolled body's page.
    pub rolled_layout: bool,
    /// Planets and moons can be added to a system.
    pub add_bodies: bool,
    /// A planet or moon can be deleted, and a colony removed from it.
    pub remove_bodies: bool,
    /// Megastructures and starbases stand where the system view can draw them: the
    /// Megastructures and starbases switch.
    pub structures: bool,
    /// A megastructure can be deleted.
    pub remove_megastructures: bool,
    /// A planet's class and model can be changed.
    pub planet_classes: bool,
    /// A planet's timed modifiers and features can be added and removed.
    pub modifiers: bool,
    /// A body's anomaly can be added and removed.
    pub anomalies: bool,
    /// A planet's dig site can be added and removed.
    pub dig_sites: bool,
    /// A body can be surveyed for a country, and its survey taken off again.
    pub surveys: bool,
    /// Systems can be revealed to a country.
    pub reveal_systems: bool,
    /// A leader's traits can be added and removed.
    pub leader_traits: bool,
    /// A species' traits can be added and removed.
    pub species_traits: bool,
    /// A system's orbit lines can be added and removed.
    pub orbit_lines: bool,
    /// What adding a megastructure to a system writes, if anything.
    pub add_megastructures: MegastructureAdds,
    /// The ruins and ambient objects a system's `effect` block places, in the shapes the
    /// editor writes, can be moved.
    pub place_structures: bool,
    /// An ambient object can be placed in a system's `effect` block, and one the editor
    /// writes moved and taken out.
    pub ambient_objects: bool,
    /// A system's modifier can be added to its `effect` block and taken out.
    pub system_modifiers: bool,
    /// Any system can be renamed from its header.
    pub rename_systems: bool,
    /// The document has a header of its own: the galaxy's name, sizes and core radius.
    pub header: bool,
    /// The document is a scenario a new game can start from, so Prepare can choose its seats,
    /// fallen empires and marauders and write them in one batch.
    pub prepare: bool,
    /// Several bodies selected together can be edited at once, as the system view's
    /// selection offers. Each field still asks its own capability: a 3.x save has this with
    /// `planet_classes` and `modifiers` off.
    pub edit_bodies: bool,
    /// Empires are seated by the scripts the systems name: the territories, day-one claims
    /// and marauder clans the game data resolves.
    pub scripted_owners: bool,
    /// Systems name the initializers and scripts that generate them: the initializer
    /// labels, the scripts tab and the initializer a system opens.
    pub scripts: bool,
    /// The document is a text file of its own, so an editor can open it: a scenario script,
    /// not a save's archive.
    pub text_file: bool,
    /// The game writes this file itself, as it does a save, so a running game can save over it.
    pub game_writes: bool,
    /// The document can be exported as a scenario script.
    pub export: bool,
    /// The levels whose flags can be added and removed.
    pub flags: FlagLevels,
}

/// The levels of a document whose flags [`crate::ops::Op::AddFlag`] and
/// [`crate::ops::Op::RemoveFlag`] take.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlagLevels {
    /// The save's global flags.
    pub galaxy: bool,
    pub system: bool,
    pub body: bool,
    pub country: bool,
}

impl FlagLevels {
    /// Every level.
    pub const ALL: Self = Self {
        galaxy: true,
        system: true,
        body: true,
        country: true,
    };

    /// Whether the flags of `holder` can be edited.
    pub fn takes(self, holder: FlagHolder) -> bool {
        match holder {
            FlagHolder::Galaxy => self.galaxy,
            FlagHolder::System { .. } => self.system,
            FlagHolder::Body { .. } => self.body,
            FlagHolder::Country { .. } => self.country,
        }
    }
}

/// What the system view's Add megastructure writes in a kind of document.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MegastructureAdds {
    /// Nothing: the document takes no added megastructure.
    #[default]
    None,
    /// A finished `megastructures` row of any type, a habitat or a whole ring world, which
    /// can be taken out again, as a save writes them.
    Rows,
    /// A ruin with no owner in a system's `effect` block, on its main star or at a point,
    /// which can be taken out again, as a scenario writes one.
    Ruins,
}

impl Capabilities {
    pub fn of(doc: &Document) -> Self {
        format::of(doc.kind()).capabilities(doc)
    }
}
