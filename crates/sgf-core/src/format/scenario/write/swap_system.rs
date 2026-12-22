//! `SwapSystems`: two systems trade places. Each `position` value goes to the other's
//! statement as it was written, less a variable that has another value there. Every
//! hyperlane statement naming one of them names the other, so each spot keeps its lanes and
//! its prevented lanes.

use super::lanes::rename_ends;
use super::matching;
use crate::cst::Node;
use crate::format::scenario::index::{VARIABLE, index};
use crate::keys::scenario as keys;
use crate::ops::rules::systems::decide_swap;
use crate::ops::{Edit, OpError, Plan, Planned};
use crate::session::Session;
use crate::span::Span;

pub(super) fn swap(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    with: u32,
) -> Result<Planned, OpError> {
    let swap = decide_swap(&s.graph, system, with)?;
    let at_system = position(plan.edit(&s.doc, system)?, s, with)?;
    let at_with = position(plan.edit(&s.doc, with)?, s, system)?;
    plan.edit(&s.doc, system)?
        .set_value(&[keys::POSITION], at_with)?;
    plan.edit(&s.doc, with)?
        .set_value(&[keys::POSITION], at_system)?;
    let renamed = swap.renamed();
    for stmt in matching(&s.doc, [system, with], |_| true) {
        rename_ends(plan, s, &stmt, &renamed)?;
    }
    Ok(Planned {
        description: swap.describe(),
        inverse: swap.inverse(),
    })
}

/// The `position` value of the system `edit` holds, to stand in the statement of `other`. A
/// variable has a value only below its definition, so one that `other` would read otherwise
/// goes as the number it gives now.
fn position(edit: &Edit, s: &Session, other: u32) -> Result<Vec<u8>, OpError> {
    let scenario = index(&s.doc);
    let to = scenario
        .system(other)
        .ok_or(OpError::UnknownSystem(other))?;
    let whole = edit.value(&[keys::POSITION])?;
    let mut scalars = Vec::new();
    if let Some(position) = edit.entity()?.find(keys::POSITION, &edit.buf) {
        list_scalars(position, &mut scalars);
    }
    let mut text = edit.buf[whole.range()].to_vec();
    for span in scalars.into_iter().rev() {
        let Some(name) = edit.text(span).strip_prefix(VARIABLE) else {
            continue;
        };
        let now = scenario.variable(name, edit.stmt);
        if now != scenario.variable(name, to) {
            let at = span.start - whole.start..span.end - whole.start;
            text.splice(at, now.unwrap_or("0").bytes());
        }
    }
    Ok(text)
}

/// The scalars at and below `node`, in file order.
fn list_scalars(node: &Node, into: &mut Vec<Span>) {
    match node.scalar_span() {
        Some(span) => into.push(span),
        None => node
            .children()
            .iter()
            .for_each(|child| list_scalars(child, into)),
    }
}
