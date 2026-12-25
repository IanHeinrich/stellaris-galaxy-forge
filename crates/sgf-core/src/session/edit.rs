use std::sync::Arc;

use super::game_data::draw_rolled_stars;
use super::report::rows_written;
use super::{Created, OpResult, Session};
use crate::document::Document;
use crate::format::{self, Format};
use crate::ops::switches::Level;
use crate::ops::{self, Applied, DetailsReach, Op, OpError, Subject};
use crate::projections::galaxy::{BypassLink, GalaxyGraph, Wayline, Waystation};
use crate::views::HistoryEntry;

impl Session {
    /// Apply `op`, record it for undo and validate. The document is unchanged on error, and
    /// an op the document's kind does not take is refused before its format sees it. Built
    /// details are brought up to date before validating, so a finding that reads them (an
    /// overlap) is current. An op that is only an inverse is refused, alone or in a batch, and
    /// so is one [`Self::set_op_switches`] turned off.
    pub fn apply(&mut self, op: Op) -> Result<OpResult, OpError> {
        op.check_sendable()?;
        let problem = self.known_problem(&op);
        if let Some(problem) = problem.as_ref().filter(|p| p.level == Level::Off) {
            return Err(OpError::TurnedOff(Box::new(problem.clone())));
        }
        let result = self.apply_inverse(op)?;
        Ok(OpResult {
            warning: problem,
            ..result
        })
    }

    /// Apply `op` as [`Self::apply`] does, taking an op that is only an inverse too: the
    /// inverse an earlier op returned.
    pub fn apply_inverse(&mut self, op: Op) -> Result<OpResult, OpError> {
        let before = Derived::of(&self.graph);
        let (applied, inverse) = ops::apply(self, op)?;
        self.draw_stars();
        let result = result(
            &self.doc,
            &self.graph,
            self.history.undo_len() + 1,
            &applied,
            &before,
            false,
        );
        self.journal.applied();
        let reach = applied.op.reach().details;
        self.history.push(applied);
        Ok(self.finish(OpResult { inverse, ..result }, reach))
    }

    /// Undo the last op; `None` when there is nothing to undo. The details are brought up
    /// to date before validating, as [`Self::apply`] does.
    pub fn undo(&mut self) -> Result<Option<OpResult>, OpError> {
        let seq = self.history.undo_len();
        let before = Derived::of(&self.graph);
        let rolled = self.rolls_stars();
        let Some(applied) = self.history.undo(&mut self.doc, &mut self.graph)? else {
            return Ok(None);
        };
        draw_rolled_stars(rolled, &mut self.graph, &self.stars);
        let result = result(&self.doc, &self.graph, seq, applied, &before, true);
        self.journal.undid(seq - 1, &applied.description);
        let reach = applied.op.reach().details;
        Ok(Some(self.finish(result, reach)))
    }

    /// Redo the last undone op; `None` when there is nothing to redo. The details are
    /// brought up to date before validating, as [`Self::apply`] does.
    pub fn redo(&mut self) -> Result<Option<OpResult>, OpError> {
        let seq = self.history.undo_len() + 1;
        let before = Derived::of(&self.graph);
        let rolled = self.rolls_stars();
        let Some(applied) = self.history.redo(&mut self.doc, &mut self.graph)? else {
            return Ok(None);
        };
        draw_rolled_stars(rolled, &mut self.graph, &self.stars);
        let result = result(&self.doc, &self.graph, seq, applied, &before, false);
        self.journal.redid();
        let reach = applied.op.reach().details;
        Ok(Some(self.finish(result, reach)))
    }

    /// Bring the details up to date with `result`, then validate: the tail of an apply, an
    /// undo and a redo.
    fn finish(&mut self, mut result: OpResult, reach: DetailsReach) -> OpResult {
        self.update_details(reach, &result);
        result.issues = self.validate();
        result
    }

    /// Bring a built details projection up to date with `result`: reread in place what `reach`
    /// says is stale when that is enough, else build it again.
    fn update_details(&mut self, reach: DetailsReach, result: &OpResult) {
        if result.details_stale.is_empty() {
            return;
        }
        let Some(details) = self.details.get_mut() else {
            return;
        };
        let refreshed = match reach {
            DetailsReach::InPlace => {
                let planets = result.subjects.iter().filter_map(|s| match *s {
                    Subject::Planet { id, system } => Some((id, system)),
                    _ => None,
                });
                let systems = result.subjects.iter().filter_map(|s| s.system());
                let details = Arc::make_mut(details);
                details
                    .refresh_planets(&self.doc, planets)
                    .and_then(|()| details.refresh_systems(&self.doc, systems))
                    .is_ok()
            }
            DetailsReach::Owners => {
                let systems = result.touched.iter().copied();
                let countries = result.subjects.iter().filter_map(|s| match *s {
                    Subject::Country(id) => Some(id),
                    _ => None,
                });
                Arc::make_mut(details)
                    .refresh_owners(&self.doc, &self.graph, systems, countries)
                    .is_ok()
            }
            DetailsReach::Untouched
            | DetailsReach::Bodies
            | DetailsReach::SaveBodies
            | DetailsReach::Rebuild
            | DetailsReach::Placements => false,
        };
        if refreshed {
            return;
        }
        self.details.take();
        // A projection that fails to build is left unbuilt, as on open.
        let _ = self.details();
    }
}

/// The lists the graph derives whole after an edit, as they stood before it, so a result
/// reports each only when the edit changed it.
struct Derived {
    waystations: Vec<Waystation>,
    waylines: Vec<Wayline>,
    bypasses: Vec<BypassLink>,
}

impl Derived {
    fn of(graph: &GalaxyGraph) -> Self {
        Self {
            waystations: graph.waystations.clone(),
            waylines: graph.waylines.clone(),
            bypasses: graph.bypasses.clone(),
        }
    }
}

/// What `applied` did, or what undoing it did when `undone`. Its issues are left for
/// [`Session::finish`] to fill, and its inverse for [`Session::apply_inverse`].
fn result(
    doc: &Document,
    graph: &GalaxyGraph,
    seq: usize,
    applied: &Applied,
    before: &Derived,
    undone: bool,
) -> OpResult {
    let format = format::of(doc.kind());
    let mut touched: Vec<u32> = applied.touched.iter().flat_map(|s| s.systems()).collect();
    touched.sort_unstable();
    touched.dedup();
    let renumbered = if undone {
        applied
            .renumbered
            .iter()
            .filter_map(|&(before, after)| Some((after?, Some(before))))
            .collect()
    } else {
        applied.renumbered.clone()
    };
    let mut details_stale = details_stale(format, &applied.op, &applied.touched);
    if !renumbered.is_empty() {
        let ids = applied
            .renumbered
            .iter()
            .flat_map(|&(old, new)| [Some(old), new]);
        details_stale.extend(ids.flatten());
        details_stale.sort_unstable();
        details_stale.dedup();
    }
    OpResult {
        keeps_bodies: !details_stale.is_empty()
            && renumbered.is_empty()
            && format.keeps_bodies(applied.op.reach().details),
        details_stale,
        reclassifies: applied.op.reach().reclassifies,
        entry: HistoryEntry {
            seq,
            description: applied.description.clone(),
        },
        inverse: Op::Batch {
            description: applied.description.clone(),
            ops: Vec::new(),
        },
        subjects: applied.touched.clone(),
        touched,
        rows: rows_written(doc, applied),
        waystations: (graph.waystations != before.waystations).then(|| graph.waystations.clone()),
        waylines: (graph.waylines != before.waylines).then(|| graph.waylines.clone()),
        bypasses: (graph.bypasses != before.bypasses).then(|| graph.bypasses.clone()),
        renumbered,
        created: match undone {
            true => Created::default(),
            false => applied.created.clone(),
        },
        issues: Vec::new(),
        warning: None,
    }
}

/// The systems `op` left the details of stale, having rewritten `subjects`, ascending, as
/// the document's format reads its reach.
fn details_stale(format: &dyn Format, op: &Op, subjects: &[Subject]) -> Vec<u32> {
    let reach = op.reach().details;
    if !reach.stales() {
        return Vec::new();
    }
    format.stale_details(reach, subjects)
}
