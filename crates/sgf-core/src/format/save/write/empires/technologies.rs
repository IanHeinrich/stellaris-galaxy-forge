//! What an empire has researched, is researching, has stored and is always offered: the lines of
//! its `tech_status`. Leaving a technology it has among its options or in a queue would have it
//! research that again, so giving one takes it out of both.

use crate::Span;
use crate::cst::Node;
use crate::emit::{self, Lines, inline, quoted};
use crate::format::save::read::dates::today;
use crate::format::save::read::government::{block, items};
use crate::format::save::read::technologies::{
    Researched, queue_key, researched, researching, status, stored,
};
use crate::format::save::write::place::{Place, insert_key};
use crate::format::save::write::text_list;
use crate::keys;
use crate::message::{Message, MessageList};
use crate::ops::rules::modifiers::listed_once;
use crate::ops::rules::{Form, check_text, named_country, refused_of, type_name};
use crate::ops::{CurrentResearch, Edit, OpError, Plan, ResearchArea, TechnologyLevel};
use crate::session::Session;

const WHAT: &str = "errors.what.technology";
const STATUS: &[&str] = &[keys::TECH_STATUS];

/// How many technologies a description names before it counts them.
const NAMED: usize = 4;

/// Where the first technology of an empire without any goes: ahead of everything.
const FIRST: Place = Place {
    key: keys::TECHNOLOGY,
    after: &[],
    before: &[
        keys::PHYSICS_QUEUE,
        keys::SOCIETY_QUEUE,
        keys::ENGINEERING_QUEUE,
        keys::STORED_TECHPOINTS_FOR_TECH,
        keys::STORED_TECHPOINTS,
        keys::ALTERNATIVES,
    ],
};
const KEPT: Place = Place {
    key: keys::ALWAYS_AVAILABLE_TECH,
    after: &[keys::AUTO_RESEARCHING_ENGINEERING],
    before: &[keys::LAST_INCREASED_TECH],
};

const fn queue_place(area: ResearchArea) -> Place {
    Place {
        key: queue_key(area),
        after: match area {
            ResearchArea::Physics => &[],
            ResearchArea::Society => &[keys::PHYSICS_QUEUE],
            ResearchArea::Engineering => &[keys::SOCIETY_QUEUE, keys::PHYSICS_QUEUE],
        },
        before: match area {
            ResearchArea::Physics => &[
                keys::SOCIETY_QUEUE,
                keys::ENGINEERING_QUEUE,
                keys::STORED_TECHPOINTS_FOR_TECH,
                keys::STORED_TECHPOINTS,
            ],
            ResearchArea::Society => &[
                keys::ENGINEERING_QUEUE,
                keys::STORED_TECHPOINTS_FOR_TECH,
                keys::STORED_TECHPOINTS,
            ],
            ResearchArea::Engineering => {
                &[keys::STORED_TECHPOINTS_FOR_TECH, keys::STORED_TECHPOINTS]
            }
        },
    }
}

/// The `tech_status` `edit`, country `country`'s, holds.
fn status_of(edit: &Edit, s: &Session, country: u32) -> Result<Node, OpError> {
    status(edit.entity()?, &edit.buf)
        .cloned()
        .ok_or_else(|| refused_of(&s.graph, "errors.op.no_technologies", country))
}

/// What a change did to one technology.
enum Change {
    Added,
    Removed,
    Level,
}

/// Make each of `technologies` researched as many times as it says, and take out those at 0. Ones
/// that are so already are left alone.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    technologies: &[TechnologyLevel],
) -> Result<Message, OpError> {
    let keys: Vec<&str> = (technologies.iter())
        .map(|each| each.technology.as_str())
        .collect();
    for key in &keys {
        check_text(WHAT, key, Form::Bare)?;
    }
    listed_once(WHAT, &keys, |key| (*key).to_owned())?;
    let edit = plan.edit_country(&s.doc, country)?;
    let status = status_of(edit, s, country)?;
    let held = researched(&status, &edit.buf);
    let mut changes = Vec::new();
    let mut added = Vec::new();
    for each in technologies {
        let had = held.iter().find(|had| had.key == each.technology);
        let change = match (had, each.level) {
            (None, 0) => continue,
            (None, _) => {
                added.push(each);
                Change::Added
            }
            (Some(had), 0) => {
                take(edit, &held, &had.key);
                Change::Removed
            }
            (Some(had), level) if had.times == level => continue,
            (Some(had), level) => {
                match had.level {
                    Some((_, number)) => edit.replace_span(number, level.to_string()),
                    None => edit
                        .bytes()
                        .insert_after(had.statement.end, &format!("{}={level}", keys::LEVEL)),
                }
                Change::Level
            }
        };
        changes.push((each, change));
    }
    if changes.is_empty() {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.technologies")
                .arg("country", named_country(&s.graph, country)),
        ));
    }
    write_added(edit, &held, &added)?;
    settle(edit, &status, &added)?;
    Ok(described(s, country, &changes))
}

/// Take every pair of lines naming `key` out.
fn take(edit: &mut Edit, held: &[Researched], key: &str) {
    for had in held.iter().filter(|had| had.key == key) {
        edit.bytes().remove_statement(had.statement);
        if let Some((level, _)) = had.level {
            edit.bytes().remove_statement(level);
        }
    }
}

/// Write `added` after the technologies `held`.
fn write_added(
    edit: &mut Edit,
    held: &[Researched],
    added: &[&TechnologyLevel],
) -> Result<(), OpError> {
    let lines: Vec<String> = added
        .iter()
        .flat_map(|each| {
            [
                format!("{}={}", keys::TECHNOLOGY, quoted(&each.technology)),
                format!("{}={}", keys::LEVEL, each.level),
            ]
        })
        .collect();
    let last = held.last().map(|last| match last.level {
        Some((level, _)) => level.end,
        None => last.statement.end,
    });
    match last {
        _ if lines.is_empty() => Ok(()),
        Some(last) => {
            for line in &lines {
                edit.bytes().insert_after(last, line);
            }
            Ok(())
        }
        None => insert_key(edit, STATUS, &FIRST, |indent| {
            let next = format!("\n{}", String::from_utf8_lossy(indent));
            lines.join(&next)
        }),
    }
}

/// Take `added` out of what the empire may pick, is researching and is always offered.
fn settle(edit: &mut Edit, status: &Node, added: &[&TechnologyLevel]) -> Result<(), OpError> {
    if added.is_empty() {
        return Ok(());
    }
    let is_added = |key: &str| added.iter().any(|each| each.technology == key);
    for area in ResearchArea::ALL {
        let queue = block(status, queue_key(area), &edit.buf);
        let entry = queue.and_then(|queue| Some((queue, researching(queue, &edit.buf)?)));
        if let Some((queue, entry)) = entry {
            let current = entry.find(keys::TECHNOLOGY, &edit.buf);
            if current
                .and_then(|line| line.scalar_str(&edit.buf))
                .is_some_and(is_added)
            {
                clear(edit, queue, entry);
            }
        }
        let options = block(status, keys::ALTERNATIVES, &edit.buf)
            .and_then(|options| block(options, area.key(), &edit.buf));
        let gone = options.map_or_else(Vec::new, |options| items(options, &edit.buf));
        for option in gone.iter().filter(|option| is_added(&option.key)) {
            edit.bytes().remove_statement(option.statement);
        }
    }
    let potential: Vec<Span> = block(status, keys::POTENTIAL, &edit.buf)
        .map_or(&[][..], Node::children)
        .iter()
        .filter(|line| line.key_str(&edit.buf).is_some_and(is_added))
        .map(Node::span)
        .collect();
    for line in potential {
        edit.bytes().remove_statement(line);
    }
    for each in added {
        text_list::take(edit, STATUS, keys::ALWAYS_AVAILABLE_TECH, &each.technology)?;
    }
    Ok(())
}

/// Take `entry` out of `queue`, and the queue with its last, as the game writes no empty one.
fn clear(edit: &mut Edit, queue: &Node, entry: &Node) {
    let gone = match queue.children().len() {
        1 => queue.span(),
        _ => entry.span(),
    };
    edit.bytes().remove_lines(gone);
}

fn described(s: &Session, country: u32, changes: &[(&TechnologyLevel, Change)]) -> Message {
    let named = |each: &TechnologyLevel| type_name(&s.graph.names, &each.technology);
    let all = |wanted: fn(&Change) -> bool| changes.iter().all(|(_, change)| wanted(change));
    let empire = named_country(&s.graph, country);
    let (few, many) = match changes {
        [(each, Change::Level)] => {
            return Message::new("ops.set_technology_level")
                .arg("empire", empire)
                .arg("technology", named(each))
                .arg("level", each.level);
        }
        _ if all(|change| matches!(change, Change::Added)) => {
            ("ops.added_technologies", "ops.added_technologies_many")
        }
        _ if all(|change| matches!(change, Change::Removed)) => {
            ("ops.removed_technologies", "ops.removed_technologies_many")
        }
        _ => {
            return Message::new("ops.changed_technologies")
                .arg("empire", empire)
                .count(changes.len());
        }
    };
    match changes {
        [others @ .., (last, _)] if changes.len() > NAMED => Message::new(many)
            .arg("empire", empire)
            .arg("technology", named(last))
            .count(others.len()),
        _ => Message::new(few).arg("empire", empire).arg(
            "technologies",
            MessageList::and(changes.iter().map(|(each, _)| named(each))),
        ),
    }
}

/// What an empire is researching in `area`: the entry of its queue that names a technology,
/// behind any special project there. `None` leaves the area idle.
pub(crate) fn plan_current(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    area: ResearchArea,
    research: Option<&CurrentResearch>,
) -> Result<Message, OpError> {
    if let Some(new) = research {
        check_text(WHAT, &new.technology, Form::Bare)?;
        check_points(new.progress)?;
    }
    let date = today(&s.doc)?;
    let edit = plan.edit_country(&s.doc, country)?;
    let status = status_of(edit, s, country)?;
    let queue = block(&status, queue_key(area), &edit.buf);
    let entry = queue.and_then(|queue| researching(queue, &edit.buf));
    let empire = named_country(&s.graph, country);
    let named = |key: &str| type_name(&s.graph.names, key);
    let unchanged = || {
        OpError::unchanged(
            Message::new("errors.unchanged.research")
                .arg("country", named_country(&s.graph, country)),
        )
    };
    let (Some(new), Some(entry)) = (research, entry) else {
        return match (research, queue.zip(entry)) {
            (None, None) => Err(unchanged()),
            (None, Some((queue, entry))) => {
                let old = scalar(edit, entry, keys::TECHNOLOGY).unwrap_or_default();
                clear(edit, queue, entry);
                Ok(Message::new("ops.stopped_research")
                    .arg("empire", empire)
                    .arg("technology", named(&old)))
            }
            (Some(new), _) => {
                begin(edit, queue, area, new, &date.to_string())?;
                Ok(Message::new("ops.set_research")
                    .arg("empire", empire)
                    .arg("technology", named(&new.technology)))
            }
        };
    };
    let old = scalar(edit, entry, keys::TECHNOLOGY).unwrap_or_default();
    let line = entry.find(keys::PROGRESS, &edit.buf);
    let had: f64 = line
        .and_then(|line| line.scalar_str(&edit.buf)?.parse().ok())
        .unwrap_or_default();
    let progress = emit::rounded(new.progress) + 0.0;
    if old == new.technology && had == progress {
        return Err(unchanged());
    }
    if had != progress {
        match line.and_then(Node::scalar_span) {
            Some(number) => edit.replace_span(number, emit::coord(progress)),
            None => edit.insert_first(
                entry.value_span(),
                entry.children().first().map(Node::span),
                &format!("{}={}", keys::PROGRESS, emit::coord(progress)),
            ),
        }
    }
    if old == new.technology {
        return Ok(Message::new("ops.set_research_progress")
            .arg("empire", empire)
            .arg("technology", named(&old))
            .arg("old", had)
            .arg("new", progress));
    }
    let technology = entry.find(keys::TECHNOLOGY, &edit.buf);
    if let Some(span) = technology.and_then(Node::scalar_span) {
        edit.replace_span(span, quoted(&new.technology));
    }
    Ok(Message::new("ops.switched_research")
        .arg("empire", empire)
        .arg("old", named(&old))
        .arg("technology", named(&new.technology)))
}

/// Write an entry for `new` in the queue of `area`, which researches nothing.
fn begin(
    edit: &mut Edit,
    queue: Option<&Node>,
    area: ResearchArea,
    new: &CurrentResearch,
    date: &str,
) -> Result<(), OpError> {
    let entry = |w: &mut Lines, depth: usize| {
        w.line(depth, "{");
        w.pair(depth + 1, keys::PROGRESS, &emit::coord(new.progress));
        w.pair(depth + 1, keys::TECHNOLOGY, &quoted(&new.technology));
        w.date(depth + 1, keys::DATE, &quoted(date));
        w.line(depth, "}");
    };
    if let Some(queue) = queue {
        let (at, indent) = edit.before_close(queue);
        let mut w = Lines::new(&indent);
        entry(&mut w, 0);
        edit.insert(at, w.into_bytes());
        return Ok(());
    }
    insert_key(edit, STATUS, &queue_place(area), |indent| {
        let mut w = Lines::new(indent);
        w.open(0, queue_key(area));
        entry(&mut w, 1);
        w.close(0);
        inline(indent, &w.into_bytes())
    })
}

/// The points an empire has saved up in `area`, one of the three numbers of `stored_techpoints`.
pub(crate) fn plan_stored(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    area: ResearchArea,
    points: f64,
) -> Result<Message, OpError> {
    check_points(points)?;
    let edit = plan.edit_country(&s.doc, country)?;
    let status = status_of(edit, s, country)?;
    let at = ResearchArea::ALL.iter().position(|&each| each == area);
    let number = at
        .zip(stored(&status, &edit.buf))
        .and_then(|(at, points)| points.get(at)?.scalar_span())
        .ok_or_else(|| refused_of(&s.graph, "errors.op.no_technologies", country))?;
    let old: f64 = (edit.text(number).parse())
        .map_err(|_| edit.parse_error(number.start, "stored research is not a number"))?;
    let new = emit::rounded(points) + 0.0;
    if old == new {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.stored_research")
                .arg("country", named_country(&s.graph, country)),
        ));
    }
    edit.replace_span(number, emit::coord(new));
    let key = match area {
        ResearchArea::Physics => "ops.set_stored_research.physics",
        ResearchArea::Society => "ops.set_stored_research.society",
        ResearchArea::Engineering => "ops.set_stored_research.engineering",
    };
    Ok(Message::new(key)
        .arg("empire", named_country(&s.graph, country))
        .arg("old", old)
        .arg("new", new))
}

/// Whether `technology` is always among an empire's options: a line of `always_available_tech`,
/// which the game takes out once the empire researches it, unless it can be researched again.
pub(crate) fn plan_keep(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    technology: &str,
    keep: bool,
) -> Result<Message, OpError> {
    check_text(WHAT, technology, Form::Bare)?;
    let edit = plan.edit_country(&s.doc, country)?;
    status_of(edit, s, country)?;
    let refused = |key| Err(technology_refused(s, key, country, technology));
    let kept = text_list::read(edit, STATUS, keys::ALWAYS_AVAILABLE_TECH)?;
    let kept = kept.iter().any(|held| held.key == technology);
    let key = match keep {
        true if kept => return refused("errors.op.technology_kept"),
        true => {
            text_list::append_statement(edit, STATUS, &KEPT, |_| {
                format!("{}={}", keys::ALWAYS_AVAILABLE_TECH, quoted(technology))
            })?;
            "ops.kept_technology"
        }
        false if !kept => return refused("errors.op.technology_not_kept"),
        false => {
            text_list::take(edit, STATUS, keys::ALWAYS_AVAILABLE_TECH, technology)?;
            "ops.unkept_technology"
        }
    };
    Ok(Message::new(key)
        .arg("empire", named_country(&s.graph, country))
        .arg("technology", type_name(&s.graph.names, technology)))
}

fn scalar(edit: &Edit, node: &Node, key: &str) -> Option<String> {
    Some(node.find(key, &edit.buf)?.scalar_str(&edit.buf)?.to_owned())
}

/// Refuse research points that are no finite number or are below 0.
fn check_points(points: f64) -> Result<(), OpError> {
    match points {
        points if !points.is_finite() => Err(OpError::NotFinite),
        points if points < 0.0 => Err(OpError::refused(Message::new(
            "errors.op.negative_research",
        ))),
        _ => Ok(()),
    }
}

/// The refusal `key` says about `technology` of country `country`.
fn technology_refused(s: &Session, key: &'static str, country: u32, technology: &str) -> OpError {
    OpError::refused(
        Message::new(key)
            .arg("technology", type_name(&s.graph.names, technology))
            .arg("country", named_country(&s.graph, country)),
    )
}
