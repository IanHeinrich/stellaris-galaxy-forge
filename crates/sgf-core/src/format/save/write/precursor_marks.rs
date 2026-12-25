//! Taking back what `AddPrecursor` set on its planet and in the empire beside the start
//! itself: the survey the game shows a site or an anomaly by, and the `prevent_anomaly` bit.
//! The bytes do not say who set them, so [`PrecursorMarks`] remembers it, and
//! `RemovePrecursor` takes back only what an add of the session set and no other start needs.

use crate::document::Document;
use crate::emit::system::{PREVENT_ANOMALY_FLAG, SURVEYED_FLAG};
use crate::format::save::added::{BinaryFlagsBefore, PrecursorMarks};
use crate::format::save::write::flags::drop_flags;
use crate::format::save::write::planet_entry::{PlanetEntry, put_flags_back, set_flag};
use crate::format::save::write::surveys;
use crate::format::save::{dig_sites, writes_binary_flags};
use crate::keys;
use crate::ops::{Edit, OpError, Plan, PrecursorScope};
use crate::projections::read;
use crate::session::Session;

/// Take back what `marks`, of a start that is going, says its add set. What another start on
/// the planet needs passes to that one, and goes with it; `surveyed_by` passes only to an empire
/// that lists the planet as surveyed. An empire that surveyed the planet since is marked as its
/// first surveyor.
pub(crate) fn take_back(
    plan: &mut Plan,
    s: &Session,
    marks: PrecursorMarks,
    system: u32,
) -> Result<(), OpError> {
    let PrecursorMarks { country, body, .. } = marks;
    let mut shown = Vec::new();
    let mut prevents = None;
    for (at, other) in plan.precursor_marks(&s.doc).iter().enumerate() {
        if other.body == body && stands(s, other)? {
            shown.push((at, other.country));
            if other.places.prevent_anomaly {
                prevents = prevents.or(Some(at));
            }
        }
    }
    let same = shown.iter().find(|&&(_, other)| other == country);

    if marks.survey_listed {
        match same {
            Some(&(at, _)) => plan.precursor_marks(&s.doc)[at].survey_listed = true,
            None => {
                surveys::unlist(plan.edit_country(&s.doc, country)?, &[body])?;
            }
        }
    }
    let mut since = None;
    if marks.surveyed {
        let surveyors = s.doc.surveyors(body);
        let mut others = shown.iter();
        match same.or_else(|| others.find(|(_, other)| surveyors.contains(other))) {
            Some(&(at, other)) => {
                let edit = plan.edit_planet(&s.doc, body, system)?;
                if other == country || surveys::rename_surveyor(edit, country, other)? {
                    plan.precursor_marks(&s.doc)[at].surveyed = true;
                }
            }
            None => {
                let edit = plan.edit_planet(&s.doc, body, system)?;
                // The add's survey came first, so another empire's since left no mark of its own.
                since = surveyors.into_iter().find(|&other| other != country);
                match since {
                    Some(other) => surveys::rename_surveyor(edit, country, other)?,
                    None => surveys::unname_surveyor(edit, country)?,
                };
            }
        }
    }
    let clears = marks.prevent_anomaly.is_some() && prevents.is_none();
    let in_flags = since.is_some() && writes_binary_flags(&s.doc)?;
    // Both bits are in `binary_flags`, which one edit writes once.
    if since.is_some() && !(clears && in_flags) {
        surveys::mark_surveyed(plan.edit_planet(&s.doc, body, system)?, in_flags)?;
    }
    if let Some(before) = marks.prevent_anomaly {
        match prevents {
            Some(at) => plan.precursor_marks(&s.doc)[at].prevent_anomaly = Some(before),
            None => {
                allow_anomaly(plan.edit_planet(&s.doc, body, system)?, before, in_flags)?;
            }
        }
    }
    Ok(())
}

/// Whether the site or the anomaly of the start `marks` is of still stands on its planet.
pub(crate) fn stands(s: &Session, marks: &PrecursorMarks) -> Result<bool, OpError> {
    if let Some(site) = &marks.places.dig_site {
        let held = dig_sites::on_planet(&s.doc, marks.body)?;
        return Ok(held.is_some_and(|held| held.kind == site.site_type));
    }
    let entry = PlanetEntry::open(s, marks.body)?;
    let held = read::scalar(&entry.node, keys::ANOMALY, entry.src);
    Ok(held.is_some() && held == marks.places.anomaly.as_deref())
}

/// Clear the `prevent_anomaly` bit an add set on `binary_flags` that stood as `before`,
/// keeping a bit something else has set since, and set the surveyed bit when `surveyed`.
fn allow_anomaly(
    edit: &mut Edit,
    before: BinaryFlagsBefore,
    surveyed: bool,
) -> Result<(), OpError> {
    let flags = read::scalar_u32(edit.entity()?, keys::BINARY_FLAGS, &edit.buf);
    if surveyed {
        let value = flags.unwrap_or(0) & !PREVENT_ANOMALY_FLAG;
        let value = BinaryFlagsBefore::Held { value }.with(SURVEYED_FLAG);
        put_flags_back(edit, BinaryFlagsBefore::Held { value })
    } else if flags == Some(before.with(PREVENT_ANOMALY_FLAG)) {
        put_flags_back(edit, before)
    } else {
        set_flag(edit, PREVENT_ANOMALY_FLAG, false)
    }
}

/// The country's survey of `bodies` is now another edit's, so no removal takes it back.
pub(crate) fn forget_surveys(plan: &mut Plan, doc: &Document, country: u32, bodies: &[u32]) {
    for marks in plan.precursor_marks(doc) {
        if marks.country == country && bodies.contains(&marks.body) {
            marks.surveyed = false;
            marks.survey_listed = false;
        }
    }
}

/// Planet `body` has left every country's `events.anomalies`, so no list holds it from
/// before an add.
pub(crate) fn forget_found(plan: &mut Plan, doc: &Document, body: u32) {
    for marks in plan.precursor_marks(doc) {
        if marks.body == body {
            marks.found_before.clear();
        }
    }
}

/// Take the flags named for one of `bodies`, added planets that are going, off the country an add
/// gave them to. The start's other flags stay, as they do when a planet the file held goes.
pub(crate) fn drop_named_flags(
    plan: &mut Plan,
    doc: &Document,
    bodies: &[u32],
) -> Result<(), OpError> {
    for marks in plan.precursor_marks(doc).clone() {
        if !bodies.contains(&marks.body) {
            continue;
        }
        let flags = marks.places.flags.iter().filter(|flag| {
            flag.holder == PrecursorScope::Country && flag.suffix == Some(PrecursorScope::Planet)
        });
        let named: Vec<String> = flags
            .map(|flag| format!("{}{}", flag.name, marks.body))
            .collect();
        if !named.is_empty() {
            let edit = plan.edit_country(doc, marks.country)?;
            drop_flags(edit, |flag| named.iter().any(|name| name == flag))?;
        }
    }
    Ok(())
}

/// `bodies` are going, and an added planet can take the id of one.
pub(crate) fn forget_planets(plan: &mut Plan, doc: &Document, bodies: &[u32]) {
    let marks = plan.precursor_marks(doc);
    marks.retain(|marks| !bodies.contains(&marks.body));
}
