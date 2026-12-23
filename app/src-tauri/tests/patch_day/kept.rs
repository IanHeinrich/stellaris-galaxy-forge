//! Whether each edit of a group is still in the save once the others are made. Each is read as the
//! words it wrote and took out in each part of the save it touched, so no row has to say what it
//! touched. A later edit that takes out what an earlier one wrote there, or writes back what it
//! took out, has undone some of it.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;

use sgf_core::document::Document;

/// Every part of the save that does not read as the file did: where it stood in the file, and what
/// stands there now.
pub type Written = Vec<(Range<usize>, Vec<u8>)>;

/// The words an edit wrote (`true`) and took out (`false`), by the part of the save and the block
/// they stand in.
type Words = HashMap<(usize, u64, Vec<u8>), bool>;

pub fn written(doc: &Document) -> Written {
    let original = doc.original();
    let file = original.as_ptr_range();
    let mut found = Vec::new();
    let mut text: Vec<u8> = Vec::new();
    let mut at = 0;
    for piece in doc.pieces().filter(|piece| !piece.is_empty()) {
        if !file.contains(&piece.as_ptr()) {
            text.extend_from_slice(piece);
            continue;
        }
        let from = piece.as_ptr().addr() - file.start.addr();
        if from > at || !text.is_empty() {
            found.push((at..from, std::mem::take(&mut text)));
        }
        at = from + piece.len();
    }
    if at < original.len() || !text.is_empty() {
        found.push((at..original.len(), text));
    }
    found
}

/// The parts of the file any of `states` wrote in, those that meet as one.
fn parts(states: &[Written]) -> Vec<Range<usize>> {
    let mut all: Vec<Range<usize>> = (states.iter().flatten())
        .map(|(range, _)| range.clone())
        .collect();
    all.sort_by_key(|range| (range.start, range.end));
    let mut joined: Vec<Range<usize>> = Vec::new();
    for range in all {
        match joined.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => joined.push(range),
        }
    }
    joined
}

/// How `part` of the file reads in `state`.
fn reads(original: &[u8], state: &Written, part: &Range<usize>) -> Vec<u8> {
    let first = state.partition_point(|(range, _)| range.start < part.start);
    let mut text = Vec::new();
    let mut at = part.start;
    for (range, held) in (state[first..].iter()).take_while(|(range, _)| range.end <= part.end) {
        text.extend_from_slice(&original[at..range.start]);
        text.extend_from_slice(held);
        at = range.end;
    }
    text.extend_from_slice(&original[at..part.end]);
    text
}

/// The words of `text`, each with the blocks it stands in. A block goes by its key, or by its
/// first word when it has none, as a hyperlane does. The game writes `random={` as one word.
fn words(text: &[u8]) -> Vec<(u64, &[u8])> {
    let mut found = Vec::new();
    let mut blocks: Vec<u64> = Vec::new();
    let mut key: Option<&[u8]> = None;
    let mut unnamed = false;
    let within = |blocks: &[u64], word: &[u8]| {
        let mut hasher = DefaultHasher::new();
        (blocks.last(), word).hash(&mut hasher);
        hasher.finish()
    };
    for word in (text.split(u8::is_ascii_whitespace)).filter(|word| !word.is_empty()) {
        if let Some(glued) = word.strip_suffix(b"{") {
            key = key.or((!glued.is_empty()).then_some(glued));
            unnamed = key.is_none();
            blocks.push(within(&blocks, key.take().unwrap_or_default()));
            continue;
        }
        if word == b"}" {
            blocks.pop();
            continue;
        }
        if std::mem::take(&mut unnamed) {
            blocks.pop();
            blocks.push(within(&blocks, word));
        }
        key = word.ends_with(b"=").then_some(word);
        found.push((blocks.last().copied().unwrap_or_default(), word));
    }
    found
}

/// The words that no edit is told by: the opening of a block, the null id, and the last id of a
/// table, which every add of one moves on.
fn says_nothing(word: &[u8]) -> bool {
    word.ends_with(b"=") || word == b"4294967295" || word.starts_with(b"last_created_")
}

/// The words that differ between two states of the save. One that its block still holds, or held
/// already, is left out: it may belong to another block of the same key, as the nebulae are.
fn changed(original: &[u8], parts: &[Range<usize>], before: &Written, after: &Written) -> Words {
    let mut found = Words::new();
    for part in parts {
        let old = reads(original, before, part);
        let new = reads(original, after, part);
        if old == new {
            continue;
        }
        let (old, new) = (words(&old), words(&new));
        let in_step = old.len() == new.len();
        let moved = |at: usize| !in_step || old[at] != new[at];
        let mut differ = |these: &[(u64, &[u8])], those: &[(u64, &[u8])], wrote: bool| {
            let mine = (0..these.len()).filter(|&at| moved(at));
            let mut mine: HashSet<_> = mine.map(|at| these[at]).collect();
            for word in those {
                mine.remove(word);
            }
            mine.retain(|(_, word)| !says_nothing(word));
            let mine = mine.into_iter();
            found.extend(mine.map(|(block, word)| ((part.start, block, word.to_vec()), wrote)));
        };
        differ(&old, &new, false);
        differ(&new, &old, true);
    }
    found
}

/// What the last edit undid of the ones before it, where `states[0]` is the save before the first
/// of `ops` and the others the save after each.
pub fn undone(original: &[u8], ops: &[&str], states: &[Written]) -> Option<String> {
    let parts = parts(states);
    let mut edits: Vec<Words> = (states.windows(2))
        .map(|pair| changed(original, &parts, &pair[0], &pair[1]))
        .collect();
    let last = edits.pop()?;
    ops.iter().zip(&edits).find_map(|(op, words)| {
        let mut lost: Vec<String> = (last.iter())
            .filter(|(word, wrote)| words.get(*word).is_some_and(|had| had != *wrote))
            .map(|((_, _, word), _)| String::from_utf8_lossy(word).into_owned())
            .collect();
        lost.sort();
        let count = lost.len();
        lost.truncate(5);
        (count > 0).then(|| format!("undoes {op} in part: {}", lost.join(" ")))
    })
}
