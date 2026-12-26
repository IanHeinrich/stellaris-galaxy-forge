//! Spawn weights: `spawn_weight = { base = N }`, the weight the generator seats an
//! empire by. The `modifier` blocks beside a base are script this editor reads and never
//! rewrites, so an edit here touches the `base` alone. A scripted seat is the whole
//! statement in its dialect's text, written and taken back whole, the player's marker
//! with it.

use crate::Span;
use crate::cst::Node;
use crate::emit::coord;
use crate::format::scenario::paint;
use crate::keys::scenario as keys;
use crate::message::Message;
use crate::ops::rules::{named, refused_at};
use crate::ops::{Edit, OpError, Plan};
use crate::projections::galaxy::SpawnScript;
use crate::session::Session;
use crate::views::ErrorKind;

/// A weight that is script is not a number to set: only its kind changes.
pub(super) fn set_weight(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    base: Option<f64>,
) -> Result<Message, OpError> {
    if let Some(base) = base {
        check_weight(base)?;
    }
    let system = s.graph.systems.get(&id).ok_or(OpError::UnknownSystem(id))?;
    if base.is_some() && system.spawn_script.is_some() {
        return Err(refused_at(&s.graph, "errors.op.scripted_spawn", id));
    }
    let edit = plan.edit(&s.doc, id)?;
    let standing = block(edit)?;
    // A script's base is not a number to set, and a script beside modifiers is only
    // ever a hand edit, which this editor does not rewrite.
    if let Some(block) = &standing
        && base.is_none()
        && system.spawn_script.is_some()
    {
        refuse_modifiers(s, id, block)?;
    }
    match (base, standing) {
        (Some(base), Some(block)) => match block.base {
            Some(_) => edit.set_value(&[keys::SPAWN_WEIGHT, keys::BASE], coord(base))?,
            // `base = N` stands before the modifiers, as the game's own example writes it.
            None => edit.insert_first(
                block.value,
                block.first_child,
                &format!("{} = {}", keys::BASE, coord(base)),
            ),
        },
        (Some(base), None) => insert_statement(
            edit,
            &format!(
                "{} = {{ {} = {} }}",
                keys::SPAWN_WEIGHT,
                keys::BASE,
                coord(base)
            ),
        )?,
        // A block of modifiers alone states no base, so there is nothing to clear.
        (None, Some(block)) => match block.base {
            Some(_) if block.foreign_modifiers.is_empty() => {
                edit.bytes().remove_statement(block.statement);
            }
            Some(span) => edit.bytes().remove_statement(span),
            None => {}
        },
        (None, None) => {}
    }
    let description = match base {
        Some(base) => Message::new("ops.set_spawn_weight").arg("weight", coord(base)),
        None => Message::new("ops.cleared_spawn_weight"),
    }
    .arg("system", named(&s.graph, id));
    Ok(description)
}

/// Write one system's scripted seat whole. A seat needs a starting initializer, so a
/// system naming none is given one of the game's random empire starts, before the weight
/// as the dialect orders them.
/// A block of modifiers is script this editor does not rewrite, so a seat is neither
/// written over one nor cleared with one.
pub(super) fn set_script(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    script: Option<&SpawnScript>,
) -> Result<Message, OpError> {
    if let Some(script) = script {
        paint::script::check(script)?;
    }
    if !s.graph.systems.contains_key(&id) {
        return Err(OpError::UnknownSystem(id));
    }
    let edit = plan.edit(&s.doc, id)?;
    let standing = block(edit)?;
    if let Some(block) = &standing {
        refuse_modifiers(s, id, block)?;
    }
    match (script, standing) {
        (Some(script), standing) => {
            if edit.entity()?.find(keys::INITIALIZER, &edit.buf).is_none() {
                let after = last_of_id_name_position(edit)?;
                let text = format!("{} = {}", keys::INITIALIZER, paint::random_empire_start(id));
                edit.bytes().insert_after(after, &text);
            }
            let text = paint::script::weight_statement(script);
            match standing {
                Some(block) => edit.bytes().replace_statement(block.statement, &text),
                None => insert_statement(edit, &text)?,
            }
        }
        (None, Some(block)) => edit.bytes().remove_statement(block.statement),
        (None, None) => {}
    }
    Ok(paint::script::description(named(&s.graph, id), script))
}

/// A `modifier` block is script this editor keeps byte for byte, so nothing rewrites
/// the statement around one. The player's marker is the script's own text and is not
/// one.
fn refuse_modifiers(s: &Session, id: u32, block: &Block) -> Result<(), OpError> {
    if block.foreign_modifiers.is_empty() {
        return Ok(());
    }
    Err(OpError::Refused {
        kind: ErrorKind::Format,
        message: Message::new("errors.op.spawn_modifiers").arg("system", named(&s.graph, id)),
    })
}

/// The `spawn_weight` block of the statement being edited, as spans: the CST borrows the
/// buffer the splices then rewrite, so nothing but offsets is carried out of it.
struct Block {
    /// `spawn_weight = { … }`, key through closing brace.
    statement: Span,
    /// The braces and what stands between them.
    value: Span,
    /// The `base = N` statement, when the block states one.
    base: Option<Span>,
    /// The `modifier` blocks that are script, the player's marker not among them.
    foreign_modifiers: Vec<Span>,
    first_child: Option<Span>,
}

fn block(edit: &Edit) -> Result<Option<Block>, OpError> {
    let Some(node) = edit.entity()?.find(keys::SPAWN_WEIGHT, &edit.buf) else {
        return Ok(None);
    };
    if node.scalar_span().is_some() {
        return Err(edit.parse_error(node.span().start, "spawn_weight is not a block"));
    }
    // The marker is the script's own text only beside the dialect's value, in the
    // shape the value's kind takes.
    let marked = paint::script::recognise(node, &edit.buf)
        .is_some_and(|SpawnScript::PaintAGalaxy { player, .. }| player);
    let foreign_modifiers = if marked {
        Vec::new()
    } else {
        node.find_all(keys::MODIFIER, &edit.buf)
            .map(Node::span)
            .collect()
    };
    Ok(Some(Block {
        statement: node.span(),
        value: node.value_span(),
        base: node.find(keys::BASE, &edit.buf).map(Node::span),
        foreign_modifiers,
        first_child: node.children().first().map(Node::span),
    }))
}

/// Write `text` as a statement of the system: beside its `initializer`, or after its
/// `name` and `position` when it names none.
fn insert_statement(edit: &mut Edit, text: &str) -> Result<(), OpError> {
    let after = match edit.entity()?.find(keys::INITIALIZER, &edit.buf) {
        Some(node) => node.span().end,
        None => last_of_id_name_position(edit)?,
    };
    edit.bytes().insert_after(after, text);
    Ok(())
}

/// Where a statement that follows the ones every system opens with goes: after the
/// `position`, or after the `name` when the file writes that second.
pub(super) fn last_of_id_name_position(edit: &Edit) -> Result<usize, OpError> {
    let position = edit.value(&[keys::POSITION])?.end;
    let name = edit
        .entity()?
        .find(keys::NAME, &edit.buf)
        .map_or(0, |node| node.span().end);
    Ok(position.max(name))
}

/// A weight is a number the generator multiplies and adds to, so a negative one says
/// nothing; zero is the mods' own idiom for "only a modifier can make this a start".
pub(super) fn check_weight(weight: f64) -> Result<(), OpError> {
    if !weight.is_finite() {
        return Err(OpError::NotFinite);
    }
    if weight < 0.0 {
        return Err(OpError::refused(Message::new(
            "errors.reason.negative_weight",
        )));
    }
    Ok(())
}
