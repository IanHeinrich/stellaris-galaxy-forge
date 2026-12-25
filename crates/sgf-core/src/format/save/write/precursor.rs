//! `AddPrecursor` and `RemovePrecursor`: the start of a precursor's chain on an empire, as
//! the precursor's intro event leaves it when a survey fires it. What the intro writes is
//! read from the install by sgf-gamedata and reaches the op as its payload. What it places on
//! the planet surveyed is written by [`super::precursor_planet`].

use crate::Span;
use crate::cst::{self, Node};
use crate::emit::scope::country_scope;
use crate::emit::{Lines, inline, quoted};
use crate::format::save::added::PrecursorMarks;
use crate::format::save::event_chains::chain_of;
use crate::format::save::write::event_target::target_named;
use crate::format::save::write::flags::{
    self, add_flags, add_values, drop_flags, flag_text, today,
};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::planet_entry::named_planet;
use crate::format::save::write::precursor_planet::{self as planet, OnPlanet};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country};
use crate::ops::{
    Edit, EventTargetOf, FlagHolder, Op, OpError, ParseAt, PlacedFlag, PlacedRecord, Plan, Planned,
    PrecursorRemoved, PrecursorStart, PrecursorTaker,
};
use crate::projections::read::flag_value;
use crate::session::Session;
use crate::views::{Capabilities, Flag, FlagValue};

/// What an add or a removal is given.
pub(crate) struct Precursor<'a> {
    pub country: u32,
    pub precursor: &'a str,
    pub name: Option<&'a str>,
    pub body: Option<u32>,
    pub start: &'a PrecursorStart,
}

impl Precursor<'_> {
    fn add(&self, body: Option<u32>, restore: Option<PrecursorRemoved>) -> Op {
        Op::AddPrecursor {
            country: self.country,
            precursor: self.precursor.to_owned(),
            name: self.name.map(str::to_owned),
            body,
            start: self.start.clone(),
            restore,
        }
    }

    fn remove(&self) -> Op {
        Op::RemovePrecursor {
            country: self.country,
            precursor: self.precursor.to_owned(),
            name: self.name.map(str::to_owned),
            body: self.body,
            start: self.start.clone(),
        }
    }

    /// Whether `marks` are what an add of this precursor to this country set.
    pub fn is_of(&self, marks: &PrecursorMarks) -> bool {
        marks.country == self.country && marks.precursor == self.precursor
    }

    /// "the Vultaum precursor", or the key in place of a name the payload does not give.
    fn shown(&self) -> Message {
        Message::new("core.the_precursor").arg("name", self.name.unwrap_or(self.precursor))
    }
}

/// The start of precursor `precursor`'s chain for save country `country`, as the precursor's intro
/// leaves it when a survey fires it: each of `start.country_flags` on the country, dated the save's
/// date, each of `start.global_flags` in the global flags, and for each of `start.event_chains` an
/// `event_chain` record in the country's `events`, its scope the country alone. What `start.planet`
/// places goes on planet `body`: the dig site as `AddDigSite` writes one, the deposit as
/// `AddDeposit` does, the anomaly as `AddAnomaly` does, found by the country, `surveyed_by` naming
/// the country with a site or an anomaly when the planet names nobody, so the game shows the site,
/// the `prevent_anomaly` bit of `binary_flags`, and the flags on the planet, its system and the
/// country, a flag named by a scope ending in that one's id, all dated the save's date. A country
/// that holds other precursors keeps them, and is given this one beside them. One of
/// `start.chosen_flags` on the country, a Lost Makers origin's choice of this precursor, lets it
/// past the global flags, as the intro's trigger does; while any empire holds one, the global flags
/// are the origin's and are not written.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    p: &Precursor,
    restore: Option<&PrecursorRemoved>,
) -> Result<Planned, OpError> {
    let named = checked(s, p, "AddPrecursor")?;
    if planet::region_systems(s, p.precursor).next().is_none() {
        return Err(OpError::NoPrecursorRegion(p.precursor.to_owned()));
    }
    let edit = plan.edit_country(&s.doc, p.country)?;
    let held = Held::of(edit)?;
    if let Some(mark) = held.first_of(&p.start.country_flags, &p.start.event_chains) {
        return Err(OpError::unchanged(
            mark.held()
                .arg("precursor", p.precursor)
                .arg("empire", named.clone()),
        ));
    }
    let reserved = held
        .flags
        .iter()
        .any(|flag| p.start.chosen_flags.contains(flag));
    if let Some(holder) = precursor_taken(s, p.start).filter(|_| !reserved) {
        let refusal = match holder {
            PrecursorTaker::Given(country) => Message::new("errors.op.precursor_taken.given")
                .arg("empire", named_country(&s.graph, country)),
            PrecursorTaker::Reserved(country) => Message::new("errors.op.precursor_taken.reserved")
                .arg("empire", named_country(&s.graph, country)),
            PrecursorTaker::Unknown => Message::new("errors.op.precursor_taken.unknown"),
        };
        return Err(OpError::PrecursorTaken {
            holder,
            refusal: refusal.arg("precursor", p.shown()),
        });
    }
    let on = match p.body {
        Some(body) => Some(OnPlanet::open(s, p, body)?),
        None if !p.start.planet.is_empty() => {
            return Err(OpError::PrecursorNeedsPlanet(p.precursor.to_owned()));
        }
        None => None,
    };
    if let Some(on) = &on {
        planet::check_free(plan, s, on)?;
    }
    let scoped = on.as_ref().map(OnPlanet::country_flags).unwrap_or_default();
    let date = today(&s.doc)?.hours().to_string();
    let edit = plan.edit_country(&s.doc, p.country)?;
    let globals: Vec<(String, Option<FlagValue>)> = match restore {
        Some(restore) => {
            put_flags_back(edit, &restore.country_flags)?;
            put_records_back(edit, p, &restore.event_chains)?;
            let held = restore.global_flags.iter();
            held.map(|flag| (flag.name.clone(), Some(flag.value.clone())))
                .collect()
        }
        None => {
            let dated: Vec<(&str, String)> = p
                .start
                .country_flags
                .iter()
                .chain(&scoped)
                .map(|flag| (flag.as_str(), date.clone()))
                .collect();
            add_flags(edit, &dated, &place::country::FLAGS)?;
            for chain in &p.start.event_chains {
                write_chain(edit, p.country, chain)?;
            }
            // A global an origin's choice set stays the origin's.
            let origins = reserved_anywhere(s, p.start);
            let fresh = p.start.global_flags.iter().filter(|name| {
                !origins && !s.graph.global_flags.iter().any(|held| &held.name == *name)
            });
            fresh.map(|name| (name.clone(), None)).collect()
        }
    };
    for (name, value) in globals {
        flags::plan_add(plan, s, FlagHolder::Galaxy, &name, value)?;
    }
    let Some(on) = on else {
        return Ok(Planned {
            description: Message::new("ops.added_precursor")
                .arg("precursor", p.shown())
                .arg("empire", named),
            inverse: p.remove(),
        });
    };
    let date = date
        .parse()
        .map_err(|_| OpError::parse(ParseAt::Meta, 0, "the date is past the flags' range"))?;
    planet::place(plan, s, p, &on, date, restore)?;
    Ok(Planned {
        description: Message::new("ops.added_precursor_on")
            .arg("precursor", p.shown())
            .arg("empire", named)
            .arg("planet", named_planet(s, on.body)?),
        inverse: p.remove(),
    })
}

/// What `AddPrecursor` writes, taken out: the start's country flags and global flags, the country's
/// `event_chain` records of its chains, and what `start.planet` placed on planet `body`, or on the
/// planet holding the start's dig site or anomaly when `body` is omitted: the site, a deposit of
/// the type, the anomaly, and the flags. Refused once the chain has gone on
/// (`OpError::PrecursorProgressed`): a counter of one of those records above 0, one of the chains
/// or `start.progress_chains` begun or completed, one of `start.progress_flags` on the country, the
/// dig site gone, dug, or past its first stage or clue, or the anomaly gone. The start's global
/// flags stay while an empire holds one of `start.chosen_flags`.
pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, p: &Precursor) -> Result<Planned, OpError> {
    let named = checked(s, p, "RemovePrecursor")?;
    let edit = plan.edit_country(&s.doc, p.country)?;
    let held = Held::of(edit)?;
    if held
        .first_of(&p.start.country_flags, &p.start.event_chains)
        .is_none()
    {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.precursor_not_held")
                .arg("precursor", p.precursor)
                .arg("empire", named.clone()),
        ));
    }
    let progressed = |progress| OpError::PrecursorProgressed {
        country: p.country,
        name: named.clone(),
        progress,
    };
    if let Some(progress) = held.progress(p.start) {
        return Err(progressed(progress));
    }
    let on = match (p.body, p.start.planet.is_empty()) {
        (_, true) => None,
        (Some(body), false) => Some(OnPlanet::open(s, p, body)?),
        (None, false) => {
            let found = found_anomalies(edit)?;
            Some(OnPlanet::open(s, p, planet::find(s, p, &named, &found)?)?)
        }
    };
    if let Some(on) = &on
        && let Some(progress) = planet::progress(s, p, on)?
    {
        return Err(progressed(progress));
    }
    let scoped = on.as_ref().map(OnPlanet::country_flags).unwrap_or_default();
    let ours = |flag: &str| {
        p.start
            .country_flags
            .iter()
            .chain(&scoped)
            .any(|f| f == flag)
    };
    let edit = plan.edit_country(&s.doc, p.country)?;
    let mut removed = PrecursorRemoved::default();
    let entity = edit.entity()?.clone();
    if let Some(block) = entity.find(keys::FLAGS, &edit.buf) {
        for (index, flag) in block.children().iter().enumerate() {
            let Some(name) = flag.key_str(&edit.buf) else {
                continue;
            };
            if ours(name) {
                removed.country_flags.push(PlacedFlag {
                    flag: Flag {
                        name: name.to_owned(),
                        value: flag_value(flag, &edit.buf),
                    },
                    index: index as u32,
                });
            }
        }
    }
    let mut records: Vec<Span> = Vec::new();
    if let Some(events) = entity.find(keys::EVENTS, &edit.buf) {
        for (index, statement) in events.children().iter().enumerate() {
            if chain_of(statement, &edit.buf).is_some_and(|c| p.start.event_chains.contains(&c)) {
                removed.event_chains.push(PlacedRecord {
                    text: edit.text(statement.span()).to_owned(),
                    index: index as u32,
                });
                records.push(statement.span());
            }
        }
    }
    drop_flags(edit, ours)?;
    for record in records {
        edit.bytes().remove_statement(record);
    }
    removed.global_flags = s
        .graph
        .global_flags
        .iter()
        .filter(|held| p.start.global_flags.contains(&held.name))
        .filter(|_| !reserved_anywhere(s, p.start))
        .cloned()
        .collect();
    for flag in &removed.global_flags {
        flags::plan_remove(plan, s, FlagHolder::Galaxy, &flag.name)?;
    }
    let Some(on) = on else {
        return Ok(Planned {
            description: Message::new("ops.removed_precursor")
                .arg("precursor", p.shown())
                .arg("empire", named),
            inverse: p.add(p.body, Some(removed)),
        });
    };
    removed.planet_flags = planet::take(plan, s, p, &on)?;
    Ok(Planned {
        description: Message::new("ops.removed_precursor_on")
            .arg("precursor", p.shown())
            .arg("empire", named)
            .arg("planet", named_planet(s, on.body)?),
        inverse: p.add(Some(on.body), Some(removed)),
    })
}

/// Whether the galaxy of `session` holds one of `start`'s global flags, which keep its
/// precursor to one empire of a galaxy, and then who has it: the empire holding one of its
/// intro flags, else the one whose origin chose it.
pub fn precursor_taken(session: &Session, start: &PrecursorStart) -> Option<PrecursorTaker> {
    let graph = &session.graph;
    let held = start
        .global_flags
        .iter()
        .any(|flag| graph.global_flags.iter().any(|held| &held.name == flag));
    if !held {
        return None;
    }
    if let Some(country) = holding(session, &start.country_flags) {
        return Some(PrecursorTaker::Given(country));
    }
    let reserved = holding(session, &start.chosen_flags);
    Some(reserved.map_or(PrecursorTaker::Unknown, PrecursorTaker::Reserved))
}

/// Whether save country `country` of `session` holds any mark of `start`: one of its country,
/// chosen or progress flags, or one of its chains or progress chains begun or completed.
pub fn holds_precursor(
    session: &Session,
    country: u32,
    start: &PrecursorStart,
) -> Result<bool, OpError> {
    let caps = Capabilities::of(&session.doc);
    if !caps.precursors || !caps.flags.country {
        return Err(OpError::Unsupported {
            op: Message::new("errors.doing.precursor_marks"),
            kind: session.doc.kind(),
        });
    }
    let mut plan = Plan::new();
    let held = Held::of(plan.edit_country(&session.doc, country)?)?;
    let flags: Vec<String> = [
        &start.country_flags,
        &start.chosen_flags,
        &start.progress_flags,
    ]
    .into_iter()
    .flatten()
    .cloned()
    .collect();
    let chains: Vec<String> = [&start.event_chains, &start.progress_chains]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    Ok(held.first_of(&flags, &chains).is_some())
}

/// The first empire holding one of `flags`.
fn holding(session: &Session, flags: &[String]) -> Option<u32> {
    let countries = session.graph.countries.iter();
    countries
        .filter(|country| country.flags.iter().any(|flag| flags.contains(&flag.name)))
        .map(|country| country.id)
        .next()
}

/// Whether an empire's origin chose the precursor of `start`: its global flags are then
/// the origin's, set at the start of the game.
fn reserved_anywhere(s: &Session, start: &PrecursorStart) -> bool {
    holding(s, &start.chosen_flags).is_some()
}

/// The planets the country lists in its `events.anomalies`.
fn found_anomalies(edit: &Edit) -> Result<Vec<u32>, OpError> {
    let entity = edit.entity()?;
    let list = entity
        .find(keys::EVENTS, &edit.buf)
        .and_then(|events| events.find(keys::ANOMALIES, &edit.buf));
    Ok(list
        .into_iter()
        .flat_map(Node::children)
        .filter_map(|id| id.scalar_str(&edit.buf)?.parse().ok())
        .collect())
}

/// What a description calls the country, once the document is known to take the op, the
/// country to exist and every name to read as one key; a `body` is refused for a start that
/// places nothing on a planet.
fn checked(s: &Session, p: &Precursor, op: &'static str) -> Result<Message, OpError> {
    let caps = Capabilities::of(&s.doc);
    if !caps.precursors || !caps.flags.country {
        return Err(OpError::Unsupported {
            op: Message::text(op),
            kind: s.doc.kind(),
        });
    }
    if p.body.is_some() && p.start.planet.is_empty() {
        return Err(OpError::PrecursorPlacesNothing(p.precursor.to_owned()));
    }
    check_text("errors.what.precursor", p.precursor, Form::Bare)?;
    let start = p.start;
    let names = [
        &start.country_flags,
        &start.global_flags,
        &start.progress_flags,
        &start.chosen_flags,
    ];
    let placed = start.planet.flags.iter().map(|flag| &flag.name);
    for name in names.into_iter().flatten().chain(placed) {
        check_text("errors.what.flag", name, Form::Bare)?;
    }
    let chains = [&start.event_chains, &start.progress_chains];
    for chain in chains.into_iter().flatten() {
        check_text("errors.what.event_chain", chain, Form::Bare)?;
    }
    target_named(s, EventTargetOf::Country { country: p.country })
}

/// The country's flags, and its event chains begun and completed.
struct Held {
    flags: Vec<String>,
    /// Each `event_chain` record, by the chain it names.
    chains: Vec<(String, Node)>,
    completed: Vec<String>,
    src: Vec<u8>,
}

impl Held {
    fn of(edit: &Edit) -> Result<Self, OpError> {
        let entity = edit.entity()?;
        let src = &edit.buf;
        let flags = entity
            .find(keys::FLAGS, src)
            .into_iter()
            .flat_map(Node::children)
            .filter_map(|flag| flag.key_str(src).map(str::to_owned))
            .collect();
        let events = entity.find(keys::EVENTS, src);
        let chains = events
            .into_iter()
            .flat_map(Node::children)
            .filter_map(|record| Some((chain_of(record, src)?, record.clone())))
            .collect();
        let completed = events
            .into_iter()
            .flat_map(|events| events.find_all(keys::COMPLETED_EVENT_CHAIN, src))
            .filter_map(|line| line.scalar_str(src).map(unquoted))
            .collect();
        Ok(Self {
            flags,
            chains,
            completed,
            src: src.to_vec(),
        })
    }

    /// The first of `flags` the country holds, else the first of `chains` it has begun or
    /// completed.
    fn first_of(&self, flags: &[String], chains: &[String]) -> Option<Mark> {
        if let Some(flag) = flags.iter().find(|flag| self.flags.contains(flag)) {
            return Some(Mark::Flag(flag.clone()));
        }
        chains.iter().find_map(|chain| {
            if self.chains.iter().any(|(held, _)| held == chain) {
                Some(Mark::Chain(chain.clone()))
            } else if self.completed.contains(chain) {
                Some(Mark::CompletedChain(chain.clone()))
            } else {
                None
            }
        })
    }

    /// How the start's chain has gone on, when it has: a counter of one of its records
    /// above 0, one of its chains completed, or one of its progress flags held.
    fn progress(&self, start: &PrecursorStart) -> Option<Message> {
        for (chain, record) in &self.chains {
            if !start.event_chains.contains(chain) {
                continue;
            }
            let counters = record.find(keys::COUNTER, &self.src).into_iter();
            for counter in counters.flat_map(Node::children) {
                let value = counter
                    .scalar_str(&self.src)
                    .and_then(|v| v.parse::<f64>().ok());
                if value.is_some_and(|value| value > 0.0) {
                    let name = counter.key_str(&self.src).unwrap_or_default();
                    return Some(
                        Message::new("errors.reason.chain_counter")
                            .arg("chain", chain)
                            .arg("counter", name),
                    );
                }
            }
        }
        if let Some(chain) = start
            .event_chains
            .iter()
            .find(|chain| self.completed.contains(chain))
        {
            return Some(Message::new("errors.reason.chain_completed").arg("chain", chain));
        }
        if let Some(chain) = start.progress_chains.iter().find(|chain| {
            self.completed.contains(chain) || self.chains.iter().any(|(held, _)| held == *chain)
        }) {
            return Some(Message::new("errors.reason.chain_begun").arg("chain", chain.as_str()));
        }
        start
            .progress_flags
            .iter()
            .find(|flag| self.flags.contains(flag))
            .map(|flag| Message::new("errors.reason.holds_progress_flag").arg("flag", flag))
    }
}

/// What shows a country holds a precursor's start.
enum Mark {
    Flag(String),
    /// Begun.
    Chain(String),
    CompletedChain(String),
}

impl Mark {
    /// The refusal of a precursor the country holds, for its arguments `precursor` and `empire`.
    fn held(&self) -> Message {
        match self {
            Self::Flag(flag) => {
                Message::new("errors.unchanged.precursor_held.flag").arg("flag", flag)
            }
            Self::Chain(chain) => {
                Message::new("errors.unchanged.precursor_held.chain").arg("chain", chain)
            }
            Self::CompletedChain(chain) => {
                Message::new("errors.unchanged.precursor_held.completed_chain").arg("chain", chain)
            }
        }
    }
}

fn unquoted(text: &str) -> String {
    text.trim_matches('"').to_owned()
}

/// Write an `event_chain` record of `chain` in the country's `events`, after the last it
/// holds, or where the game writes the first.
fn write_chain(edit: &mut Edit, country: u32, chain: &str) -> Result<(), OpError> {
    let text = |indent: &[u8]| inline(indent, &chain_record(indent, country, chain));
    let last = events(edit)?
        .find_all(keys::EVENT_CHAIN, &edit.buf)
        .last()
        .map(Node::span);
    match last {
        Some(last) => {
            let text = text(&edit.indent(last.start));
            edit.bytes().insert_after(last.end, &text);
            Ok(())
        }
        None => insert_key(edit, &[keys::EVENTS], &place::country::EVENT_CHAIN, text),
    }
}

/// The country's `events` block.
fn events(edit: &Edit) -> Result<Node, OpError> {
    let entity = edit.entity()?;
    let events = entity
        .find(keys::EVENTS, &edit.buf)
        .ok_or_else(|| edit.parse_error(entity.span().start, "the country has no events"))?;
    if events.scalar_span().is_some() {
        return Err(edit.parse_error(events.span().start, "events is not a block"));
    }
    Ok(events.clone())
}

/// The record of `chain` begun for `country`, as the game writes one whose scope is the
/// country alone, indented with `indent` and ending its line.
fn chain_record(indent: &[u8], country: u32, chain: &str) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.open(0, keys::EVENT_CHAIN);
    w.pair(1, keys::EVENT_CHAIN, &quoted(chain));
    w.open(1, keys::SCOPE);
    country_scope(&mut w, 2, country, chain);
    w.close(1);
    w.close(0);
    w.into_bytes()
}

/// Write back each statement that stood at one of `indices` in `block`, in that order, as
/// `text` gives the `k`th for the indentation it lands beside: the `k`th before the
/// statement now at `index - k`, which the ones written back before it had stood ahead of,
/// or after the last statement. `false` when the block holds nothing to write beside.
fn put_back(
    edit: &mut Edit,
    block: &Node,
    indices: &[u32],
    mut text: impl FnMut(usize, &[u8]) -> String,
) -> bool {
    let children: Vec<Span> = block.children().iter().map(Node::span).collect();
    let Some(&last) = children.last() else {
        return false;
    };
    for (k, index) in indices.iter().enumerate() {
        match (*index as usize)
            .checked_sub(k)
            .and_then(|at| children.get(at))
        {
            Some(&before) => {
                let text = text(k, &edit.indent(before.start));
                edit.bytes().insert_before(before, &text);
            }
            None => {
                let text = text(k, &edit.indent(last.start));
                edit.bytes().insert_after(last.end, &text);
            }
        }
    }
    true
}

/// The flags of a removal written back with their values where they stood.
fn put_flags_back(edit: &mut Edit, flags: &[PlacedFlag]) -> Result<(), OpError> {
    let mut flags = flags.to_vec();
    flags.sort_by_key(|placed| placed.index);
    let indices: Vec<u32> = flags.iter().map(|placed| placed.index).collect();
    let block = edit.entity()?.find(keys::FLAGS, &edit.buf).cloned();
    let text = |k: usize, indent: &[u8]| {
        let Flag { name, value } = &flags[k].flag;
        flag_text(name, value.clone(), indent)
    };
    if block.is_some_and(|block| put_back(edit, &block, &indices, text)) {
        return Ok(());
    }
    let values: Vec<(&str, _)> = flags
        .iter()
        .map(|placed| (placed.flag.name.as_str(), placed.flag.value.clone()))
        .collect();
    add_values(edit, &values, &place::country::FLAGS)
}

/// The records of a removal written back as their text where they stood, each first read
/// as one `event_chain` block of one of the start's chains.
fn put_records_back(
    edit: &mut Edit,
    p: &Precursor,
    records: &[PlacedRecord],
) -> Result<(), OpError> {
    let mut records = records.to_vec();
    records.sort_by_key(|record| record.index);
    for record in &records {
        let root = cst::parse_script(record.text.as_bytes(), 0).ok();
        let chain = root.as_ref().and_then(|root| match root.children() {
            [one] => chain_of(one, record.text.as_bytes()),
            _ => None,
        });
        if !chain.is_some_and(|chain| p.start.event_chains.contains(&chain)) {
            return Err(OpError::parse(
                ParseAt::Country(p.country),
                0,
                "a record to write back is not one event_chain block of the start's chains",
            ));
        }
    }
    let indices: Vec<u32> = records.iter().map(|record| record.index).collect();
    let block = events(edit)?;
    if put_back(edit, &block, &indices, |k, _| records[k].text.clone()) {
        return Ok(());
    }
    for record in &records {
        insert_key(edit, &[keys::EVENTS], &place::country::EVENT_CHAIN, |_| {
            record.text.clone()
        })?;
    }
    Ok(())
}
