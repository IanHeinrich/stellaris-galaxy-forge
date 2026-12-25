//! Taking out what names an added body by its id when the body goes. A later add takes the id
//! again, and whatever still named it would then belong to the new body.

use std::collections::BTreeSet;

use crate::format::save::dig_sites;
use crate::format::save::write::fleets::parked;
use crate::format::save::write::move_fleet::leave_orbit;
use crate::format::save::write::shared::rewritten_countries;
use crate::format::save::write::{anomaly, event_target, precursor_marks, surveys};
use crate::ops::{OpError, Plan, Subject};
use crate::session::Session;

/// Take out what names `bodies`, added bodies of `systems` that are going: their dig sites, their
/// event targets, their places in every country's `events.anomalies` and
/// `surveyed_deposit_holders`, the marks of the precursors started on them and the country flags
/// those named for them, and the orbit of a fleet parked at one, which stays where it stands.
/// Returns how many dig sites went.
pub(crate) fn bodies(
    plan: &mut Plan,
    s: &Session,
    systems: &BTreeSet<u32>,
    bodies: &[u32],
) -> Result<usize, OpError> {
    let doc = &s.doc;
    let mut sites = dig_sites::sites(doc)?;
    sites.retain(|(_, site)| site.planet.is_some_and(|planet| bodies.contains(&planet)));
    for &(anchor, _) in &sites {
        plan.erase(doc, Subject::Record(anchor), anchor)?;
    }
    event_target::forget_bodies(plan, doc, bodies)?;
    precursor_marks::drop_named_flags(plan, doc, bodies)?;
    precursor_marks::forget_planets(plan, doc, bodies);
    for country in rewritten_countries(doc) {
        let edit = plan.edit_country(doc, country)?;
        anomaly::unlist(edit, bodies)?;
        surveys::unlist(edit, bodies)?;
    }
    for &system in systems {
        for (fleet, _) in parked(s, system, bodies)? {
            leave_orbit(plan, doc, fleet)?;
        }
    }
    Ok(sites.len())
}
