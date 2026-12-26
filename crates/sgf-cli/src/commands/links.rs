//! `sgf links`: every place in a save that names a row of another table, with how many ids it
//! holds, how many of them are gone and what an edit does with it. Below those stand the paths
//! that hold live ids and that the table of links lacks, as after a game update.

use std::collections::BTreeMap;
use std::path::Path;

use sgf_core::validate::links::{Save, Table};
use sgf_core::{archive, scan};

use super::{Outcome, Run, saves_only};

#[derive(Default)]
struct Held {
    ids: usize,
    gone: usize,
}

pub fn run(sav: &Path) -> Run {
    if let Some(outcome) = saves_only("links", sav) {
        return Ok(outcome);
    }
    let gamestate = archive::read_sav(sav)?.gamestate;
    let save = Save::read(&gamestate, &scan::scan(&gamestate)?)?;

    let mut places: BTreeMap<(&str, Table, &str), Held> = BTreeMap::new();
    for statement in &save.statements {
        for link in statement.links()? {
            let place = (link.place.path, link.table, link.place.after.word());
            let held = places.entry(place).or_default();
            held.ids += 1;
            held.gone += usize::from(!save.holds(link.table, link.id));
        }
    }
    for ((path, table, after), Held { ids, gone }) in &places {
        println!("{path} -> {}: {ids}, {gone} gone, {after}", table.path());
    }
    let unlisted = save.unlisted()?;
    if !unlisted.is_empty() {
        println!("\nnot in the table of links:");
        for (path, (table, ids)) in &unlisted {
            println!("{path} -> {}? {ids}", table.path());
        }
    }
    Ok(Outcome::Ok)
}
