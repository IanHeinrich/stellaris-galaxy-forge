//! Rules of the codebase that a test holds rather than a reviewer: kind checks stay in the
//! format seam, code that only reads a save imports no writer of one, every op is named with a
//! verb from the engineering rules, every test file in a subfolder of `tests/` is declared as a
//! module, and every path a contributor document names exists.

use std::path::{Path, PathBuf};

use sgf_core::ops::Op;
use strum::VariantNames;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file under `dir` whose name ends with one of `extensions`, as a path from the
/// repository root with forward slashes, skipping `node_modules`, `generated` and `target`.
pub(crate) fn files(dir: &str, extensions: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![repo().join(dir)];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries {
            let path = entry.expect("a directory entry").path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if path.is_dir() {
                if !matches!(name, "node_modules" | "generated" | "target") {
                    pending.push(path);
                }
            } else if extensions.iter().any(|ext| name.ends_with(ext)) {
                let relative = path.strip_prefix(repo()).expect("under the repository");
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    found
}

pub(crate) fn read(file: &str) -> String {
    std::fs::read_to_string(repo().join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// Whether `word` stands in `line` as a whole identifier.
fn has_word(line: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    line.match_indices(word)
        .any(|(at, _)| !line[..at].ends_with(ident) && !line[at + word.len()..].starts_with(ident))
}

/// Where a kind check belongs: where a document's kind is read and the format chosen by it.
const KIND_SEAM: &[&str] = &[
    "crates/sgf-core/src/document.rs",
    "crates/sgf-core/src/format/mod.rs",
];

/// Today's kind checks, each with what replaces it.
const KIND_OFFENDERS: &[(&str, &str)] = &[
    ("crates/sgf-core/src/export/mod.rs", "a capability"),
    ("crates/sgf-cli/src/commands/prepare.rs", "a capability"),
];

/// `source` up to its inline `#[cfg(test)] mod tests`, if it has one.
fn production(source: &str) -> &str {
    let end = source
        .match_indices("#[cfg(test)]")
        .find(|(at, attr)| {
            source[at + attr.len()..]
                .trim_start()
                .starts_with("mod tests")
        })
        .map_or(source.len(), |(at, _)| at);
    &source[..end]
}

fn asks_the_kind(file: &str, line: &str) -> bool {
    let names_a_kind = ["DocumentKind::Save", "DocumentKind::Scenario"]
        .iter()
        .any(|kind| line.contains(kind));
    let branches = ["==", "!=", "matches!"].iter().any(|op| line.contains(op))
        || [
            "DocumentKind::Save =>",
            "DocumentKind::Scenario =>",
            "DocumentKind::Save |",
            "DocumentKind::Scenario |",
        ]
        .iter()
        .any(|arm| line.contains(arm));
    // Gamedata's diagnostics have a `kind()` of their own.
    let compares_kinds = !file.starts_with("crates/sgf-gamedata/")
        && (line.contains("kind() ==") || line.contains("kind() !="))
        && !line.contains("ErrorKind");
    (names_a_kind && branches)
        || compares_kinds
        || has_word(line, "is_save")
        || has_word(line, "is_scenario")
}

#[test]
fn production_code_asks_capabilities_not_the_document_kind() {
    let mut unlisted = Vec::new();
    let mut found = Vec::new();
    for dir in ["crates", "app/src-tauri/src"] {
        for file in files(dir, &[".rs"]) {
            if file.contains("/tests/") || KIND_SEAM.contains(&file.as_str()) {
                continue;
            }
            let source = read(&file);
            for (i, line) in production(&source).lines().enumerate() {
                if line.trim_start().starts_with("//") || !asks_the_kind(&file, line) {
                    continue;
                }
                found.push(file.clone());
                if !KIND_OFFENDERS.iter().any(|(listed, _)| *listed == file) {
                    unlisted.push(format!("{file}:{}: {}", i + 1, line.trim()));
                }
            }
        }
    }
    let cleared: Vec<_> = KIND_OFFENDERS
        .iter()
        .filter(|(listed, _)| !found.iter().any(|file| file == listed))
        .map(|(listed, _)| listed)
        .collect();
    assert!(
        unlisted.is_empty(),
        "Ask the document's capabilities, not its kind (ADR 0004). These lines compare a kind:\n{}",
        unlisted.join("\n")
    );
    assert!(
        cleared.is_empty(),
        "These files no longer compare a kind; delete their KIND_OFFENDERS line: {cleared:?}"
    );
}

const SAVE: &str = "crates/sgf-core/src/format/save/";

/// Who imports the save's writers from outside `format/save/write/`: the file, the module of
/// `write/`, and why.
const WRITER_IMPORTS: &[(&str, &str, &str)] = &[
    (
        "crates/sgf-core/src/ops/mod.rs",
        "game_tables",
        "a value copied from the game",
    ),
    (
        "crates/sgf-core/src/ops/mod.rs",
        "bodies::planet_class",
        "`colony_loss` is a read to move to `read/`",
    ),
    (
        "crates/sgf-core/src/session/save.rs",
        "megastructures::add_megastructure",
        "words the batch an add goes in",
    ),
    (
        "crates/sgf-core/src/session/save.rs",
        "megastructures::add_ring_world",
        "builds the op",
    ),
    (
        "crates/sgf-core/src/session/save.rs",
        "map::add_system",
        "asks the add's own check",
    ),
    (
        "crates/sgf-core/src/session/save.rs",
        "map::add_systems",
        "builds the op",
    ),
    (
        "crates/sgf-core/src/session/save.rs",
        "bodies::copy_bodies",
        "builds the op",
    ),
    (
        "crates/sgf-core/src/session/save.rs",
        "bodies::move_planet",
        "plans the move to check it",
    ),
    (
        "crates/sgf-core/src/session/save.rs",
        "map::wormhole_pair",
        "builds the op",
    ),
];

/// `source` without its comment lines and its whitespace.
fn squeezed(source: &str) -> String {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
        .flat_map(str::chars)
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// The name `path` starts with; `*` for a glob.
fn first_name(path: &str) -> &str {
    let end = path
        .find(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | '*'))
        .unwrap_or(path.len());
    &path[..end]
}

/// What a path goes on to after its `::`: the rest of it, or of each branch of a `{…}` group.
fn branches(rest: &str) -> Vec<&str> {
    let Some(group) = rest.strip_prefix('{') else {
        return vec![rest];
    };
    let mut depth = 0;
    let mut branches = vec![group];
    for (at, c) in group.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => break,
            '}' => depth -= 1,
            ',' if depth == 0 => branches.push(&group[at + 1..]),
            _ => {}
        }
    }
    branches.retain(|branch| !first_name(branch).is_empty());
    branches
}

/// The modules `rest` names, a path in `folder` of `format/save/write/`: a subject's folder is
/// looked into, so `map::{lanes, nebula}` names two.
fn modules_in(folder: &str, rest: &str) -> Vec<String> {
    let mut modules = Vec::new();
    for branch in branches(rest) {
        let name = first_name(branch);
        let module = format!("{folder}{name}");
        match branch[name.len()..].strip_prefix("::") {
            Some(rest) if repo().join(format!("{SAVE}write/{module}")).is_dir() => {
                modules.extend(modules_in(&format!("{module}/"), rest));
            }
            _ => modules.push(module.replace('/', "::")),
        }
    }
    modules
}

/// The modules of `format/save/write/` that `file` names in `source`; `self` or an empty name
/// when it names the folder itself.
fn save_writers(file: &str, source: &str) -> Vec<String> {
    let code = squeezed(source);
    let mut writers = Vec::new();
    for (at, _) in code.match_indices("save::") {
        let rest = &code[at + "save::".len()..];
        if let Some(rest) = rest.strip_prefix("write") {
            if let Some(rest) = rest.strip_prefix("::") {
                writers.extend(modules_in("", rest));
            } else if !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
                writers.push(String::new());
            }
        } else if branches(rest)
            .into_iter()
            .any(|to| first_name(to) == "write")
        {
            writers.push(String::new());
        }
    }
    if file.starts_with(SAVE) {
        let path = "super::write::";
        for (at, _) in code.match_indices(path) {
            writers.extend(modules_in("", &code[at + path.len()..]));
        }
    }
    writers
}

#[test]
fn only_a_write_imports_the_saves_writers() {
    let mut reading = Vec::new();
    let mut unlisted = Vec::new();
    let mut found = Vec::new();
    for file in files("crates/sgf-core/src", &[".rs"]) {
        // The save format's entry point hands each op to its writer.
        if file == format!("{SAVE}mod.rs") || file.starts_with(&format!("{SAVE}write/")) {
            continue;
        }
        for writer in save_writers(&file, &read(&file)) {
            if file.starts_with(&format!("{SAVE}read/")) {
                reading.push(format!("{file}: write::{writer}"));
            } else if WRITER_IMPORTS
                .iter()
                .any(|(listed, module, _)| *listed == file && *module == writer)
            {
                found.push((file.clone(), writer));
            } else {
                unlisted.push(format!("{file}: write::{writer}"));
            }
        }
    }
    let cleared: Vec<_> = WRITER_IMPORTS
        .iter()
        .filter(|(listed, module, _)| {
            !found
                .iter()
                .any(|(file, writer)| file == listed && writer == module)
        })
        .map(|(listed, module, _)| format!("{listed}: write::{module}"))
        .collect();
    assert!(
        reading.is_empty(),
        "Nothing in {SAVE}read/ imports a writer. Move what these read into read/:\n{}",
        reading.join("\n")
    );
    assert!(
        unlisted.is_empty(),
        "Code that only reads a save imports from {SAVE}read/, not write/. These import a \
         writer:\n{}",
        unlisted.join("\n")
    );
    assert!(
        cleared.is_empty(),
        "These imports are gone; delete their WRITER_IMPORTS lines: {cleared:?}"
    );
}

/// The backticked words of the "- Verbs." bullet in `docs/engineering-rules.md`.
fn op_verbs() -> Vec<String> {
    let rules = read("docs/engineering-rules.md");
    let bullet: String = rules
        .lines()
        .skip_while(|line| !line.starts_with("- Verbs."))
        .enumerate()
        .take_while(|(i, line)| *i == 0 || line.starts_with("  "))
        .map(|(_, line)| format!("{line} "))
        .collect();
    let verbs: Vec<String> = bullet
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    assert!(
        !verbs.is_empty(),
        "docs/engineering-rules.md has no \"- Verbs.\" bullet"
    );
    verbs
}

#[test]
fn every_op_is_named_with_a_verb_from_the_engineering_rules() {
    let verbs = op_verbs();
    let unnamed: Vec<_> = Op::VARIANTS
        .iter()
        .filter(|&&name| name != "Batch")
        .filter(|name| {
            !verbs.iter().any(|verb| {
                name.strip_prefix(verb)
                    .is_some_and(|subject| subject.starts_with(char::is_uppercase))
            })
        })
        .collect();
    assert!(
        unnamed.is_empty(),
        "crates/sgf-core/src/ops/op.rs: an op is a verb and a subject, and the verb is one of \
         {verbs:?} (docs/engineering-rules.md, \"Naming ops\"). These are not: {unnamed:?}"
    );
}

/// Whether `source` declares the module `name` as a file of its own.
fn declares(source: &str, name: &str) -> bool {
    let bare = format!("mod {name};");
    source.lines().map(str::trim).any(|line| {
        line == bare || (line.starts_with("pub") && line.ends_with(&format!(" {bare}")))
    })
}

/// Cargo runs a file under `tests/` only as a target or as a module of one, so an undeclared file
/// in a subfolder never runs. Each `tests/main.rs` answers for the files directly in `tests/`.
#[test]
fn every_test_file_in_a_subfolder_is_declared() {
    let all: Vec<String> = ["crates", "app/src-tauri/tests", "server", "workshop"]
        .iter()
        .flat_map(|dir| files(dir, &[".rs"]))
        .collect();
    let mut undeclared = Vec::new();
    for file in &all {
        if file.contains("/src/") {
            continue;
        }
        let Some((package, below)) = file.split_once("/tests/") else {
            continue;
        };
        let tests = format!("{package}/tests");
        let Some((folders, name)) = below.rsplit_once('/') else {
            continue;
        };
        // A `main.rs` one folder down is a target of its own.
        if name == "main.rs" && !folders.contains('/') {
            continue;
        }
        let mut module = format!("{tests}/{folders}");
        let mut declared_name = name.trim_end_matches(".rs").to_owned();
        if name == "mod.rs" {
            let (parent, folder) = module.rsplit_once('/').expect("under tests/");
            (module, declared_name) = (parent.to_owned(), folder.to_owned());
        }
        let declarers = [
            format!("{module}/mod.rs"),
            format!("{module}/main.rs"),
            format!("{module}.rs"),
        ];
        let declared = all.iter().any(|other| {
            let beside = module == tests
                && other
                    .rsplit_once('/')
                    .is_some_and(|(folder, _)| folder == tests);
            (beside || declarers.contains(other)) && declares(&read(other), &declared_name)
        });
        if !declared {
            undeclared.push(file.as_str());
        }
    }
    assert!(
        undeclared.is_empty(),
        "No module declares these test files, so they never run: {undeclared:?}"
    );
}

/// Paths in backticks that are meant as something other than a file of the repository: what a
/// build writes, and the files and folders of the game and the launcher.
const NOT_IN_THE_REPOSITORY: &[&str] = &[
    "app/node_modules/.vitest-cache",
    "latest.json",
    "releases/latest/download/latest.json",
    "steamapps/common/Stellaris",
    "mods_registry.json",
    "common/scripted_variables",
    "common/solar_system_initializers",
    "common/scripted_triggers",
    "map/setup_scenarios/*.txt",
    "gfx/models",
    "gfx/worldgfx",
    "gfx/models/effects/nomads.gfx",
];

/// The extensions that make a word without a slash a file name.
const SOURCE_EXTENSIONS: &[&str] = &[
    ".rs", ".ts", ".tsx", ".js", ".mjs", ".css", ".md", ".json", ".toml", ".yml", ".sh", ".desktop",
];

/// The documents for contributors.
fn contributor_documents() -> Vec<String> {
    let mut documents: Vec<String> = ["docs/adr", ".github"]
        .iter()
        .flat_map(|dir| files(dir, &[".md"]))
        .collect();
    documents.extend(
        ["app/src", "crates"]
            .iter()
            .flat_map(|dir| files(dir, &["README.md"])),
    );
    documents.extend(
        ["architecture", "engineering-rules", "maintaining"].map(|name| format!("docs/{name}.md")),
    );
    documents
}

/// Every file and folder of the repository, each with a leading slash and a folder with a
/// trailing one.
fn tree() -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![repo()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("a folder") {
            let path = entry.expect("a directory entry").path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(name, ".git" | ".claude" | "node_modules" | "target") {
                continue;
            }
            let relative = path.strip_prefix(repo()).expect("under the repository");
            let relative = relative.to_string_lossy().replace('\\', "/");
            if path.is_dir() {
                found.push(format!("/{relative}/"));
                pending.push(path);
            } else {
                found.push(format!("/{relative}"));
            }
        }
    }
    found
}

/// The words in backticks, outside fenced blocks, that read as a path.
fn paths_named(document: &str) -> Vec<String> {
    let mut fenced = false;
    let mut prose = String::new();
    for line in document.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            prose.push_str(line);
            prose.push('\n');
        }
    }
    prose
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|word| {
            !word.contains(|c: char| c.is_whitespace() || matches!(c, ':' | '<' | '=' | '$'))
                && (word.contains('/') || SOURCE_EXTENSIONS.iter().any(|end| word.ends_with(end)))
                && !SOURCE_EXTENSIONS.contains(word)
        })
        .map(str::to_owned)
        .collect()
}

/// Whether `name` is `pattern`, where each `*` in it stands for any run of characters.
fn matches_name(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((head, rest)) => name.strip_prefix(head).is_some_and(|tail| {
            tail.char_indices()
                .map(|(at, _)| at)
                .chain([tail.len()])
                .any(|at| matches_name(rest, &tail[at..]))
        }),
    }
}

/// Whether `entry` ends with `path`, name by name. A trailing slash asks for a folder.
fn ends_with_path(entry: &str, path: &str) -> bool {
    if path.ends_with('/') && !entry.ends_with('/') {
        return false;
    }
    let mut names = entry.trim_end_matches('/').rsplit('/');
    path.trim_end_matches('/')
        .rsplit('/')
        .take_while(|wanted| !matches!(*wanted, "." | ".."))
        .all(|wanted| names.next().is_some_and(|name| matches_name(wanted, name)))
}

/// The endings a module is imported without.
const MODULE_EXTENSIONS: &[&str] = &["", ".ts", ".tsx", ".rs"];

/// A path passes when some file or folder ends with it, because a document names a path from
/// whichever folder it is talking about. A module's path needs no extension.
#[test]
fn every_path_a_contributor_document_names_exists() {
    let tree = tree();
    let mut missing = Vec::new();
    let mut listed = Vec::new();
    for document in contributor_documents() {
        for path in paths_named(&read(&document)) {
            if NOT_IN_THE_REPOSITORY.contains(&path.as_str()) {
                listed.push(path);
            } else if !MODULE_EXTENSIONS.iter().any(|extension| {
                let file = format!("{path}{extension}");
                tree.iter().any(|entry| ends_with_path(entry, &file))
            }) {
                missing.push(format!("{document}: {path}"));
            }
        }
    }
    let unused: Vec<_> = NOT_IN_THE_REPOSITORY
        .iter()
        .filter(|path| !listed.iter().any(|seen| seen == *path))
        .collect();
    assert!(
        missing.is_empty(),
        "These documents name a path that doesn't exist:\n{}",
        missing.join("\n")
    );
    assert!(
        unused.is_empty(),
        "No document names these any more; delete them from NOT_IN_THE_REPOSITORY: {unused:?}"
    );
}
