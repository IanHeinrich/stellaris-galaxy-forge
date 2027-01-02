//! The hyperlane statements of a scenario and the systems each names.

use super::{ScenarioIndex, Stmt};
use crate::overlay::Anchor;

/// One `add_hyperlane` or `prevent_hyperlane` statement as it currently reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaneStmt {
    pub anchor: Anchor,
    pub from: u32,
    pub to: u32,
    /// `prevent_hyperlane` rather than `add_hyperlane`.
    pub prevent: bool,
}

impl ScenarioIndex {
    /// Every hyperlane statement as its current bytes read it, in file order; one whose
    /// ends do not parse is left out.
    pub fn lane_statements(&self) -> impl DoubleEndedIterator<Item = LaneStmt> + '_ {
        self.stmts
            .iter()
            .filter_map(|(&anchor, stmt)| lane_stmt(anchor, stmt))
    }

    /// Every hyperlane statement naming system `id` at either end, in file order.
    pub fn lanes_naming(&self, id: u32) -> impl Iterator<Item = LaneStmt> + '_ {
        self.lanes_of
            .get(&id)
            .into_iter()
            .flatten()
            .filter_map(|&anchor| lane_stmt(anchor, self.stmts.get(&anchor)?))
    }

    /// File `anchor` under the systems its hyperlane statement names, or take it away.
    pub(super) fn index_lanes(&mut self, anchor: Anchor, stmt: &Stmt, add: bool) {
        let Stmt::Lane {
            ends: Some((from, to)),
            ..
        } = *stmt
        else {
            return;
        };
        for id in [from, to] {
            if add {
                self.lanes_of.entry(id).or_default().insert(anchor);
            } else if let Some(anchors) = self.lanes_of.get_mut(&id) {
                anchors.remove(&anchor);
                if anchors.is_empty() {
                    self.lanes_of.remove(&id);
                }
            }
        }
    }
}

fn lane_stmt(anchor: Anchor, stmt: &Stmt) -> Option<LaneStmt> {
    let Stmt::Lane {
        prevent,
        ends: Some((from, to)),
    } = *stmt
    else {
        return None;
    };
    Some(LaneStmt {
        anchor,
        from,
        to,
        prevent,
    })
}
