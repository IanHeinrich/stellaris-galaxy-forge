//! Systems: where they stand, what they are called and what they spawn from.

use super::spawn::last_of_id_name_position;
use super::{index, set_position, system_indent};
use crate::NULL_ID;
use crate::cst::{self, Node};
use crate::emit::coord;
use crate::emit::quoted;
use crate::format::scenario::emit::{SpawnStmt, SystemStmt, system_stmt};
use crate::format::scenario::index::{SCENARIO_X_SIGN, SCENARIO_Y_SIGN};
use crate::format::scenario::paint;
use crate::keys::scenario as keys;
use crate::message::Message;
use crate::message::MessageArg;
use crate::ops::rules;
use crate::ops::rules::systems::{decide_move, decide_moves};
use crate::ops::rules::{
    Form, bulk_description, check_name, check_text, each_once, labelled, named,
};
use crate::ops::{Emitted, NewSystem, OpError, Plan, Subject, SystemMove};
use crate::projections::galaxy::SpawnScript;
use crate::projections::name::looks_like_key;
use crate::session::Session;

pub(super) fn move_one(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    x: f64,
    y: f64,
) -> Result<Message, OpError> {
    let moved = decide_move(&s.graph, id, x, y)?;
    set_position(plan.edit(&s.doc, id)?, x, y)?;
    Ok(moved.describe())
}

pub(super) fn move_many(
    plan: &mut Plan,
    s: &Session,
    moves: &[SystemMove],
) -> Result<Message, OpError> {
    decide_moves(&s.graph, moves)?;
    for m in moves {
        set_position(plan.edit(&s.doc, m.system)?, m.x, m.y)?;
    }
    Ok(Message::new("ops.moved").arg("what", rules::systems(moves.len())))
}

/// [`Op::AddSystem`]'s fields, borrowed for planning.
pub(super) struct SystemFields<'a> {
    pub id: Option<u32>,
    pub x: f64,
    pub y: f64,
    pub name: Option<&'a str>,
    pub initializer: Option<&'a str>,
    pub spawn_weight: Option<f64>,
    pub spawn_script: Option<&'a SpawnScript>,
}

impl<'a> From<&'a NewSystem> for SystemFields<'a> {
    fn from(new: &'a NewSystem) -> Self {
        Self {
            id: Some(new.system),
            x: new.x,
            y: new.y,
            name: new.name.as_deref(),
            initializer: new.initializer.as_deref(),
            spawn_weight: new.spawn_weight,
            spawn_script: new.spawn_script.as_ref(),
        }
    }
}

pub(super) fn add_system(
    plan: &mut Plan,
    s: &Session,
    new: SystemFields,
) -> Result<Message, OpError> {
    let indent = system_indent(&s.doc, index(&s.doc));
    emit_system(plan, s, &indent, new)
}

pub(super) fn add_systems(
    plan: &mut Plan,
    s: &Session,
    systems: &[NewSystem],
) -> Result<Message, OpError> {
    each_once(systems, |new| new.system)?;
    let indent = system_indent(&s.doc, index(&s.doc));
    let mut one = None;
    for new in systems {
        one = Some(emit_system(plan, s, &indent, new.into())?);
    }
    let one = one.ok_or(OpError::NoEntries)?;
    Ok(bulk_description(systems.len(), one, "ops.added_systems"))
}

/// A seat needs a starting initializer, so a scripted system naming none is given the
/// dialect's basic one, as [`Op::SetSpawnScript`](crate::ops::Op::SetSpawnScript) gives it.
/// Returns what to call the change.
fn emit_system(
    plan: &mut Plan,
    s: &Session,
    indent: &[u8],
    new: SystemFields,
) -> Result<Message, OpError> {
    check_fields(&new)?;
    let SystemFields {
        id,
        x,
        y,
        name,
        initializer,
        spawn_weight,
        spawn_script,
    } = new;
    let scenario = index(&s.doc);
    let id = id.unwrap_or_else(|| scenario.next_id());
    if id == NULL_ID {
        return Err(OpError::refused(
            Message::new("errors.op.null_system_id").arg("id", id.to_string()),
        ));
    }
    if scenario.system(id).is_some() {
        return Err(OpError::refused(
            Message::new("errors.op.system_exists").arg("system", id.to_string()),
        ));
    }
    let initializer = match (initializer, spawn_script) {
        (None, Some(_)) => Some(paint::random_empire_start(id)),
        (initializer, _) => initializer,
    };
    let spawn = match (spawn_weight, spawn_script) {
        (Some(weight), _) => SpawnStmt::Base(weight),
        (_, Some(script)) => SpawnStmt::Script(script.clone()),
        (None, None) => SpawnStmt::None,
    };
    let text = system_stmt(
        indent,
        &SystemStmt {
            id,
            name: name.unwrap_or("").to_owned(),
            x: x * SCENARIO_X_SIGN,
            y: y * SCENARIO_Y_SIGN,
            initializer: initializer.map(str::to_owned),
            spawn,
            effect: None,
        },
    );
    let text = cst::with_eol(&text, cst::eol_at(s.doc.original(), scenario.insert_at));
    plan.emit(Emitted::System(id), scenario.insert_at, text);
    plan.created().systems.push(id);
    let label = labelled(
        &s.graph,
        name.unwrap_or(""),
        name.is_some_and(|n| !looks_like_key(n)),
        id,
    );
    let added = Message::new("ops.added_system_at")
        .arg("system", label)
        .arg("x", coord(x))
        .arg("y", coord(y));
    Ok(match spawn_script {
        Some(script) => Message::new("ops.as_spawn")
            .arg("edit", added)
            .arg("seat", paint::script::label(script)),
        None => added,
    })
}

fn check_fields(new: &SystemFields) -> Result<(), OpError> {
    if !new.x.is_finite() || !new.y.is_finite() {
        return Err(OpError::NotFinite);
    }
    if new.spawn_weight.is_some() && new.spawn_script.is_some() {
        return Err(OpError::refused(Message::new(
            "errors.op.weight_and_script",
        )));
    }
    if let Some(weight) = new.spawn_weight {
        super::spawn::check_weight(weight)?;
    }
    if let Some(script) = new.spawn_script {
        paint::script::check(script)?;
    }
    if let Some(name) = new.name {
        check_name(name)?;
    }
    if let Some(initializer) = new.initializer {
        check_initializer(initializer)?;
    }
    Ok(())
}

/// An initializer is written bare, as the key the game looks it up by.
fn check_initializer(initializer: &str) -> Result<(), OpError> {
    check_text("errors.what.initializer", initializer, Form::Bare)
}

pub(super) fn remove_system(plan: &mut Plan, s: &Session, id: u32) -> Result<Message, OpError> {
    remove_systems(plan, s, &[id])
}

pub(super) fn remove_systems(
    plan: &mut Plan,
    s: &Session,
    ids: &[u32],
) -> Result<Message, OpError> {
    let lanes = erase_systems(plan, s, ids)?;
    let what: MessageArg = match ids {
        [id] => named(&s.graph, *id).into(),
        _ => rules::systems(ids.len()).into(),
    };
    let description = Message::new("ops.removed_systems")
        .arg("what", what)
        .arg("lanes", Message::new("counts.lane").count(lanes));
    Ok(description)
}

/// Empty each system's statement and every hyperlane statement naming any of them, once
/// each. Returns how many `add_hyperlane` statements went with them.
fn erase_systems(plan: &mut Plan, s: &Session, ids: &[u32]) -> Result<usize, OpError> {
    each_once(ids, |&id| id)?;
    let scenario = index(&s.doc);
    for &id in ids {
        let anchor = scenario.system(id).ok_or(OpError::UnknownSystem(id))?;
        plan.erase(&s.doc, Subject::System(id), anchor)?;
    }
    let statements = super::matching(&s.doc, ids.iter().copied(), |_| true);
    for stmt in &statements {
        super::erase(plan, &s.doc, stmt)?;
    }
    Ok(statements.iter().filter(|l| !l.prevent).count())
}

/// No name is not a name: an empty one takes the `name` statement away.
pub(super) fn set_name(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    name: &str,
) -> Result<Message, OpError> {
    if !name.is_empty() {
        check_name(name)?;
    }
    if !s.graph.systems.contains_key(&id) {
        return Err(OpError::UnknownSystem(id));
    }
    let edit = plan.edit(&s.doc, id)?;
    let named = edit.entity()?.find(keys::NAME, &edit.buf).map(Node::span);
    match (named, name.is_empty()) {
        (Some(span), true) => edit.bytes().remove_statement(span),
        (Some(_), false) => edit.set_scalar(&[keys::NAME], quoted(name))?,
        (None, true) => {}
        // The id opens the statement, so a name belongs right after it.
        (None, false) => {
            let at = edit.value(&[keys::ID])?.end;
            let text = format!(" {} = {}", keys::NAME, quoted(name));
            edit.insert(at, text.into_bytes());
        }
    }
    let system = rules::named(&s.graph, id);
    let description = match name.is_empty() {
        true => Message::new("ops.left_for_game_to_name").arg("system", system),
        false => Message::new("ops.renamed")
            .arg("old", system)
            .arg("new", name),
    };
    Ok(description)
}

/// The `spawn_weight` beside the initializer is not this op's to touch: a weight is a
/// separate statement with its own op, and a modifier-only one is script we do not read.
pub(super) fn set_initializer(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    initializer: Option<&str>,
) -> Result<Message, OpError> {
    if !s.graph.systems.contains_key(&id) {
        return Err(OpError::UnknownSystem(id));
    }
    if let Some(initializer) = initializer {
        check_initializer(initializer)?;
    }
    let edit = plan.edit(&s.doc, id)?;
    let entity = edit.entity()?;
    let held = entity
        .find(keys::INITIALIZER, &edit.buf)
        .is_some_and(|n| n.scalar_str(&edit.buf).is_some());
    match (initializer, held) {
        (Some(text), true) => edit.set_scalar(&[keys::INITIALIZER], text)?,
        (Some(text), false) => {
            let after = last_of_id_name_position(edit)?;
            let text = format!("{} = {text}", keys::INITIALIZER);
            edit.bytes().insert_after(after, &text);
        }
        (None, true) => {
            let span = edit
                .entity()?
                .find(keys::INITIALIZER, &edit.buf)
                .expect("just found")
                .span();
            edit.bytes().remove_statement(span);
        }
        (None, false) => {}
    }

    let description = match initializer {
        Some(text) => Message::new("ops.set_initializer").arg("initializer", text),
        None => Message::new("ops.cleared_initializer"),
    }
    .arg("system", named(&s.graph, id));
    Ok(description)
}
