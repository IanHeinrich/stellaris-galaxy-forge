//! The flags an entity's `flags` block holds, written and taken out, and the dates the game
//! gives a flag it sets: `AddFlag` and `RemoveFlag` for the galaxy, a system, a body and a
//! country, and the marker flags other ops write beside what they add.

use crate::Span;
use crate::archive;
use crate::cst::Node;
use crate::date::GameDate;
use crate::document::Document;
use crate::emit::{Lines, inline};
use crate::format::save::entity_at;
use crate::format::save::write::event_target::target_named;
use crate::format::save::write::place::{self, Place, insert_key};
use crate::format::save::write::planet_entry::PlanetEntry;
use crate::keys::{self, GAME_STARTED};
use crate::message::Message;
use crate::ops::rules::{Form, check_text, check_value};
use crate::ops::{Edit, FlagHolder, Op, OpError, ParseAt, Plan, Planned};
use crate::overlay::Anchor;
use crate::projections::read::flag_value;
use crate::session::Session;
use crate::views::{Capabilities, FlagValue};

/// The save's day one: the date of its global `game_started` flag, which a mod that moves the
/// start year moves too, or [`GameDate::START`] once that flag is gone.
pub(crate) fn day_one(doc: &Document) -> String {
    doc.index()
        .section(keys::FLAGS)
        .and_then(|section| {
            entity_at(doc, Anchor::Original(section.stmt))
                .ok()
                .flatten()
        })
        .and_then(|(flags, bytes)| {
            let date = flags.find(GAME_STARTED, bytes)?.scalar_str(bytes)?;
            Some(date.to_owned())
        })
        .unwrap_or_else(|| GameDate::START.hours().to_string())
}

/// The flags of entity `node` that `gone` picks, or its whole `flags` block when they are
/// all it holds.
pub(crate) fn flag_spans(node: &Node, src: &[u8], gone: impl Fn(&str) -> bool) -> Vec<Span> {
    let Some(flags) = node.find(keys::FLAGS, src) else {
        return Vec::new();
    };
    let picked: Vec<Span> = flags
        .children()
        .iter()
        .filter(|flag| flag.key_str(src).is_some_and(&gone))
        .map(Node::span)
        .collect();
    if !picked.is_empty() && picked.len() == flags.children().len() {
        return vec![flags.span()];
    }
    picked
}

/// Take the flags `gone` picks off the entity `edit` holds, as [`flag_spans`] finds them.
/// Whether any went.
pub(crate) fn drop_flags(edit: &mut Edit, gone: impl Fn(&str) -> bool) -> Result<bool, OpError> {
    let spans = flag_spans(edit.entity()?, &edit.buf, gone);
    for &span in &spans {
        edit.bytes().remove_statement(span);
    }
    Ok(!spans.is_empty())
}

/// Give the entity `edit` holds the flags `flags`, each with its date, after its last flag,
/// writing its `flags` block where `place` says when it has none.
pub(crate) fn add_flags(
    edit: &mut Edit,
    flags: &[(&str, String)],
    place: &Place,
) -> Result<(), OpError> {
    write_flags(edit, &dated(flags), place)
}

fn dated<'a>(flags: &[(&str, String)]) -> Vec<NewFlag<'a>> {
    flags
        .iter()
        .map(|(flag, date)| NewFlag::Line(format!("{flag}={date}")))
        .collect()
}

/// Take the flags `gone` picks off the entity `edit` holds and give it the flags `flags`, as
/// [`drop_flags`] and [`add_flags`] do in one edit, whose block is written anew when every
/// flag in it goes.
pub(crate) fn replace_flags(
    edit: &mut Edit,
    gone: impl Fn(&str) -> bool,
    flags: &[(&str, String)],
    place: &Place,
) -> Result<(), OpError> {
    let block = edit.entity()?.find(keys::FLAGS, &edit.buf).cloned();
    let emptied = block.filter(|block| {
        let kept = |flag: &Node| !flag.key_str(&edit.buf).is_some_and(&gone);
        !flags.is_empty() && !block.children().iter().any(kept)
    });
    let Some(block) = emptied else {
        drop_flags(edit, gone)?;
        return add_flags(edit, flags, place);
    };
    let indent = edit.indent(block.span().start);
    let text = block_text(&dated(flags), &indent);
    edit.bytes().replace_statement(block.span(), &text);
    Ok(())
}

/// Give the entity `edit` holds the flags `flags`, each with its value, after its last flag,
/// writing its `flags` block where `place` says when it has none.
pub(crate) fn add_values(
    edit: &mut Edit,
    flags: &[(&str, FlagValue)],
    place: &Place,
) -> Result<(), OpError> {
    let lines: Vec<NewFlag> = flags
        .iter()
        .map(|(name, value)| NewFlag::of(name, value.clone()))
        .collect();
    write_flags(edit, &lines, place)
}

/// Give the entity `edit` holds each of `flags` it lacks, each once, as [`add_values`] does.
pub(crate) fn add_missing(
    edit: &mut Edit,
    flags: Vec<(&str, FlagValue)>,
    place: &Place,
) -> Result<(), OpError> {
    let block = edit.entity()?.find(keys::FLAGS, &edit.buf);
    let mut new: Vec<(&str, FlagValue)> = Vec::new();
    for (name, value) in flags {
        let held = block.is_some_and(|block| block.find(name, &edit.buf).is_some());
        if !held && !new.iter().any(|(set, _)| *set == name) {
            new.push((name, value));
        }
    }
    add_values(edit, &new, place)
}

/// The value of a flag the game sets on the save's current date.
pub(crate) fn set_today(doc: &Document) -> Result<FlagValue, OpError> {
    let hours = today(doc)?.hours();
    Ok(match u32::try_from(hours) {
        Ok(date) => FlagValue::Plain { date },
        Err(_) => FlagValue::Other {
            text: hours.to_string(),
        },
    })
}

/// Flag `name` holding `value`, as a statement written where one indented `indent` stands.
pub(crate) fn flag_text(name: &str, value: FlagValue, indent: &[u8]) -> String {
    NewFlag::of(name, value).text(indent)
}

/// One flag to write: a `name=<date>` line, or a timer's block.
enum NewFlag<'a> {
    Line(String),
    Timed { name: &'a str, date: u32, days: i32 },
}

impl<'a> NewFlag<'a> {
    fn of(name: &'a str, value: FlagValue) -> Self {
        match value {
            FlagValue::Plain { date } => Self::Line(format!("{name}={date}")),
            FlagValue::Timed { date, days } => Self::Timed { name, date, days },
            FlagValue::Other { text } => Self::Line(format!("{name}={text}")),
        }
    }

    /// The flag at `depth` below `w`'s indentation, as the game writes it.
    fn write(&self, w: &mut Lines, depth: usize) {
        match *self {
            Self::Line(ref line) => w.line(depth, line),
            Self::Timed { name, date, days } => {
                w.open(depth, name);
                w.pair(depth + 1, keys::FLAG_DATE, &date.to_string());
                w.pair(depth + 1, keys::FLAG_DAYS, &days.to_string());
                w.close(depth);
            }
        }
    }

    /// The flag as a statement written where one indented `indent` stands.
    fn text(&self, indent: &[u8]) -> String {
        let mut w = Lines::new(indent);
        self.write(&mut w, 0);
        inline(indent, &w.into_bytes())
    }
}

/// Write `flags` after the last flag of the entity `edit` holds, writing its `flags` block
/// where `place` says when it has none or an empty one.
fn write_flags(edit: &mut Edit, flags: &[NewFlag], place: &Place) -> Result<(), OpError> {
    if flags.is_empty() {
        return Ok(());
    }
    let block = edit.entity()?.find(keys::FLAGS, &edit.buf).cloned();
    if let Some(last) = block.as_ref().and_then(|block| block.children().last()) {
        append(edit, last.span(), flags);
        return Ok(());
    }
    match block {
        Some(block) => {
            let text = block_text(flags, &edit.indent(block.span().start));
            edit.bytes().replace_statement(block.span(), &text);
        }
        None => insert_key(edit, &[], place, |indent| block_text(flags, indent))?,
    }
    Ok(())
}

/// A `flags` block of `flags` as a statement written where one indented `indent` stands.
fn block_text(flags: &[NewFlag], indent: &[u8]) -> String {
    let mut w = Lines::new(indent);
    w.open(0, keys::FLAGS);
    for flag in flags {
        flag.write(&mut w, 1);
    }
    w.close(0);
    inline(indent, &w.into_bytes())
}

/// Write `flags` after the flag at `last`, each in its shape.
fn append(edit: &mut Edit, last: Span, flags: &[NewFlag]) {
    let indent = edit.indent(last.start);
    for flag in flags {
        let text = flag.text(&indent);
        edit.bytes().insert_after(last.end, &text);
    }
}

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    holder: FlagHolder,
    name: &str,
    value: Option<FlagValue>,
) -> Result<Planned, OpError> {
    let named = checked(s, holder, name, "AddFlag")?;
    let value = match value {
        Some(FlagValue::Other { text }) => {
            check_value("errors.what.flag_value", &text)?;
            FlagValue::Other { text }
        }
        Some(value) => value,
        None => set_today(&s.doc)?,
    };
    let edit = holder_edit(plan, s, holder)?;
    if !lines(edit, holder, name)?.is_empty() {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.flag_on")
                .arg("flag", name)
                .arg("holder", named),
        ));
    }
    let flag = [NewFlag::of(name, value)];
    match holder {
        FlagHolder::Galaxy => {
            let block = edit.entity()?.clone();
            match block.children().last() {
                Some(last) => append(edit, last.span(), &flag),
                // An empty block written on one line, `flags={ }`, takes the flag between
                // its braces.
                None if !edit.starts_line(block.value_span().end - 1) => {
                    let indent = edit.indent(block.span().start);
                    edit.insert_first(block.value_span(), None, &flag[0].text(&indent));
                }
                None => {
                    let (at, indent) = edit.before_close(&block);
                    let eol = edit.eol(at);
                    let line = [&indent[..], flag[0].text(&indent).as_bytes(), eol].concat();
                    edit.insert(at, line);
                }
            }
        }
        FlagHolder::System { .. } => write_flags(edit, &flag, &place::system::FLAGS)?,
        FlagHolder::Body { .. } => write_flags(edit, &flag, &place::planet::FLAGS)?,
        FlagHolder::Country { .. } => write_flags(edit, &flag, &place::country::FLAGS)?,
    }
    Ok(Planned {
        description: Message::new("ops.added_flag")
            .arg("flag", name)
            .arg("holder", named),
        inverse: Op::RemoveFlag {
            holder,
            name: name.to_owned(),
        },
    })
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    holder: FlagHolder,
    name: &str,
) -> Result<Planned, OpError> {
    let named = checked(s, holder, name, "RemoveFlag")?;
    let edit = holder_edit(plan, s, holder)?;
    let held = lines(edit, holder, name)?;
    let Some(first) = held.first() else {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.flag_not_on")
                .arg("flag", name)
                .arg("holder", named),
        ));
    };
    let value = flag_value(first, &edit.buf);
    let spans: Vec<Span> = match holder {
        FlagHolder::Galaxy => held.iter().map(Node::span).collect(),
        _ => flag_spans(edit.entity()?, &edit.buf, |flag| flag == name),
    };
    for span in spans {
        edit.bytes().remove_statement(span);
    }
    Ok(Planned {
        description: Message::new("ops.removed_flag")
            .arg("flag", name)
            .arg("holder", named),
        inverse: Op::AddFlag {
            holder,
            name: name.to_owned(),
            value: Some(value),
        },
    })
}

/// What a description calls `holder`, once the document is known to take its flags for
/// `op`, the holder to exist and `name` to read as one key.
fn checked(
    s: &Session,
    holder: FlagHolder,
    name: &str,
    op: &'static str,
) -> Result<Message, OpError> {
    if !Capabilities::of(&s.doc).flags.takes(holder) {
        return Err(OpError::Unsupported {
            op: Message::text(op),
            kind: s.doc.kind(),
        });
    }
    check_text("errors.what.flag", name, Form::Bare)?;
    match holder.target() {
        Some(target) => target_named(s, target),
        None => Ok(Message::new("core.the_galaxy")),
    }
}

/// The edit of the statement holding `holder`'s flags: the save's `flags` section for the
/// galaxy, else the holder's entity.
pub(crate) fn holder_edit<'p>(
    plan: &'p mut Plan,
    s: &Session,
    holder: FlagHolder,
) -> Result<&'p mut Edit, OpError> {
    match holder {
        FlagHolder::Galaxy => plan.edit_flags(&s.doc),
        FlagHolder::System { system } => plan.edit(&s.doc, system),
        FlagHolder::Body { body } => {
            let system = PlanetEntry::open(s, body)?.system;
            plan.edit_planet(&s.doc, body, system)
        }
        FlagHolder::Country { country } => plan.edit_country(&s.doc, country),
    }
}

/// The lines of the flag `name` in `holder`'s `flags` block as `edit` holds it, in file
/// order.
fn lines(edit: &Edit, holder: FlagHolder, name: &str) -> Result<Vec<Node>, OpError> {
    let entity = edit.entity()?;
    let block = match holder {
        FlagHolder::Galaxy => Some(entity),
        _ => entity.find(keys::FLAGS, &edit.buf),
    };
    Ok(block
        .map(|block| block.find_all(name, &edit.buf).cloned().collect())
        .unwrap_or_default())
}

/// The save's current date, as its `meta` repeats it.
pub(crate) fn today(doc: &Document) -> Result<GameDate, OpError> {
    let date = archive::parse_meta(doc.meta())
        .map(|meta| meta.date)
        .map_err(|_| OpError::MissingKey(keys::meta::DATE))?;
    date.parse()
        .map_err(|_| OpError::parse(ParseAt::Meta, 0, format!("date {date:?} is not a date")))
}
