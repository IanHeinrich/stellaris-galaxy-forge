//! The byte-span index: one linear pass over `gamestate` recording every top-level statement
//! and every id-keyed block one level down. Structure comes from brace counting only; the
//! scan never looks at indentation or line boundaries.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;

use memchr::{memchr, memchr3};

use crate::Span;
use crate::lexer::{Mode, closing_quote};

mod error;

pub use error::ScanError;
use error::TOO_MANY;

/// The most statements one [`Index`] records, at 130 to 300 bytes each. A list of the shortest
/// statements would otherwise index to forty times its size. The most seen in a save is
/// 290,000, and a `gamestate` of 2 GB as dense as that one would hold under 3 million.
const MOST_STATEMENTS: usize = 4_000_000;

const NO_TOKEN: &str = "expected a token";

/// The value side of a `key=value` statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    /// `{ ... }`: offsets of the opening and closing brace.
    Block { open: usize, close: usize },
    /// A quoted or bare scalar (empty when `key=` is followed by `}`).
    Scalar(Span),
}

/// A depth-0 statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section {
    /// The key token as written (quotes included when quoted).
    pub key: Span,
    /// Key start through the end of the value.
    pub stmt: Span,
    pub value: Value,
}

/// A depth-1 statement with a numeric key inside a depth-0 block: `<id>={ ... }`, or a
/// tombstone such as `<id>=none`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub id: u64,
    /// Key start through the end of the value.
    pub stmt: Span,
    pub value: Value,
}

/// Every top-level statement in file order, with id-keyed entities per block section.
#[derive(Clone, Debug, Default)]
pub struct Index {
    sections: Vec<Section>,
    by_key: HashMap<String, Vec<usize>>,
    /// Parallel to `sections`.
    entities: Vec<Vec<Entity>>,
    /// Parallel to `sections`: entity id → index into `entities[i]`.
    by_id: Vec<HashMap<u64, usize>>,
    /// The first `=` without a key in each section it stands in, by the section's place in
    /// `sections`.
    strays: Vec<(usize, ScanError)>,
}

impl Index {
    /// All top-level statements in file order, duplicates included.
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// The first top-level statement with this key.
    pub fn section(&self, key: &str) -> Option<&Section> {
        self.by_key.get(key).map(|ix| &self.sections[ix[0]])
    }

    /// Every top-level statement with this key, in file order.
    pub fn sections_named<'a>(&'a self, key: &str) -> impl Iterator<Item = &'a Section> {
        self.by_key
            .get(key)
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .map(|&i| &self.sections[i])
    }

    /// The id-keyed statements of the first section with this key, in file order.
    pub fn entities(&self, section_key: &str) -> &[Entity] {
        self.by_key
            .get(section_key)
            .map(|ix| self.entities[ix[0]].as_slice())
            .unwrap_or(&[])
    }

    /// The entity `id` in the first section with this key that has it.
    pub fn entity(&self, section_key: &str, id: u64) -> Option<&Entity> {
        self.by_key
            .get(section_key)?
            .iter()
            .find_map(|&i| self.by_id[i].get(&id).map(|&e| &self.entities[i][e]))
    }

    /// Each section with an `=` that stands where a key or an id should, and where that is.
    pub fn strays(&self) -> impl Iterator<Item = (&Section, &ScanError)> {
        (self.strays.iter()).map(|(i, stray)| (&self.sections[*i], stray))
    }

    /// [`Self::strays`] of the first section with this key.
    pub fn stray(&self, section_key: &str) -> Option<&ScanError> {
        let first = self.by_key.get(section_key)?[0];
        let stray = self.strays.iter().find(|(i, _)| *i == first)?;
        Some(&stray.1)
    }

    /// Gaps between consecutive statements that are not pure whitespace: between top-level
    /// statements (including before the first and after the last) and, in each section that has
    /// entities, between the braces and consecutive entities. Empty on a well-understood file.
    pub fn coverage_gaps(&self, bytes: &[u8]) -> Vec<Span> {
        let mut gaps = Vec::new();
        let mut push = |start: usize, end: usize| {
            if !bytes[start..end].iter().all(|b| is_ws(*b)) {
                gaps.push(Span::new(start, end));
            }
        };
        let mut pos = 0;
        for s in &self.sections {
            push(pos, s.stmt.start);
            pos = s.stmt.end;
        }
        push(pos, bytes.len());
        for (s, ents) in self.sections.iter().zip(&self.entities) {
            let (Value::Block { open, close }, false) = (s.value, ents.is_empty()) else {
                continue;
            };
            let mut pos = open + 1;
            for e in ents {
                push(pos, e.stmt.start);
                pos = e.stmt.end;
            }
            push(pos, close);
        }
        gaps
    }
}

/// Build the index for a `gamestate` (or `meta`) buffer.
pub fn scan(bytes: &[u8]) -> Result<Index, ScanError> {
    scan_range(bytes, 0..bytes.len())
}

/// [`scan`], refusing `bytes` once the index would record more than `most` statements.
pub fn scan_within(bytes: &[u8], most: usize) -> Result<Index, ScanError> {
    let mut scanner = Scanner {
        most,
        ..Scanner::new(bytes, 0, Mode::Save)
    };
    scanner.run()?;
    Ok(scanner.index)
}

/// Index `bytes[range]` as if it were a whole file, so a block body such as the inside of
/// `planets={ ... }` yields its own statements as sections with their id-keyed entities.
/// Every span and error offset is absolute into `bytes`; `coverage_gaps` assumes a
/// whole-file index and is not meaningful on the result.
pub fn scan_range(bytes: &[u8], range: Range<usize>) -> Result<Index, ScanError> {
    scan_range_with(bytes, range, Mode::Save)
}

/// Like [`scan_range`], but in [`Mode::Script`] a `#` outside a quoted string starts a
/// comment that runs to the next `\n` (or end of input); comment bytes are skipped and never
/// become part of a key, value or statement span.
pub fn scan_range_with(bytes: &[u8], range: Range<usize>, mode: Mode) -> Result<Index, ScanError> {
    let mut scanner = Scanner::new(&bytes[..range.end], range.start, mode);
    scanner.run()?;
    Ok(scanner.index)
}

/// Whether [`scan`] would accept `bytes`, without building the index.
pub fn check(bytes: &[u8]) -> Result<(), ScanError> {
    let mut scanner = Scanner {
        record: false,
        ..Scanner::new(bytes, 0, Mode::Save)
    };
    scanner.run()
}

/// A key or scalar token with surrounding quotes removed and what is between them as written;
/// [`crate::lexer::scalar_text`] reads a text a player may have typed.
pub fn unquote(token: &[u8]) -> &[u8] {
    match token {
        [b'"', inner @ .., b'"'] => inner,
        _ => token,
    }
}

/// The unquoted key of a section as text.
pub fn key_name<'a>(bytes: &'a [u8], section: &Section) -> Cow<'a, str> {
    String::from_utf8_lossy(unquote(section.key.slice(bytes)))
}

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
    index: Index,
    /// Whether sections and entities go into `index`; [`check`] only walks them.
    record: bool,
    /// How many statements were recorded, or would have been, and how many may be.
    recorded: usize,
    most: usize,
    mode: Mode,
    /// The last search for a `#`: where it started and what it found. Without it a file
    /// with no comments is searched to its end once per block.
    hash: Option<(usize, Option<usize>)>,
}

/// What a statement turned out to be once its first token was read.
enum Stmt {
    Keyed {
        key: Span,
        value: Value,
        stmt: Span,
    },
    /// A bare list value or an anonymous block: walked, not recorded.
    Bare,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8], pos: usize, mode: Mode) -> Self {
        Self {
            bytes,
            pos,
            index: Index::default(),
            record: true,
            recorded: 0,
            most: MOST_STATEMENTS,
            mode,
            hash: None,
        }
    }

    /// Count the statement at `stmt` against the most this scan may record.
    fn count(&mut self, stmt: Span) -> Result<(), ScanError> {
        self.recorded += 1;
        if self.recorded > self.most {
            return Err(ScanError {
                offset: stmt.start,
                reason: TOO_MANY,
            });
        }
        Ok(())
    }

    fn run(&mut self) -> Result<(), ScanError> {
        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                return Ok(());
            }
            if self.bytes[self.pos] == b'}' {
                return Err(self.err("unexpected `}` at top level"));
            }
            if let Stmt::Keyed { key, value, stmt } = self.statement(0)? {
                self.count(stmt)?;
                if !self.record {
                    continue;
                }
                let name = String::from_utf8_lossy(unquote(key.slice(self.bytes))).into_owned();
                let i = self.index.sections.len();
                self.index.sections.push(Section { key, stmt, value });
                self.index.by_key.entry(name).or_default().push(i);
                if matches!(value, Value::Scalar(_)) {
                    self.index.entities.push(Vec::new());
                    self.index.by_id.push(HashMap::new());
                }
            }
        }
    }

    /// Parse one statement starting at `self.pos` (not whitespace). At depth 0 a block value is
    /// walked so its entities are recorded; at depth 1 it is skipped.
    fn statement(&mut self, depth: u8) -> Result<Stmt, ScanError> {
        let start = self.pos;
        if self.bytes[self.pos] == b'{' {
            let close = self.skip_block(self.pos)?;
            self.pos = close + 1;
            return Ok(Stmt::Bare);
        }
        let key = self.token()?;
        self.skip_ws();
        if self.peek() != Some(b'=') {
            return Ok(Stmt::Bare);
        }
        self.pos += 1;
        let eq_end = self.pos;
        self.skip_ws();
        let value = match self.peek() {
            Some(b'{') => {
                let open = self.pos;
                let close = if depth == 0 {
                    self.walk_block(open)?
                } else {
                    self.skip_block(open)?
                };
                self.pos = close + 1;
                Value::Block { open, close }
            }
            // `key=` followed by `}` or EOF: an empty value directly after the `=`,
            // matching the CST so both views agree on the statement's extent. So is `key==`.
            next if next.is_none_or(|b| b == b'}' || b == b'=' && depth == 1) => {
                self.pos = eq_end;
                Value::Scalar(Span::new(eq_end, eq_end))
            }
            _ => Value::Scalar(self.token()?),
        };
        Ok(Stmt::Keyed {
            key,
            value,
            stmt: Span::new(start, self.pos),
        })
    }

    /// Walk the children of the depth-0 block opening at `open`, recording entities; returns
    /// the offset of its closing brace. An `=` without a key in a save's block may stand where a
    /// row's id was: a block with rows is refused, and [`Index::strays`] lists one without.
    fn walk_block(&mut self, open: usize) -> Result<usize, ScanError> {
        let mut entities = Vec::new();
        let mut by_id = HashMap::new();
        let (recorded, mut stray) = (self.recorded, None);
        self.pos = open + 1;
        let close = loop {
            self.skip_ws();
            match self.peek() {
                None => {
                    return Err(ScanError {
                        offset: open,
                        reason: "unterminated block",
                    });
                }
                Some(b'}') => break self.pos,
                Some(b'=') if self.mode == Mode::Save => {
                    stray.get_or_insert(self.err(NO_TOKEN));
                    self.pos += 1;
                }
                Some(_) => {
                    if let Stmt::Keyed { key, value, stmt } = self.statement(1)?
                        && let Some(id) = parse_id(key.slice(self.bytes))
                    {
                        self.count(stmt)?;
                        if self.record {
                            by_id.entry(id).or_insert(entities.len());
                            entities.push(Entity { id, stmt, value });
                        }
                    }
                }
            }
        };
        if let Some(stray) = stray {
            if self.recorded > recorded {
                return Err(stray);
            }
            let section = self.index.entities.len();
            self.index.strays.push((section, stray));
        }
        if self.record {
            self.index.entities.push(entities);
            self.index.by_id.push(by_id);
        }
        Ok(close)
    }

    /// The brace matching the one at `open`, past those in quotes and in a script's `#` comments.
    fn skip_block(&mut self, open: usize) -> Result<usize, ScanError> {
        let mut pos = open + 1;
        let mut depth = 1usize;
        let unterminated = ScanError {
            offset: open,
            reason: "unterminated block",
        };
        loop {
            let quote_brace = memchr3(b'"', b'{', b'}', &self.bytes[pos..]);
            let hash = self.next_hash(pos).map(|at| at - pos);
            let Some(i) = [quote_brace, hash].into_iter().flatten().min() else {
                return Err(unterminated);
            };
            let at = pos + i;
            pos = at + 1;
            match self.bytes[at] {
                b'#' => {
                    pos = memchr(b'\n', &self.bytes[at..]).map_or(self.bytes.len(), |j| at + j);
                }
                b'"' => match closing_quote(self.bytes, at) {
                    Some(close) => pos = close + 1,
                    None => return Err(unterminated),
                },
                b'{' => depth += 1,
                _ => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(at);
                    }
                }
            }
        }
    }

    /// The first `#` at or after `pos` in [`Mode::Script`].
    fn next_hash(&mut self, pos: usize) -> Option<usize> {
        if self.mode != Mode::Script {
            return None;
        }
        if let Some((from, found)) = self.hash
            && from <= pos
            && found.is_none_or(|at| at >= pos)
        {
            return found;
        }
        let found = memchr(b'#', &self.bytes[pos..]).map(|i| pos + i);
        self.hash = Some((pos, found));
        found
    }

    /// A quoted string or a run of bytes up to whitespace, `{`, `}` or `=`.
    fn token(&mut self) -> Result<Span, ScanError> {
        let start = self.pos;
        if self.bytes[start] == b'"' {
            let Some(close) = closing_quote(self.bytes, start) else {
                return Err(self.err("unterminated quote"));
            };
            self.pos = close + 1;
            return Ok(Span::new(start, self.pos));
        }
        while let Some(b) = self.peek() {
            if is_separator(b) {
                break;
            }
            if self.mode == Mode::Script && b == b'#' {
                break;
            }
            self.pos += 1;
        }
        if self.pos == start {
            return Err(self.err(NO_TOKEN));
        }
        Ok(Span::new(start, self.pos))
    }

    /// Skip whitespace and, in [`Mode::Script`], `#` comments running to the next `\n`.
    fn skip_ws(&mut self) {
        loop {
            while let Some(b) = self.peek() {
                if !is_ws(b) {
                    break;
                }
                self.pos += 1;
            }
            if self.mode == Mode::Script && self.peek() == Some(b'#') {
                self.pos = memchr(b'\n', &self.bytes[self.pos..])
                    .map_or(self.bytes.len(), |i| self.pos + i);
                continue;
            }
            break;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn err(&self, reason: &'static str) -> ScanError {
        ScanError {
            offset: self.pos,
            reason,
        }
    }
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

/// Whether `b` ends a bare token: whitespace, a brace, `=` or an opening quote.
pub(crate) fn is_separator(b: u8) -> bool {
    is_ws(b) || matches!(b, b'{' | b'}' | b'=' | b'"')
}

fn parse_id(key: &[u8]) -> Option<u64> {
    if key.is_empty() || !key.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(key).ok()?.parse().ok()
}

#[cfg(test)]
mod tests;
