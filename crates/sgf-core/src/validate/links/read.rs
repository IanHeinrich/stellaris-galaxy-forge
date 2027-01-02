//! Reads a save's links: its rows by table, and each id a statement holds at a place of the table
//! of links.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};

use super::{Names, Place, Table, places};
use crate::cst::{self, CstError, Node};
use crate::keys;
use crate::scan::{self, Index, ScanError, Value};
use crate::{NULL_ID, Span};

const ID: &str = "#";
const ANONYMOUS: &str = "[]";
const ANY_NAME: &str = "*";
const ANY_BLOCKS: &str = "..";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("gamestate: {0}")]
    Scan(#[from] ScanError),
    #[error("{path}: {source}")]
    Statement {
        path: String,
        #[source]
        source: CstError,
    },
}

/// One id a statement holds, with the place it stands at and the table it belongs to.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub place: &'static Place,
    pub table: Table,
    pub id: u32,
}

/// One row of a table, or a statement outside the tables.
#[derive(Clone, Debug)]
pub struct Statement<'s> {
    /// `country/#` for a row of `country`, `nebula` for a statement of its own.
    pub path: Arc<str>,
    /// The row's id.
    pub row: Option<u32>,
    pub bytes: &'s [u8],
}

/// A save as its statements, with the live rows of each table.
pub struct Save<'s> {
    live: HashMap<Table, BTreeSet<u32>>,
    pub statements: Vec<Statement<'s>>,
}

impl<'s> Save<'s> {
    pub fn read(src: &'s [u8], index: &Index) -> Result<Self, Error> {
        let mut save = Self {
            live: HashMap::new(),
            statements: Vec::new(),
        };
        save.split(src, index, "")?;
        Ok(save)
    }

    /// Take the statements of the block at `above`, a table's as its rows.
    fn split(&mut self, src: &'s [u8], index: &Index, above: &str) -> Result<(), ScanError> {
        for section in index.sections() {
            let mut path = above.to_owned();
            push(&mut path, &scan::key_name(src, section));
            let table = Table::at(&path);
            match section.value {
                Value::Block { open, close } if table.is_some() || Table::is_above(&path) => {
                    let inside = scan::scan_range(src, open + 1..close)?;
                    match table {
                        Some(table) => self.take_rows(src, table, &inside),
                        None => self.split(src, &inside, &path)?,
                    }
                }
                _ => self.statements.push(Statement {
                    path: path.into(),
                    row: None,
                    bytes: section.stmt.slice(src),
                }),
            }
        }
        Ok(())
    }

    fn take_rows(&mut self, src: &'s [u8], table: Table, rows: &Index) {
        let path: Arc<str> = format!("{}/{ID}", table.path()).into();
        let live = self.live.entry(table).or_default();
        for row in rows.sections() {
            let Some(id) = number(row.key.slice(src)) else {
                continue;
            };
            if let Value::Block { .. } = row.value {
                live.insert(id);
                self.statements.push(Statement {
                    path: path.clone(),
                    row: Some(id),
                    bytes: row.stmt.slice(src),
                });
            }
        }
    }

    /// Whether `id` is a live row of `table`.
    pub fn holds(&self, table: Table, id: u32) -> bool {
        self.live
            .get(&self.standing_for(table))
            .is_some_and(|live| live.contains(&id))
    }

    /// The table whose rows stand for `table`'s in this save: planets for colonies before 4.0.
    fn standing_for(&self, table: Table) -> Table {
        match table {
            Table::Colony if !self.live.contains_key(&table) => Table::Planet,
            table => table,
        }
    }

    /// The table that holds the `ids` of a path the table of links lacks, or `None` where they look
    /// like plain numbers. An id that a slot's reuse has raised past [`GENERATION`] can hardly be a
    /// number, and a low one counts only under a word that names rows elsewhere.
    fn guess(&self, path: &str, ids: &BTreeSet<u32>) -> Option<Table> {
        let word = path.rsplit('/').next()?;
        let named = places()
            .filter(|place| !GENERAL.contains(&word) && place.path.rsplit('/').next() == Some(word))
            .filter_map(|place| match place.names {
                Names::One(table) => Some(table),
                Names::ByType(_) | Names::Key(_) => None,
            });
        let tables: BTreeSet<Table> = match ids.iter().any(|&id| id >= GENERATION) {
            true => self.live.keys().copied().collect(),
            false => named.collect(),
        };
        (tables.into_iter()).find(|&table| ids.iter().all(|&id| self.holds(table, id)))
    }

    /// The paths that hold live ids and aren't in the table of links, each with the table its ids
    /// look to belong to and how many there are.
    pub fn unlisted(&self) -> Result<BTreeMap<String, (Table, usize)>, Error> {
        let mut found: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
        for statement in &self.statements {
            let root = statement.parse()?;
            let Some(node) = root.children().first() else {
                continue;
            };
            let mut path = statement.path.to_string();
            gather(
                node,
                statement.bytes,
                &mut path,
                &statement.steps(),
                &mut found,
            );
        }
        let guessed = found.into_iter().filter_map(|(path, ids)| {
            let table = self.guess(&path, &ids)?;
            Some((path, (table, ids.len())))
        });
        Ok(guessed.collect())
    }
}

/// The lowest id of a slot used twice: the high byte of an id counts the slot's uses.
const GENERATION: u32 = 1 << 24;

/// Steps that hold ids in one block and plain numbers in the next.
const GENERAL: [&str; 6] = [ID, ANONYMOUS, "id", "value", "target", "parent"];

impl Statement<'_> {
    fn parse(&self) -> Result<Node, Error> {
        cst::parse_within(self.bytes, 0, usize::MAX).map_err(|source| Error::Statement {
            path: self.path.to_string(),
            source,
        })
    }

    fn steps(&self) -> Vec<&'static Step> {
        let mut at = vec![first_step()];
        for step in self.path.split('/') {
            at = into(&at, step);
        }
        at
    }

    /// Every id it holds at a place of the table of links.
    pub fn links(&self) -> Result<Vec<Link>, Error> {
        let mut links = Vec::new();
        let at = self.steps();
        if at.is_empty() {
            return Ok(links);
        }
        let root = self.parse()?;
        if let Some(node) = root.children().first() {
            collect(node, &root, self.bytes, &at, &mut links);
        }
        Ok(links)
    }
}

/// One step of the paths of the table of links: what may follow it, and the place it ends.
#[derive(Default)]
struct Step {
    next: BTreeMap<&'static str, Step>,
    place: Option<&'static Place>,
    /// It is a `..`, which any block leaves standing.
    stays: bool,
}

fn first_step() -> &'static Step {
    static STEPS: OnceLock<Step> = OnceLock::new();
    STEPS.get_or_init(|| {
        let mut first = Step::default();
        for place in places() {
            let mut at = &mut first;
            for step in place.path.split('/') {
                at = at.next.entry(step).or_default();
                at.stays = step == ANY_BLOCKS;
            }
            at.place = Some(place);
        }
        first
    })
}

/// Where the paths that stand at `at` stand after a block or a value named `name`.
fn into(at: &[&'static Step], name: &str) -> Vec<&'static Step> {
    let mut next = Vec::new();
    for &step in at {
        if step.stays {
            next.push(step);
        }
        next.extend(step.next.get(name));
        if ![ID, ANONYMOUS].contains(&name) {
            next.extend(step.next.get(ANY_NAME));
        }
        if let Some(any) = step.next.get(ANY_BLOCKS) {
            next.extend(into(&[any], name));
        }
    }
    next
}

/// What a path calls `node`, or `None` for a value of a list.
fn name<'s>(node: &Node, src: &'s [u8]) -> Option<Cow<'s, str>> {
    match node.key {
        Some(key) => {
            let key = scan::unquote(key.slice(src));
            Some(match number(key) {
                Some(_) => ID.into(),
                None => String::from_utf8_lossy(key),
            })
        }
        None if node.scalar_span().is_some() => None,
        None => Some(ANONYMOUS.into()),
    }
}

fn collect(node: &Node, beside: &Node, src: &[u8], at: &[&'static Step], links: &mut Vec<Link>) {
    for place in at.iter().filter_map(|step| step.place) {
        let mut take = |table, ids: Vec<u32>| {
            links.extend(ids.into_iter().map(|id| Link { place, table, id }));
        };
        match place.names {
            Names::One(table) => take(table, ids(node, src)),
            Names::Key(table) => {
                let id = node
                    .key
                    .and_then(|key| number(scan::unquote(key.slice(src))));
                take(table, id.into_iter().collect());
            }
            Names::ByType(types) => {
                let word = beside.find(keys::TYPE, src).and_then(|node| node.text(src));
                let table = types
                    .iter()
                    .find(|(named, _)| Some(*named) == word.as_deref());
                if let Some(&(_, table)) = table {
                    take(table, ids(node, src));
                }
            }
        }
    }
    for child in node.children() {
        let Some(name) = name(child, src) else {
            continue;
        };
        let next = into(at, &name);
        if !next.is_empty() {
            collect(child, node, src, &next, links);
        }
    }
}

/// The ids `node` holds as its value or lists in its block, without the null id.
fn ids(node: &Node, src: &[u8]) -> Vec<u32> {
    let id = |span: Span| number(span.slice(src)).filter(|&id| id != NULL_ID);
    match node.scalar_span() {
        Some(span) => id(span).into_iter().collect(),
        None => (node.children().iter())
            .filter(|value| value.key.is_none())
            .filter_map(|value| id(value.scalar_span()?))
            .collect(),
    }
}

/// Gather the numbers `node` and the blocks in it hold at paths that `at` leads to no place for.
fn gather(
    node: &Node,
    src: &[u8],
    path: &mut String,
    at: &[&'static Step],
    found: &mut BTreeMap<String, BTreeSet<u32>>,
) {
    if at.iter().all(|step| step.place.is_none()) {
        let ids = ids(node, src);
        if !ids.is_empty() {
            match found.get_mut(path) {
                Some(held) => held.extend(ids),
                None => {
                    found.insert(path.clone(), ids.into_iter().collect());
                }
            }
        }
    }
    for child in node.children() {
        let Some(name) = name(child, src) else {
            continue;
        };
        let length = path.len();
        push(path, &name);
        gather(child, src, path, &into(at, &name), found);
        path.truncate(length);
    }
}

fn push(path: &mut String, step: &str) {
    if !path.is_empty() {
        path.push('/');
    }
    path.push_str(step);
}

fn number(bytes: &[u8]) -> Option<u32> {
    std::str::from_utf8(bytes).ok()?.parse().ok()
}
