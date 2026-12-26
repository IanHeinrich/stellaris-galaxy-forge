//! What the graph says about where a system stands: that it exists and that the
//! destination is a place. Both formats' move and swap writers start here and differ only
//! in the bytes they then splice. A save's height writer starts here too.

use std::collections::BTreeMap;

use crate::emit::coord;
use crate::message::Message;
use crate::ops::rules::{each_once, named};
use crate::ops::{OpError, SystemHeight, SystemMove};
use crate::projections::galaxy::GalaxyGraph;

/// The most systems one bulk add writes into a save.
pub const BULK_ADD_CAP: usize = 200;

/// How far from the centre a new system in a save may be placed, as a share of the galaxy's
/// radius. A move has no such limit: the game takes systems far past the radius.
pub const GALAXY_REACH: f64 = 1.5;

/// Refuse a new system at (x, y) farther from the centre than [`GALAXY_REACH`] times the
/// galaxy's radius, when the save records one.
pub(crate) fn check_reach(graph: &GalaxyGraph, x: f64, y: f64) -> Result<(), OpError> {
    let radius = graph.galaxy_radius;
    if radius <= 0.0 {
        return Ok(());
    }
    let limit = radius * GALAXY_REACH;
    if x.hypot(y) > limit {
        return Err(OpError::OutsideGalaxy {
            x,
            y,
            radius,
            limit,
        });
    }
    Ok(())
}

/// Where a system stands and where it is going, with the name a description calls it by.
pub(crate) struct Move {
    pub name: Message,
    pub from: (f64, f64),
    pub to: (f64, f64),
}

impl Move {
    /// `Moved <name> #<id> from (x, y) to (x, y)`, which both formats open with.
    pub fn describe(&self) -> Message {
        Message::new("ops.moved_system")
            .arg("system", &self.name)
            .arg("from_x", coord(self.from.0))
            .arg("from_y", coord(self.from.1))
            .arg("x", coord(self.to.0))
            .arg("y", coord(self.to.1))
    }
}

/// What the graph says about moving `id` to (x, y): that it exists and that the
/// destination is a place.
pub(crate) fn decide_move(graph: &GalaxyGraph, id: u32, x: f64, y: f64) -> Result<Move, OpError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(OpError::NotFinite);
    }
    let system = graph.systems.get(&id).ok_or(OpError::UnknownSystem(id))?;
    Ok(Move {
        name: named(graph, id),
        from: (system.x, system.y),
        to: (x, y),
    })
}

/// What the graph says about moving `moves` as one: every system exists, is listed once
/// and is going somewhere real. Shared by both formats' bulk-move writers.
pub(crate) fn decide_moves(graph: &GalaxyGraph, moves: &[SystemMove]) -> Result<(), OpError> {
    each_once(moves, |m| m.system)?;
    for m in moves {
        if !m.x.is_finite() || !m.y.is_finite() {
            return Err(OpError::NotFinite);
        }
        if !graph.systems.contains_key(&m.system) {
            return Err(OpError::UnknownSystem(m.system));
        }
    }
    Ok(())
}

/// Two systems trading places, each going to the spot the other stands at.
pub(crate) struct Swap {
    pub system: u32,
    pub with: u32,
    /// `system` to `with`'s spot and `with` to `system`'s.
    pub moves: [SystemMove; 2],
    names: [Message; 2],
}

impl Swap {
    /// `Swapped <name> #<id> and <name> #<id>`, which both formats open with.
    pub fn describe(&self) -> Message {
        Message::new("ops.swapped_systems")
            .arg("system", &self.names[0])
            .arg("with", &self.names[1])
    }

    /// The other of the two for each, which a lane naming one of them names afterwards.
    pub fn renamed(&self) -> BTreeMap<u32, u32> {
        BTreeMap::from([(self.system, self.with), (self.with, self.system)])
    }
}

/// What the graph says about swapping `system` and `with`: that they are two systems and
/// both exist. Shared by both formats' swap writers.
pub(crate) fn decide_swap(graph: &GalaxyGraph, system: u32, with: u32) -> Result<Swap, OpError> {
    each_once(&[system, with], |&id| id)?;
    let spot = |id: u32| {
        let node = graph.systems.get(&id).ok_or(OpError::UnknownSystem(id))?;
        Ok::<_, OpError>((node.x, node.y))
    };
    let (a, b) = (spot(system)?, spot(with)?);
    Ok(Swap {
        system,
        with,
        moves: [
            SystemMove {
                system,
                x: b.0,
                y: b.1,
            },
            SystemMove {
                system: with,
                x: a.0,
                y: a.1,
            },
        ],
        names: [named(graph, system), named(graph, with)],
    })
}

/// What the graph says about setting `heights` as one: every system exists, is listed once
/// and is given a finite height or none.
pub(crate) fn decide_heights(graph: &GalaxyGraph, heights: &[SystemHeight]) -> Result<(), OpError> {
    each_once(heights, |h| h.system)?;
    for h in heights {
        if h.height.is_some_and(|height| !height.is_finite()) {
            return Err(OpError::NotFinite);
        }
        if !graph.systems.contains_key(&h.system) {
            return Err(OpError::UnknownSystem(h.system));
        }
    }
    Ok(())
}
