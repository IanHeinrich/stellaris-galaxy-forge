use super::Session;
use crate::format::save::read::{
    body_specs, keep_system, megastructures, pre_ftl, ring_world_clearing,
};
use crate::format::save::write::bodies::{copy_bodies, move_planet};
use crate::format::save::write::map::{add_system, add_systems, wormhole_pair};
use crate::format::save::write::megastructures::{add_megastructure, add_ring_world};
use crate::format::save::{alloc, event_targets, planet_entity, planet_system, site};
use crate::message::Message;
use crate::ops::{
    BodyMarks, EventTargetOf, LaneEnd, MegastructureDismantle, NewBody, NewRingWorld, Op, OpError,
    SystemAdd,
};
use crate::saved_system::{Kept, LayoutFlags};
use crate::views::details::ConstructionSite;
use crate::views::{OrbitPlacement, PlanetMoveCheck, PlanetMoveTargets, RingWorldClearing};

/// The queries only a save answers, over its megastructure rows, construction sites, ring
/// worlds and planets. [`Session::save`] hands them out.
#[derive(Clone, Copy)]
pub struct SaveQueries<'s> {
    session: &'s Session,
}

/// A save megastructure row's type, its system, the body it is tied to and its owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MegastructureStanding {
    pub kind: String,
    pub system: u32,
    pub body: Option<u32>,
    pub owner: Option<u32>,
}

impl Session {
    /// The save-only queries, for `query`, the key of what the caller asks them for, such as
    /// `errors.doing.copy_planets`; refused once for a document that is not a save, naming
    /// `query` and the kind, and for a save before Stellaris 4.0.
    pub fn save(&self, query: &'static str) -> Result<SaveQueries<'_>, OpError> {
        self.format().save_queries(&self.doc, query)?;
        Ok(SaveQueries { session: self })
    }
}

impl SaveQueries<'_> {
    /// The `type` of save megastructure row `id` as it stands now; `None` when the document
    /// holds no such row.
    pub fn megastructure_kind(&self, id: u32) -> Option<String> {
        megastructures::read(&self.session.doc, id)
            .ok()
            .flatten()
            .map(|tied| tied.kind)
    }

    /// Where save megastructure row `id` stands and who owns it; `None` when the document holds
    /// no such row or the row names no system.
    pub fn megastructure_standing(&self, id: u32) -> Option<MegastructureStanding> {
        let tied = megastructures::read(&self.session.doc, id).ok()??;
        let graph = &self.session.graph;
        Some(MegastructureStanding {
            kind: tied.kind,
            system: tied.system?,
            body: tied.planet,
            owner: graph.megastructure_owner(tied.system, tied.owner),
        })
    }

    /// The types of save megastructure row `id`, of the other rows on its body and of those on
    /// body `onto`, each once: those whose marks an op that takes the row off its body, or moves
    /// it onto `onto`, reads. Empty when the document holds no such row.
    pub fn megastructure_types_around(&self, id: u32, onto: Option<u32>) -> Vec<String> {
        let doc = &self.session.doc;
        let Ok(Some(tied)) = megastructures::read(doc, id) else {
            return Vec::new();
        };
        let mut kinds = vec![tied.kind];
        for body in tied.planet.into_iter().chain(onto) {
            let on = megastructures::typed_rows_on(doc, body).unwrap_or_default();
            for (_, kind) in on {
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
        }
        kinds
    }

    /// The types of save megastructure row `id`, of the other rows on its body, in its system
    /// and of its owner, each once: those whose marks [`Op::SetMegastructureType`] reads. Empty
    /// when the document holds no such row.
    pub fn megastructure_types_sharing(&self, id: u32) -> Vec<String> {
        let doc = &self.session.doc;
        let Ok(Some(tied)) = megastructures::read(doc, id) else {
            return Vec::new();
        };
        let mut kinds = self.megastructure_types_around(id, None);
        let graph = &self.session.graph;
        let held = graph.megastructure_owner(tied.system, tied.owner);
        let sharing = megastructures::typed_rows_where(doc, |origin, owner| {
            (origin.is_some() && origin == tied.system)
                || (held.is_some() && graph.megastructure_owner(origin, owner) == held)
        })
        .unwrap_or_default();
        for (_, kind) in sharing {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        kinds
    }

    /// Whether save body `body` takes an orbital: it has none yet, as the game keeps one orbital
    /// to a body. [`Op::AddHabitat`] writes a restored complex's orbital only then, and
    /// [`Op::AddMegastructure`] refuses a second.
    pub fn takes_orbital(&self, body: u32) -> Result<bool, OpError> {
        megastructures::body_takes_orbital(&self.session.doc, body)
    }

    /// The planet the capital of save country `country` stands on; `None` when the country has no
    /// capital the save holds, or it is aboard a ship.
    pub fn capital_planet(&self, country: u32) -> Result<Option<u32>, OpError> {
        pre_ftl::capital_planet(&self.session.doc, country)
    }

    /// Whether save country `country` has the situation that moves a pre-FTL civilisation to its
    /// next age.
    pub fn progresses(&self, country: u32) -> Result<bool, OpError> {
        pre_ftl::progresses(&self.session.doc, country)
    }

    /// Save system `system` as a megastructure's construction scripts look at it.
    pub fn construction_site(&self, system: u32) -> Result<ConstructionSite, OpError> {
        site::read(self.session, system)
    }

    /// What the [`Op::Batch`] that adds megastructure `shown`, as the install names it, at
    /// save planet `body` and changes the planet as the megastructure's build does, says in
    /// the undo list: "Added the Yggdrasil Orchid at Gas Giant Beta #6 and made it a Food
    /// Giant, removing its 3 moons". `class` is the new class as the install names it, and
    /// `size` the new size; each is `None` when it stays. `moons` is how many of the planet's
    /// moons the batch deletes.
    pub fn megastructure_planet_change_description(
        &self,
        shown: &str,
        body: u32,
        class: Option<&str>,
        size: Option<u32>,
        moons: usize,
    ) -> Result<Message, OpError> {
        add_megastructure::planet_change_description(self.session, shown, body, class, size, moons)
    }

    /// What clearing save system `system` for a ring world takes, as the game's frame
    /// clears it: every body that is not a star, with the colonies on them, and every belt.
    pub fn ring_world_clearing(&self, system: u32) -> Result<RingWorldClearing, OpError> {
        ring_world_clearing::clearing(self.session, system)
    }

    /// The op that adds `ring` round save system `system`'s star for `owner`: one
    /// [`Op::AddRingWorld`], or with `clear` a batch that first deletes every body that is
    /// not a star with [`Op::DeleteBody`], moons first, and every belt with
    /// [`Op::RemoveBelt`], as [`Self::ring_world_clearing`] lists them. Clearing a body a
    /// starbase orbits is refused.
    pub fn ring_world_op(
        &self,
        system: u32,
        owner: Option<u32>,
        ring: NewRingWorld,
        clear: bool,
    ) -> Result<Op, OpError> {
        add_ring_world::add_op(self.session, system, owner, ring, clear)
    }

    /// The op that adds `systems` to the save, the one way a save takes new systems: an
    /// [`Op::AddSystemFromSpec`] per system, the `j`th taking the next system id plus `j` and its
    /// spec's own lanes dropped; then each system's extras, its anomalies, dig sites, habitats and
    /// megastructures, orbit lines and inner radius only with `extras` and its global event targets
    /// whatever it says, leaving out a target whose name the save already holds; then one
    /// [`Op::AddLanePairs`] laying `lanes` between new and held systems. The extras name the ids
    /// the new bodies take. It is one [`Op::Batch`] described as `description`, or by what it adds
    /// when that is `None`, and then a lone system with nothing beside it is its add alone. Refused
    /// before any op is built when there are none or more than [`crate::ops::BULK_ADD_CAP`], when
    /// one stands on the point of another system or of a new one before it, and when a lane end
    /// names no system.
    pub fn add_systems_op(
        &self,
        systems: Vec<SystemAdd>,
        lanes: &[(LaneEnd, LaneEnd)],
        extras: bool,
        description: Option<Message>,
    ) -> Result<Op, OpError> {
        add_systems::add_op(self.session, systems, lanes, extras, description)
    }

    /// Why [`Self::add_systems_op`] would refuse the place of each of `points`, systems added
    /// together in that order, or `None` for each place it takes: the point of another system
    /// or one of `points` before it, or one outside the galaxy.
    pub fn place_refusals(&self, points: &[(f64, f64)]) -> Result<Vec<Option<OpError>>, OpError> {
        let s = self.session;
        let first = alloc::next_system(&s.doc)?;
        Ok(add_system::place_refusals(&s.graph, first, points))
    }

    /// Whether the save holds a global event target named `name`, which an add of a system
    /// whose script saves it leaves to the one there.
    pub fn holds_event_target(&self, name: &str) -> bool {
        event_targets::find(&self.session.doc, name).is_some()
    }

    /// The system the global event target named `name` stands in: the one it names, or that of
    /// the body it names. `None` for a target of another kind, or that the save doesn't hold.
    pub fn event_target_system(&self, name: &str) -> Option<u32> {
        let doc = &self.session.doc;
        match event_targets::find(doc, name)?.1.target? {
            EventTargetOf::System { system } => Some(system),
            EventTargetOf::Body { body } => {
                let (node, src) = planet_entity(doc, body).ok()?;
                planet_system(&node, src, body).ok()
            }
            EventTargetOf::Country { .. } => None,
        }
    }

    /// Where the save planets `planets` may move together, and which of them cannot move.
    pub fn planet_move_targets(&self, planets: &[u32]) -> PlanetMoveTargets {
        move_planet::targets(self.session, planets)
    }

    /// The op that moves `planets` to system `to`: one [`Op::MoveBodyToSystem`] per planet
    /// [`Self::planet_move_targets`] keeps, in order, the first at `at` when given, batched
    /// when there are several. Refused when it keeps none.
    pub fn planet_move_op(
        &self,
        planets: &[u32],
        to: u32,
        at: Option<OrbitPlacement>,
    ) -> Result<Op, OpError> {
        move_planet::move_op(self.session, planets, to, at)
    }

    /// Why [`Self::planet_move_op`] would be refused, or else the colonies and stations it
    /// takes into another country's system. Nothing is written: each move is planned
    /// against the session and dropped.
    pub fn planet_move_check(
        &self,
        planets: &[u32],
        to: u32,
        at: Option<OrbitPlacement>,
    ) -> PlanetMoveCheck {
        move_planet::check(self.session, planets, to, at)
    }

    /// The save bodies `bodies` as specs that [`Self::paste_bodies_op`] writes back, in any
    /// save: a moon whose planet is among them goes with its planet, a moon alone becomes a
    /// planet, and each planet carries its moons placed about it. A numbered name is left
    /// for the paste to number again. Refused for a star, a body with a megastructure on or
    /// around it or a moon that has one, a ring world segment, and a save before Stellaris 4.0.
    pub fn copy_bodies(&self, bodies: &[u32]) -> Result<Vec<NewBody>, OpError> {
        body_specs::copy(self.session, bodies)
    }

    /// Everything of system `system` an add can write again, as it stands with the unsaved edits,
    /// and a count of what is left behind. The megastructures of the types `carried` holds are
    /// kept, but for one with a name built from neither its body's nor the system's, on a body left
    /// behind, or with a bypass [`Op::AddMegastructure`](crate::ops::Op::AddMegastructure) refuses,
    /// each with the modifiers it left on the system. The modifiers and deposits `gone` lists,
    /// which the megastructures left behind put on its bodies, are left off them; its variables are
    /// not read. Of the flags of the system and its bodies, only those `flags` lists are kept, and
    /// those a kept megastructure left on the system. Its habitats are kept without their colonies,
    /// but for one round a body left behind, and so are the sections of a ring world, with what
    /// `flags` says a ring world sets. Refused when the body at the system's centre can't be
    /// written again.
    pub fn keep_system(
        &self,
        system: u32,
        gone: &MegastructureDismantle,
        flags: &LayoutFlags,
        carried: &BodyMarks,
    ) -> Result<Kept, OpError> {
        keep_system::keep(self.session, system, gone, flags, carried)
    }

    /// The op that pastes `copies` into system `system`: one [`Op::AddBody`] per copy,
    /// batched when there are several. With `at`, the first copy goes there and each next one
    /// follows outward at the same angle, past the one before and both their moons by the
    /// system's usual gap. Without it, each takes the next free orbit past the system's
    /// reach at 0°.
    pub fn paste_bodies_op(
        &self,
        system: u32,
        copies: &[NewBody],
        at: Option<OrbitPlacement>,
    ) -> Result<Op, OpError> {
        copy_bodies::paste_op(self.session, system, copies, at)
    }

    /// The op that writes the wormhole pair between systems `a` and `b` again at fresh ids,
    /// for a pair an editor before 0.27.4 numbered beside a bypass the game wrote: see
    /// [`crate::validate::IssueCode::BypassSlotShared`]. Refused for a pair whose ids the
    /// game does not share.
    pub fn renumber_wormhole_op(&self, a: u32, b: u32) -> Result<Op, OpError> {
        wormhole_pair::renumber_op(self.session, a, b)
    }
}
