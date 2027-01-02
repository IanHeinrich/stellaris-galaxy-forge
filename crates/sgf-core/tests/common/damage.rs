//! The 4.6 sample with one thing in it spoilt, for the tests of what a reader goes past.

use std::ops::Range;

/// A key with a second `=` after it, which the game never writes and no reader makes sense of.
pub const NONSENSE: &str = "spoilt==yes\n";

/// The top-level section `key`, from its key to its closing brace.
pub fn section(gamestate: &str, key: &str) -> Range<usize> {
    let head = format!("\n{key}=\n{{");
    let start = gamestate.find(&head).expect("the section") + 1;
    let end = gamestate[start..].find("\n}").expect("its end");
    start..start + end + 2
}

/// Entry `id` of section `key`, from its id to its closing brace.
pub fn row(gamestate: &str, key: &str, id: u32) -> Range<usize> {
    let tabs = match key {
        "planets" | "starbase_mgr" | "archaeological_sites" => "\t\t",
        _ => "\t",
    };
    let section = section(gamestate, key);
    let text = &gamestate[section.clone()];
    let start = text.find(&format!("\n{tabs}{id}=\n")).expect("the entry") + 1;
    let end = text[start..].find(&format!("\n{tabs}}}")).expect("its end");
    let start = section.start + start;
    start..start + end + 2 + tabs.len()
}

/// Make `key` hold `none` in place of its block.
pub fn empty(gamestate: &mut String, key: &str) {
    let section = section(gamestate, key);
    gamestate.replace_range(section, &format!("{key}=none"));
}

/// Make entry `id` of section `key` impossible to read, its braces still matched.
pub fn spoil(gamestate: &mut String, key: &str, id: u32) {
    let row = row(gamestate, key, id);
    let open = row.start + gamestate[row].find("{\n").expect("its block") + 2;
    gamestate.insert_str(open, NONSENSE);
}

/// Write `with` over the first `from` in entry `id` of section `key`.
pub fn rewrite(gamestate: &mut String, key: &str, id: u32, from: &str, with: &str) {
    let row = row(gamestate, key, id);
    let at = row.start + gamestate[row].find(from).expect("the text to rewrite");
    gamestate.replace_range(at..at + from.len(), with);
}
