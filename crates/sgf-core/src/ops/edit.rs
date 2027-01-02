//! The edit primitive every op is planned in terms of: one statement's current bytes,
//! their CST, and the splices to make in them.
//!
//! A [`Subject`] names what the statement stands for so that an error reads as the op's
//! caller expects; [`splice`] applies the planned ranges to a copy of the bytes.
//!
//! Ops reach the bytes through the methods of [`Edit`] and [`BufEdit`]: a value is
//! rewritten ([`Edit::set_scalar`], [`Edit::set_value`], `replace_span`), and a statement or
//! line is inserted, removed or replaced (`insert`, `insert_after`, `insert_before`,
//! `remove_statement`, `remove_lines`, `replace_statement`). Structure comes from the CST and
//! indentation is copied from the line the text lands beside; only a line written last in a
//! block adds a tab to its closing brace's ([`Edit::before_close`]).

use std::ops::Range;

use crate::Span;
use crate::cst::{self, Node};
use crate::document::Document;
use crate::format;
use crate::keys;
use crate::ops::{OpError, ParseAt};
pub(crate) use crate::overlay::blank_slot;
use crate::overlay::{Anchor, is_blank};

/// One local splice: replace `range` of the statement's current bytes with the text.
pub(crate) type Splice = (Range<usize>, Vec<u8>);

/// What an [`Edit`] stands for: a `galactic_object` entity, a save's `planets.planet`
/// entity with the system it is a body of, the `index`th `nebula` section, one statement
/// that is nobody's entity (a scenario's standalone `add_hyperlane`, which belongs to the
/// two systems it names rather than to either), one of a scenario header's statements,
/// which belongs to no system at all, a save's top-level `flags` section, its top-level
/// `galaxy` section, a save's `country` entity, or a save statement no projection reads (a
/// counter, a deposit, an entry of a name pool).
///
/// The order is the order edits are committed in: every system, then every planet, then
/// every nebula, then every standalone statement, then the header, then the flags, then
/// the settings, then every country, then every such save statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    System(u32),
    Planet { id: u32, system: u32 },
    Nebula(usize),
    Statement { anchor: Anchor, ends: (u32, u32) },
    Header(Anchor),
    Flags,
    Settings,
    Country(u32),
    Record(Anchor),
}

impl Subject {
    /// The system id, when this subject names a system.
    pub const fn system(self) -> Option<u32> {
        match self {
            Self::System(id) => Some(id),
            Self::Planet { .. }
            | Self::Nebula(_)
            | Self::Statement { .. }
            | Self::Header(_)
            | Self::Flags
            | Self::Settings
            | Self::Country(_)
            | Self::Record(_) => None,
        }
    }

    /// Every system this subject re-projects: itself, the system a planet is a body of, or
    /// both ends of a lane statement.
    pub fn systems(self) -> impl Iterator<Item = u32> {
        let ids = match self {
            Self::System(id) | Self::Planet { system: id, .. } => vec![id],
            Self::Nebula(_)
            | Self::Header(_)
            | Self::Flags
            | Self::Settings
            | Self::Country(_)
            | Self::Record(_) => Vec::new(),
            Self::Statement { ends, .. } => vec![ends.0, ends.1],
        };
        ids.into_iter()
    }

    pub fn parse_error(self, offset: usize, reason: impl Into<String>) -> OpError {
        let at = match self {
            Self::System(system)
            | Self::Statement {
                ends: (system, _), ..
            } => ParseAt::System(system),
            Self::Planet { id, .. } => ParseAt::Body(id),
            Self::Nebula(nebula) => ParseAt::Nebula(nebula),
            Self::Header(_) => ParseAt::Header,
            Self::Flags => ParseAt::Flags,
            Self::Settings => ParseAt::Settings,
            Self::Country(country) => ParseAt::Country(country),
            Self::Record(_) => ParseAt::Record,
        };
        OpError::parse(at, offset, reason)
    }
}

/// One statement loaded for editing: its current bytes, their CST (spans relative to
/// `buf`) and the splices planned so far.
pub(crate) struct Edit {
    pub subject: Subject,
    pub stmt: Anchor,
    pub buf: Vec<u8>,
    pub root: Node,
    pub splices: Vec<Splice>,
    /// The lists written whole among those splices.
    pub begun: Vec<ListBegun>,
    /// The document's line ending at the statement, for when `buf` holds no line end.
    pub document_eol: &'static [u8],
}

/// A list of ids or texts an [`Edit`] writes whole.
pub(crate) struct ListBegun {
    /// The blocks below the entity that the list stands inside.
    pub within: &'static [&'static str],
    pub key: &'static str,
    /// Which of the edit's splices holds it.
    pub splice: usize,
    pub items: Vec<String>,
}

impl Edit {
    /// The `<id>=` node of the entity, or the `nebula=` node of the section.
    pub fn entity(&self) -> Result<&Node, OpError> {
        self.root
            .children()
            .first()
            .ok_or_else(|| self.parse_error(0, "empty statement"))
    }

    /// The `hyperlane` node when present; an error if it is not a block.
    pub fn hyperlane(&self) -> Result<Option<&Node>, OpError> {
        let Some(node) = self.entity()?.find(keys::HYPERLANE, &self.buf) else {
            return Ok(None);
        };
        if node.scalar_span().is_some() {
            return Err(self.parse_error(node.span().start, "hyperlane is not a block"));
        }
        Ok(Some(node))
    }

    /// The `to` id of one lane entry, `None` when it is missing or not a number.
    pub fn lane_to(&self, entry: &Node) -> Option<u32> {
        entry
            .find(keys::TO, &self.buf)
            .and_then(|n| n.scalar_str(&self.buf))
            .and_then(|s| s.parse().ok())
    }

    /// The `length` scalar of one lane entry.
    pub fn lane_length(&self, entry: &Node) -> Result<Span, OpError> {
        entry
            .find(keys::LENGTH, &self.buf)
            .and_then(Node::scalar_span)
            .ok_or_else(|| self.parse_error(entry.span().start, "lane entry has no length"))
    }

    pub fn parse_error(&self, offset: usize, reason: impl Into<String>) -> OpError {
        self.subject.parse_error(offset, reason)
    }

    pub fn text(&self, span: Span) -> &str {
        std::str::from_utf8(span.slice(&self.buf)).unwrap_or("")
    }

    /// The node at `path` below the entity, `path` being keys from the entity down
    /// (`["coordinate", "x"]`).
    fn node_at(&self, path: &[&str]) -> Result<&Node, OpError> {
        if path.is_empty() {
            return Err(self.parse_error(0, "empty path"));
        }
        let mut node = self.entity()?;
        for (i, key) in path.iter().enumerate() {
            node = node
                .find(key, &self.buf)
                .ok_or_else(|| self.missing(node, &path[..=i]))?;
        }
        Ok(node)
    }

    fn missing(&self, near: &Node, path: &[&str]) -> OpError {
        self.parse_error(near.span().start, format!("missing {}", path.join(".")))
    }

    /// The span of the scalar at `path` below the entity (see [`Self::node_at`]).
    pub fn scalar(&self, path: &[&str]) -> Result<Span, OpError> {
        let node = self.node_at(path)?;
        node.scalar_span().ok_or_else(|| self.missing(node, path))
    }

    /// Rewrite the scalar at `path` (see [`Self::scalar`]).
    pub fn set_scalar(&mut self, path: &[&str], text: impl Into<Vec<u8>>) -> Result<(), OpError> {
        let span = self.scalar(path)?;
        self.replace_span(span, text);
        Ok(())
    }

    /// The span of the whole value at `path`, scalar or block, below the entity. A
    /// scenario axis is one or the other (`x = 12`, `x = { min = 20 max = 30 }`), so a
    /// writer that fixes it to a point replaces the value rather than its text. Inline maths
    /// written with spaces, `@[ 4 * x ]`, is one value.
    pub fn value(&self, path: &[&str]) -> Result<Span, OpError> {
        let start = self.node_at(path)?.value_span().start;
        let parent = match &path[..path.len() - 1] {
            [] => self.entity()?,
            above => self.node_at(above)?,
        };
        let children = parent.children();
        let at = children
            .iter()
            .position(|child| child.value_span().start == start)
            .ok_or_else(|| self.missing(parent, path))?;
        let end = cst::statement_span(children, at, &self.buf).end;
        Ok(Span::new(start, end))
    }

    /// Rewrite the whole value at `path`, scalar or block (see [`Self::value`]).
    pub fn set_value(&mut self, path: &[&str], text: impl Into<Vec<u8>>) -> Result<(), OpError> {
        let span = self.value(path)?;
        self.splices.push((span.range(), text.into()));
        Ok(())
    }

    /// Write `text` in place of `span` of the statement's bytes.
    pub fn replace_span(&mut self, span: Span, text: impl Into<Vec<u8>>) {
        self.splices.push((span.range(), text.into()));
    }

    /// Whether an earlier writer of the plan takes out the statement at `span`.
    pub fn taken(&self, span: Span) -> bool {
        self.splices.iter().any(|(range, text)| {
            text.is_empty() && range.start <= span.start && span.end <= range.end
        })
    }

    /// Whether `block` is left with nothing once the statements at `spans` go with what earlier
    /// writers of the plan took out of it.
    pub fn empties(&self, block: &Node, spans: &[Span]) -> bool {
        let block_range = block.value_span().range();
        let mut children = block.children().iter().map(Node::span);
        children.all(|child| spans.contains(&child) || self.taken(child))
            && !self.splices.iter().any(|(range, text)| {
                let inside = block_range.start <= range.start && range.end <= block_range.end;
                inside && !text.is_empty()
            })
    }

    /// Insert `text` at offset `at` in the statement's bytes: whole lines at a line
    /// boundary, which [`Self::line_start`] and [`Self::line_end`] produce.
    pub fn insert(&mut self, at: usize, text: Vec<u8>) {
        self.splices.push((at..at, text));
    }

    /// The start of the line holding `at`.
    pub fn line_start(&self, at: usize) -> usize {
        cst::line_start(&self.buf, at)
    }

    /// Just past the line holding `at`.
    pub fn line_end(&self, at: usize) -> usize {
        cst::line_end(&self.buf, at)
    }

    /// The indentation of the line holding `at`, to copy onto text inserted beside it.
    pub fn indent(&self, at: usize) -> Vec<u8> {
        cst::indent_of(&self.buf, at).to_vec()
    }

    /// The line ending of the line holding `at`, to end text inserted beside it with.
    pub fn eol(&self, at: usize) -> &'static [u8] {
        eol(&self.buf, at, self.document_eol)
    }

    /// Refuse a block that is not in the game's multi-line shape: the open brace either
    /// alone on its own line, or the last non-blank thing on the key's line (as 3.4 to 3.9
    /// write it), and the close brace and every child's braces alone on theirs. Line
    /// insertion and removal assume that shape.
    pub fn require_block_shape(&self, block: &Node) -> Result<(), OpError> {
        let key = block
            .key
            .ok_or_else(|| self.parse_error(block.span().start, "block has no key"))?;
        let value = block.value_span();
        let open = Span::new(value.start, value.start + 1);
        let open_well_formed = alone_on_line(&self.buf, open)
            || (self.line_start(value.start) == self.line_start(key.start)
                && ends_line(&self.buf, open.end));
        let mut braces = vec![value.end - 1];
        for child in block.children() {
            let span = child.value_span();
            braces.push(span.start);
            braces.push(span.end - 1);
        }
        let well_formed = open_well_formed
            && braces
                .iter()
                .all(|&at| alone_on_line(&self.buf, Span::new(at, at + 1)));
        if !well_formed {
            return Err(self.parse_error(
                key.start,
                format!(
                    "{} block is not in the game's multi-line shape",
                    self.text(key)
                ),
            ));
        }
        Ok(())
    }

    /// Refuse a statement sharing its line with anything but whitespace, `what` naming it.
    pub fn require_alone_on_line(&self, span: Span, what: &str) -> Result<(), OpError> {
        if alone_on_line(&self.buf, span) {
            return Ok(());
        }
        Err(self.parse_error(span.start, format!("{what} holds other text")))
    }

    /// Whether only blanks stand between the start of `at`'s line and `at`.
    pub fn starts_line(&self, at: usize) -> bool {
        starts_line(&self.buf, at)
    }

    /// Where a line goes last in `node`'s block, and the indentation it takes: the start of
    /// the closing brace's line, one tab deeper than the brace.
    pub fn before_close(&self, node: &Node) -> (usize, Vec<u8>) {
        let close = node.value_span().end - 1;
        let mut indent = self.indent(close);
        indent.push(b'\t');
        (self.line_start(close), indent)
    }

    /// Write `text` as the first statement of the block whose braces `value` spans, in the
    /// shape `first_child`, the statement standing first, is written in.
    pub fn insert_first(&mut self, value: Span, first_child: Option<Span>, text: &str) {
        match first_child {
            Some(child) if self.starts_line(child.start) => {
                let eol = self.eol(child.start);
                let line = [&self.indent(child.start)[..], text.as_bytes(), eol].concat();
                self.insert(self.line_start(child.start), line);
            }
            _ => self.insert(value.start + 1, format!(" {text}").into_bytes()),
        }
    }

    /// The statement's bytes and the splices planned in them, to plan more through.
    pub fn bytes(&mut self) -> BufEdit<'_> {
        BufEdit {
            buf: &self.buf,
            splices: &mut self.splices,
            document_eol: self.document_eol,
        }
    }
}

/// Splices planned in `buf`, laid out as an [`Edit`] lays out its own: for bytes that are
/// no statement of the document, such as `meta`, or for edits an op plans alike there and
/// in a statement.
pub(crate) struct BufEdit<'b> {
    pub buf: &'b [u8],
    pub splices: &'b mut Vec<Splice>,
    /// The line ending to use when `buf` holds no line end to copy.
    pub document_eol: &'static [u8],
}

impl BufEdit<'_> {
    fn eol(&self, at: usize) -> &'static [u8] {
        eol(self.buf, at, self.document_eol)
    }

    /// Write `text` in place of `span` of the bytes.
    pub fn replace_span(&mut self, span: Span, text: impl Into<Vec<u8>>) {
        self.splices.push((span.range(), text.into()));
    }

    fn insert(&mut self, at: usize, text: Vec<u8>) {
        self.splices.push((at..at, text));
    }

    /// Delete one statement: the whole line when it is alone on one, else the statement
    /// and the whitespace that separated it from its neighbour.
    pub fn remove_statement(&mut self, span: Span) {
        if alone_on_line(self.buf, span) {
            return self.remove_lines(span);
        }
        let mut start = span.start;
        while start > 0 && is_blank(self.buf[start - 1]) {
            start -= 1;
        }
        self.splices.push((start..span.end, Vec::new()));
    }

    /// Delete every line `span` touches, taking the single-space line the game writes
    /// between list entries with it.
    pub fn remove_lines(&mut self, span: Span) {
        let start = cst::line_start(self.buf, span.start);
        let mut end = cst::line_end(self.buf, span.end);
        if self.buf[end..].starts_with(b" \n") {
            end += 2;
        } else if self.buf[end..].starts_with(b" \r\n") {
            end += 3;
        }
        self.splices.push((start..end, Vec::new()));
    }

    /// Write `text` as the statement following the one ending at `after`, in the shape that
    /// statement is written in: on a line of its own when that one ends its line, else
    /// beside it. Two statements written after the same one land in the order written.
    pub fn insert_after(&mut self, after: usize, text: &str) {
        let end = cst::line_end(self.buf, after);
        if ends_line(self.buf, after) && self.buf[..end].ends_with(b"\n") {
            let eol = self.eol(after);
            let line = [cst::indent_of(self.buf, after), text.as_bytes(), eol].concat();
            self.insert(end, line);
        } else {
            self.insert(after, format!(" {text}").into_bytes());
        }
    }

    /// Write `text` in place of the statement at `span`, which the caller then removes: on
    /// a line of its own ahead of it when it starts its line, else beside it, where its
    /// removal leaves off. Without that removal, text beside a statement lands after it.
    pub fn insert_before(&mut self, span: Span, text: &str) {
        if starts_line(self.buf, span.start) {
            let eol = self.eol(span.start);
            let line = [cst::indent_of(self.buf, span.start), text.as_bytes(), eol].concat();
            self.insert(cst::line_start(self.buf, span.start), line);
        } else {
            self.insert(span.end, format!(" {text}").into_bytes());
        }
    }

    /// Write `text` where the statement at `span` stands, taking that statement back. The
    /// two splices meet at a boundary rather than overlapping: the replacement lands at the
    /// start of the line the removal takes, or right where a statement removed in place
    /// ended.
    pub fn replace_statement(&mut self, span: Span, text: &str) {
        self.insert_before(span, text);
        self.remove_statement(span);
    }
}

/// Whether the statement at `span` of `src` has its line to itself: only blanks before
/// it and after it. A comment after it is text of its own, which removing the line would
/// take.
pub(crate) fn alone_on_line(src: &[u8], span: Span) -> bool {
    starts_line(src, span.start) && ends_line(src, span.end)
}

/// Whether the statement at `span` of `src` has its line to itself but for a trailing
/// comment, which belongs to the line and goes with it.
pub(crate) fn owns_line(src: &[u8], span: Span) -> bool {
    starts_line(src, span.start)
        && src[span.end..cst::line_end(src, span.end)]
            .iter()
            .take_while(|&&b| b != b'#')
            .all(|&b| is_blank(b) || b == b'\n')
}

/// The line ending of the line holding `at` in `src`, or `document_eol` when it has none.
fn eol(src: &[u8], at: usize, document_eol: &'static [u8]) -> &'static [u8] {
    cst::eol_in(src, at).unwrap_or(document_eol)
}

fn starts_line(src: &[u8], at: usize) -> bool {
    src[cst::line_start(src, at)..at]
        .iter()
        .all(|&b| is_blank(b))
}

fn ends_line(src: &[u8], at: usize) -> bool {
    blank_slot(&src[at..cst::line_end(src, at)])
}

pub(super) fn load(doc: &Document, subject: Subject, stmt: Anchor) -> Result<Edit, OpError> {
    let buf = doc.current(stmt)?.to_vec();
    parsed(doc, subject, stmt, buf)
}

/// An edit of `stmt`, whose current bytes are `buf`.
pub(super) fn parsed(
    doc: &Document,
    subject: Subject,
    stmt: Anchor,
    buf: Vec<u8>,
) -> Result<Edit, OpError> {
    let root = format::of(doc.kind())
        .parse(&buf, 0)
        .map_err(|e| subject.parse_error(e.offset, e.reason))?;
    Ok(Edit {
        subject,
        stmt,
        buf,
        root,
        splices: Vec::new(),
        begun: Vec::new(),
        document_eol: cst::eol_at(doc.original(), stmt.start()),
    })
}

/// Replace the `length` scalar of every lane entry to `to` with `text(existing)`; returns
/// how many entries were rewritten.
pub(crate) fn replace_lengths(
    edit: &mut Edit,
    to: u32,
    text: impl Fn(&str) -> String,
) -> Result<usize, OpError> {
    let mut splices = Vec::new();
    if let Some(block) = edit.hyperlane()? {
        for entry in block.children() {
            if edit.lane_to(entry) != Some(to) {
                continue;
            }
            let span = edit.lane_length(entry)?;
            splices.push((span.range(), text(edit.text(span)).into_bytes()));
        }
    }
    let n = splices.len();
    edit.splices.extend(splices);
    Ok(n)
}

/// Apply `splices` to a copy of `buf` (see [`spliced`]), naming `subject` when two ranges
/// overlap.
pub(super) fn splice(
    subject: Subject,
    buf: &[u8],
    splices: Vec<Splice>,
) -> Result<Vec<u8>, OpError> {
    spliced(buf, splices).map_err(|at| subject.parse_error(at, "edit ranges overlap"))
}

/// Apply `splices` to a copy of `buf`, in one pass. A deletion inside another goes with it,
/// since two writers of a plan may each take out what is going. No other ranges may overlap,
/// and the error is the offset where two do; insertions sharing an offset land in planning order.
pub(crate) fn spliced(buf: &[u8], mut splices: Vec<Splice>) -> Result<Vec<u8>, usize> {
    splices.sort_by_key(|(r, _)| (r.start, r.end));
    splices.dedup_by(|(next, text), (kept, kept_text)| {
        let inside = next.end <= kept.end || next.start == kept.start;
        let dropped = inside && text.is_empty() && kept_text.is_empty();
        if dropped {
            kept.end = kept.end.max(next.end);
        }
        dropped
    });
    for pair in splices.windows(2) {
        if pair[0].0.end > pair[1].0.start {
            return Err(pair[1].0.start);
        }
    }
    let added: usize = splices.iter().map(|(_, text)| text.len()).sum();
    let mut out = Vec::with_capacity(buf.len() + added);
    let mut at = 0;
    for (range, text) in splices {
        out.extend_from_slice(&buf[at..range.start]);
        out.extend_from_slice(&text);
        at = range.end;
    }
    out.extend_from_slice(&buf[at..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{Subject, load, splice};
    use crate::Span;
    use crate::document::Document;
    use crate::format;

    #[test]
    fn a_line_beside_a_one_line_statement_takes_the_ending_of_the_file() {
        let text = "static_galaxy_scenario = {\r\n\tsystem = { id = \"0\" position = { x = 0 y = 0 } }\r\n\tsystem = { id = \"1\" position = { x = 5 y = 0 } }\r\n}";
        let doc = Document::from_scenario_bytes(text.as_bytes().to_vec()).unwrap();
        for system in [0, 1] {
            let subject = Subject::System(system);
            let anchor = format::of(doc.kind()).statement(&doc, subject).unwrap();
            let mut edit = load(&doc, subject, anchor).unwrap();
            assert!(!edit.buf.contains(&b'\n'));
            let whole = Span::new(0, edit.buf.len());
            edit.bytes().replace_statement(whole, "note = 1");
            let written: Vec<u8> = edit
                .splices
                .iter()
                .flat_map(|(_, text)| text.clone())
                .collect();
            assert_eq!(written, b"note = 1\r\n".to_vec(), "system {system}");
        }
    }

    #[test]
    fn splices_apply_in_offset_order_and_reject_overlap() {
        let buf = b"abcdef";
        let out = splice(
            Subject::System(0),
            buf,
            vec![
                (4..5, b"E".to_vec()),
                (1..3, b"BC".to_vec()),
                (6..6, b"!".to_vec()),
                (6..6, b"?".to_vec()),
            ],
        )
        .unwrap();
        assert_eq!(out, b"aBCdEf!?");
        assert!(
            splice(
                Subject::System(0),
                buf,
                vec![(1..3, vec![]), (2..4, vec![])]
            )
            .is_err()
        );
    }

    /// `cde` goes with `bcdef` round it, whichever was planned first and however often. Text
    /// written into what goes is still a mistake of the writer's.
    #[test]
    fn a_deletion_inside_another_is_dropped() {
        let buf = b"abcdefgh";
        let gone = |range: std::ops::Range<usize>| (range, Vec::new());
        for splices in [
            vec![gone(1..6), gone(2..5)],
            vec![gone(2..5), gone(1..6)],
            vec![gone(1..3), gone(1..6), gone(4..6)],
            vec![gone(1..6), gone(1..6), gone(2..3), gone(4..5)],
        ] {
            let shown = format!("{splices:?}");
            let out = splice(Subject::System(0), buf, splices).expect(&shown);
            assert_eq!(out, b"agh", "{shown}");
        }
        for text in [(2..5, b"x".to_vec()), (3..3, b"x".to_vec())] {
            let splices = vec![gone(1..6), text];
            assert!(splice(Subject::System(0), buf, splices).is_err());
        }
    }
}
