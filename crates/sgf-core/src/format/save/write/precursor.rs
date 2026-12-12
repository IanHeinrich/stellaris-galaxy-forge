//! `AddPrecursor` and `RemovePrecursor`: the start of a precursor's chain on an empire, as
//! the precursor's intro event leaves it when a survey fires it. What the intro writes is
//! read from the install by sgf-gamedata and reaches the op as its payload.

use crate::NULL_ID;
use crate::Span;
use crate::cst::{self, Node};
use crate::emit::{Lines, inline, quoted};
use crate::format::save::write::event_target::target_named;
use crate::format::save::write::flags::{
    self, add_flags, add_values, drop_flags, flag_text, today,
};
use crate::format::save::write::place::{self, insert_key};
use crate::keys;
use crate::ops::rules::{Form, check_text};
use crate::ops::{
    Edit, EventTargetOf, FlagHolder, Op, OpError, ParseAt, PlacedFlag, PlacedRecord, Plan, Planned,
    PrecursorMark, PrecursorMarks, PrecursorRemoved, PrecursorStart,
};
use crate::projections::read::{self, flag_value};
use crate::rng;
use crate::session::Session;
use crate::views::{Capabilities, Flag, FlagValue};

/// What an add or a removal is given.
pub(crate) struct Precursor<'a> {
    pub country: u32,
    pub precursor: &'a str,
    pub name: Option<&'a str>,
    pub body: Option<u32>,
    pub start: &'a PrecursorStart,
    pub held: &'a PrecursorMarks,
}

impl Precursor<'_> {
    fn add(&self, restore: Option<PrecursorRemoved>) -> Op {
        Op::AddPrecursor {
            country: self.country,
            precursor: self.precursor.to_owned(),
            name: self.name.map(str::to_owned),
            body: self.body,
            start: self.start.clone(),
            held: self.held.clone(),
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
            held: self.held.clone(),
        }
    }

    /// "the Vultaum precursor", or the key in place of a name the payload does not give.
    fn shown(&self) -> String {
        format!("the {} precursor", self.name.unwrap_or(self.precursor))
    }
}

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    p: &Precursor,
    restore: Option<&PrecursorRemoved>,
) -> Result<Planned, OpError> {
    let named = checked(s, p, "AddPrecursor")?;
    if !s
        .graph
        .systems
        .values()
        .any(|system| system.flags.iter().any(|flag| flag.name == p.precursor))
    {
        return Err(OpError::NoPrecursorRegion(p.precursor.to_owned()));
    }
    let edit = plan.edit_country(&s.doc, p.country)?;
    let held = Held::of(edit)?;
    if let Some(mark) = held.first_of(&p.start.country_flags, &p.start.event_chains) {
        return Err(OpError::unchanged(
            format!("precursor {}", p.precursor),
            format!("is already {named}'s: it holds {mark}"),
        ));
    }
    if let Some(mark) = held.first_of(&p.held.country_flags, &p.held.event_chains) {
        return Err(OpError::HasPrecursor {
            country: p.country,
            name: named,
            mark,
        });
    }
    let globals: Vec<(String, Option<FlagValue>)> = match restore {
        Some(restore) => {
            put_flags_back(edit, &restore.country_flags)?;
            put_records_back(edit, p, &restore.event_chains)?;
            let held = restore.global_flags.iter();
            held.map(|flag| (flag.name.clone(), Some(flag.value.clone())))
                .collect()
        }
        None => {
            let date = today(&s.doc)?;
            let dated: Vec<(&str, String)> = p
                .start
                .country_flags
                .iter()
                .map(|flag| (flag.as_str(), date.clone()))
                .collect();
            add_flags(edit, &dated, &place::country::FLAGS)?;
            for chain in &p.start.event_chains {
                write_chain(edit, p.country, chain)?;
            }
            let fresh = p.start.global_flags.iter();
            fresh.map(|name| (name.clone(), None)).collect()
        }
    };
    for (name, value) in globals {
        flags::plan_add(plan, s, FlagHolder::Galaxy, &name, value)?;
    }
    Ok(Planned {
        description: format!("Added {} to {named}", p.shown()),
        inverse: p.remove(),
    })
}

pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, p: &Precursor) -> Result<Planned, OpError> {
    let named = checked(s, p, "RemovePrecursor")?;
    let edit = plan.edit_country(&s.doc, p.country)?;
    let held = Held::of(edit)?;
    if held
        .first_of(&p.start.country_flags, &p.start.event_chains)
        .is_none()
    {
        return Err(OpError::unchanged(
            format!("precursor {}", p.precursor),
            format!("is not {named}'s"),
        ));
    }
    if let Some(progress) = held.progress(p.start) {
        return Err(OpError::PrecursorProgressed {
            country: p.country,
            name: named,
            progress,
        });
    }
    let mut removed = PrecursorRemoved::default();
    let entity = edit.entity()?.clone();
    if let Some(block) = entity.find(keys::FLAGS, &edit.buf) {
        for (index, flag) in block.children().iter().enumerate() {
            let Some(name) = flag.key_str(&edit.buf) else {
                continue;
            };
            if p.start.country_flags.iter().any(|f| f == name) {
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
    drop_flags(edit, |flag| p.start.country_flags.iter().any(|f| f == flag))?;
    for record in records {
        edit.bytes().remove_statement(record);
    }
    removed.global_flags = s
        .graph
        .global_flags
        .iter()
        .filter(|held| p.start.global_flags.contains(&held.name))
        .cloned()
        .collect();
    for flag in &removed.global_flags {
        flags::plan_remove(plan, s, FlagHolder::Galaxy, &flag.name)?;
    }
    Ok(Planned {
        description: format!("Removed {} from {named}", p.shown()),
        inverse: p.add(Some(removed)),
    })
}

/// What a description calls the country, once the document is known to take the op, the
/// country to exist and every name to read as one key; a `body` is refused, since no start
/// the payload can carry places anything on a planet.
fn checked(s: &Session, p: &Precursor, op: &'static str) -> Result<String, OpError> {
    let caps = Capabilities::of(&s.doc);
    if !caps.precursors || !caps.flags.country {
        return Err(OpError::Unsupported {
            op,
            kind: s.doc.kind(),
        });
    }
    if p.body.is_some() {
        return Err(OpError::PrecursorPlacesNothing(p.precursor.to_owned()));
    }
    check_text("a precursor", p.precursor, Form::Bare)?;
    let start = p.start;
    let names = [
        &start.country_flags,
        &start.global_flags,
        &start.progress_flags,
        &p.held.country_flags,
    ];
    for name in names.into_iter().flatten() {
        check_text("a flag", name, Form::Bare)?;
    }
    for chain in start.event_chains.iter().chain(&p.held.event_chains) {
        check_text("an event chain", chain, Form::Bare)?;
    }
    target_named(s, EventTargetOf::Country { country: p.country })
}

/// The chain an `event_chain` record of a country's `events` names; `None` for any other
/// statement.
fn chain_of(statement: &Node, src: &[u8]) -> Option<String> {
    if statement.key_str(src) != Some(keys::EVENT_CHAIN) {
        return None;
    }
    read::scalar(statement, keys::EVENT_CHAIN, src).map(unquoted)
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
    fn first_of(&self, flags: &[String], chains: &[String]) -> Option<PrecursorMark> {
        if let Some(flag) = flags.iter().find(|flag| self.flags.contains(flag)) {
            return Some(PrecursorMark::Flag(flag.clone()));
        }
        chains.iter().find_map(|chain| {
            if self.chains.iter().any(|(held, _)| held == chain) {
                Some(PrecursorMark::Chain(chain.clone()))
            } else if self.completed.contains(chain) {
                Some(PrecursorMark::CompletedChain(chain.clone()))
            } else {
                None
            }
        })
    }

    /// How the start's chain has gone on, when it has: a counter of one of its records
    /// above 0, one of its chains completed, or one of its progress flags held.
    fn progress(&self, start: &PrecursorStart) -> Option<String> {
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
                    return Some(format!("{chain}'s counter {name} is above 0"));
                }
            }
        }
        if let Some(chain) = start
            .event_chains
            .iter()
            .find(|chain| self.completed.contains(chain))
        {
            return Some(format!("{chain} is completed"));
        }
        start
            .progress_flags
            .iter()
            .find(|flag| self.flags.contains(flag))
            .map(|flag| format!("it holds the flag {flag}"))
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
    w.pair(2, keys::TYPE, keys::COUNTRY);
    w.pair(2, keys::ID, &country.to_string());
    w.pair(2, keys::OPENER_ID, &NULL_ID.to_string());
    w.pair(
        2,
        keys::RANDOM,
        &format!("{{ 0 {} }}", seed(country, chain)),
    );
    w.pair(2, keys::RANDOM_ALLOWED, "yes");
    w.close(1);
    w.close(0);
    w.into_bytes()
}

/// The scope's random seed, which the game draws afresh for each scope it saves: one fixed
/// by the country and the chain, so the op writes the same bytes each time.
fn seed(country: u32, chain: &str) -> u32 {
    let folded = chain.bytes().fold(u64::from(country), |acc, byte| {
        rng::mix(acc ^ u64::from(byte))
    });
    (rng::mix(folded) >> 32) as u32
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
