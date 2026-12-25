//! What `AddPrecursor` places on the planet its intro surveyed, and `RemovePrecursor` takes
//! off it again: the dig site, deposit and anomaly through their own ops' writers, the
//! planet's `surveyed_by` and `prevent_anomaly` bit, the planet in the empire's
//! `surveyed_deposit_holders`, and the flags of the planet and its system; and the planets
//! of a precursor's region the add can place a start on.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::as_u32;
use crate::emit::system::PREVENT_ANOMALY_FLAG;
use crate::entity::facts::planet::BodyRole;
use crate::format::save::marks::{BinaryFlagsBefore, NamedFlag, Namesake, PrecursorMarks};
use crate::format::save::write::flags::{add_values, drop_flags, holder_edit, stands};
use crate::format::save::write::place;
use crate::format::save::write::planet_entry::{PlanetEntry, named_planet, set_flag};
use crate::format::save::write::precursor::Precursor;
use crate::format::save::write::{anomaly, deposits, dig_site, precursor_marks, surveys};
use crate::format::save::{dig_sites, planet_entity};
use crate::keys;
use crate::message::Message;
use crate::ops::{FlagHolder, OpError, Plan, PrecursorPlanet, PrecursorScope};
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::session::Session;
use crate::views::FlagValue;

/// The planet a start is placed on, and its flags named for the country, the planet and its
/// system.
pub(crate) struct OnPlanet {
    pub body: u32,
    pub system: u32,
    /// Each flag of the start's planet, by its holder, its name ending in an id when a scope
    /// names it.
    pub flags: Vec<(FlagHolder, String)>,
    /// Those of `flags` named for the planet or a system.
    named: Vec<NamedFlag>,
}

impl OnPlanet {
    pub fn open(s: &Session, p: &Precursor, body: u32) -> Result<Self, OpError> {
        let system = PlanetEntry::open(s, body)?.system;
        Self::flagged(s, p, body, [Some(system), Some(system)])
    }

    /// The planet a start stands on, whose system's flags are on the one it was in when an add of
    /// the session placed the start. What is gone holds none.
    pub fn started(s: &Session, p: &Precursor, body: u32) -> Result<Self, OpError> {
        let system = PlanetEntry::open(s, body)?.system;
        let mut marks = s.doc.added().marks().precursors.iter();
        let marks = marks.find(|marks| p.is_of(marks) && marks.body == body);
        let named = marks.map_or(Some(system), |marks| marks.system);
        let holder = match named {
            Some(system) if stands(s, FlagHolder::System { system })? => named,
            _ => None,
        };
        Self::flagged(s, p, body, [named, holder])
    }

    /// The flags of a start on `body`, those for its system `named` for one and held by another,
    /// or none of them without one.
    fn flagged(
        s: &Session,
        p: &Precursor,
        body: u32,
        [named, holder]: [Option<u32>; 2],
    ) -> Result<Self, OpError> {
        let mut on = Self {
            body,
            system: PlanetEntry::open(s, body)?.system,
            flags: Vec::new(),
            named: Vec::new(),
        };
        for flag in &p.start.planet.flags {
            let holder = match flag.holder {
                PrecursorScope::Country => Some(FlagHolder::Country { country: p.country }),
                PrecursorScope::Planet => Some(FlagHolder::Body { body }),
                PrecursorScope::System => holder.map(|system| FlagHolder::System { system }),
            };
            let (id, namesake) = match flag.suffix {
                None => (Some(String::new()), None),
                Some(PrecursorScope::Country) => (Some(p.country.to_string()), None),
                Some(PrecursorScope::Planet) => {
                    (Some(body.to_string()), Some(Namesake::Body(body)))
                }
                Some(PrecursorScope::System) => {
                    (named.map(|id| id.to_string()), named.map(Namesake::System))
                }
            };
            let (Some(holder), Some(id)) = (holder, id) else {
                continue;
            };
            let name = format!("{}{id}", flag.name);
            on.flags.push((holder, name.clone()));
            on.named.extend(namesake.map(|named| NamedFlag {
                holder,
                name,
                named,
            }));
        }
        Ok(on)
    }

    /// The names of the flags it sets on the country.
    pub fn country_flags(&self) -> Vec<String> {
        self.held_by(|holder| matches!(holder, FlagHolder::Country { .. }))
    }

    fn held_by(&self, pick: impl Fn(FlagHolder) -> bool) -> Vec<String> {
        self.flags
            .iter()
            .filter(|(holder, _)| pick(*holder))
            .map(|(_, name)| name.clone())
            .collect()
    }

    /// The flags of the planet and its system, each holder once, in the order the start
    /// names them.
    fn placed(&self) -> Vec<(FlagHolder, Vec<String>)> {
        let mut out: Vec<(FlagHolder, Vec<String>)> = Vec::new();
        for (holder, name) in &self.flags {
            if matches!(holder, FlagHolder::Country { .. }) {
                continue;
            }
            match out.iter_mut().find(|(held, _)| held == holder) {
                Some((_, names)) => names.push(name.clone()),
                None => out.push((*holder, vec![name.clone()])),
            }
        }
        out
    }
}

/// The flag of the start a holder already has, refused as one `AddFlag` would refuse.
pub(crate) fn check_free(plan: &mut Plan, s: &Session, on: &OnPlanet) -> Result<(), OpError> {
    for (holder, name) in &on.flags {
        let edit = holder_edit(plan, s, *holder)?;
        let flags = edit.entity()?.find(keys::FLAGS, &edit.buf);
        if flags.is_some_and(|flags| flags.find(name, &edit.buf).is_some()) {
            return Err(OpError::unchanged(
                Message::new("errors.unchanged.flag_on")
                    .arg("flag", name)
                    .arg("holder", held_name(s, *holder)?),
            ));
        }
    }
    Ok(())
}

fn held_name(s: &Session, holder: FlagHolder) -> Result<Message, OpError> {
    match holder {
        FlagHolder::Body { body } => named_planet(s, body),
        FlagHolder::System { system } => Ok(crate::ops::rules::named(&s.graph, system)),
        FlagHolder::Country { country } => Ok(crate::ops::rules::named_country(&s.graph, country)),
        FlagHolder::Galaxy => Ok(Message::new("core.the_galaxy")),
    }
}

/// Place the start's site, deposit, anomaly and marks on the planet, `surveyed_by` and the planet
/// in the empire's `surveyed_deposit_holders` with a site or an anomaly, and its flags on the
/// planet and its system, dated `date`. What it set that the planet lacked is kept for the removal.
pub(crate) fn place(
    plan: &mut Plan,
    s: &Session,
    p: &Precursor,
    on: &OnPlanet,
    date: u32,
) -> Result<(), OpError> {
    let start = &p.start.planet;
    if let Some(site) = &start.dig_site {
        dig_site::plan_add(plan, s, on.body, &site.site_type, site.difficulty)?;
    }
    if let Some(kind) = &start.deposit {
        deposits::plan_add(plan, s, on.body, kind)?;
    }
    let mut marks = PrecursorMarks {
        country: p.country,
        precursor: p.precursor.to_owned(),
        body: on.body,
        system: Some(on.system),
        places: start.clone(),
        surveyed: false,
        survey_listed: false,
        found_before: s.doc.anomaly_finders(on.body),
        prevent_anomaly: None,
    };
    if let Some(category) = &start.anomaly {
        anomaly::plan_add(plan, s, on.body, category, Some(p.country))?;
    }
    let edit = plan.edit_planet(&s.doc, on.body, on.system)?;
    let entity = edit.entity()?;
    let flags = read::scalar_u32(entity, keys::BINARY_FLAGS, &edit.buf);
    let shown = start.anomaly.is_some() || start.dig_site.is_some();
    // The game shows a dig site only once its planet is surveyed, as a real intro's always is.
    if shown {
        marks.surveyed = surveys::name_surveyor(edit, p.country)?;
    }
    if start.prevent_anomaly && flags.is_none_or(|flags| flags & PREVENT_ANOMALY_FLAG == 0) {
        set_flag(edit, PREVENT_ANOMALY_FLAG, true)?;
        marks.prevent_anomaly = Some(BinaryFlagsBefore::of(flags));
    }
    if shown {
        let edit = plan.edit_country(&s.doc, p.country)?;
        marks.survey_listed = surveys::list(edit, &[on.body])?;
    }
    for (holder, names) in on.placed() {
        let values: Vec<(&str, FlagValue)> = names
            .iter()
            .map(|name| (name.as_str(), FlagValue::Plain { date }))
            .collect();
        let place = match holder {
            FlagHolder::System { .. } => &place::system::FLAGS,
            _ => &place::planet::FLAGS,
        };
        add_values(holder_edit(plan, s, holder)?, &values, place)?;
    }
    let held = plan.precursor_marks(&s.doc);
    held.retain(|held| !p.is_of(held));
    held.push(marks);
    plan.marks(&s.doc).flags.extend(on.named.iter().cloned());
    Ok(())
}

/// The planet a start was placed on, when the removal names none: the one an add of the session
/// placed it on, while it stands there. Otherwise it is read from the save: the first holding a
/// site of the start's type, or the first of `found`, the planets the country lists in
/// `events.anomalies`, holding the start's anomaly.
pub(crate) fn find(
    s: &Session,
    p: &Precursor,
    named: &Message,
    found: &[u32],
) -> Result<u32, OpError> {
    let mut added = s.doc.added().marks().precursors.iter();
    if let Some(marks) = added.find(|marks| p.is_of(marks))
        && precursor_marks::stands(s, marks)?
    {
        return Ok(marks.body);
    }
    let start = &p.start.planet;
    let gone = |what: Message| OpError::PrecursorProgressed {
        country: p.country,
        name: named.clone(),
        progress: what,
    };
    if let Some(site) = &start.dig_site {
        return dig_sites::sites(&s.doc)?
            .into_iter()
            .find_map(|(_, held)| (held.kind == site.site_type).then_some(held.planet)?)
            .ok_or_else(|| {
                gone(Message::new("errors.reason.dig_site_gone").arg("site", &site.site_type))
            });
    }
    let Some(category) = &start.anomaly else {
        return Err(OpError::PrecursorNeedsPlanet(p.precursor.to_owned()));
    };
    let found = found.iter().copied().find(|&body| {
        PlanetEntry::open(s, body).is_ok_and(|entry| {
            read::scalar(&entry.node, keys::ANOMALY, entry.src) == Some(category.as_str())
        })
    });
    found.ok_or_else(|| gone(Message::new("errors.reason.anomaly_gone").arg("anomaly", category)))
}

/// How the planet's site or anomaly has gone on, when it has: the site dug, gone or past its
/// first clue or stage, or the anomaly gone.
pub(crate) fn progress(
    s: &Session,
    p: &Precursor,
    on: &OnPlanet,
) -> Result<Option<Message>, OpError> {
    let start = &p.start.planet;
    let planet = named_planet(s, on.body)?;
    if let Some(site) = &start.dig_site {
        let held =
            dig_sites::on_planet(&s.doc, on.body)?.filter(|held| held.kind == site.site_type);
        match held {
            None => {
                return Ok(Some(
                    Message::new("errors.reason.dig_site_gone_from")
                        .arg("site", &site.site_type)
                        .arg("planet", planet),
                ));
            }
            Some(held) if held.index > 0 || held.clues > 0 || held.excavating || held.dug => {
                return Ok(Some(
                    Message::new("errors.reason.dig_site_dug")
                        .arg("site", &site.site_type)
                        .arg("planet", planet),
                ));
            }
            Some(_) => {}
        }
    }
    if let Some(category) = &start.anomaly {
        let entry = PlanetEntry::open(s, on.body)?;
        if read::scalar(&entry.node, keys::ANOMALY, entry.src) != Some(category.as_str()) {
            return Ok(Some(
                Message::new("errors.reason.anomaly_gone_from")
                    .arg("anomaly", category)
                    .arg("planet", planet),
            ));
        }
    }
    Ok(None)
}

/// Take the start's site, deposit, anomaly and flags off the planet and its system, the planet
/// out of each empire's `events.anomalies` unless that list held it before the add, and
/// what an add of the session marked.
pub(crate) fn take(
    plan: &mut Plan,
    s: &Session,
    p: &Precursor,
    on: &OnPlanet,
) -> Result<(), OpError> {
    let start = &p.start.planet;
    if let Some(site) = &start.dig_site {
        let held =
            dig_sites::on_planet(&s.doc, on.body)?.filter(|held| held.kind == site.site_type);
        if let Some(held) = held {
            dig_site::plan_remove(plan, s, held.id)?;
        }
    }
    if let Some(kind) = &start.deposit
        && let Some(deposit) = deposits::last_of_kind(&s.doc, on.body, kind)?
    {
        deposits::plan_remove(plan, s, deposit)?;
    }
    let held = plan.precursor_marks(&s.doc);
    let marks = (held.iter().position(|held| p.is_of(held)))
        .map(|at| held.remove(at))
        .filter(|marks| marks.body == on.body);
    if start.anomaly.is_some() {
        let mut finders = s.doc.anomaly_finders(on.body);
        if let Some(marks) = &marks {
            finders.retain(|country| !marks.found_before.contains(country));
        }
        anomaly::take_off(plan, s, on.body, &finders)?;
    }
    if let Some(marks) = marks {
        precursor_marks::take_back(plan, s, marks, on.system)?;
    }
    for (holder, names) in on.placed() {
        let edit = holder_edit(plan, s, holder)?;
        drop_flags(edit, |flag| names.iter().any(|name| name == flag))?;
    }
    let held = &mut plan.marks(&s.doc).flags;
    held.retain(|flag| !on.named.contains(flag));
    Ok(())
}

/// The systems carrying precursor `precursor`'s region flag, in file order.
pub(crate) fn region_systems<'a>(
    s: &'a Session,
    precursor: &'a str,
) -> impl Iterator<Item = u32> + 'a {
    s.graph.order.iter().copied().filter(move |id| {
        s.graph
            .systems
            .get(id)
            .is_some_and(|system| system.flags.iter().any(|flag| flag.name == precursor))
    })
}

/// A planet of a precursor's region, which [`crate::ops::Op::AddPrecursor`] places the
/// start on unless `refused` says why not.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionPlanet {
    pub body: u32,
    pub system: u32,
    pub name: NameTemplate,
    /// Its planet class, `pc_barren`.
    pub class: String,
    /// Hyperlane jumps from the empire's capital system; `None` when no lane reaches it or
    /// the empire has no capital.
    pub jumps: Option<u32>,
    pub refused: Option<PrecursorPlanetRefusal>,
}

/// Why `AddPrecursor` refuses to place a start on a planet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PrecursorPlanetRefusal {
    /// The start places a dig site and the planet holds one, of type `site_type`.
    DigSite { site_type: String },
    /// The start places an anomaly and the planet holds one, of category `category`.
    Anomaly { category: String },
}

/// The planets, not stars, of the systems carrying precursor `precursor`'s region flag, in
/// file order, each with its jumps from country `country`'s capital system and why the add
/// placing `start` on it would refuse it, as [`crate::ops::Op::AddDigSite`] and
/// [`crate::ops::Op::AddAnomaly`] refuse their planet. Empty when `start` places nothing or
/// the document holds no planets.
pub fn region_planets(
    s: &Session,
    country: u32,
    precursor: &str,
    start: &PrecursorPlanet,
) -> Result<Vec<RegionPlanet>, OpError> {
    if start.is_empty() || !s.format().has_details(&s.doc) {
        return Ok(Vec::new());
    }
    let capital = s
        .graph
        .countries
        .iter()
        .find(|node| node.id == country)
        .and_then(|node| node.capital_system);
    let jumps = capital
        .map(|capital| s.graph.jumps_from(&BTreeSet::from([capital])))
        .unwrap_or_default();
    let sites = match start.dig_site {
        Some(_) => dig_sites::sites(&s.doc)?,
        None => Vec::new(),
    };
    let details = s.details()?;
    let mut out = Vec::new();
    for system in region_systems(s, precursor) {
        let Some(raw) = details.raw(system) else {
            continue;
        };
        let planets = raw
            .planets
            .iter()
            .filter(|planet| matches!(planet.role, BodyRole::Planet | BodyRole::Moon));
        for planet in planets {
            let site =
                dig_site::site_on(&sites, planet.id).map(|site| PrecursorPlanetRefusal::DigSite {
                    site_type: site.kind.clone(),
                });
            let anomaly = match start.anomaly {
                Some(_) => {
                    let (node, src) = planet_entity(&s.doc, planet.id)?;
                    anomaly::anomaly_on(&node, src).map(|category| {
                        PrecursorPlanetRefusal::Anomaly {
                            category: category.to_owned(),
                        }
                    })
                }
                None => None,
            };
            out.push(RegionPlanet {
                body: planet.id,
                system,
                name: planet.name.clone(),
                class: planet.class.clone(),
                jumps: jumps.get(&system).map(|&n| as_u32(n)),
                refused: site.or(anomaly),
            });
        }
    }
    Ok(out)
}
