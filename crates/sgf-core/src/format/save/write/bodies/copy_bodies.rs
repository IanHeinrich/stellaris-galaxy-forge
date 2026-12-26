//! Pasting copies of save planets as new bodies. A copy is the physical
//! planet only, read back as the [`NewBody`] that writes it with its moons placed about it:
//! no colony, owner, station, anomaly or dig site goes with it. A paste is one
//! [`Op::AddBody`] per copy, built from the specs alone, so it can go into another save.

use crate::format::save::read::bodies::frame;
use crate::format::save::read_spec::belts;
use crate::message::Message;
use crate::ops::rules::named;
use crate::ops::{NewBody, Op, OpError};
use crate::projections::geometry::system_reach;
use crate::session::Session;
use crate::views::OrbitPlacement;

/// The op that pastes `copies` into system `system`: see [`Session::paste_bodies_op`].
pub(crate) fn paste_op(
    s: &Session,
    system: u32,
    copies: &[NewBody],
    at: Option<OrbitPlacement>,
) -> Result<Op, OpError> {
    if copies.is_empty() {
        return Err(OpError::NoEntries);
    }
    if !s.graph.systems.contains_key(&system) {
        return Err(OpError::UnknownSystem(system));
    }
    let planets = copies.iter().map(|copy| NewBody {
        moon_of: None,
        ..copy.clone()
    });
    let mut first = at.map(|at| at.radius);
    let mut reach = match at {
        Some(_) => 0.0,
        None => outer_reach(s, system)?,
    };
    let angle = at.map_or(0.0, |at| at.angle);
    let mut ops: Vec<Op> = Vec::with_capacity(copies.len());
    for spec in planets {
        let extent = spec
            .moons
            .iter()
            .map(|moon| moon.at.radius)
            .fold(0.0, f64::max);
        let radius = first
            .take()
            .unwrap_or_else(|| (reach + s.radii().inner_offset + extent).ceil());
        reach = radius + extent;
        let at = OrbitPlacement { radius, angle };
        ops.push(Op::AddBody { system, spec, at });
    }
    if ops.len() == 1 {
        return Ok(ops.remove(0));
    }
    Ok(Op::Batch {
        description: Message::new("ops.pasted_planets")
            .count(ops.len())
            .arg("system", named(&s.graph, system)),
        ops,
    })
}

/// How far from its centre system `system`'s bodies and belts reach.
fn outer_reach(s: &Session, system: u32) -> Result<f64, OpError> {
    let bodies: Vec<_> = frame(s, system)?.into_iter().map(|b| b.body).collect();
    let belt_radii: Vec<f64> = belts(&s.doc, system)?
        .iter()
        .map(|belt| belt.inner_radius)
        .collect();
    Ok(system_reach(&bodies, &belt_radii))
}
