//! `SetDate`: the save's date, with every dated value moved by the same days.
//!
//! The values are found by their shape in one pass over the document as it stands, since they
//! are in nearly every table. Each is written into the slot an op on its entity would use, so
//! that a later op finds that entity whole: the slot it is in, else its `<id>={ … }` row, else
//! the top-level statement around it.

use std::collections::BTreeSet;

use crate::Span;
use crate::cst::Node;
use crate::date::GameDate;
use crate::document::Document;
use crate::format::save::write::flags::today;
use crate::format::save::write::planet_entry::PlanetEntry;
use crate::keys;
use crate::lexer::{Token, TokenKind, tokens};
use crate::message::Message;
use crate::ops::{Op, OpError, Plan, Planned, Subject};
use crate::overlay::Anchor;
use crate::scan::unquote;
use crate::session::Session;

/// The dates the game writes for "never": `last_bombardment` on a planet never bombarded,
/// hour 0 for an astral action never used, and the `return_date` of a fleet not coming back.
const NEVER: [&str; 3] = ["0.01.01", "-5070.07.21", "9999.01.01"];

/// The keys of a text the player or the game's log gave, which may read as a date, and the
/// ends of the others'.
const TEXT_KEYS: [&[u8]; 6] = [
    b"name",
    b"key",
    b"value",
    b"effect",
    b"origin",
    b"original_owner",
];
const TEXT_KEY_ENDS: [&[u8]; 5] = [b"_name", b"_names", b"_variables", b"_text", b"_bio"];

pub(crate) fn plan_set(plan: &mut Plan, s: &Session, date: GameDate) -> Result<Planned, OpError> {
    let from = today(&s.doc)?;
    if from == date {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.date").arg("date", date.to_string()),
        ));
    }
    let shift = Shift::new(from, date);
    let pass = Pass::over(&s.doc, &shift)?;
    for (anchor, bytes) in pass.rewrites {
        plan.rewrite(anchor, bytes);
    }
    for system in pass.systems {
        plan.stale(Subject::System(system));
    }
    for id in pass.planets {
        // A planet row in no system is on no system's page.
        if let Ok(PlanetEntry { system, .. }) = PlanetEntry::open(s, id) {
            plan.stale(Subject::Planet { id, system });
        }
    }
    for country in pass.countries {
        plan.stale(Subject::Country(country));
    }
    if pass.galaxy_flags {
        plan.stale(Subject::Flags);
    }
    let (root, mut meta) = plan.edit_meta(&s.doc)?;
    if let Some(span) = root
        .find(keys::meta::DATE, meta.buf)
        .and_then(Node::scalar_span)
    {
        meta.replace_span(span, format!("\"{date}\""));
    }
    Ok(Planned {
        description: Message::new("ops.moved_date")
            .arg("from", from.to_string())
            .arg("to", date.to_string()),
        inverse: Op::SetDate { date: from },
    })
}

/// How far the save moves, and what a dated value becomes.
struct Shift {
    to: GameDate,
    days: i64,
    never: Vec<GameDate>,
}

impl Shift {
    fn new(from: GameDate, to: GameDate) -> Self {
        Self {
            to,
            days: to.days_since(from),
            never: NEVER.iter().filter_map(|date| date.parse().ok()).collect(),
        }
    }

    /// A quoted date moved, with its quotes; `None` for one that means "never" and for any
    /// other text.
    fn date(&self, token: &[u8]) -> Result<Option<Vec<u8>>, OpError> {
        let text = unquote(token);
        if !text.last().is_some_and(u8::is_ascii_digit) {
            return Ok(None);
        }
        let Some(date) = std::str::from_utf8(text)
            .ok()
            .and_then(|text| text.parse::<GameDate>().ok())
        else {
            return Ok(None);
        };
        if self.never.contains(&date) {
            return Ok(None);
        }
        let moved = date
            .add_days(self.days)
            .ok_or_else(|| self.refused(Message::new("errors.reason.date_out_of_range")))?;
        if self.never.contains(&moved) {
            return Err(self.lands_on(moved));
        }
        Ok(Some(format!("\"{moved}\"").into_bytes()))
    }

    /// A flag's hour count moved; `None` for one that means "never" and for anything but a
    /// number as the game writes one.
    fn hours(&self, token: &[u8]) -> Result<Option<Vec<u8>>, OpError> {
        let Some(hours) = std::str::from_utf8(token)
            .ok()
            .and_then(|text| Some((text, text.parse::<i64>().ok()?)))
            .filter(|(text, hours)| hours.to_string() == *text)
            .map(|(_, hours)| hours)
        else {
            return Ok(None);
        };
        let never = |hours: i64| {
            self.never
                .iter()
                .copied()
                .find(|date| date.hours() == hours)
        };
        if never(hours).is_some() {
            return Ok(None);
        }
        let moved = hours
            .checked_add(self.days * 24)
            .ok_or_else(|| self.refused(Message::new("errors.reason.date_out_of_range")))?;
        match never(moved) {
            Some(date) => Err(self.lands_on(date)),
            None => Ok(Some(moved.to_string().into_bytes())),
        }
    }

    fn lands_on(&self, never: GameDate) -> OpError {
        self.refused(Message::new("errors.reason.date_never").arg("never", never.to_string()))
    }

    fn refused(&self, reason: Message) -> OpError {
        OpError::DateRefused {
            date: self.to,
            reason,
        }
    }
}

/// A moved value: where it stands, in the piece of the document being read, and what it
/// becomes.
struct Moved {
    span: Span,
    text: Vec<u8>,
}

/// `src`, which stands at `base`, with each of `moved` written, in file order.
fn written(src: &[u8], base: usize, moved: &[Moved]) -> Vec<u8> {
    let grown: usize = moved.iter().map(|m| m.text.len()).sum();
    let mut out = Vec::with_capacity(src.len() + grown);
    let mut pos = base;
    for Moved { span, text } in moved {
        out.extend_from_slice(&src[pos - base..span.start - base]);
        out.extend_from_slice(text);
        pos = span.end;
    }
    out.extend_from_slice(&src[pos - base..]);
    out
}

/// Where the bytes being read stand: in the file as loaded between two slots, counted in
/// order, or in a slot.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece {
    Gap(usize),
    Slot,
}

/// A statement's key, and the place it starts at.
#[derive(Clone, Copy)]
struct Key<'d> {
    text: &'d [u8],
    piece: Piece,
    at: usize,
}

impl Key<'_> {
    /// The id of a table's row.
    fn id(&self) -> Option<u32> {
        let digits = !self.text.is_empty() && self.text.iter().all(u8::is_ascii_digit);
        digits
            .then(|| std::str::from_utf8(self.text).ok()?.parse().ok())
            .flatten()
    }

    fn names_text(&self) -> bool {
        TEXT_KEYS.contains(&self.text) || TEXT_KEY_ENDS.iter().any(|end| self.text.ends_with(end))
    }
}

/// A block the pass is inside, under the key it or the nearest keyed block round it has.
#[derive(Clone, Copy)]
struct Block<'d> {
    key: Option<Key<'d>>,
    in_flags: bool,
}

/// A statement whose values may share a slot, with those found in it outside any slot.
struct Open<'d> {
    key: Key<'d>,
    moved: Vec<Moved>,
}

/// One pass over the document, and what it found.
struct Pass<'d> {
    doc: &'d Document,
    shift: &'d Shift,
    piece: Piece,
    src: &'d [u8],
    base: usize,
    blocks: Vec<Block<'d>>,
    /// The key whose value comes next.
    key: Option<Key<'d>>,
    /// The top-level statement, with the values in none of its rows.
    section: Option<Open<'d>>,
    /// Whether the section holds rows, which ops address one by one.
    has_rows: bool,
    /// The outermost `<id>={ … }` row, and how many blocks it stands in.
    row: Option<(Open<'d>, usize)>,
    in_slot: Vec<Moved>,
    rewrites: Vec<(Anchor, Vec<u8>)>,
    systems: BTreeSet<u32>,
    planets: BTreeSet<u32>,
    countries: BTreeSet<u32>,
    galaxy_flags: bool,
}

impl<'d> Pass<'d> {
    fn over(doc: &'d Document, shift: &'d Shift) -> Result<Self, OpError> {
        let mut pass = Self {
            doc,
            shift,
            piece: Piece::Gap(0),
            src: &[],
            base: 0,
            blocks: Vec::new(),
            key: None,
            section: None,
            has_rows: false,
            row: None,
            in_slot: Vec::new(),
            rewrites: Vec::new(),
            systems: BTreeSet::new(),
            planets: BTreeSet::new(),
            countries: BTreeSet::new(),
            galaxy_flags: false,
        };
        let original = doc.original();
        let mut pos = 0;
        let mut gap = 0;
        for (anchor, bytes) in doc.overlay().slots() {
            pass.read(Piece::Gap(gap), &original[pos..anchor.start()], pos)?;
            pass.read(Piece::Slot, bytes, 0)?;
            let moved = std::mem::take(&mut pass.in_slot);
            if !moved.is_empty() {
                pass.rewrites.push((anchor, written(bytes, 0, &moved)));
            }
            pos = anchor.end();
            gap += 1;
        }
        pass.read(Piece::Gap(gap), &original[pos..], pos)?;
        Ok(pass)
    }

    /// Read one piece of the document, whose first byte stands at `base`. No slot parts a key
    /// from its `=`, so a scalar left over at the end is an item of a list.
    fn read(&mut self, piece: Piece, src: &'d [u8], base: usize) -> Result<(), OpError> {
        (self.piece, self.src, self.base) = (piece, src, base);
        let mut scalar: Option<Token> = None;
        for token in tokens(src, base) {
            match token.kind {
                TokenKind::Scalar { .. } => match self.key.take() {
                    Some(key) => {
                        self.value(key, token)?;
                        if self.blocks.is_empty() {
                            self.end_section(token.span.end);
                        }
                    }
                    None => {
                        self.item(scalar.replace(token))?;
                    }
                },
                TokenKind::Eq | TokenKind::Cmp(_) => {
                    let Some(token) = scalar.take() else {
                        continue;
                    };
                    let key = Key {
                        text: unquote(self.bytes(token)),
                        piece,
                        at: token.span.start,
                    };
                    if self.blocks.is_empty() {
                        self.has_rows = false;
                        self.section = Some(Open {
                            key,
                            moved: Vec::new(),
                        });
                    }
                    self.key = Some(key);
                }
                TokenKind::LBrace => {
                    self.item(scalar.take())?;
                    self.open();
                }
                TokenKind::RBrace => {
                    self.item(scalar.take())?;
                    self.close(token.span.end);
                }
            }
        }
        self.item(scalar)
    }

    fn bytes(&self, token: Token) -> &'d [u8] {
        &self.src[token.span.start - self.base..token.span.end - self.base]
    }

    fn open(&mut self) {
        let around = self.blocks.last().copied();
        let key = self.key.take();
        if let Some(key) = key
            && !self.blocks.is_empty()
            && self.row.is_none()
            && key.id().is_some()
        {
            let moved = Vec::new();
            self.has_rows = true;
            self.row = Some((Open { key, moved }, self.blocks.len()));
        }
        self.blocks.push(Block {
            key: key.or(around.and_then(|block| block.key)),
            in_flags: around.is_some_and(|block| block.in_flags)
                || key.is_some_and(|key| key.text == keys::FLAGS.as_bytes()),
        });
    }

    /// Leave the block whose closing brace ends at `end`.
    fn close(&mut self, end: usize) {
        self.key = None;
        self.blocks.pop();
        if let Some((row, _)) = self.row.take_if(|(_, depth)| *depth == self.blocks.len()) {
            self.settle(row, end, true);
        }
        if self.blocks.is_empty() {
            self.end_section(end);
        }
    }

    fn end_section(&mut self, end: usize) {
        if let Some(section) = self.section.take() {
            self.settle(section, end, !self.has_rows);
        }
    }

    /// Write what was found in a statement that ends at `end`: into one slot for the statement
    /// when it may have one and no slot stands in it, else into one for each value.
    fn settle(&mut self, statement: Open<'d>, end: usize, whole: bool) {
        let Open { key, moved } = statement;
        if moved.is_empty() {
            return;
        }
        let src = self.doc.original();
        let span = Span::new(key.at, end);
        let clear = matches!(key.piece, Piece::Gap(_))
            && key.piece == self.piece
            && !self.doc.overlay().has_insert_within(span);
        if whole && clear {
            let bytes = written(span.slice(src), span.start, &moved);
            self.rewrites.push((Anchor::Original(span), bytes));
        } else {
            let values = moved.into_iter();
            self.rewrites
                .extend(values.map(|m| (Anchor::Original(m.span), m.text)));
        }
    }

    /// The value of `key`: a date in quotes, or an hour count in a `flags` block.
    fn value(&mut self, key: Key<'d>, token: Token) -> Result<(), OpError> {
        let bytes = self.bytes(token);
        let text = match token.kind {
            TokenKind::Scalar { quoted: true } if !key.names_text() => self.shift.date(bytes)?,
            TokenKind::Scalar { quoted: false }
                if key.text != keys::FLAG_DAYS.as_bytes()
                    && self.blocks.last().is_some_and(|block| block.in_flags) =>
            {
                self.shift.hours(bytes)?
            }
            _ => None,
        };
        self.found(token, text);
        Ok(())
    }

    /// An item of a list, which its block's key names.
    fn item(&mut self, token: Option<Token>) -> Result<(), OpError> {
        let Some(token) = token.filter(|t| t.kind == TokenKind::Scalar { quoted: true }) else {
            return Ok(());
        };
        let key = self.blocks.last().and_then(|block| block.key);
        if key.is_none_or(|key| !key.names_text()) {
            let text = self.shift.date(self.bytes(token))?;
            self.found(token, text);
        }
        Ok(())
    }

    fn found(&mut self, token: Token, text: Option<Vec<u8>>) {
        let Some(text) = text else {
            return;
        };
        self.touch();
        let moved = Moved {
            span: token.span,
            text,
        };
        match (self.piece, &mut self.row, &mut self.section) {
            (Piece::Slot, ..) => self.in_slot.push(moved),
            (Piece::Gap(_), Some((open, _)), _) | (Piece::Gap(_), None, Some(open)) => {
                open.moved.push(moved);
            }
            (Piece::Gap(_), None, None) => {
                let value = (Anchor::Original(moved.span), moved.text);
                self.rewrites.push(value);
            }
        }
    }

    /// Note the entity the pass is in, when a projection reads its dates.
    fn touch(&mut self) {
        let Some(section) = &self.section else {
            return;
        };
        let section = std::str::from_utf8(section.key.text).unwrap_or_default();
        let row = self.row.as_ref().and_then(|(row, _)| row.key.id());
        match (section, row) {
            (keys::GALACTIC_OBJECT, Some(id)) => {
                self.systems.insert(id);
            }
            (keys::PLANETS, Some(id)) => {
                self.planets.insert(id);
            }
            (keys::COUNTRY, Some(id)) => {
                self.countries.insert(id);
            }
            (keys::FLAGS, None) => self.galaxy_flags = true,
            _ => {}
        }
    }
}
