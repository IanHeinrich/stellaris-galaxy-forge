//! What an empire has of each resource: the `<resource>=<amount>` lines of
//! `country.<id>.modules.standard_economy_module.resources`. The game writes no line for an
//! amount of zero, in the order the install defines the resources, and leaves the block
//! out with its last line.

use crate::cst::Node;
use crate::emit;
use crate::format::save::write::restore::exact_inverse;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country};
use crate::ops::{Edit, Op, OpError, Plan, Planned, SavedTable};
use crate::session::Session;
use crate::views::details::ResourceAmount;

/// The `standard_economy_module` of the country `entity`, which alone holds stored resources.
fn module<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    entity
        .find(keys::MODULES, src)?
        .find(keys::STANDARD_ECONOMY_MODULE, src)
        .filter(|module| module.scalar_span().is_none())
}

/// What the country `entity` has of each resource, in file order; `None` for one that keeps
/// no resources.
pub(crate) fn read(entity: &Node, src: &[u8]) -> Option<Vec<ResourceAmount>> {
    let Some(block) = module(entity, src)?.find(keys::RESOURCES, src) else {
        return Some(Vec::new());
    };
    let amount = |line: &Node| {
        Some(ResourceAmount {
            resource: line.key_str(src)?.to_owned(),
            amount: line.scalar_str(src)?.parse().ok()?,
        })
    };
    Some(block.children().iter().filter_map(amount).collect())
}

/// What an empire has of one resource: the `<resource>=<amount>` line of its
/// `modules.standard_economy_module.resources`, written to five decimals. An `amount` of 0 takes
/// the line out, and the block with its last line, as the game writes neither. A line the block
/// lacks goes after the last one it holds of `after`, else first, and a module with no block gets
/// one.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    resource: &str,
    amount: f64,
    after: &[String],
) -> Result<Planned, OpError> {
    check_text("errors.what.resource", resource, Form::Bare)?;
    if !amount.is_finite() {
        return Err(OpError::NotFinite);
    }
    let edit = plan.edit_country(&s.doc, country)?;
    // Adding 0 makes a negative zero plain.
    let new = emit::rounded(amount) + 0.0;
    let Written { old, before } = write(edit, country, resource, new, after)?;

    let named = s.graph.names.get(resource);
    let description = Message::new("ops.set_stored_resource")
        .arg("empire", named_country(&s.graph, country))
        .arg("resource", named.unwrap_or_else(|| resource.to_owned()))
        .arg("old", old)
        .arg("new", new);
    let same = Op::SetStoredResource {
        country,
        resource: resource.to_owned(),
        amount: old,
        after: before.clone(),
    };
    let inverse = exact_inverse(
        &s.doc,
        edit,
        (SavedTable::Country, country),
        &description,
        same,
        |edit| write(edit, country, resource, old, &before).map(drop),
    )?;
    Ok(Planned {
        description,
        inverse,
    })
}

/// What [`write`] displaced.
struct Written {
    old: f64,
    /// The resources listed before a line it took out.
    before: Vec<String>,
}

/// Plan in `edit`, country `country`'s, the splices that make its amount of `resource` `new`.
fn write(
    edit: &mut Edit,
    country: u32,
    resource: &str,
    new: f64,
    after: &[String],
) -> Result<Written, OpError> {
    let module = module(edit.entity()?, &edit.buf)
        .ok_or(OpError::NoStoredResources(country))?
        .clone();
    let block = module.find(keys::RESOURCES, &edit.buf);
    let lines = block.map(Node::children).unwrap_or_default();
    let key = |line: &Node| line.key_str(&edit.buf).map(str::to_owned);
    let at = lines
        .iter()
        .position(|line| key(line).as_deref() == Some(resource));
    let old = at.map_or(Ok(0.0), |at| amount_of(edit, &lines[at]))?;
    if new == old {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.stored_resource")
                .arg("country", country.to_string())
                .arg("resource", resource),
        ));
    }

    let mut before = Vec::new();
    let text = emit::coord(new);
    let line = format!("{resource}={text}");
    match (at, block) {
        (Some(at), Some(block)) if new == 0.0 => {
            before = lines[..at].iter().filter_map(key).collect();
            let gone = if lines.len() == 1 { block } else { &lines[at] };
            edit.bytes().remove_statement(gone.span());
        }
        (Some(at), _) => edit.replace_span(lines[at].value_span(), text),
        (None, Some(block)) => {
            let place = lines
                .iter()
                .rposition(|line| key(line).is_some_and(|key| after.contains(&key)));
            match (place, lines.first()) {
                (Some(place), _) => edit.bytes().insert_after(lines[place].span().end, &line),
                (None, Some(first)) => {
                    edit.insert_first(block.value_span(), Some(first.span()), &line);
                }
                (None, None) => insert_last(edit, block, &[line])?,
            }
        }
        (None, None) => insert_block(edit, &module, &line)?,
    }
    Ok(Written { old, before })
}

fn amount_of(edit: &Edit, line: &Node) -> Result<f64, OpError> {
    let value = line
        .scalar_span()
        .ok_or_else(|| edit.parse_error(line.span().start, "a stored amount is a block"))?;
    edit.text(value)
        .parse()
        .map_err(|_| edit.parse_error(value.start, "a stored amount is not a number"))
}

/// Write `lines` last in `block`, one tab deeper than its closing brace.
fn insert_last(edit: &mut Edit, block: &Node, lines: &[String]) -> Result<(), OpError> {
    let close = block.value_span().end - 1;
    if !edit.starts_line(close) {
        return Err(edit.parse_error(close, "a closing brace shares its line"));
    }
    let (at, indent) = edit.before_close(block);
    let eol = edit.eol(close);
    let text: Vec<u8> = lines
        .iter()
        .flat_map(|line| [&indent[..], line.as_bytes(), eol].concat())
        .collect();
    edit.insert(at, text);
    Ok(())
}

/// Write a `resources` block holding `line` last in `module`, its brace beside the key or
/// below it as the module's own is.
fn insert_block(edit: &mut Edit, module: &Node, line: &str) -> Result<(), OpError> {
    let open = module.value_span().start;
    let beside = edit.line_start(open) == edit.line_start(module.span().start);
    let key = format!("{}=", keys::RESOURCES);
    let opening = match beside {
        true => vec![format!("{key}{{")],
        false => vec![key, "{".to_owned()],
    };
    let lines = [opening, vec![format!("\t{line}"), "}".to_owned()]].concat();
    insert_last(edit, module, &lines)
}
