//! Taking out what names an added body or an added system by its id when it goes. A later add
//! takes the id again, and whatever still named it would then belong to the new one.

use std::collections::{BTreeMap, BTreeSet};

use crate::entity::views::EntityKind;
use crate::format::save::marks::Namesake;
use crate::format::save::write::bodies::anomaly;
use crate::format::save::write::bodies::orbital_lines::remove_lines;
use crate::format::save::write::empires::{named_flags, precursor_marks, surveys};
use crate::format::save::write::event_target;
use crate::format::save::write::fleets::move_fleet::leave_orbit;
use crate::format::save::write::fleets::standing_fleets::parked;
use crate::format::save::write::megastructures::add_habitat;
use crate::format::save::write::shared::{FreedDeposits, rewritten_countries};
use crate::format::save::write::table_rows::Gone;
use crate::format::save::{dig_sites, planet_entity};
use crate::keys;
use crate::ops::{OpError, Plan, Subject};
use crate::projections::read;
use crate::session::Session;

/// Take out what names `bodies`, added bodies of `systems` that are going, but for what `gone`
/// takes whole: their dig sites, their places in every country's `events.anomalies`, the orbit of
/// a fleet parked at one, which stays where it stands, and what [`names`] takes. Returns how many
/// dig sites went.
pub(crate) fn bodies(
    plan: &mut Plan,
    s: &Session,
    systems: &BTreeSet<u32>,
    bodies: &[u32],
    gone: Gone,
) -> Result<usize, OpError> {
    let doc = &s.doc;
    let mut sites = dig_sites::sites(doc)?;
    sites.retain(|(_, site)| site.planet.is_some_and(|planet| bodies.contains(&planet)));
    for &(anchor, _) in &sites {
        plan.erase(doc, Subject::Record(anchor), anchor)?;
    }
    anomaly::forget(plan, doc, bodies)?;
    for &system in systems {
        orbits(plan, s, system, bodies, &[])?;
    }
    names(plan, s, bodies, gone)?;
    Ok(sites.len())
}

/// Take out what the added ones among the bodies `gone` takes leave of `system`, whose deletion
/// has taken their dig sites and their places in `events.anomalies`: their deposits, the orbit
/// lines about them and what [`names`] takes. One that the file held keeps its id for good, so
/// what names it is left for the game.
pub(crate) fn deleted(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    gone: Gone,
) -> Result<(), OpError> {
    let doc = &s.doc;
    add_habitat::take_back(plan, s, gone)?;
    let added = added_among(s, gone.planets);
    if added.is_empty() {
        return Ok(());
    }
    let mut deposits = FreedDeposits::default();
    for &body in &added {
        let (node, src) = planet_entity(doc, body)?;
        for deposit in read::ids(&node, keys::DEPOSITS, src) {
            if let Some(anchor) = doc.added().get(EntityKind::Deposit, deposit) {
                deposits.free(plan, doc, deposit, anchor)?;
            }
        }
    }
    deposits.settle(plan, doc)?;
    remove_lines(plan, doc, system, Some(&added), gone)?;
    names(plan, s, &added, gone)
}

/// Those of `bodies` an op added.
pub(crate) fn added_among(s: &Session, bodies: &[u32]) -> Vec<u32> {
    let added = |body: &u32| s.doc.added().get(EntityKind::Planet, *body).is_some();
    bodies.iter().copied().filter(added).collect()
}

/// Have each fleet of `system` parked at one of `bodies` orbit nothing where it stands, but for
/// those of `going`.
pub(crate) fn orbits(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    bodies: &[u32],
    going: &[u32],
) -> Result<(), OpError> {
    for (fleet, _) in parked(s, system, bodies)? {
        if !going.contains(&fleet) {
            leave_orbit(plan, &s.doc, fleet)?;
        }
    }
    Ok(())
}

/// Take out the event targets of `bodies`, added bodies that are going, their places in every
/// country's `surveyed_deposit_holders` and the flags named for them, and drop what the marks hold
/// of them.
fn names(plan: &mut Plan, s: &Session, bodies: &[u32], gone: Gone) -> Result<(), OpError> {
    let doc = &s.doc;
    event_target::forget_bodies(plan, doc, bodies)?;
    for country in rewritten_countries(doc) {
        surveys::unlist(plan.edit_country(doc, country)?, bodies)?;
    }
    let going: Vec<Namesake> = bodies.iter().copied().map(Namesake::Body).collect();
    named_flags::forget(plan, s, &going, gone)?;
    precursor_marks::forget_planets(plan, doc, bodies);
    for &body in bodies {
        let lost = &mut plan.marks(doc).lost;
        for row in doc.added().constructions_on(body) {
            if !lost.contains(&(row, body)) {
                lost.push((row, body));
            }
        }
    }
    Ok(())
}

/// Take out the flags named for one of `removed`, added systems that are going, and have the
/// marks and the flags that name one of `renumber` name its new id.
pub(crate) fn systems(
    plan: &mut Plan,
    s: &Session,
    removed: &[u32],
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    let gone = Gone {
        systems: removed,
        ..Gone::default()
    };
    let going: Vec<Namesake> = removed.iter().copied().map(Namesake::System).collect();
    named_flags::forget(plan, s, &going, gone)?;
    named_flags::renumber(plan, s, renumber)?;
    let marks = plan.marks(&s.doc);
    let habitats = marks.habitats.iter_mut().map(|marks| &mut marks.system);
    let starts = marks.precursors.iter_mut().map(|marks| &mut marks.system);
    for system in habitats.chain(starts) {
        *system = system
            .filter(|system| !removed.contains(system))
            .map(|system| renumber.get(&system).copied().unwrap_or(system));
    }
    Ok(())
}
