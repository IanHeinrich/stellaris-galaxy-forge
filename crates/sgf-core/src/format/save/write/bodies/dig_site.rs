//! `AddDigSite` and `RemoveDigSite`: one entry of `archaeological_sites.sites`. A new entry
//! is written as the game writes a site nobody has touched, less `visible_to`, which the game
//! fills in itself. A removal takes the entry alone: the order of a fleet excavating the site
//! is left as it stands.

use crate::NULL_ID;
use crate::emit::{Lines, quoted};
use crate::format::save::alloc::{TableEnd, next_id};
use crate::format::save::dig_sites::{self, site_on};
use crate::format::save::read::planet_entry::{PlanetEntry, label_planet, named_planet};
use crate::format::save::reference::SITE_ON_PLANET;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Emitted, Op, OpError, Plan, StarEdit, Subject};
use crate::session::Session;
use crate::validate::links::Table;
use crate::views::DocumentKind;

/// The base game's `ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS`, which every untouched site's `days_left`
/// holds.
pub const DISCOVERY_DAYS: u32 = 90;

/// [`Op::AddDigSite`] as a save takes it.
pub(crate) fn plan_op(plan: &mut Plan, s: &Session, op: &Op) -> Result<Message, OpError> {
    match op {
        Op::AddDigSite {
            body,
            site_type,
            difficulty,
            days,
        } => plan_add(plan, s, *body, site_type, *difficulty, *days),
        _ => Err(OpError::Unsupported {
            op: Message::text(op.name()),
            kind: DocumentKind::Save,
        }),
    }
}

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    planet: u32,
    kind: &str,
    difficulty: i32,
    days: Option<u32>,
) -> Result<Message, OpError> {
    check_text("errors.what.dig_site_type", kind, Form::Bare)?;
    let PlanetEntry { system, .. } = PlanetEntry::open_unless_star(s, planet, StarEdit::DigSite)?;
    let sites = dig_sites::sites(&s.doc)?;
    if let Some(held) = site_on(&sites, planet) {
        return Err(OpError::refused(
            Message::new("errors.op.dig_site_present")
                .arg("body", label_planet(s, planet))
                .arg("site", &held.kind),
        ));
    }
    let id = next_id(&s.doc, Table::Site)?;
    let mut end = TableEnd::of(&s.doc, Table::Site)?;
    let days = days.unwrap_or(DISCOVERY_DAYS);
    let location = SITE_ON_PLANET.kind_in(&s.doc);
    let on = (location.as_str(), planet);
    let entry = site_entry(end.indent(), id, on, kind, (difficulty, days));
    plan.emit(Emitted::Record, end.at(), end.shape(entry.into_bytes()));
    plan.stale(Subject::Planet { id: planet, system });
    Ok(Message::new("ops.added_dig_site")
        .arg("site", kind)
        .arg("id", id.to_string())
        .arg("planet", named_planet(s, planet)?))
}

pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, site: u32) -> Result<Message, OpError> {
    let (anchor, found) = dig_sites::sites(&s.doc)?
        .into_iter()
        .find(|(_, each)| each.id == site)
        .ok_or_else(|| {
            OpError::not_found(
                Message::new("errors.op.unknown_dig_site").arg("site", site.to_string()),
            )
        })?;
    let planet = found.planet.ok_or_else(|| {
        OpError::refused(
            Message::new("errors.op.dig_site_not_on_planet").arg("site", site.to_string()),
        )
    })?;
    plan.erase(&s.doc, Subject::Record(anchor), anchor)?;
    if let Ok(system) = planet_of(s, planet) {
        plan.stale(Subject::Planet { id: planet, system });
    }
    let removed = Message::new("ops.removed_dig_site")
        .arg("site", &found.kind)
        .arg("id", site.to_string())
        .arg("planet", label_planet(s, planet));
    Ok(match found.excavating {
        true => Message::new("ops.which_a_fleet_is_excavating").arg("edit", removed),
        false => removed,
    })
}

/// The system planet `id` is a body of.
fn planet_of(s: &Session, id: u32) -> Result<u32, OpError> {
    Ok(PlanetEntry::open(s, id)?.system)
}

/// Site `id`'s entry on `planet`, a `location` of type `location`, each line indented from `indent` and the last ending its line.
fn site_entry(
    indent: &[u8],
    id: u32,
    (location, planet): (&str, u32),
    kind: &str,
    (difficulty, days): (i32, u32),
) -> String {
    let mut w = Lines::new(indent);
    w.open(0, &id.to_string());
    w.open(1, keys::LOCATION);
    w.pair(2, keys::TYPE, location);
    w.pair(2, keys::ID, &planet.to_string());
    w.close(1);
    w.pair(1, keys::LAST_EXCAVATOR_COUNTRY, &NULL_ID.to_string());
    w.pair(1, keys::EXCAVATOR_FLEET, &NULL_ID.to_string());
    w.pair(1, keys::TYPE, &quoted(kind));
    w.pair(1, keys::INDEX, "0");
    w.pair(1, keys::CLUES, "0");
    w.pair(1, keys::LAST_ROLL, "0");
    w.pair(1, keys::DAYS_LEFT, &days.to_string());
    w.pair(1, keys::DIFFICULTY, &difficulty.to_string());
    w.close(0);
    String::from_utf8_lossy(&w.into_bytes()).into_owned()
}
