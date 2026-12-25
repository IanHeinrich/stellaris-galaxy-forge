//! Undo/redo stacks of [`Applied`] records. Undo and redo put recorded bytes back
//! and re-project the touched systems; they never re-run an op.

use crate::document::Document;
use crate::message::Message;
use crate::ops::{Applied, Beside, OpError, Replaced, anchors, refresh};
use crate::projections::galaxy::GalaxyGraph;
use crate::views::{HistoryEntry, HistoryView};

#[derive(Debug, Clone, Default)]
pub struct History {
    undo: Vec<Applied>,
    redo: Vec<Applied>,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a committed op; a new edit discards the redo stack.
    pub fn push(&mut self, applied: Applied) {
        self.undo.push(applied);
        self.redo.clear();
    }

    /// Restore the bytes the last op displaced, most recent replacement first, and
    /// re-project its systems. `None` when there is nothing to undo.
    pub fn undo(
        &mut self,
        doc: &mut Document,
        graph: &mut GalaxyGraph,
    ) -> Result<Option<&Applied>, OpError> {
        let Some(applied) = self.undo.pop() else {
            return Ok(None);
        };
        restore_before(doc, &applied.slots, &applied.beside);
        let slots = anchors(&applied.slots);
        if let Err(e) = refresh(doc, graph, &applied.touched, &slots) {
            let _ = replay_after(doc, &applied);
            let _ = refresh(doc, graph, &applied.touched, &slots);
            self.undo.push(applied);
            return Err(e);
        }
        self.redo.push(applied);
        Ok(self.redo.last())
    }

    /// Re-apply the bytes of the last undone op and re-project its systems.
    pub fn redo(
        &mut self,
        doc: &mut Document,
        graph: &mut GalaxyGraph,
    ) -> Result<Option<&Applied>, OpError> {
        let Some(applied) = self.redo.pop() else {
            return Ok(None);
        };
        let slots = anchors(&applied.slots);
        if let Err(e) = replay_after(doc, &applied) {
            self.redo.push(applied);
            return Err(e);
        }
        if let Err(e) = refresh(doc, graph, &applied.touched, &slots) {
            restore_before(doc, &applied.slots, &applied.beside);
            let _ = refresh(doc, graph, &applied.touched, &slots);
            self.redo.push(applied);
            return Err(e);
        }
        self.undo.push(applied);
        Ok(self.undo.last())
    }

    /// Applied ops waiting to be undone.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// The descriptions of the applied ops after the first `depth`, oldest first.
    pub fn applied_from(&self, depth: usize) -> impl Iterator<Item = &Message> {
        self.undo
            .iter()
            .skip(depth)
            .map(|applied| &applied.description)
    }

    /// The change log's lines of the applied ops after the first `depth`, oldest first, each
    /// with what was applied.
    pub(crate) fn entries_from(
        &self,
        depth: usize,
    ) -> impl Iterator<Item = (HistoryEntry, &Applied)> {
        let applied = self.undo.iter().enumerate().skip(depth);
        applied.map(|(i, applied)| (entry(i + 1, applied), applied))
    }

    /// The change log: applied ops oldest first, then undone ops next-to-redo first.
    /// `seq` numbers ops from 1 in the order they were applied.
    pub fn entries(&self) -> HistoryView {
        let undo: Vec<_> = self
            .undo
            .iter()
            .enumerate()
            .map(|(i, a)| entry(i + 1, a))
            .collect();
        let redo: Vec<_> = self
            .redo
            .iter()
            .rev()
            .enumerate()
            .map(|(i, a)| entry(self.undo.len() + i + 1, a))
            .collect();
        HistoryView { undo, redo }
    }
}

fn entry(seq: usize, applied: &Applied) -> HistoryEntry {
    HistoryEntry {
        seq,
        description: applied.description.clone(),
    }
}

/// Put back what an op displaced, most recent replacement first, and what it changed `beside`
/// its slots.
pub(super) fn restore_before(doc: &mut Document, slots: &[Replaced], beside: &Beside) {
    for replaced in slots.iter().rev() {
        replaced.before.restore(doc, replaced.slot);
    }
    if let Some(meta) = &beside.meta {
        doc.restore_meta(meta.before.clone());
    }
    if let (Some(marks), Some(added)) = (&beside.marks, doc.added_mut()) {
        added.set_precursor_marks(marks.before.clone());
    }
}

/// Put back what an op wrote. On an error the document holds what it did before the call.
fn replay_after(doc: &mut Document, applied: &Applied) -> Result<(), OpError> {
    for (done, replaced) in applied.slots.iter().enumerate() {
        if let Err(e) = replaced.after.replay(doc, replaced.slot) {
            restore_before(doc, &applied.slots[..done], &Beside::default());
            return Err(e.into());
        }
    }
    if let Some(meta) = &applied.beside.meta {
        doc.restore_meta(meta.after.clone());
    }
    if let (Some(marks), Some(added)) = (&applied.beside.marks, doc.added_mut()) {
        added.set_precursor_marks(marks.after.clone());
    }
    Ok(())
}
