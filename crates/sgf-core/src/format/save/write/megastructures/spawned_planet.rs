//! A planet a build effect spawns finished, as the game's `spawn_planet` and
//! `spawn_habitat_effect` leave one: the habitat [`Op::AddHabitat`] writes, the segments of
//! [`Op::AddRingWorld`] and the planet [`Op::AddMegastructure`] spawns round its body. It
//! takes a planet slot as an added body does, and one round a body names it in `moon_of`
//! without the moon bit.
//!
//! [`Op::AddHabitat`]: crate::ops::Op::AddHabitat
//! [`Op::AddRingWorld`]: crate::ops::Op::AddRingWorld
//! [`Op::AddMegastructure`]: crate::ops::Op::AddMegastructure

use crate::document::Document;
use crate::emit::system::{SpawnedEntry, TimedItem, items_and_features, spawned_entry};
use crate::format::save::alloc::SlotTable;
use crate::format::save::planet_entity;
use crate::format::save::read::bodies::Stored;
use crate::format::save::read::planet_entry::{body_is_star, named_entity, named_planet};
use crate::format::save::write::bodies::deposits::write_deposit;
use crate::format::save::write::bodies::planet_entry::list_moon;
use crate::format::save::write::id_list::list_planets;
use crate::format::save::write::megastructures::megastructure_links;
use crate::format::save::write::shared::write_slot;
use crate::ops::rules::bodies::check_placement;
use crate::ops::rules::modifiers::{check_flags, check_timed, listed_once};
use crate::ops::rules::{Form, check_text};
use crate::ops::{
    Emitted, MegastructureRefusal, NewModifier, NewPlanet, OpError, Plan, RefusedStructure,
};
use crate::projections::geometry::{Body, point, reach};
use crate::projections::name::NameTemplate;
use crate::session::Session;

/// Refuse a planet whose values cannot be written, its name key in the form `name`.
pub(crate) fn check(planet: &NewPlanet, name: Form) -> Result<(), OpError> {
    check_text("errors.what.planet_class", &planet.class, Form::Bare)?;
    if planet.size == 0 {
        return Err(OpError::ZeroPlanetSize);
    }
    check_placement(planet.at.radius, planet.at.angle)?;
    check_text("errors.what.name_key", &planet.name, name)?;
    if let Some(model) = &planet.model {
        check_text("errors.what.model", model, Form::Bare)?;
    }
    planet.modifiers.iter().try_for_each(check_timed)?;
    let names: Vec<&str> = planet
        .modifiers
        .iter()
        .map(|m| m.modifier.as_str())
        .collect();
    listed_once("errors.what.modifier", &names, |name| (*name).to_owned())?;
    check_flags("errors.what.planet_flag", &planet.flags)
}

/// Body `body` of `system`, whose bodies are `stored`, for a planet that structure `kind`
/// spawns round it; refused when it orbits a planet.
pub(crate) fn host<'a>(
    s: &Session,
    stored: &'a [Stored],
    system: u32,
    body: u32,
    kind: &RefusedStructure,
) -> Result<&'a Stored, OpError> {
    let host = stored
        .iter()
        .find(|b| b.body.id == body)
        .ok_or(OpError::NotABody { body, system })?;
    if let Some(parent) = host.body.parent
        && !body_is_star(s, stored, parent)?
    {
        let (node, src) = planet_entity(&s.doc, body)?;
        return Err(megastructure_links::refused(
            kind,
            MegastructureRefusal::RoundSatellite {
                body,
                planet: named_entity(s, &node, src, body),
                parent,
                orbits: named_planet(s, parent)?,
            },
        ));
    }
    Ok(host)
}

/// A planet to write, where it stands and what it orbits.
pub(crate) struct Spawned<'a> {
    pub(crate) planet: &'a NewPlanet,
    pub(crate) name: &'a NameTemplate,
    /// Relative to the system's centre.
    pub(crate) at: (f64, f64),
    /// Its distance from what it orbits.
    pub(crate) orbit: f64,
    /// The body it orbits; `None` round the system's centre.
    pub(crate) moon_of: Option<u32>,
    pub(crate) megastructure_icon: bool,
    /// The name is the effect's own rather than one a colony gave.
    pub(crate) fixed_name: bool,
    /// Which of the class's models it takes.
    pub(crate) entity: u32,
    /// The picture shown in place of its class's.
    pub(crate) picture: Option<&'a str>,
    pub(crate) prevent_anomaly: bool,
    pub(crate) ring: bool,
    /// Deposit types, which the caller has checked.
    pub(crate) deposits: &'a [String],
    /// What it has beside `planet`'s modifiers, which the caller has checked.
    pub(crate) modifiers: &'a [NewModifier],
}

/// The table slots the planets of one op take, with their deposits.
pub(crate) struct Slots {
    planets: SlotTable,
    /// Read for the first planet with a deposit.
    deposits: Option<SlotTable>,
}

impl Slots {
    pub(crate) fn new(doc: &Document) -> Result<Self, OpError> {
        Ok(Self {
            planets: SlotTable::planets(doc)?,
            deposits: None,
        })
    }
}

/// Write `spawned` into the next slot of `slots`, in `system`, its flags dated `date`, with its
/// deposits, and return the body it is. The system's list and the `moons` of what it orbits are the
/// caller's.
pub(crate) fn write(
    plan: &mut Plan,
    doc: &Document,
    system: u32,
    slots: &mut Slots,
    spawned: &Spawned<'_>,
    date: &str,
) -> Result<Body, OpError> {
    let slot = slots.planets.take();
    let id = slot.id();
    let (kept, features) = items_and_features(spawned.modifiers);
    let own = spawned.planet.modifiers.iter();
    let modifiers: Vec<TimedItem<'_>> = own
        .map(|m| TimedItem::new(&m.modifier, m.written_days()))
        .chain(kept)
        .collect();
    let mut deposits = Vec::with_capacity(spawned.deposits.len());
    if !spawned.deposits.is_empty() {
        let table = match &mut slots.deposits {
            Some(table) => table,
            unread => unread.insert(SlotTable::deposits(doc)?),
        };
        for kind in spawned.deposits {
            deposits.push(write_deposit(plan, doc, table, kind, id)?);
        }
    }
    let entry = SpawnedEntry {
        id,
        class: &spawned.planet.class,
        size: spawned.planet.size,
        name: spawned.name,
        fixed_name: spawned.fixed_name,
        x: spawned.at.0,
        y: spawned.at.1,
        system,
        orbit: spawned.orbit,
        moon_of: spawned.moon_of,
        flags: &spawned.planet.flags,
        flag_date: date,
        entity_name: spawned.planet.model.as_deref(),
        megastructure_icon: spawned.megastructure_icon,
        entity: spawned.entity,
        picture: spawned.picture,
        prevent_anomaly: spawned.prevent_anomaly,
        ring: spawned.ring,
        modifiers: &modifiers,
        features: &features,
        deposits: &deposits,
    };
    let emitted = Emitted::Planet { id, system };
    write_slot(plan, doc, slot, &mut slots.planets, emitted, |indent| {
        spawned_entry(indent, &entry)
    })?;
    Ok(Body {
        id,
        parent: spawned.moon_of,
        at: spawned.at,
        orbit: spawned.orbit,
    })
}

impl<'a> Spawned<'a> {
    /// `planet`, named `name`, about the system's centre at `at`, `orbit` from it.
    pub(crate) fn central(
        planet: &'a NewPlanet,
        name: &'a NameTemplate,
        at: (f64, f64),
        orbit: f64,
    ) -> Self {
        Self {
            planet,
            name,
            at,
            orbit,
            moon_of: None,
            megastructure_icon: false,
            fixed_name: true,
            entity: 0,
            picture: None,
            prevent_anomaly: false,
            ring: false,
            deposits: &[],
            modifiers: &[],
        }
    }

    /// `planet`, named `name`, round `host` at `planet.at`'s radius and the save angle
    /// `angle` about it.
    pub(crate) fn round(
        host: &Stored,
        planet: &'a NewPlanet,
        name: &'a NameTemplate,
        angle: f64,
    ) -> Self {
        let at = point(host.body.at, planet.at.radius, angle);
        Self {
            moon_of: Some(host.body.id),
            ..Self::central(planet, name, at, planet.at.radius)
        }
    }
}

/// Write `spawned` round the body it orbits in `system`, whose bodies are `stored`, its
/// flags dated `date`: listed after the system's last `planet=` line and in the body's
/// `moons`. Returns its id and how far from the centre the system then reaches.
pub(crate) fn add_round(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    stored: &[Stored],
    spawned: &Spawned<'_>,
    date: &str,
) -> Result<(u32, f64), OpError> {
    let mut slots = Slots::new(&s.doc)?;
    let added = write(plan, &s.doc, system, &mut slots, spawned, date)?;
    list_planets(plan.edit(&s.doc, system)?, &[added.id])?;
    if let Some(host) = spawned.moon_of {
        list_moon(plan.edit_planet(&s.doc, host, system)?, added.id)?;
    }
    let mut after: Vec<Body> = stored.iter().map(|b| b.body).collect();
    after.push(added);
    Ok((added.id, reach(&after, &added)))
}
