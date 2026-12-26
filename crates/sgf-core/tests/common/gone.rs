//! What a save's edits leave naming a row that is gone, at the places the table of links says an
//! edit leaves none.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock, PoisonError, RwLock};

use sgf_core::scan::Index;
use sgf_core::validate::links::{After, Link, Save, Statement};

/// What `current` names that is gone from it, but for what the same statement of `original` named
/// that was gone already.
pub fn left((original, opened): (&[u8], &Index), (current, index): (&[u8], &Index)) -> Vec<String> {
    let after = gone(current, index);
    let before = match after.is_empty() {
        true => HashMap::new(),
        false => gone(original, opened),
    };
    let mut left = Vec::new();
    for (holder, links) in after {
        let known = before.get(&holder);
        for link in links {
            let known = known.is_some_and(|known| {
                known.iter().any(|was| {
                    (was.place.path, was.table, was.id) == (link.place.path, link.table, link.id)
                })
            });
            if !known {
                left.push(worded(&holder, &link));
            }
        }
    }
    left
}

fn worded((path, row): &Holder, link: &Link) -> String {
    let row = row.map_or(String::new(), |row| format!(" {row}"));
    let (place, table, id) = (link.place.path, link.table.path(), link.id);
    format!("{path}{row} names {table} {id}, which is gone, at {place}")
}

type Holder = (Arc<str>, Option<u32>);

fn gone(src: &[u8], index: &Index) -> HashMap<Holder, Vec<Link>> {
    let save = Save::read(src, index).expect("the rows");
    let mut gone: HashMap<Holder, Vec<Link>> = HashMap::new();
    for (statement, links) in save.statements.iter().zip(links(&save.statements)) {
        let taken = links.iter().filter(|link| link.place.after == After::Taken);
        for link in taken.filter(|link| !save.holds(link.table, link.id)) {
            let holder = (statement.path.clone(), statement.row);
            gone.entry(holder).or_default().push(*link);
        }
    }
    gone
}

/// What each of `statements` names. A statement is parsed the first time its bytes are met, and
/// the samples' thousands stand unchanged in nearly every document.
fn links(statements: &[Statement]) -> Vec<Arc<[Link]>> {
    static MET: OnceLock<RwLock<HashMap<u64, Arc<[Link]>>>> = OnceLock::new();
    let met = MET.get_or_init(RwLock::default);
    let keys: Vec<u64> = (statements.iter())
        .map(|statement| {
            let mut hasher = DefaultHasher::new();
            (&statement.path, statement.bytes).hash(&mut hasher);
            hasher.finish()
        })
        .collect();
    let found: Vec<Option<Arc<[Link]>>> = {
        let met = met.read().unwrap_or_else(PoisonError::into_inner);
        keys.iter().map(|key| met.get(key).cloned()).collect()
    };
    let mut new = Vec::new();
    let all = (found.into_iter().zip(&keys).zip(statements))
        .map(|((found, &key), statement)| {
            found.unwrap_or_else(|| {
                let links: Arc<[Link]> = statement.links().expect("its links").into();
                new.push((key, links.clone()));
                links
            })
        })
        .collect();
    if !new.is_empty() {
        let mut met = met.write().unwrap_or_else(PoisonError::into_inner);
        met.extend(new);
    }
    all
}
