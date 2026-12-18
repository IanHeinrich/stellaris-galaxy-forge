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
use crate::format::save::write::flags::{add_values, drop_flags, holder_edit};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::planet_entry::{PlanetEntry, named_planet, set_flag};
use crate::format::save::write::precursor::Precursor;
use crate::format::save::write::{anomaly, deposits, dig_site, surveys};
use crate::format::save::{dig_sites, planet_entity};
use crate::keys;
use crate::message::Message;
use crate::ops::{
    BinaryFlagsBefore, FlagHolder, HeldFlag, OpError, Plan, PrecursorMarked, PrecursorPlanet,
    PrecursorRemoved, PrecursorScope,
};
use crate::projections::name::NameTemplate;
use crate::projections::read::{self, flag_value};
use crate::session::Session;
use crate::views::{Flag, FlagValue};

/// The planet a start is placed on, and its flags named for the country, the planet and its
/// system.
pub(crate) struct OnPlanet {
    pub body: u32,
    pub system: u32,
    /// Each flag of the start's planet, by its holder, its name ending in an id when a scope
    /// names it.
    pub flags: Vec<(FlagHolder, String)>,
}

impl OnPlanet {
    pub fn open(s: &Session, p: &Precursor, body: u32) -> Result<Self, OpError> {
        let system = PlanetEntry::open(s, body)?.system;
        let id = |scope: PrecursorScope| match scope {
            PrecursorScope::Country => p.country,
            PrecursorScope::Planet => body,
            PrecursorScope::System => system,
        };
        let flags = p
            .start
            .planet
            .flags
            .iter()
            .map(|flag| {
                let holder = match flag.holder {
                    PrecursorScope::Country => FlagHolder::Country { country: p.country },
                    PrecursorScope::Planet => FlagHolder::Body { body },
                    PrecursorScope::System => FlagHolder::System { system },
                };
                let name = match flag.suffix {
                    Some(scope) => format!("{}{}", flag.name, id(scope)),
                    None => flag.name.clone(),
                };
                (holder, name)
            })
            .collect();
        Ok(Self {
            body,
            system,
            flags,
        })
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

/// Place the start's site, deposit, anomaly and marks on the planet, `surveyed_by` and the
/// planet in the empire's `surveyed_deposit_holders` with a site or an anomaly, and its flags on the planet and its system: those `restore` holds with their values, the rest dated `date`.
/// What it set that the planet lacked.
pub(crate) fn place(
    plan: &mut Plan,
    s: &Session,
    p: &Precursor,
    on: &OnPlanet,
    date: u32,
    restore: Option<&PrecursorRemoved>,
) -> Result<PrecursorMarked, OpError> {
    let start = &p.start.planet;
    if let Some(site) = &start.dig_site {
        dig_site::plan_add(plan, s, on.body, &site.site_type, site.difficulty)?;
    }
    if let Some(kind) = &start.deposit {
        deposits::plan_add(plan, s, on.body, kind)?;
    }
    let mut marked = PrecursorMarked::default();
    if let Some(category) = &start.anomaly {
        marked.listed = !s.doc.anomaly_finders(on.body).contains(&p.country);
        anomaly::plan_add(plan, s, on.body, category, Some(&[p.country]))?;
    }
    let edit = plan.edit_planet(&s.doc, on.body, on.system)?;
    let entity = edit.entity()?;
    let surveyed = read::scalar(entity, keys::SURVEYED_BY, &edit.buf).is_some();
    let flags = read::scalar_u32(entity, keys::BINARY_FLAGS, &edit.buf);
    let shown = start.anomaly.is_some() || start.dig_site.is_some();
    // The game shows a dig site only once its planet is surveyed, as a real intro's always is.
    if shown && !surveyed {
        let text = format!("{}={}", keys::SURVEYED_BY, p.country);
        insert_key(edit, &[], &place::planet::SURVEYED_BY, |_| text)?;
        marked.surveyed = true;
    }
    if start.prevent_anomaly && flags.is_none_or(|flags| flags & PREVENT_ANOMALY_FLAG == 0) {
        set_flag(edit, PREVENT_ANOMALY_FLAG, true)?;
        marked.prevent_anomaly = Some(match flags {
            Some(value) => BinaryFlagsBefore::Held { value },
            None => BinaryFlagsBefore::Absent,
        });
    }
    if shown {
        marked.survey_listed = surveys::list(plan.edit_country(&s.doc, p.country)?, on.body)?;
    }
    for (holder, names) in on.placed() {
        let values: Vec<(&str, FlagValue)> = names
            .iter()
            .map(|name| {
                let kept = restore
                    .into_iter()
                    .flat_map(|r| &r.planet_flags)
                    .find(|held| held.holder == holder && &held.flag.name == name);
                let value = kept.map_or(FlagValue::Plain { date }, |held| held.flag.value.clone());
                (name.as_str(), value)
            })
            .collect();
        let place = match holder {
            FlagHolder::System { .. } => &place::system::FLAGS,
            _ => &place::planet::FLAGS,
        };
        add_values(holder_edit(plan, s, holder)?, &values, place)?;
    }
    Ok(marked)
}

/// The planet a start was placed on, read from the save when the removal names none: the one
/// holding a site of the start's type, else the one of `found`, the planets the country
/// lists in `events.anomalies`, holding the start's anomaly.
pub(crate) fn find(
    s: &Session,
    p: &Precursor,
    named: &Message,
    found: &[u32],
) -> Result<u32, OpError> {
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

/// Take the start's site, deposit, anomaly and flags off the planet and its system, and undo
/// what `marked` says the add set; without it, the planet leaves every empire's
/// `events.anomalies` and keeps `surveyed_by`, `binary_flags` and its place in the empire's
/// `surveyed_deposit_holders`. The flags taken, with
/// their values.
pub(crate) fn take(
    plan: &mut Plan,
    s: &Session,
    p: &Precursor,
    on: &OnPlanet,
) -> Result<Vec<HeldFlag>, OpError> {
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
    let marked = p.marked;
    if start.anomaly.is_some() {
        let finders = match marked {
            Some(marked) if marked.listed => vec![p.country],
            Some(_) => Vec::new(),
            None => s.doc.anomaly_finders(on.body),
        };
        anomaly::take_off(plan, s, on.body, &finders)?;
    }
    let marked = marked.unwrap_or_default();
    let edit = plan.edit_planet(&s.doc, on.body, on.system)?;
    let entity = edit.entity()?;
    let surveyed = entity
        .find(keys::SURVEYED_BY, &edit.buf)
        .filter(|line| line.scalar_str(&edit.buf) == Some(p.country.to_string().as_str()))
        .map(|line| line.span());
    let flags = entity
        .find(keys::BINARY_FLAGS, &edit.buf)
        .map(|line| line.span());
    if marked.surveyed
        && let Some(span) = surveyed
    {
        edit.bytes().remove_statement(span);
    }
    match (marked.prevent_anomaly, flags) {
        (Some(BinaryFlagsBefore::Held { value }), Some(_)) => {
            edit.set_scalar(&[keys::BINARY_FLAGS], value.to_string())?;
        }
        (Some(BinaryFlagsBefore::Absent), Some(span)) => edit.bytes().remove_statement(span),
        _ => {}
    }
    if marked.survey_listed {
        surveys::unlist(plan.edit_country(&s.doc, p.country)?, on.body)?;
    }
    let mut taken = Vec::new();
    for (holder, names) in on.placed() {
        let edit = holder_edit(plan, s, holder)?;
        if let Some(flags) = edit.entity()?.find(keys::FLAGS, &edit.buf) {
            for name in &names {
                if let Some(line) = flags.find(name, &edit.buf) {
                    taken.push(HeldFlag {
                        holder,
                        flag: Flag {
                            name: name.clone(),
                            value: flag_value(line, &edit.buf),
                        },
                    });
                }
            }
        }
        drop_flags(edit, |flag| names.iter().any(|name| name == flag))?;
    }
    Ok(taken)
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
