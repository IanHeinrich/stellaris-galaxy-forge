use crate::message::Message;
use crate::ops::history::History;

/// What stands between the document and its file as opened or last saved: how deep in the undo
/// stack the two agree, and the file's edits undone since.
#[derive(Clone, Debug, Default)]
pub(super) struct Journal {
    /// How many of the oldest edits on the undo stack the file holds too.
    shared: usize,
    /// The file's edits undone since, in the order they were.
    undone: Vec<Message>,
    /// How many of the last of [`Self::undone`] a redo can still put back.
    redoable: usize,
}

impl Journal {
    /// The document and its file agree with `depth` edits on the undo stack.
    pub(super) fn matched_at(depth: usize) -> Self {
        Self {
            shared: depth,
            ..Self::default()
        }
    }

    /// An edit was made, which discards every undone one.
    pub(super) fn applied(&mut self) {
        self.redoable = 0;
    }

    /// The edit `description` was undone, `depth` being left on the undo stack.
    pub(super) fn undid(&mut self, depth: usize, description: &Message) {
        if depth < self.shared {
            self.shared = depth;
            self.undone.push(description.clone());
            self.redoable += 1;
        }
    }

    /// The last edit undone was put back.
    pub(super) fn redid(&mut self) {
        // The undo stack has only the file's edits while one of those is next to redo.
        if self.redoable > 0 {
            self.redoable -= 1;
            self.undone.pop();
            self.shared += 1;
        }
    }

    /// Whether the document stands as its file did.
    pub(super) fn is_clean(&self, history: &History) -> bool {
        self.undone.is_empty() && history.undo_len() == self.shared
    }

    /// How many of the oldest edits on the undo stack the file holds too.
    pub(super) fn shared(&self) -> usize {
        self.shared
    }

    /// What a save now changes in the file, in the order it was done: the file's edits undone,
    /// then the edits made. An edit made and undone since is not among them.
    pub(super) fn changes(&self, history: &History) -> Vec<Message> {
        let undone = self
            .undone
            .iter()
            .map(|edit| Message::new("core.undid").arg("edit", edit));
        undone
            .chain(history.applied_from(self.shared).cloned())
            .collect()
    }
}
