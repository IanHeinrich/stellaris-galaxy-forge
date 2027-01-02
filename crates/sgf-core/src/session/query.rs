use super::Session;
use crate::format::scenario::effect;
use crate::format::scenario::placed::Placed;
use crate::message::Message;
use crate::ops::switches::{KnownProblem, Level};
use crate::ops::{self, Op, OpError, Plan};
use crate::search;
use crate::views::{SearchKind, SearchResult, TurnedOffEdit};

impl Session {
    /// A scenario system's own `effect = { … }` block and the line it starts on.
    pub fn scenario_system_effect(&self, id: u32) -> Option<(String, u32)> {
        effect::system_effect(&self.doc, id)
    }

    /// Every scenario system carrying an `effect = { … }` block, in file order: its id,
    /// the block's text and the line it starts on. A save document has none.
    pub fn scenario_system_effects(&self) -> Vec<(u32, String, u32)> {
        effect::system_effects(&self.doc)
    }

    /// What a scenario system's `effect` block, the one the game runs, places, with the
    /// system statement's current bytes the spans index.
    pub fn scenario_system_placements(&self, id: u32) -> Option<(&[u8], Vec<Placed>)> {
        effect::system_placements(&self.doc, id)
    }

    /// Systems, countries, planets, fleets, nebulae and star types matching `query` by id,
    /// key or resolved name; see [`search::search`].
    ///
    /// Planets and fleets are only searched once the details projection is built, which
    /// search never does itself: it runs under the session lock, and building parses about
    /// half the file. The app calls [`Session::warm_details`] after a save opens. A document
    /// whose layouts are rolled has no star types: a system there has a star class only when
    /// its initializer fixes one, so a count would leave out every star the game draws at
    /// random.
    pub fn search(
        &self,
        query: &str,
        limit: usize,
        resolve: search::NameResolver<'_>,
        special: search::SpecialLabels<'_>,
    ) -> SearchResult {
        let mut result = search::search(
            &self.graph,
            self.built_details().as_deref(),
            &self.stars,
            query,
            limit,
            resolve,
            special,
        );
        if self.rolls_stars() {
            result.hits.retain(|hit| hit.kind != SearchKind::StarType);
        }
        result
    }

    /// Why `op` would be refused, or `None` when it would apply. Nothing is written: the op
    /// is planned against the session and dropped. A batch is refused, since its members
    /// after the first would be planned against a session none of them had changed, and so
    /// is an op with a second step, which is planned against its first.
    pub fn check_op(&self, op: &Op) -> Option<Message> {
        self.unchecked(op)
            .or_else(|| self.refusal(op).map(|error| error.message()))
    }

    /// The description the history would give `op`, or why it would be refused, as
    /// [`Self::check_op`] says: the op is planned against the session and dropped, so nothing
    /// is written.
    pub fn describe_op(&self, op: &Op) -> Result<Message, Message> {
        if let Some(refused) = self.unchecked(op) {
            return Err(refused);
        }
        self.planned(op).map_err(|error| error.message())
    }

    /// Why [`Self::check_op`] refuses `op` before planning it.
    fn unchecked(&self, op: &Op) -> Option<Message> {
        if matches!(op, Op::Batch { .. }) {
            let refused = self.turned_off(op).map(|error| error.message());
            return refused.or_else(|| Some(Message::new("errors.check.batch")));
        }
        if let Err(error) = op.check_kind(self.kind()) {
            return Some(error.message());
        }
        if let Some(error) = self.turned_off(op) {
            return Some(error.message());
        }
        if op.reach().follow_up {
            return Some(Message::new("errors.check.follow_up").arg("op", op.name()));
        }
        None
    }

    /// The refusal of `op` when it, a member of it or an op it is made of is turned off.
    pub(super) fn turned_off(&self, op: &Op) -> Option<OpError> {
        self.known_problem(op)
            .filter(|problem| problem.level == Level::Off)
            .map(|problem| OpError::TurnedOff(Box::new(problem)))
    }

    /// The known problem in force that covers `op`, a member of it or an op it is made of: one
    /// that turns it off before one that warns of it.
    pub fn known_problem(&self, op: &Op) -> Option<KnownProblem> {
        self.switches
            .known(&self.versions, self.kind(), &self.graph, op)
    }

    /// The known problems in force for the document and the versions given to
    /// [`Self::set_op_switches`], leaving out one whose ops the document's kind doesn't take. The
    /// first that names an op is the one [`Self::known_problem`] answers with.
    pub fn known_problems(&self) -> Vec<KnownProblem> {
        self.switches.in_force(&self.versions, self.kind())
    }

    /// The installed Stellaris version as 4.7, when it is newer than the newest one the edits
    /// were tested on; see `OpSwitches::newer_than_checked`.
    pub fn unchecked_game(&self) -> Option<String> {
        self.switches
            .newer_than_checked(&self.versions.installed()?)
    }

    /// The edits made since the document was opened or last saved that are turned off now,
    /// oldest first. Each counts when a member of it or an op it was made of is off.
    pub fn turned_off_edits(&self) -> Vec<TurnedOffEdit> {
        self.history
            .entries_from(self.journal.shared())
            .filter_map(|(entry, applied)| {
                let problem =
                    self.switches
                        .turned_off_since(&self.versions, self.kind(), applied)?;
                Some(TurnedOffEdit { entry, problem })
            })
            .collect()
    }

    /// The error the format refuses `op` with, planned against the session as it is, or
    /// `None` when it would apply. Nothing is written. Unlike [`Self::check_op`], it plans any
    /// op it is given, so a caller checking a batch or a two-step op owns what that means.
    /// An op made of others is refused for its own reasons or for the first of its ops'.
    pub fn refusal(&self, op: &Op) -> Option<OpError> {
        self.planned(op).err()
    }

    /// The description `op` would be given, planned against the session as it is, or the
    /// error the format refuses it with. Nothing is written. An op made of others is refused
    /// for its own reasons, for what they do together or for the first of its ops'.
    fn planned(&self, op: &Op) -> Result<Message, OpError> {
        match ops::composed(&self.graph, op) {
            Some(composed) => {
                ops::check_read(self, op)?;
                let (description, members) = composed?;
                if ops::plan_whole(&mut Plan::new(), self, &members)? {
                    return Ok(description);
                }
                match members.iter().find_map(|member| self.refusal(member)) {
                    Some(error) => Err(error),
                    None => Ok(description),
                }
            }
            None => ops::plan_one(&mut Plan::new(), self, op),
        }
    }
}
