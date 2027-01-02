//! Every op on a save that holds what the samples hold, written another way or with more in it:
//! lists on one line, braces on their key's line, keys the editor doesn't know. An op writes there
//! what it writes in the sample, or is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use sgf_core::ops::OpError;
use sgf_core::scan::{self, Entity, Index, Value};
use sgf_core::session::Session;
use sgf_core::validate::links::Table;

use crate::common;
use common::examples::one_of_each;
use common::line_diff::line_diff;
use common::{current, from_text};

/// Apply each op of a save to its sample and to that sample as `reshape` writes it, and hand
/// `check` the op's name, the bytes the first holds then, and the second, or why it is refused.
fn on_reshaped(
    reshape: impl Fn(&[u8]) -> Vec<u8>,
    mut check: impl FnMut(&str, &[u8], Result<&Session, OpError>),
) {
    let mut reshaped: BTreeMap<usize, Session> = BTreeMap::new();
    // An address tells two samples apart only while both are held.
    let mut samples = Vec::new();
    for example in one_of_each() {
        let name = example.name();
        let Some(op) = example.save else {
            continue;
        };
        let mut plain = (example.open_save)();
        let sample = plain.doc().original();
        let session = reshaped.entry(sample.as_ptr() as usize);
        let session = session.or_insert_with(|| {
            let text = String::from_utf8(reshape(sample)).expect("utf-8");
            from_text(text, plain.doc().original_meta().to_vec())
        });
        let mut session = session.clone();
        let applied = plain.apply(op.clone());
        applied.unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut ops = example.first.map(|first| first()).into_iter().chain([op]);
        let applied = ops.try_for_each(|op| session.apply(op).map(|_| ()));
        check(name, &current(&plain), applied.map(|()| &session));
        samples.push(plain);
    }
}

/// The next token of `src` from `at` on: a brace, an `=`, a quoted text or a bare word.
fn token(src: &[u8], at: usize) -> Option<Range<usize>> {
    let start = at + src[at..].iter().position(|b| !b.is_ascii_whitespace())?;
    let rest = &src[start + 1..];
    let more = match src[start] {
        b'{' | b'}' | b'=' => 0,
        b'"' => {
            let mut escaped = false;
            let close = rest.iter().position(|&b| {
                let closes = b == b'"' && !escaped;
                escaped = b == b'\\' && !escaped;
                closes
            });
            close.expect("a closing quote") + 1
        }
        _ => {
            let ends = |b: &u8| b.is_ascii_whitespace() || b"{}=\"".contains(b);
            rest.iter().position(ends).unwrap_or(rest.len())
        }
    };
    Some(start..start + 1 + more)
}

fn tokens(src: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let next = token(src, at)?;
        at = next.end;
        Some(&src[next])
    })
}

/// `src` with every block below the top level that holds no other on its key's line, with all it
/// holds: `moons={ 3 7 }`.
fn lists_on_one_line(src: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    let (mut at, mut depth) = (0, 0);
    while let Some(next) = token(src, at) {
        let end = next.end;
        match src[next.start] {
            b'{' => {
                let mut held = tokens(&src[end..]).take_while(|t| *t != b"{");
                if depth > 0 && held.any(|t| t == b"}") {
                    out.push(b'{');
                    at = end;
                    while !out.ends_with(b"}") {
                        let next = token(src, at).expect("the block's end");
                        if src[next.start] != b'=' && !out.ends_with(b"=") {
                            out.push(b' ');
                        }
                        at = next.end;
                        out.extend_from_slice(&src[next]);
                    }
                    continue;
                }
                depth += 1;
            }
            b'}' => depth -= 1,
            _ => {}
        }
        out.extend_from_slice(&src[at..end]);
        at = end;
    }
    out.extend_from_slice(&src[at..]);
    out
}

/// `src` with each opening brace on its key's line. The game did so until 3.9, but those saves have no
/// blank lines either: `3.4.sav` stands for them.
fn braces_beside_keys(src: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    for line in src.split_inclusive(|&b| b == b'\n') {
        if line.trim_ascii() == b"{" && out.ends_with(b"=\n") {
            out.pop();
            out.extend_from_slice(b"{\n");
        } else {
            out.extend_from_slice(line);
        }
    }
    out
}

/// The ops whose first look at a row searches it for the line the game writes, `leader=7` alone
/// on it, and so pass one by that has it on a line with others. The game writes no such line.
const PASS_ONE_BY: [&str; 3] = ["DeleteFleet", "RemoveLeader", "SetLeaderEmpire"];

/// The ops that write something else than in the sample, where `reshape` moved only blanks.
fn differing(reshape: impl Fn(&[u8]) -> Vec<u8>) -> Vec<String> {
    let mut differing = Vec::new();
    on_reshaped(reshape, |name, plain, applied| {
        if let Ok(session) = applied
            && !tokens(&current(session)).eq(tokens(plain))
        {
            differing.push(name.to_owned());
        }
    });
    differing
}

#[test]
fn an_op_writes_the_same_with_the_lists_on_one_line_or_is_refused() {
    assert_eq!(differing(lists_on_one_line), PASS_ONE_BY);
}

#[test]
fn an_op_writes_the_same_with_the_braces_beside_the_keys_or_is_refused() {
    assert_eq!(differing(braces_beside_keys), [""; 0]);
}

const FIRST: &str = "sgf_unknown_first=yes\n";
const LAST: &str = "sgf_unknown_last={ a=1 b=\"}\" }\n";

/// The blocks of `src`'s live rows, by table and id.
fn rows(src: &[u8]) -> BTreeMap<(Table, u64), Range<usize>> {
    let top = scan::scan(src).expect("scan");
    let mut rows = BTreeMap::new();
    let mut take = |table: Table, entities: &[Entity]| {
        for row in entities {
            if let Value::Block { open, close } = row.value {
                rows.insert((table, row.id), open..close);
            }
        }
    };
    for table in Table::all() {
        let mut path = table.path().split('/').peekable();
        let mut inner: Option<Index> = None;
        while let Some(key) = path.next() {
            let index = inner.as_ref().unwrap_or(&top);
            if path.peek().is_none() {
                take(table, index.entities(key));
                break;
            }
            let Some(Value::Block { open, close }) = index.section(key).map(|held| held.value)
            else {
                break;
            };
            inner = Some(scan::scan_range(src, open + 1..close).expect("scan"));
        }
    }
    rows
}

/// `src` with [`FIRST`] at the head of every row of every table and [`LAST`] at its end, as a mod
/// or a later version of the game could have them.
fn with_unknown_keys(src: &[u8]) -> Vec<u8> {
    let mut lines: BTreeSet<(usize, &str, &[u8])> = BTreeSet::new();
    let line_start = |at: usize| src[..at].iter().rposition(|&b| b == b'\n').unwrap() + 1;
    for block in rows(src).into_values() {
        let head = block.start + src[block.start..].iter().position(|&b| b == b'\n').unwrap() + 1;
        let end = line_start(block.end);
        let indent = &src[end..block.end];
        lines.extend([(head, FIRST, indent), (end, LAST, indent)]);
    }
    let mut out = Vec::with_capacity(src.len() * 11 / 10);
    let mut from = 0;
    for (at, line, indent) in lines {
        out.extend_from_slice(&src[from..at]);
        out.extend_from_slice(indent);
        out.push(b'\t');
        out.extend_from_slice(line.as_bytes());
        from = at;
    }
    out.extend_from_slice(&src[from..]);
    out
}

fn is_unknown(line: &[u8]) -> bool {
    let line = line.trim_ascii_start();
    line == FIRST.as_bytes() || line == LAST.as_bytes()
}

fn without_unknown_keys(src: &[u8]) -> Vec<u8> {
    let lines = src.split_inclusive(|&b| b == b'\n');
    lines
        .filter(|line| !is_unknown(line))
        .collect::<Vec<_>>()
        .concat()
}

/// Every op writes the rows it changes around what it doesn't know in them, and a row it writes
/// anew from what it read would lose it.
#[test]
fn an_op_keeps_every_key_it_doesnt_know() {
    let mut held: BTreeMap<usize, BTreeSet<(Table, u64)>> = BTreeMap::new();
    let mut wrong = Vec::new();
    on_reshaped(with_unknown_keys, |name, plain, applied| {
        let session = applied.unwrap_or_else(|e| panic!("{name}: {e}"));
        let (original, bytes) = (session.doc().original(), current(session));
        let held = held.entry(original.as_ptr() as usize);
        let held = held.or_insert_with(|| rows(original).into_keys().collect());
        let lost = rows(&bytes).into_iter().find(|(row, block)| {
            let lines = bytes[block.clone()].split_inclusive(|&b| b == b'\n');
            held.contains(row) && lines.filter(|line| is_unknown(line)).count() < 2
        });
        if let Some((row, _)) = lost {
            wrong.push(format!("{name}: {row:?} lost a key"));
        }
        let bytes = without_unknown_keys(&bytes);
        if bytes != plain {
            let [plain, bytes] = [plain, &bytes].map(String::from_utf8_lossy);
            let diff = line_diff(&plain, &bytes, ("in the sample", "beside unknown keys"));
            wrong.push(format!("{name} writes something else:\n{diff}"));
        }
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
