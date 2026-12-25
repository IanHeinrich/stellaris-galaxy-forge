//! The `.sav` side of the seam: how a save is projected, written and saved.

mod abundance;
pub(crate) mod added;
pub(crate) mod alloc;
pub mod details;
pub(crate) mod dig_sites;
pub(crate) mod event_chains;
pub(crate) mod event_targets;
pub(crate) mod galaxy;
pub(crate) mod orbital_lines;
pub(crate) mod pending_events;
pub(crate) mod planet_extras;
pub(crate) mod read_spec;
pub mod ring_world;
pub mod site;
pub mod system_spec;
pub(crate) mod write;

pub use galaxy::KALEIDOSCOPE_FLAG;
pub use galaxy::lgate::{OPENED_FLAG, flags_of};
pub use galaxy::systems::NEBULA_MODIFIERS;
pub use write::add_habitat::{HABITAT, HAS_HABITAT, ORBITAL_TYPES};
pub use write::delete_system::SHROUD_TUNNEL;
pub use write::dig_site::DISCOVERY_DAYS;
pub use write::galaxy_setting::{OLD_SCALING_OFF, SETTING_WORDS, SETTING_WORDS_SINCE, START_YEAR};
pub use write::game_tables::{
    CALM_KINDS, CLASS_A, FIRST_CONTACT, OCEAN_PARADISE, TURBULENT_KINDS, turbulent_of,
};
pub use write::megastructure_links::{BODY_FLAGS, BYPASS_KINDS, DELETED_BYPASS_KINDS, HALL_FLAGS};
pub use write::outpost::OUTPOST_SIZE;
pub use write::system_kept::CAPITAL_ARKSHIP;
pub use write::teardown::ORBITAL_RING_LEVEL;

use std::collections::BTreeSet;

use crate::archive::{self, Place, Written};
use crate::cst::{self, CstError, Node};
use crate::document::{self, Document, Review};
use crate::entity::views::EntityKind;
use crate::format::save::write::{
    add_body, add_habitat, add_megastructure, add_ring_world, add_system, anomaly, belts, bodies,
    bulk, delete_fleet, delete_megastructure, delete_pre_ftl, delete_ring_world, delete_system,
    deposits, dig_site, empire_name, event_target, flag, flags, galaxy_setting, government, gray,
    lanes, leader_edits, leader_roster, lgate, map_colors, move_fleet, move_megastructure,
    move_planet, move_system, nebula, paragon, planet_class, planet_entity, planet_landscape,
    planet_modifier, planet_ring, planet_size, pre_ftl_age, precursor, remove_planet,
    remove_system, rename_planet, rename_system, replace_system, restore, set_date,
    set_megastructure_type, spawned_planet, species_traits, star_class, stored_resources, surveys,
    swap_system, system_height, system_owner, visited, wormhole, wormhole_pair,
};
use crate::format::{self, Format};
use crate::keys;
use crate::message::Message;
use crate::ops::{BodyMarks, DetailsReach, Op, OpError, ParseAt, Plan, Planned, Subject};
use crate::overlay::Anchor;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError};
use crate::projections::read;
use crate::scan::{self, Index, ScanError, Value};
use crate::session::Session;
use crate::validate::{self, Issue, references, unfamiliar};
use crate::views::{Capabilities, DocumentKind, FlagLevels, MegastructureAdds, SaveMeta};

pub(crate) struct Save;

impl Format for Save {
    fn next_systems(
        &self,
        doc: &Document,
        _graph: &GalaxyGraph,
        n: usize,
    ) -> Result<Vec<u32>, OpError> {
        let first = crate::format::save::alloc::next_system(doc)?;
        Ok((first..).take(n).collect())
    }

    fn build_graph(&self, doc: &Document) -> Result<GalaxyGraph, ProjectionError> {
        GalaxyGraph::build(doc)
    }

    fn parse(&self, bytes: &[u8], base: usize) -> Result<Node, CstError> {
        cst::parse(bytes, base)
    }

    fn statement(&self, doc: &Document, subject: Subject) -> Result<Anchor, OpError> {
        match subject {
            Subject::System(id) => system_statement(doc, id).ok_or(OpError::UnknownSystem(id)),
            Subject::Planet { id, .. } => {
                planet_statement(doc, id)?.ok_or(OpError::UnknownPlanet(id))
            }
            Subject::Nebula(index) => doc
                .nebulae()
                .get(index)
                .copied()
                .ok_or(OpError::UnknownNebula(index)),
            Subject::Statement { anchor, .. }
            | Subject::Header(anchor)
            | Subject::Record(anchor) => Ok(anchor),
            Subject::Flags => doc
                .index()
                .section(keys::FLAGS)
                .map(|section| Anchor::Original(section.stmt))
                .ok_or(OpError::NoFlags),
            Subject::Settings => doc
                .index()
                .section(keys::GALAXY)
                .filter(|section| matches!(section.value, Value::Block { .. }))
                .map(|section| Anchor::Original(section.stmt))
                .ok_or(OpError::NoSettings),
            Subject::Country(id) => country_statement(doc, id),
        }
    }

    fn refresh(
        &self,
        doc: &mut Document,
        graph: &mut GalaxyGraph,
        touched: &[Subject],
        slots: &[Anchor],
    ) -> Result<Vec<Subject>, OpError> {
        let nebulae = touched.iter().any(|s| matches!(s, Subject::Nebula(_)));
        doc.refresh_save(slots, nebulae);
        let mut subjects = Vec::new();
        let mut bodies = BTreeSet::new();
        // A nebula goes on listing a deleted system, so which members it has follows both.
        let mut came_or_went = false;
        for &subject in touched {
            match subject {
                Subject::System(id) => {
                    let held = graph.systems.contains_key(&id);
                    let Some((root, buf)) = live_system(doc, id)? else {
                        graph.drop_system(id);
                        came_or_went |= held;
                        continue;
                    };
                    came_or_went |= !held;
                    // A system whose count of `planet` lines changed has its bodies read
                    // again: an undo of a removal brings back a system with none read yet,
                    // and a planet moved between systems leaves one list for another.
                    let listed = graph.systems.get(&id).map(|s| s.planet_count);
                    graph.refresh_system(id, &root, buf)?;
                    if graph.systems.get(&id).map(|s| s.planet_count) != listed {
                        bodies.insert(id);
                    }
                    let added = doc.added().get(EntityKind::System, id).is_some();
                    if let Some(system) = graph.systems.get_mut(&id) {
                        system.added = added;
                    }
                }
                Subject::Planet { system, .. } => {
                    bodies.insert(system);
                }
                Subject::Nebula(_) => {}
                Subject::Flags => {
                    let (flags, buf) = entity(doc, subject, self.statement(doc, subject)?)?;
                    graph.refresh_lgate(&flags, buf);
                }
                Subject::Settings => {
                    let (galaxy, buf) = entity(doc, subject, self.statement(doc, subject)?)?;
                    graph.refresh_settings(&galaxy, buf);
                }
                // A pre-FTL country goes with its homeworld's system as a tombstone, and an undo
                // brings it back.
                Subject::Country(id) => {
                    let anchor = self.statement(doc, subject)?;
                    match entity_at(doc, anchor)
                        .map_err(|e| subject.parse_error(e.offset, e.reason))?
                    {
                        Some((country, buf)) => {
                            subjects.extend(graph.refresh_country(doc, id, &country, buf)?);
                        }
                        None => graph.drop_country(id),
                    }
                }
                Subject::Statement { .. } | Subject::Header(_) | Subject::Record(_) => {}
            }
        }
        bodies.retain(|id| graph.systems.contains_key(id));
        for id in bodies {
            let subject = Subject::System(id);
            let (root, buf) = parsed_statement(doc, subject, self.statement(doc, subject)?)?;
            graph.refresh_bodies(id, &root, buf, doc)?;
        }
        if writes_bypasses(doc, touched) {
            graph.refresh_bypasses(doc)?;
        }
        if records_in(doc, touched, keys::WAYSTATION_NETWORKS)
            .next()
            .is_some()
        {
            graph.refresh_waystations(doc)?;
        }
        if nebulae || came_or_went {
            let before = graph.nebulae.clone();
            subjects.extend(graph.refresh_nebulae(doc)?.into_iter().map(Subject::System));
            let relisted = before.iter().zip(&graph.nebulae).enumerate();
            if !nebulae {
                subjects.extend(
                    relisted
                        .filter(|(_, (was, now))| was.systems != now.systems)
                        .map(|(index, _)| Subject::Nebula(index)),
                );
            }
        }
        subjects.extend(graph.refresh_owners(doc, touched)?);
        // A member's modifiers alone can change how turbulent its nebula reads, and the
        // map only takes the nebulae again when a subject names one.
        let turbulence = graph.refresh_turbulence();
        let moved: Vec<u32> = touched.iter().filter_map(|s| s.system()).collect();
        graph.refresh_stale(&moved);
        if !nebulae {
            subjects.extend(turbulence.into_iter().map(Subject::Nebula));
        }
        Ok(subjects)
    }

    fn write(&self, plan: &mut Plan, s: &Session, op: &Op) -> Result<Planned, OpError> {
        if op.reach().whole_entries {
            check_version(&s.doc)?;
        }
        match op {
            Op::MoveSystem { system, x, y } => move_system::plan(plan, s, *system, *x, *y),
            Op::AddLane { a, b, bridge } => lanes::plan_add(plan, s, *a, *b, *bridge),
            Op::AddLanes { from, to } => lanes::plan_add_many(plan, s, *from, to),
            Op::RemoveLane { a, b } => lanes::plan_remove(plan, s, *a, *b),
            Op::RemoveLanes { from, to } => lanes::plan_remove_many(plan, s, *from, to),
            Op::SetLaneLength { a, b, length } => lanes::plan_set_length(plan, s, *a, *b, *length),
            Op::IsolateSystem { system } => lanes::plan_isolate(plan, s, *system),
            Op::MoveSystems { moves } => bulk::plan_move_many(plan, s, moves),
            Op::SwapSystems { system, with } => swap_system::plan_swap(plan, s, *system, *with),
            Op::SetSystemOwner { system, country } => {
                system_owner::plan_set(plan, s, *system, *country)
            }
            Op::AddLanePairs { lanes } => bulk::plan_add_pairs(plan, s, lanes),
            Op::RemoveLanePairs { lanes } => bulk::plan_remove_pairs(plan, s, lanes),
            Op::IsolateSystems { systems } => bulk::plan_isolate_many(plan, s, systems),
            Op::SetLaneLengths { lanes } => bulk::plan_set_lengths(plan, s, lanes),
            Op::NormaliseLaneLength { a, b } => lanes::plan_normalise_length(plan, s, *a, *b),
            Op::NormaliseLaneLengths { systems } => bulk::plan_normalise_lengths(plan, s, systems),
            Op::MoveNebula { index, x, y } => nebula::plan_move(plan, s, *index, *x, *y),
            Op::AddNebula { x, y, radius, name } => {
                nebula::plan_add(plan, s, *x, *y, *radius, name.as_deref())
            }
            Op::RemoveNebula { index } => nebula::plan_remove(plan, s, *index),
            Op::SetNebulaRadius { index, radius } => {
                nebula::plan_set_radius(plan, s, *index, *radius)
            }
            Op::RenameNebula { index, name } => nebula::plan_set_name(plan, s, *index, name),
            Op::SetLGateOutcome { outcome } => lgate::plan_set_outcome(plan, s, *outcome),
            Op::SetGalaxySetting { setting } => galaxy_setting::plan_set(plan, s, setting),
            Op::RestoreGalaxySetting {
                description,
                key,
                text,
            } => galaxy_setting::plan_restore(plan, s, description, key, text.as_deref()),
            Op::AddFlag {
                holder,
                name,
                value,
            } => flags::plan_add(plan, s, *holder, name, value.clone()),
            Op::RemoveFlag { holder, name } => flags::plan_remove(plan, s, *holder, name),
            Op::AddPrecursor {
                country,
                precursor: key,
                name,
                body,
                start,
                restore,
            } => {
                let given = precursor::Precursor {
                    country: *country,
                    precursor: key,
                    name: name.as_deref(),
                    body: *body,
                    start,
                    marked: None,
                };
                precursor::plan_add(plan, s, &given, restore.as_ref())
            }
            Op::RemovePrecursor {
                country,
                precursor: key,
                name,
                body,
                start,
                marked,
            } => {
                let given = precursor::Precursor {
                    country: *country,
                    precursor: key,
                    name: name.as_deref(),
                    body: *body,
                    start,
                    marked: *marked,
                };
                precursor::plan_remove(plan, s, &given)
            }
            Op::SetStarClass {
                system,
                class,
                bodies,
            } => star_class::plan_set(plan, s, *system, class, bodies),
            Op::SetBodySize { body, size } => planet_size::plan_set(plan, s, *body, *size),
            Op::AddBodyModifier {
                body,
                modifier,
                days,
                feature,
                flags,
            } => {
                planet_modifier::plan_add(plan, s, *body, modifier, days, feature.as_deref(), flags)
            }
            Op::RemoveBodyModifier {
                body,
                modifier,
                feature,
                flags,
            } => planet_modifier::plan_remove(plan, s, *body, modifier, feature.as_deref(), flags),
            Op::AddAnomaly {
                body,
                category,
                found_by,
            } => anomaly::plan_add(plan, s, *body, category, found_by.as_deref()),
            Op::RemoveAnomaly { body } => anomaly::plan_remove(plan, s, *body),
            Op::SetSurveyed {
                country,
                body,
                surveyed,
                marks,
            } => surveys::plan_set(plan, s, *country, *body, *surveyed, *marks),
            Op::SetSurveyedBodies {
                country,
                bodies,
                surveyed,
            } => surveys::plan_set_many(plan, s, *country, bodies, *surveyed),
            Op::AddVisitedSystem { country, system } => {
                visited::plan_add(plan, s, *country, *system)
            }
            Op::AddVisitedSystems { country, systems } => {
                visited::plan_add_many(plan, s, *country, systems)
            }
            Op::RemoveVisitedSystem { country, system } => {
                visited::plan_remove(plan, s, *country, *system)
            }
            Op::SetDate { date } => set_date::plan_set(plan, s, *date),
            Op::SetEmpireMapColors { country, colors } => {
                map_colors::plan_set(plan, s, *country, colors.as_ref())
            }
            Op::SetEmpireFlag { country, flag } => flag::plan_set(plan, s, *country, flag),
            Op::RenameEmpire {
                country,
                name,
                value,
                custom_name,
            } => empire_name::plan_rename(plan, s, *country, name, value.as_deref(), *custom_name),
            Op::SetStoredResource {
                country,
                resource,
                amount,
                after,
            } => stored_resources::plan_set(plan, s, *country, resource, *amount, after),
            Op::SetLeaderLevel {
                leader,
                level,
                offer,
            } => leader_edits::plan_level(plan, s, *leader, *level, offer),
            Op::SetLeaderAge { leader, age } => leader_edits::plan_age(plan, s, *leader, *age),
            Op::RenameLeader { leader, name } => leader_edits::plan_rename(plan, s, *leader, name),
            Op::SetEmpireEthics { country, ethics } => {
                government::plan_ethics(plan, s, *country, ethics)
            }
            Op::AddCivic { country, civic } => government::plan_add_civic(plan, s, *country, civic),
            Op::RemoveCivic {
                country,
                civic,
                seat,
            } => government::plan_remove_civic(plan, s, *country, civic, seat.as_deref()),
            Op::AddLeaderTrait {
                leader,
                r#trait,
                replaces,
            } => leader_edits::plan_add_trait(plan, s, *leader, r#trait, replaces),
            Op::RemoveLeaderTrait { leader, r#trait } => {
                leader_edits::plan_remove_trait(plan, s, *leader, r#trait)
            }
            Op::AddSpeciesTrait { species, r#trait } => {
                species_traits::plan_add(plan, s, *species, r#trait)
            }
            Op::RemoveSpeciesTrait { species, r#trait } => {
                species_traits::plan_remove(plan, s, *species, r#trait)
            }
            Op::RecruitLeader { leader } => leader_roster::plan_recruit(plan, s, *leader),
            Op::AddLeader { country, leader } => leader_roster::plan_add(plan, s, *country, leader),
            Op::AddParagon { country, paragon } => paragon::plan_add(plan, s, *country, paragon),
            Op::AddGray { country } => gray::plan_add(plan, s, *country),
            Op::RemoveLeader { leader } => leader_roster::plan_remove(plan, s, *leader),
            Op::SetLeaderEmpire { leader, country } => {
                leader_roster::plan_set_empire(plan, s, *leader, *country)
            }
            Op::AddSystemFromSpec { spec } => add_system::plan_add(plan, s, spec),
            Op::AddDeposit { body, kind } => deposits::plan_add(plan, s, *body, kind),
            Op::RemoveDeposit { deposit } => deposits::plan_remove(plan, s, *deposit),
            Op::AddOrbitalLine {
                system,
                orbit,
                around,
                line,
                coordinate,
            } => write::orbital_lines::plan_add(
                plan,
                s,
                *system,
                *orbit,
                *around,
                *line,
                *coordinate,
            ),
            Op::RemoveOrbitalLine { system, line } => {
                write::orbital_lines::plan_remove(plan, s, *system, *line)
            }
            Op::AddDigSite {
                body,
                site_type,
                difficulty,
            } => dig_site::plan_add(plan, s, *body, site_type, *difficulty),
            Op::RemoveDigSite { site } => dig_site::plan_remove(plan, s, *site),
            Op::AddEventTarget { name, target } => event_target::plan_add(plan, s, name, *target),
            Op::RemoveEventTarget { name } => event_target::plan_remove(plan, s, name),
            Op::RemoveSystem { system } => remove_system::plan_remove(plan, s, &[*system]),
            Op::RemoveSystems { systems } => remove_system::plan_remove(plan, s, systems),
            Op::MoveFleet {
                fleet,
                system,
                at,
                body,
            } => move_fleet::plan_move(plan, s, *fleet, *system, *at, *body),
            Op::DeleteFleet { fleet } => delete_fleet::plan_delete(plan, s, *fleet),
            Op::DeleteSystem { system } => delete_system::plan_delete(plan, s, *system),
            Op::ReplaceSystemFromSpec { system, spec } => {
                replace_system::plan_strip(plan, s, *system, spec)
            }
            Op::RenameSystem { system, name } => rename_system::plan_rename(plan, s, *system, name),
            Op::SetNebulaTurbulent { nebula, turbulent } => {
                nebula::plan_set_turbulent(plan, s, *nebula, *turbulent)
            }
            Op::SetNebulaFootprints { footprints } => {
                nebula::plan_set_footprints(plan, s, footprints)
            }
            Op::MoveBody {
                system,
                body,
                radius,
                angle,
            } => bodies::plan_move(plan, s, *system, *body, *radius, *angle),
            Op::MoveBodyToSystem { body, to, at } => {
                move_planet::plan_move(plan, s, *body, *to, *at)
            }
            Op::RenameBody { body, name } => rename_planet::plan_rename(plan, s, *body, name),
            Op::AddBody { system, spec, at } => add_body::plan_add(plan, s, *system, spec, *at),
            Op::RemoveBody { body } => add_body::plan_remove(plan, s, *body),
            Op::AddHabitat { body, habitat } => add_habitat::plan_add(plan, s, *body, habitat),
            Op::AddSpawnedPlanet { body, planet } => {
                spawned_planet::plan_add(plan, s, *body, planet)
            }
            Op::AddRingWorld {
                system,
                owner,
                ring,
            } => add_ring_world::plan_add(plan, s, *system, *owner, ring),
            Op::RemoveRingWorld { system, written } => {
                add_ring_world::plan_remove(plan, s, *system, written)
            }
            Op::SetBodyParent {
                system,
                body,
                parent,
                radius,
                angle,
            } => bodies::plan_parent(plan, s, *system, *body, *parent, *radius, *angle),
            Op::MoveWormhole {
                wormhole,
                radius,
                angle,
            } => wormhole::plan_move(plan, s, *wormhole, *radius, *angle),
            Op::AddWormholePair { a, b, at } => wormhole_pair::plan_add(plan, s, *a, *b, *at),
            Op::RemoveWormholePair { a, b } => wormhole_pair::plan_remove(plan, s, *a, *b),
            Op::SetBodyRing { body, ring } => planet_ring::plan_set(plan, s, *body, *ring),
            Op::SetPreFtlAge {
                country,
                age,
                name,
                start,
            } => pre_ftl_age::plan_set(plan, s, *country, age, name.as_deref(), start),
            Op::DeletePreFtl { country, leave } => {
                delete_pre_ftl::plan_delete(plan, s, *country, leave)
            }
            Op::RemoveColony { body } => remove_planet::plan_remove_colony(plan, s, *body),
            Op::DeleteBody { body } => remove_planet::plan_delete(plan, s, *body),
            Op::DeleteMegastructure {
                megastructure,
                dismantle,
                marks,
            } => delete_megastructure::plan_delete(
                plan,
                s,
                *megastructure,
                dismantle.as_ref(),
                marks,
            ),
            Op::DeleteRingWorld {
                system,
                radius,
                rings,
            } => delete_ring_world::plan_delete(plan, s, *system, *radius, rings.as_deref()),
            Op::RestoreEntities {
                description,
                entities,
            } => restore::plan_restore(plan, s, description, entities),
            Op::SetBodyModel { body, entity } => {
                planet_entity::plan_set(plan, s, *body, entity.as_deref())
            }
            Op::SetBodyLandscape { body, landscape } => {
                planet_landscape::plan_set(plan, s, *body, landscape.as_deref())
            }
            Op::SetBodyClass {
                body,
                from,
                to,
                look,
            } => planet_class::plan_set(plan, s, *body, from, to, look.as_ref()),
            Op::AddBelt {
                system,
                kind,
                radius,
            } => belts::plan_add(plan, s, *system, kind, *radius),
            Op::RemoveBelt { system, index } => belts::plan_remove(plan, s, *system, *index),
            Op::SetBeltRadius {
                system,
                index,
                radius,
            } => belts::plan_set_radius(plan, s, *system, *index, *radius),
            Op::SetBeltKind {
                system,
                index,
                kind,
            } => belts::plan_set_kind(plan, s, *system, *index, kind),
            Op::SetInnerRadius { system, radius } => {
                belts::plan_inner_radius(plan, s, *system, *radius)
            }
            Op::SetSystemHeights { heights } => system_height::plan_set(plan, s, heights),
            Op::AddMegastructure { system, spec } => {
                add_megastructure::plan_add(plan, s, *system, spec)
            }
            Op::RemoveMegastructure {
                megastructure,
                construction,
                left_out,
                body_flags,
            } => add_megastructure::plan_remove(
                plan,
                s,
                *megastructure,
                construction.as_ref(),
                *left_out,
                body_flags.as_deref(),
                &BodyMarks::default(),
            ),
            Op::MoveMegastructure {
                megastructure,
                at,
                marks,
            } => move_megastructure::plan_move(plan, s, *megastructure, *at, marks),
            Op::SetMegastructureType {
                megastructure,
                kind,
                kinds,
                marks,
                from,
                to,
            } => set_megastructure_type::plan_set_type(
                plan,
                s,
                *megastructure,
                kind,
                kinds,
                marks,
                (from, to),
            ),
            Op::Batch { .. } => Err(OpError::NestedBatch),
            // A rotation reaches a format as the moves it is made of.
            Op::RotateSystems { .. }
            | Op::AddSystem { .. }
            | Op::AddSystems { .. }
            | Op::SetInitializer { .. }
            | Op::SetHeaderField { .. }
            | Op::SetHeaderKeys { .. }
            | Op::SetHeaderList { .. }
            | Op::SetSpawnWeight { .. }
            | Op::SetSpawnScript { .. }
            | Op::SetFeZone { .. }
            | Op::SetWormholePair { .. }
            | Op::SetWormholeEnds { .. }
            | Op::SetFeLinks { .. }
            | Op::SetFeLinkFlags { .. }
            | Op::SetHomeSystem { .. }
            | Op::PreventLane { .. }
            | Op::AllowLane { .. }
            | Op::AddAmbientObject { .. }
            | Op::MoveAmbientObject { .. }
            | Op::RemoveAmbientObject { .. }
            | Op::AddSystemModifier { .. }
            | Op::RemoveSystemModifier { .. } => Err(OpError::Unsupported {
                op: Message::text(op.name()),
                kind: DocumentKind::Save,
            }),
        }
    }

    fn write_run(
        &self,
        plan: &mut Plan,
        s: &Session,
        ops: &[Op],
    ) -> Result<Option<(usize, Planned)>, OpError> {
        match ops {
            [Op::SetSystemOwner { .. }, Op::SetSystemOwner { .. }, ..] => {
                check_version(&s.doc)?;
                system_owner::plan_run(plan, s, ops)
            }
            _ => Ok(None),
        }
    }

    fn follow_up(&self, plan: &mut Plan, s: &Session, op: &Op) -> Result<Option<Planned>, OpError> {
        match op {
            Op::AddSystemFromSpec { spec } => add_system::plan_join(plan, s, spec),
            Op::ReplaceSystemFromSpec { system, spec } => {
                replace_system::plan_fill(plan, s, *system, spec).map(Some)
            }
            _ => Ok(None),
        }
    }

    fn save(
        &self,
        doc: &Document,
        place: &Place<'_>,
        review: Option<Box<Review<'_>>>,
        progress: &mut dyn FnMut(f64),
    ) -> Result<Written, document::Error> {
        let mut held = Vec::new();
        let check = |gamestate: &[u8], meta: &[u8]| {
            check_meta(meta)?;
            let Some(review) = review else {
                return scan::check(gamestate).map_err(unscanned);
            };
            // Indexed only for as long as the review reads it, beside the bytes read back.
            let index = scan::scan(gamestate).map_err(unscanned)?;
            held = review(gamestate, &index);
            match held.is_empty() {
                true => Ok(()),
                false => Err(Message::text("held")),
            }
        };
        let written = archive::write_sav_with(place, doc.pieces(), doc.meta(), check, progress);
        if !held.is_empty() {
            return Err(document::Error::held(place.path(), held));
        }
        Ok(written?)
    }

    fn references(&self, bytes: &[u8], index: &Index) -> Option<Vec<Issue>> {
        references::check(bytes, index).ok()
    }

    fn unfamiliar(&self, doc: &Document, links: Option<&[Issue]>) -> Vec<String> {
        let read = match links {
            Some(links) => Ok(links),
            None => Err(references::check(doc.original(), doc.index())
                .err()
                .map_or_else(String::new, |e| e.to_string())),
        };
        unfamiliar::unfamiliar(doc, read)
    }

    fn title(&self, doc: &Document) -> String {
        archive::parse_meta(doc.meta())
            .map(|meta| meta.name)
            .unwrap_or_default()
    }

    fn meta(&self, doc: &Document) -> Result<Option<SaveMeta>, archive::Error> {
        archive::parse_meta(doc.meta()).map(Some)
    }

    fn painted(&self, _doc: &Document) -> bool {
        false
    }

    fn issues(&self, doc: &Document, graph: &GalaxyGraph) -> Vec<Issue> {
        validate::bypasses::shared_bypass_slots(doc, graph)
    }

    fn curates_entities(&self) -> bool {
        true
    }

    /// A save system's lanes rewrite its neighbours, so an op that writes bodies stales only
    /// the systems whose bodies it wrote.
    fn stale_details(&self, reach: DetailsReach, subjects: &[Subject]) -> Vec<u32> {
        let bodies_only = matches!(reach, DetailsReach::Bodies | DetailsReach::SaveBodies);
        format::stale_systems(subjects, bodies_only)
    }

    fn save_queries(&self, doc: &Document, _query: &'static str) -> Result<(), OpError> {
        check_version(doc)
    }

    fn capabilities(&self, doc: &Document) -> Capabilities {
        let whole_entries = check_version(doc).is_ok();
        Capabilities {
            empires: true,
            details: true,
            lane_lengths: true,
            nebulae: true,
            nebula_turbulence: whole_entries,
            bypasses: true,
            special: true,
            precursors: true,
            waylines: true,
            added_systems: whole_entries,
            delete_systems: check_delete_systems(doc).is_ok(),
            set_system_owner: whole_entries,
            set_date: true,
            edit_fleets: whole_entries,
            leader_roster: whole_entries,
            pre_ftl_ages: true,
            remove_pre_ftl: whole_entries,
            bulk_add_systems: whole_entries,
            bodies: true,
            deposits: whole_entries,
            geometry: whole_entries,
            map_colors: true,
            lgate: true,
            wormhole_pairs: whole_entries,
            system_heights: true,
            planet_moves: whole_entries,
            add_bodies: whole_entries,
            remove_bodies: whole_entries,
            structures: true,
            remove_megastructures: whole_entries,
            planet_classes: whole_entries,
            modifiers: whole_entries,
            anomalies: whole_entries,
            dig_sites: whole_entries,
            surveys: surveys::check_list(doc).is_ok(),
            reveal_systems: true,
            leader_traits: whole_entries,
            species_traits: true,
            orbit_lines: doc.index().section(keys::ORBITAL_LINE).is_some(),
            add_megastructures: if whole_entries {
                MegastructureAdds::Rows
            } else {
                MegastructureAdds::None
            },
            edit_bodies: true,
            game_writes: true,
            export: true,
            flags: FlagLevels::ALL,
            ..Capabilities::default()
        }
    }
}

/// Whether `touched` names a row of `bypasses` or `natural_wormholes`, which the graph's
/// bypass links are read from.
fn writes_bypasses(doc: &Document, touched: &[Subject]) -> bool {
    [keys::BYPASSES, keys::NATURAL_WORMHOLES]
        .into_iter()
        .any(|key| records_in(doc, touched, key).next().is_some())
}

/// The records of the top-level section `section` among `touched`.
pub(crate) fn records_in(
    doc: &Document,
    touched: &[Subject],
    section: &str,
) -> impl Iterator<Item = Anchor> {
    let table = doc.index().section(section).map(|section| section.stmt);
    touched.iter().filter_map(move |subject| match *subject {
        Subject::Record(anchor) => table
            .is_some_and(|table| (table.start..table.end).contains(&anchor.start()))
            .then_some(anchor),
        _ => None,
    })
}

/// System `id`'s entity as it stands now; `None` for one the save does not hold, or holds
/// as a tombstone.
fn live_system(doc: &Document, id: u32) -> Result<Option<(Node, &[u8])>, OpError> {
    let Some(anchor) = system_statement(doc, id) else {
        return Ok(None);
    };
    entity_at(doc, anchor).map_err(|e| Subject::System(id).parse_error(e.offset, e.reason))
}

/// The bytes standing at `anchor`, `subject`'s statement, parsed whole.
fn parsed_statement(
    doc: &Document,
    subject: Subject,
    anchor: Anchor,
) -> Result<(Node, &[u8]), OpError> {
    let buf = doc.current(anchor)?;
    let root = cst::parse(buf, 0).map_err(|e| subject.parse_error(e.offset, e.reason))?;
    Ok((root, buf))
}

/// The first major version whose saves take the ops that write whole entries.
pub const WHOLE_ENTRIES_FROM_MAJOR: u32 = 4;

/// The first major and minor version whose game removes a system whole, and so loads a save
/// with one removed.
const DELETE_SYSTEMS_FROM: (u32, u32) = (4, 6);

/// Only a 4.x save takes the ops that write whole entries: a 3.x system carries an `arm`
/// and more that nothing here writes. The version is `Cygnus v4.5.0` or a bare `4.5.0`;
/// one whose major number cannot be read is refused too.
pub(crate) fn check_version(doc: &Document) -> Result<(), OpError> {
    let version = version(doc);
    let major = version_numbers(&version).next();
    match major {
        Some(major) if major >= WHOLE_ENTRIES_FROM_MAJOR => Ok(()),
        Some(_) => Err(OpError::VersionTooOld(version)),
        None => Err(OpError::UnknownVersion(version)),
    }
}

/// Only a save of [`DELETE_SYSTEMS_FROM`] or later takes [`Op::DeleteSystem`] of a system it
/// held when it was opened.
pub(crate) fn check_delete_systems(doc: &Document) -> Result<(), OpError> {
    let version = version(doc);
    let found = {
        let mut numbers = version_numbers(&version);
        numbers
            .next()
            .map(|major| (major, numbers.next().unwrap_or(0)))
    };
    match found {
        Some(found) if found >= DELETE_SYSTEMS_FROM => Ok(()),
        Some(_) => Err(OpError::VersionBefore {
            needed: DELETE_SYSTEMS_FROM,
            version,
        }),
        None => Err(OpError::UnknownVersion(version)),
    }
}

/// Whether the save's version has a planet list its rows in `megastructures`, as 4.6 does.
pub(crate) fn lists_planet_megastructures(doc: &Document) -> bool {
    version_numbers(&version(doc)).ge([4, 6])
}

/// Whether the save's version writes a leader's `background_stratum`, as 4.6 does.
pub(crate) fn writes_background_stratum(doc: &Document) -> bool {
    version_numbers(&version(doc)).ge([4, 6])
}

/// Whether the save's version has a starbase write its `design_required_components`, as 4.6
/// does.
pub(crate) fn writes_required_components(doc: &Document) -> bool {
    version_numbers(&version(doc)).ge([4, 6])
}

/// The block of a fleet that says it is a station: `properties` from 4.5, `settings` before.
pub(crate) fn fleet_kind_block(doc: &Document) -> &'static str {
    match version_numbers(&version(doc)).ge([4, 5]) {
        true => keys::PROPERTIES,
        false => keys::SETTINGS,
    }
}

/// Whether the save's version ends the coordinate of an orbit line, a fleet or a ship with
/// `randomized=no`, as 3.x and 4.6 saves do and 4.4 and 4.5 saves don't.
pub(crate) fn writes_randomized(doc: &Document) -> bool {
    let version = version(doc);
    let mut numbers = version_numbers(&version);
    match numbers.next() {
        Some(3) => true,
        Some(major) => [major].into_iter().chain(numbers).ge([4, 6]),
        None => false,
    }
}

/// Whether the save's planets write `binary_flags`, as those of 4.x do and no 3.x planet does.
/// The day a galaxy starts, its moons and ringed planets already write it.
pub(crate) fn writes_binary_flags(doc: &Document) -> Result<bool, ProjectionError> {
    let key = memchr::memmem::Finder::new(keys::BINARY_FLAGS);
    Ok(doc.inner_index(keys::PLANETS)?.is_some_and(|index| {
        let mut planets = index.entities(keys::PLANET).iter();
        planets.any(|planet| key.find(planet.stmt.slice(doc.original())).is_some())
    }))
}

/// What is wrong with a gamestate the scan opening a save makes of it refuses, when a write
/// left it on disk.
fn unscanned(e: ScanError) -> Message {
    document::Error::from(e).message()
}

/// Opening checks nothing of `meta`; the scan it makes of the gamestate holds the `meta` a
/// write left on disk to the save's grammar.
fn check_meta(meta: &[u8]) -> Result<(), Message> {
    scan::check(meta).map_err(|e| archive::Error::from(e).message())
}

pub(crate) fn version(doc: &Document) -> String {
    archive::parse_meta(doc.meta())
        .map(|meta| meta.version)
        .unwrap_or_default()
}

/// The leading numbers of `version`: 4, 5 and 0 of `Cygnus v4.5.0` or `4.5.0-beta`.
pub(crate) fn version_numbers(version: &str) -> impl Iterator<Item = u32> {
    version
        .split_whitespace()
        .next_back()
        .unwrap_or_default()
        .trim_start_matches(['v', 'V'])
        .split('-')
        .next()
        .unwrap_or_default()
        .split('.')
        .map_while(|number| number.parse().ok())
}

/// The statement of country `id`, refused when the save holds no such country.
pub(crate) fn country_statement(doc: &Document, id: u32) -> Result<Anchor, OpError> {
    match doc.index().entity(keys::COUNTRY, u64::from(id)) {
        Some(e) if matches!(e.value, Value::Block { .. }) => Ok(Anchor::Original(e.stmt)),
        _ => Err(OpError::UnknownCountry(id)),
    }
}

/// The statement standing for system `id`: one an op added, or the one loaded.
pub(crate) fn system_statement(doc: &Document, id: u32) -> Option<Anchor> {
    doc.added().get(EntityKind::System, id).or_else(|| {
        doc.index()
            .entity(keys::GALACTIC_OBJECT, u64::from(id))
            .filter(|e| matches!(e.value, Value::Block { .. }))
            .map(|e| Anchor::Original(e.stmt))
    })
}

/// The statement standing for planet `id`: one an op added, or the one loaded; `None` for
/// a planet the save does not hold, holds as a tombstone, or whose slot an added planet took.
pub(crate) fn planet_statement(doc: &Document, id: u32) -> Result<Option<Anchor>, ProjectionError> {
    if let Some(anchor) = doc.added().get(EntityKind::Planet, id) {
        return Ok(Some(anchor));
    }
    Ok(doc
        .inner_index(keys::PLANETS)?
        .and_then(|index| index.entity(keys::PLANET, u64::from(id)))
        .filter(|e| matches!(e.value, Value::Block { .. }))
        .map(|e| Anchor::Original(e.stmt))
        .filter(|&anchor| {
            doc.added()
                .entries(EntityKind::Planet)
                .all(|(_, taken)| taken != anchor)
        }))
}

/// The `<id>={ … }` entity `bytes` hold; `None` for a tombstone, `<id>=none`, or no
/// statement at all.
pub(crate) fn entity_in(bytes: &[u8]) -> Result<Option<Node>, CstError> {
    let node = cst::parse(bytes, 0)?.into_first_child();
    Ok(node.filter(|node| node.scalar_span().is_none()))
}

/// The entity the bytes standing at `anchor` hold, with those bytes: see [`entity_in`].
pub(crate) fn entity_at(doc: &Document, anchor: Anchor) -> Result<Option<(Node, &[u8])>, CstError> {
    let bytes = doc.current(anchor).map_err(|_| CstError {
        offset: 0,
        reason: "no statement stands there",
    })?;
    Ok(entity_in(bytes)?.map(|node| (node, bytes)))
}

/// [`entity_at`] for an op, which refuses a slot holding no entity as its subject's.
pub(crate) fn entity(
    doc: &Document,
    subject: Subject,
    anchor: Anchor,
) -> Result<(Node, &[u8]), OpError> {
    entity_at(doc, anchor)
        .map_err(|e| subject.parse_error(e.offset, e.reason))?
        .ok_or_else(|| subject.parse_error(0, "no entity stands there"))
}

/// Planet `id`'s entity as it stands now.
pub(crate) fn planet_entity(doc: &Document, id: u32) -> Result<(Node, &[u8]), OpError> {
    let anchor = planet_statement(doc, id)?.ok_or(OpError::UnknownPlanet(id))?;
    let parse_error =
        |offset, reason: &str| OpError::parse(ParseAt::Body(id), offset, reason.to_owned());
    entity_at(doc, anchor)
        .map_err(|e| parse_error(e.offset, e.reason))?
        .ok_or(OpError::UnknownPlanet(id))
}

/// The system planet `id`, whose entity is `node`, is a body of: its `coordinate.origin`.
pub(crate) fn planet_system(node: &Node, src: &[u8], id: u32) -> Result<u32, OpError> {
    read::origin(node, src).ok_or_else(|| {
        let reason = format!("missing {}.{}", keys::COORDINATE, keys::ORIGIN);
        OpError::parse(ParseAt::Body(id), node.span().start, reason)
    })
}

/// Every planet the save now holds, loaded or added, with its statement, in file order;
/// a tombstone is left out.
pub(crate) fn planet_statements(doc: &Document) -> Result<Vec<(u32, Anchor)>, ProjectionError> {
    let mut planets: Vec<(u32, Anchor)> = doc.added().entries(EntityKind::Planet).collect();
    let taken: BTreeSet<Anchor> = planets.iter().map(|&(_, anchor)| anchor).collect();
    if let Some(index) = doc.inner_index(keys::PLANETS)? {
        planets.extend(
            index
                .entities(keys::PLANET)
                .iter()
                .filter(|e| matches!(e.value, Value::Block { .. }))
                .filter_map(|e| Some((u32::try_from(e.id).ok()?, Anchor::Original(e.stmt))))
                .filter(|(_, anchor)| !taken.contains(anchor)),
        );
    }
    planets.sort_by_key(|&(_, anchor)| anchor);
    Ok(planets)
}

/// Where a new `nebula` section's bytes go: past the last one the file holds, else at
/// the top-level section that follows the systems, else at the end.
pub(crate) fn nebula_insert_at(doc: &Document) -> usize {
    let src = doc.original();
    if let Some(last) = doc.index().sections_named(keys::NEBULA).last() {
        return cst::line_end(src, last.stmt.end);
    }
    let sections = doc.index().sections();
    sections
        .iter()
        .position(|s| scan::key_name(src, s) == keys::GALACTIC_OBJECT)
        .and_then(|i| sections.get(i + 1))
        .map_or(src.len(), |next| cst::line_start(src, next.stmt.start))
}
