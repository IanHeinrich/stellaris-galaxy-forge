//! Planning an op: the edits it makes, keyed by the entity each rewrites, and the
//! statements it emits whole, committed to the document at once or not at all.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use super::edit::{BufEdit, Edit, Splice, load, owns_line, parsed, splice, spliced};
use super::values::{Recorded, Replaced, Values, write_values};
use super::{Applied, Beside, Change, Created, Op, OpError, ParseAt, Subject, refresh, rollback};
use crate::Span;
use crate::cst::{self, Node};
use crate::document::Document;
use crate::format;
use crate::format::save::added::Written;
use crate::format::save::marks::{Marks, PrecursorMarks};
use crate::message::Message;
use crate::overlay::{Anchor, Content, OverlayError};
use crate::session::Session;

/// What a statement an op emits will stand for; its [`Subject`] needs the anchor the
/// overlay only hands out once the text is in.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Emitted {
    System(u32),
    /// A save planet and the system it is a body of.
    Planet {
        id: u32,
        system: u32,
    },
    Lane(u32, u32),
    /// A whole `nebula` statement, which lands last and so knows its own index.
    Nebula(usize),
    /// A header statement a key the file lacked was written as.
    Header,
    /// A save statement no projection reads, such as a deposit.
    Record,
}

impl Emitted {
    pub(crate) fn subject(self, anchor: Anchor) -> Subject {
        match self {
            Self::System(id) => Subject::System(id),
            Self::Planet { id, system } => Subject::Planet { id, system },
            Self::Nebula(index) => Subject::Nebula(index),
            Self::Lane(a, b) => Subject::Statement {
                anchor,
                ends: (a, b),
            },
            Self::Header => Subject::Header(anchor),
            Self::Record => Subject::Record(anchor),
        }
    }
}

/// A planned op: one edit per entity it rewrites, keyed by what that entity stands for,
/// plus the statements it emits whole and the save's `meta` it rewrites.
pub(crate) struct Plan {
    edits: BTreeMap<Subject, Edit>,
    /// See [`Self::rewrite`].
    rewrites: Vec<(Anchor, Values)>,
    emits: Vec<(Emitted, usize, Vec<u8>)>,
    meta: Option<Meta>,
    /// The slot of a statement an earlier op rewrote, which its erasure's line replaces.
    absorbed: BTreeMap<Subject, Anchor>,
    /// See [`Applied::renumbered`].
    renumbered: Vec<(u32, Option<u32>)>,
    /// See [`Self::stale`].
    stales: Vec<Subject>,
    /// See [`Self::created`].
    created: Created,
    /// See [`Self::keep_written`].
    written: Vec<(u32, Written)>,
    /// See [`Self::marks`].
    marks: Option<Marks>,
}

impl Plan {
    pub(crate) fn new() -> Self {
        Self {
            edits: BTreeMap::new(),
            rewrites: Vec::new(),
            emits: Vec::new(),
            meta: None,
            absorbed: BTreeMap::new(),
            renumbered: Vec::new(),
            stales: Vec::new(),
            created: Created::default(),
            written: Vec::new(),
            marks: None,
        }
    }

    /// What the op adds: every writer of a system, planet, megastructure or ambient object
    /// lists its id here.
    pub fn created(&mut self) -> &mut Created {
        &mut self.created
    }

    /// Keep `written`, what megastructure `id` was written with beyond what its row says, once
    /// the plan commits.
    pub fn keep_written(&mut self, id: u32, written: Written) {
        self.written.push((id, written));
    }

    /// What the session's adds left on other things, for the op to leave as it is once the plan
    /// commits.
    pub fn marks(&mut self, doc: &Document) -> &mut Marks {
        self.marks
            .get_or_insert_with(|| doc.added().marks().clone())
    }

    /// Those of [`Self::marks`] the added precursors left.
    pub fn precursor_marks(&mut self, doc: &Document) -> &mut Vec<PrecursorMarks> {
        &mut self.marks(doc).precursors
    }

    /// Record that system `old` is now `new`, or gone when `None`, once the plan commits.
    pub fn renumber(&mut self, old: u32, new: Option<u32>) {
        self.renumbered.push((old, new));
    }

    /// The id system `id` has once the plan commits.
    pub fn system_after(&self, id: u32) -> u32 {
        let mut renumbered = self.renumbered.iter();
        let new = renumbered.find_map(|&(old, new)| new.filter(|_| old == id));
        new.unwrap_or(id)
    }

    /// Count `subject` among what the op touched though it writes none of its bytes: a dig
    /// site's entry stands outside the planet it belongs to.
    pub fn stale(&mut self, subject: Subject) {
        self.stales.push(subject);
    }

    /// Write `values` into the bytes standing at `anchor`, unparsed: for an op that edits the
    /// whole document in one pass, which names the entities it touched through
    /// [`Self::stale`]. No other edit of the plan may reach the same bytes. The op's record
    /// keeps the values rather than the slot's bytes.
    pub fn rewrite(&mut self, anchor: Anchor, mut values: Values) {
        values.shrink();
        self.rewrites.push((anchor, values));
    }

    /// The edit for system `id`, loading and parsing its entity on first use.
    pub fn edit(&mut self, doc: &Document, id: u32) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::System(id))
    }

    /// The edit for a save's planet `id`, a body of `system`, loading and parsing its
    /// entity on first use.
    pub fn edit_planet(
        &mut self,
        doc: &Document,
        id: u32,
        system: u32,
    ) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Planet { id, system })
    }

    /// The edit for the `index`th `nebula` section, loading and parsing it on first use.
    pub fn edit_nebula(&mut self, doc: &Document, index: usize) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Nebula(index))
    }

    /// The edit for the standalone statement at `anchor` joining `ends`, loading and parsing
    /// it on first use.
    pub fn edit_statement(
        &mut self,
        doc: &Document,
        anchor: Anchor,
        ends: (u32, u32),
    ) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Statement { anchor, ends })
    }

    /// The edit for one header statement, loading and parsing it on first use.
    pub fn edit_header(&mut self, doc: &Document, anchor: Anchor) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Header(anchor))
    }

    /// The edit for a save's top-level `flags` section, loading and parsing it on first use.
    pub fn edit_flags(&mut self, doc: &Document) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Flags)
    }

    /// The edit for a save's top-level `galaxy` section, loading and parsing it on first use.
    pub fn edit_settings(&mut self, doc: &Document) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Settings)
    }

    /// The edit for a save's `country` entity `id`, loading and parsing it on first use.
    pub fn edit_country(&mut self, doc: &Document, id: u32) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Country(id))
    }

    /// The edit for a save statement no projection reads, at `anchor`, loading and parsing
    /// it on first use.
    pub fn edit_record(&mut self, doc: &Document, anchor: Anchor) -> Result<&mut Edit, OpError> {
        self.subject(doc, Subject::Record(anchor))
    }

    /// Write `bytes` in place of the statement at `anchor`, which then stands for `subject`:
    /// a new entity taking the slot of a tombstone.
    pub fn replace(
        &mut self,
        doc: &Document,
        subject: Subject,
        anchor: Anchor,
        bytes: Vec<u8>,
    ) -> Result<(), OpError> {
        let edit = match self.edits.entry(subject) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(load(doc, subject, anchor)?),
        };
        let end = edit.buf.len();
        edit.splices.push((0..end, bytes));
        Ok(())
    }

    /// Whether an earlier writer of the plan takes `subject` out, or writes another in its place.
    pub fn replaces(&self, subject: Subject) -> bool {
        self.edits.get(&subject).is_some_and(|edit| {
            let whole = 0..edit.buf.len();
            edit.splices.iter().any(|(range, _)| *range == whole)
        })
    }

    /// [`Self::replace`], dropping what earlier writers planned in the statement: an entity a
    /// deletion takes whole, such as a pre-FTL country, may already have been edited as an
    /// owner or a controller.
    pub fn supersede(
        &mut self,
        doc: &Document,
        subject: Subject,
        anchor: Anchor,
        bytes: Vec<u8>,
    ) -> Result<(), OpError> {
        if let Some(edit) = self.edits.get_mut(&subject) {
            edit.splices.clear();
            edit.begun.clear();
        }
        self.replace(doc, subject, anchor, bytes)
    }

    /// The save's `meta`, parsed on first use, and the splices to make in it once the
    /// gamestate edits are in.
    pub fn edit_meta(&mut self, doc: &Document) -> Result<(&Node, BufEdit<'_>), OpError> {
        let meta = match &mut self.meta {
            Some(meta) => meta,
            empty => {
                let buf = doc.meta().to_vec();
                let root = cst::parse(&buf, 0)
                    .map_err(|e| OpError::parse(ParseAt::Meta, e.offset, e.reason))?;
                empty.insert(Meta {
                    buf,
                    root,
                    splices: Vec::new(),
                })
            }
        };
        let out = BufEdit {
            buf: &meta.buf,
            splices: &mut meta.splices,
            document_eol: b"\n",
        };
        Ok((&meta.root, out))
    }

    /// Emit `bytes` as a new statement at original offset `at`.
    pub fn emit(&mut self, what: Emitted, at: usize, bytes: Vec<u8>) {
        self.emits.push((what, at, bytes));
    }

    /// Leave nothing where the statement at `anchor` stands. An original statement alone
    /// on its line takes the line with it, so the slot is the line rather than the
    /// statement, and a slot an earlier op gave the statement goes into the line's; an
    /// inserted one empties its own slot.
    pub fn erase(
        &mut self,
        doc: &Document,
        subject: Subject,
        anchor: Anchor,
    ) -> Result<(), OpError> {
        let slot = erasure_slot(doc, anchor);
        let Entry::Vacant(vacant) = self.edits.entry(subject) else {
            return Ok(());
        };
        let rewritten = slot != anchor && doc.overlay().has_original_at(anchor.start());
        let edit = if rewritten {
            let src = doc.original();
            let buf = [
                &src[slot.start()..anchor.start()],
                doc.current(anchor)?,
                &src[anchor.end()..slot.end()],
            ]
            .concat();
            let edit = parsed(doc, subject, slot, buf)?;
            self.absorbed.insert(subject, anchor);
            vacant.insert(edit)
        } else {
            vacant.insert(load(doc, subject, slot)?)
        };
        let end = edit.buf.len();
        edit.splices.push((0..end, Vec::new()));
        Ok(())
    }

    fn subject(&mut self, doc: &Document, subject: Subject) -> Result<&mut Edit, OpError> {
        match self.edits.entry(subject) {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => Ok(e.insert(load(doc, subject, statement(doc, subject)?)?)),
        }
    }

    pub(crate) fn commit(
        self,
        session: &mut Session,
        op: Op,
        description: Message,
    ) -> Result<Applied, OpError> {
        let meta = match self.meta {
            Some(meta) if !meta.splices.is_empty() => {
                Some(spliced(&meta.buf, meta.splices).map_err(|offset| {
                    OpError::parse(ParseAt::Meta, offset, "edit ranges overlap")
                })?)
            }
            _ => None,
        };
        let mut slots = Vec::new();
        let mut touched = Vec::new();
        let mut replacements = Vec::new();
        for (subject, edit) in self.edits {
            if edit.splices.is_empty() {
                continue;
            }
            let new_buf = splice(subject, &edit.buf, edit.splices)?;
            replacements.push((subject, edit.stmt, Content::from(new_buf)));
        }
        for (subject, stmt, new_buf) in replacements {
            let replaced = match self.absorbed.get(&subject) {
                Some(&inner) => absorb(&mut session.doc, inner).map(|prev| {
                    slots.push(Replaced {
                        slot: inner,
                        before: Recorded::Slot(Some(prev)),
                        after: Recorded::Slot(None),
                    });
                }),
                None => Ok(()),
            }
            .and_then(|()| session.doc.replace(stmt, new_buf.clone()));
            match replaced {
                Ok(prev) => {
                    slots.push(Replaced {
                        slot: stmt,
                        before: Recorded::Slot(prev),
                        after: Recorded::Slot(Some(new_buf)),
                    });
                    touched.push(subject);
                }
                Err(e) => {
                    rollback(session, &slots, &touched, &Beside::default());
                    return Err(e.into());
                }
            }
        }
        for (anchor, values) in self.rewrites {
            match write_values(&mut session.doc, anchor, &values) {
                Ok(before) => slots.push(Replaced {
                    slot: anchor,
                    before,
                    after: Recorded::Values(values),
                }),
                Err(e) => {
                    rollback(session, &slots, &touched, &Beside::default());
                    return Err(e.into());
                }
            }
        }
        for (what, at, bytes) in self.emits {
            let bytes = Content::from(bytes);
            match session.doc.insert(at, bytes.clone()) {
                Ok(anchor) => {
                    slots.push(Replaced {
                        slot: anchor,
                        before: Recorded::Slot(None),
                        after: Recorded::Slot(Some(bytes)),
                    });
                    touched.push(what.subject(anchor));
                }
                Err(e) => {
                    rollback(session, &slots, &touched, &Beside::default());
                    return Err(e.into());
                }
            }
        }
        touched.extend(self.stales);
        match refresh(
            &mut session.doc,
            &mut session.graph,
            &touched,
            &anchors(&slots),
        ) {
            Ok(reassigned) => {
                touched.extend(reassigned);
                touched.sort_unstable();
                touched.dedup();
            }
            Err(e) => {
                rollback(session, &slots, &touched, &Beside::default());
                return Err(e);
            }
        }
        let mut marks = None;
        if let Some(added) = session.doc.added_mut() {
            for (id, written) in self.written {
                added.keep_written(id, written);
            }
            if let Some(after) = self.marks.filter(|after| after != added.marks()) {
                let before = added.marks().clone();
                added.set_marks(after.clone());
                marks = Some(Change { before, after });
            }
        }
        let meta = meta.map(|bytes| {
            let before = session.doc.replace_meta(bytes);
            let after = session.doc.edited_meta().map(<[u8]>::to_vec);
            Change { before, after }
        });
        Ok(Applied {
            op,
            description,
            slots,
            touched,
            renumbered: self.renumbered,
            beside: Beside { meta, marks },
            created: self.created,
            parts: Vec::new(),
        })
    }
}

/// The save's `meta` as an op plans its edits in it.
struct Meta {
    buf: Vec<u8>,
    root: Node,
    splices: Vec<Splice>,
}

/// Take away the slot `inner`, returning its bytes, so the line enclosing it can have one.
fn absorb(doc: &mut Document, inner: Anchor) -> Result<Content, OverlayError> {
    let prev = doc.current(inner)?.into();
    doc.restore(inner, None);
    Ok(prev)
}

/// Where the slots an edit wrote stand.
pub(crate) fn anchors(slots: &[Replaced]) -> Vec<Anchor> {
    slots.iter().map(|replaced| replaced.slot).collect()
}

/// The statement holding the subject's bytes.
fn statement(doc: &Document, subject: Subject) -> Result<Anchor, OpError> {
    format::of(doc.kind()).statement(doc, subject)
}

/// The slot an erasure replaces: the whole line for an original statement that has it to
/// itself, so that no blank line is left behind, and the statement's own span otherwise.
/// A trailing comment belongs to the line, and so goes with it. The line is read from the
/// original bytes, so a statement an earlier op rewrote takes the same line. A line an
/// insert stands in cannot be a slot, so there the statement keeps its span.
fn erasure_slot(doc: &Document, anchor: Anchor) -> Anchor {
    let Anchor::Original(span) = anchor else {
        return anchor;
    };
    let src = doc.original();
    if !owns_line(src, span) {
        return anchor;
    }
    let line = Span::new(
        cst::line_start(src, span.start),
        cst::line_end(src, span.end),
    );
    if doc.overlay().has_insert_within(line) {
        return anchor;
    }
    Anchor::Original(line)
}
