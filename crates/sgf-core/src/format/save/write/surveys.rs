//! A country's surveys: its `surveyed_deposit_holders`, which holds `{ type=0 id=<planet> }`
//! for every planet it has surveyed in `type`, `id` order, and what a survey leaves on the
//! planet when it is the first to: `surveyed_by`, which names it, and the surveyed bit of
//! `binary_flags`, or `surveyed=yes` in a save of 3.10 to 3.14.

use std::collections::{BTreeSet, HashMap};

use crate::Span;
use crate::as_u32;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::system::{PLANET_HOLDER, SURVEYED_FLAG};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::planet_entry::{
    PlanetEntry, named_planet, put_flags_back, set_flag,
};
use crate::format::save::write::precursor_marks;
use crate::format::save::write::shared::{live_country, rewritten_countries};
use crate::format::save::{version, writes_binary_flags};
use crate::keys;
use crate::message::{Message, MessageArg};
use crate::ops::rules::named_country;
use crate::ops::{BinaryFlagsBefore, Edit, Op, OpError, Plan, Planned, SurveyMarks};
use crate::projections::read;
use crate::scan::{self, Value};
use crate::session::Session;

/// With `surveyed`, the body goes in the country's `surveyed_deposit_holders`, which the game keeps
/// in `type`, `id` order; a country without the list gets one. A body no other country lists also
/// gets what the game writes for a first surveyor: `surveyed_by` when it names nobody, and the
/// surveyed bit of `binary_flags`, or `surveyed=yes` where a save of 3.10 to 3.14 writes no
/// `binary_flags`. A body another country lists, as an empire lists its home system from the start,
/// gets the list entry alone. Without `surveyed`, the body leaves the list, which goes with its
/// last entry, and loses a `surveyed_by` naming the country; the bit or `surveyed=yes` stays, as it
/// does when the game's own `set_surveyed` takes a survey back.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    body: u32,
    surveyed: bool,
    marks: Option<SurveyMarks>,
) -> Result<Planned, OpError> {
    let changed = set(plan, s, country, &[body], surveyed, marks)?;
    let named = named_planet(s, body)?;
    let Some(&(_, marks)) = changed.first() else {
        return Err(unchanged(s, country, named, surveyed));
    };
    Ok(Planned {
        description: describe(s, country, named, surveyed),
        inverse: undoing(country, body, surveyed, marks),
    })
}

pub(crate) fn plan_set_many(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    bodies: &[u32],
    surveyed: bool,
) -> Result<Planned, OpError> {
    if bodies.is_empty() {
        return Err(OpError::NoEntries);
    }
    let once: BTreeSet<u32> = bodies.iter().copied().collect();
    let bodies: Vec<u32> = once.into_iter().collect();
    let mut changed = set(plan, s, country, &bodies, surveyed, None)?;
    if changed.is_empty() {
        let bodies = Message::new("counts.body").count(bodies.len());
        return Err(unchanged(s, country, bodies, surveyed));
    }
    // Put back one at a time, an entry stands at its old index once those before it do.
    changed.sort_by_key(|&(body, marks)| (marks.index, body));
    let bodies = Message::new("counts.body").count(changed.len());
    let description = describe(s, country, bodies, surveyed);
    Ok(Planned {
        inverse: Op::Batch {
            description: Message::new("ops.undid").arg("edit", description.clone()),
            ops: changed
                .into_iter()
                .map(|(body, marks)| undoing(country, body, surveyed, marks))
                .collect(),
        },
        description,
    })
}

fn describe(s: &Session, country: u32, body: impl Into<MessageArg>, surveyed: bool) -> Message {
    match surveyed {
        true => Message::new("ops.surveyed"),
        false => Message::new("ops.unsurveyed"),
    }
    .arg("body", body)
    .arg("empire", named_country(&s.graph, country))
}

fn unchanged(s: &Session, country: u32, body: impl Into<MessageArg>, surveyed: bool) -> OpError {
    let unchanged = match surveyed {
        true => Message::new("errors.unchanged.surveyed"),
        false => Message::new("errors.unchanged.not_surveyed"),
    };
    OpError::unchanged(
        unchanged
            .arg("empire", named_country(&s.graph, country))
            .arg("body", body),
    )
}

fn undoing(country: u32, body: u32, surveyed: bool, marks: SurveyMarks) -> Op {
    Op::SetSurveyed {
        country,
        body,
        surveyed: !surveyed,
        marks: Some(marks),
    }
}

/// Survey `bodies` for the country, or take its survey off them, rewriting its list once.
/// A body another country lists already goes in the list and is itself left as it is. `marks`
/// say what to write in place of what a survey writes. The bodies that changed, each with
/// what putting it back takes.
fn set(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    bodies: &[u32],
    surveyed: bool,
    marks: Option<SurveyMarks>,
) -> Result<Vec<(u32, SurveyMarks)>, OpError> {
    check_list(&s.doc)?;
    let edit = live_country(plan, &s.doc, country)?;
    let listed: BTreeSet<u32> = holders(edit)?
        .iter()
        .filter_map(|holder| holder.planet())
        .collect();

    let in_flags = writes_binary_flags(&s.doc)?;
    let mut changed = Vec::new();
    for &body in bodies {
        let PlanetEntry { node, src, system } = PlanetEntry::open(s, body)?;
        let names = read::scalar_u32(&node, keys::SURVEYED_BY, src) == Some(country);
        let held = listed.contains(&body) || (!surveyed && names);
        if held == surveyed {
            continue;
        }
        let flags = read::scalar_u32(&node, keys::BINARY_FLAGS, src);
        let first = surveyed && !s.doc.surveyed_by_another(country, body);
        let edit = plan.edit_planet(&s.doc, body, system)?;
        let named = marks.map_or(!surveyed || first, |marks| marks.named)
            && match surveyed {
                true => name_surveyor(edit, country)?,
                false => unname_surveyor(edit, country)?,
            };
        let flagged = match marks {
            Some(marks) => match marks.binary_flags {
                Some(before) => {
                    put_flags_back(edit, before)?;
                    true
                }
                None => false,
            },
            None => {
                let lacks =
                    first && in_flags && flags.is_none_or(|flags| flags & SURVEYED_FLAG == 0);
                if lacks {
                    set_flag(edit, SURVEYED_FLAG, true)?;
                }
                lacks
            }
        };
        let line =
            marks.map_or(first && !in_flags, |marks| marks.line) && set_line(edit, surveyed)?;
        let marks = SurveyMarks {
            named,
            binary_flags: flagged.then(|| BinaryFlagsBefore::of(flags)),
            line,
            index: None,
        };
        changed.push((body, marks));
    }

    let ids: Vec<u32> = changed.iter().map(|&(body, _)| body).collect();
    precursor_marks::forget_surveys(plan, &s.doc, country, &ids);
    let edit = plan.edit_country(&s.doc, country)?;
    let moved: HashMap<u32, u32> = match (surveyed, marks) {
        (true, Some(SurveyMarks { index: None, .. })) => HashMap::new(),
        (true, marks) => list(edit, &ids, marks.and_then(|marks| marks.index))?,
        (false, _) => unlist(edit, bodies)?,
    };
    for (body, marks) in &mut changed {
        marks.index = moved.get(body).copied();
    }
    Ok(changed)
}

/// Refuse a save whose countries list their surveys in `surveyed={ 0 1 2 }`, as 3.4 to 3.9
/// do: the list the ops write would stand beside it, unread.
pub(crate) fn check_list(doc: &Document) -> Result<(), OpError> {
    let old = doc.index().entities(keys::COUNTRY).iter().find_map(|c| {
        let Value::Block { open, close } = c.value else {
            return None;
        };
        let inner = scan::scan_range(doc.original(), open + 1..close).ok()?;
        match inner.section(keys::SURVEYED_DEPOSIT_HOLDERS) {
            Some(_) => Some(false),
            None => inner.section(keys::SURVEYED).map(|_| true),
        }
    });
    match old {
        Some(true) => Err(OpError::VersionBefore {
            needed: (3, 10),
            version: version(doc),
        }),
        _ => Ok(()),
    }
}

/// Write `surveyed=yes` on a planet without it, or take it off one with it. Whether it did.
fn set_line(edit: &mut Edit, surveyed: bool) -> Result<bool, OpError> {
    let line = edit
        .entity()?
        .find(keys::SURVEYED, &edit.buf)
        .map(Node::span);
    match (surveyed, line) {
        (true, None) => {
            let text = format!("{}=yes", keys::SURVEYED);
            insert_key(edit, &[], &place::planet::SURVEYED, |_| text)?;
        }
        (false, Some(span)) => edit.bytes().remove_statement(span),
        _ => return Ok(false),
    }
    Ok(true)
}

/// Write `surveyed_by=<country>` where the game does, on a planet that names nobody. Whether
/// it was written.
pub(crate) fn name_surveyor(edit: &mut Edit, country: u32) -> Result<bool, OpError> {
    let entity = edit.entity()?;
    if entity.find(keys::SURVEYED_BY, &edit.buf).is_some() {
        return Ok(false);
    }
    // Only a 3.x planet writes `favorite_jobs`, and every one does.
    let place = match entity.find(keys::FAVORITE_JOBS, &edit.buf) {
        Some(_) => &place::planet::SURVEYED_BY_3_X,
        None => &place::planet::SURVEYED_BY,
    };
    let text = format!("{}={country}", keys::SURVEYED_BY);
    insert_key(edit, &[], place, |_| text)?;
    Ok(true)
}

/// Take `surveyed_by` off a planet that names `country` in it. Whether it went.
pub(crate) fn unname_surveyor(edit: &mut Edit, country: u32) -> Result<bool, OpError> {
    let line = edit
        .entity()?
        .find(keys::SURVEYED_BY, &edit.buf)
        .filter(|line| line.scalar_str(&edit.buf) == Some(country.to_string().as_str()))
        .map(Node::span);
    if let Some(span) = line {
        edit.bytes().remove_statement(span);
    }
    Ok(line.is_some())
}

/// Make a planet's `surveyed_by` that names `from` name `to`. Whether it did.
pub(crate) fn rename_surveyor(edit: &mut Edit, from: u32, to: u32) -> Result<bool, OpError> {
    let named = read::scalar_u32(edit.entity()?, keys::SURVEYED_BY, &edit.buf) == Some(from);
    if named {
        edit.set_scalar(&[keys::SURVEYED_BY], to.to_string())?;
    }
    Ok(named)
}

/// One entry of a country's `surveyed_deposit_holders`.
struct Holder {
    kind: u32,
    id: u32,
    span: Span,
}

impl Holder {
    fn read(node: &Node, src: &[u8]) -> Self {
        let number = |key| read::scalar_u32(node, key, src).unwrap_or(u32::MAX);
        Self {
            kind: number(keys::TYPE),
            id: number(keys::ID),
            span: node.span(),
        }
    }

    /// The planet it holds, when it holds one.
    fn planet(&self) -> Option<u32> {
        (self.kind == PLANET_KIND).then_some(self.id)
    }

    /// Whether the game writes it after planet `body`.
    fn follows(&self, body: u32) -> bool {
        (self.kind, self.id) > (PLANET_KIND, body)
    }
}

/// [`PLANET_HOLDER`], the lowest type.
const PLANET_KIND: u32 = 0;

/// The entries of the country's `surveyed_deposit_holders`, none for a country without.
fn holders(edit: &Edit) -> Result<Vec<Holder>, OpError> {
    let Some(block) = edit
        .entity()?
        .find(keys::SURVEYED_DEPOSIT_HOLDERS, &edit.buf)
    else {
        return Ok(Vec::new());
    };
    Ok(block
        .children()
        .iter()
        .map(|node| Holder::read(node, &edit.buf))
        .collect())
}

/// The planets the `surveyed_deposit_holders` whose statement is `list` holds.
pub(crate) fn surveyed_planets(list: &Node, src: &[u8]) -> Vec<u32> {
    let entries = list.children().iter();
    entries
        .filter_map(|node| Holder::read(node, src).planet())
        .collect()
}

/// Whether the country whose entity is `country` lists planet `body` as surveyed.
pub(crate) fn holds(country: &Node, src: &[u8], body: u32) -> bool {
    country
        .find(keys::SURVEYED_DEPOSIT_HOLDERS, src)
        .is_some_and(|list| surveyed_planets(list, src).contains(&body))
}

/// Put the planets `bodies` in the country's `surveyed_deposit_holders`, each before the
/// first entry that follows it in `type`, `id` order, or all at `index`, in the layout the
/// game writes each entry in. A country without the list gets it where the game writes it.
/// The planets that went in, each with its index: not those the country lists already.
pub(crate) fn list(
    edit: &mut Edit,
    bodies: &[u32],
    index: Option<u32>,
) -> Result<HashMap<u32, u32>, OpError> {
    let held = holders(edit)?;
    let listed: BTreeSet<u32> = held.iter().filter_map(Holder::planet).collect();
    let new: BTreeSet<u32> = bodies
        .iter()
        .copied()
        .filter(|body| !listed.contains(body))
        .collect();
    let mut indexes = HashMap::new();
    if new.is_empty() {
        return Ok(indexes);
    }
    let eol = String::from_utf8_lossy(edit.eol(edit.entity()?.span().start)).into_owned();
    let Some(block) = edit
        .entity()?
        .find(keys::SURVEYED_DEPOSIT_HOLDERS, &edit.buf)
        .cloned()
    else {
        indexes.extend((0..).zip(&new).map(|(at, &body)| (body, at)));
        let text = |indent: &[u8]| {
            let indent = String::from_utf8_lossy(indent);
            let entries: String = new
                .iter()
                .map(|&body| entry(&format!("{indent}\t"), &eol, body))
                .collect();
            format!(
                "{}={eol}{indent}{{{eol}{indent}\t{eol}{entries}{indent}}}",
                keys::SURVEYED_DEPOSIT_HOLDERS
            )
        };
        insert_key(edit, &[], &place::country::SURVEYED_DEPOSIT_HOLDERS, text)?;
        return Ok(indexes);
    };
    edit.require_block_shape(&block)?;
    let (close, indent) = edit.before_close(&block);
    let indent = String::from_utf8_lossy(&indent).into_owned();
    let mut inserts: Vec<(usize, String)> = Vec::new();
    let mut at = 0;
    for (before, &body) in (0..).zip(&new) {
        at = match index {
            Some(index) => held.len().min(index as usize),
            // In ascending order, the place of each is at or past that of the one before.
            None => held[at..]
                .iter()
                .position(|holder| holder.follows(body))
                .map_or(held.len(), |further| at + further),
        };
        indexes.insert(body, as_u32(at) + before);
        let text = entry(&indent, &eol, body);
        match inserts.last_mut() {
            Some((last, texts)) if *last == at => texts.push_str(&text),
            _ => inserts.push((at, text)),
        }
    }
    for (at, text) in inserts {
        let offset = held
            .get(at)
            .map_or(close, |holder| edit.line_start(holder.span.start));
        edit.insert(offset, text.into_bytes());
    }
    Ok(indexes)
}

/// The lines of the entry holding planet `body`, with the blank one the game writes after it.
fn entry(indent: &str, eol: &str, body: u32) -> String {
    format!(
        "{indent}{{{eol}{indent}\t{}={PLANET_HOLDER}{eol}{indent}\t{}={body}{eol}{indent}}}{eol} {eol}",
        keys::TYPE,
        keys::ID,
    )
}

/// Take the planets `bodies` out of the country's `surveyed_deposit_holders`, and the list
/// with its last entry, as the game writes no empty one. The planets that went, each with the
/// index it stood at.
pub(crate) fn unlist(edit: &mut Edit, bodies: &[u32]) -> Result<HashMap<u32, u32>, OpError> {
    let bodies: BTreeSet<u32> = bodies.iter().copied().collect();
    let held = holders(edit)?;
    let mut indexes = HashMap::new();
    let mut gone = Vec::new();
    for (index, holder) in (0..).zip(&held) {
        if let Some(body) = holder.planet().filter(|body| bodies.contains(body)) {
            indexes.insert(body, index);
            gone.push(holder.span);
        }
    }
    if gone.is_empty() {
        return Ok(indexes);
    }
    if let Some(block) = edit
        .entity()?
        .find(keys::SURVEYED_DEPOSIT_HOLDERS, &edit.buf)
    {
        edit.require_block_shape(block)?;
        if gone.len() == held.len() {
            gone = vec![block.span()];
        }
    }
    for span in gone {
        edit.bytes().remove_lines(span);
    }
    Ok(indexes)
}

/// Take `bodies`, added planets that are going, out of the surveys of every country an op
/// has rewritten: a later add takes their ids, and the new planet would load surveyed.
pub(crate) fn forget(plan: &mut Plan, doc: &Document, bodies: &[u32]) -> Result<(), OpError> {
    for country in rewritten_countries(doc) {
        unlist(plan.edit_country(doc, country)?, bodies)?;
    }
    Ok(())
}
