//! Limits on the lines of a source file and the files of a folder. What is over one is listed
//! here with its size and why, and the listed size can only fall.

use std::collections::BTreeMap;

use crate::guards::{files, read};

const PRODUCTION_LINES: usize = 500;
const TEST_LINES: usize = 700;
/// Production files directly in one folder.
const FOLDER_FILES: usize = 30;
/// A recorded size is rounded up to the next step, so a small edit leaves the list alone.
const LINE_STEP: usize = 100;
const FILE_STEP: usize = 10;

/// Only for a file recorded at [`FIRST_DAY_LINES`] or less: growth since then needs its own reason.
const FIRST_DAY: &str = "Already over the limit when the limit was set.";
const FIRST_DAY_LINES: usize = 700;
const WHY: &str = "why it is one subject";

/// Each file or folder over its limit: its path, a folder's ending in `/`, its recorded size in
/// lines or files, and why it is that long.
const OVERSIZED: &[(&str, usize, &str)] = &[
    ("app/src-tauri/src/bug_report/mod.rs", 600, FIRST_DAY),
    (
        "app/src-tauri/src/commands/gamedata.rs",
        700,
        "To be split by subject: names and texts, art, and catalogues.",
    ),
    ("app/src-tauri/src/commands/session.rs", 600, FIRST_DAY),
    ("app/src-tauri/src/watch/mod.rs", 600, FIRST_DAY),
    ("app/src/App.css", 700, FIRST_DAY),
    (
        "app/src/lib/",
        90,
        "To be split by subject: the scenario, megastructure, empire and leader modules each move to a folder of their own.",
    ),
    (
        "app/src/lib/details/",
        60,
        "One system's and one body's details; the megastructure modules are to move to a folder of their own.",
    ),
    ("app/src/lib/details/bodiesEdit.ts", 600, FIRST_DAY),
    ("app/src/lib/details/labels.ts", 600, FIRST_DAY),
    (
        "app/src/lib/details/spawnFacts.ts",
        1000,
        "Words what a scenario leaves to chance; the star class odds and the deposit pools can each move out.",
    ),
    (
        "app/src/lib/megastructurePicks.ts",
        1100,
        "To be shrunk: what it works out about each megastructure type is to be read in Rust, leaving the dialog's list.",
    ),
    ("app/src/lib/openRows.ts", 700, FIRST_DAY),
    ("app/src/lib/shapes/arrange.ts", 600, FIRST_DAY),
    (
        "app/src/lib/shapes/placement.ts",
        900,
        "Places a shape's systems and lays its lanes; the lanes can move to a file of their own.",
    ),
    (
        "app/src/lib/shapes/specs.ts",
        1000,
        "One entry for each kind of shape with all that differs between them; each entry can move to a file of its own.",
    ),
    (
        "app/src/map/interaction/InteractionController.ts",
        600,
        FIRST_DAY,
    ),
    (
        "app/src/map/layers/",
        40,
        "The layers of the galaxy map, one file each, and the drawing helpers they share.",
    ),
    (
        "app/src/map/layers/HighlightsLayer.ts",
        700,
        "To be split: the rotate handle, the nebula ghost and the new system's preview move to layers/highlights/.",
    ),
    ("app/src/map/system/SystemInteraction.ts", 600, FIRST_DAY),
    (
        "app/src/map/system/context.ts",
        800,
        "Builds what the system view draws; the exits, handles and wormholes can move out.",
    ),
    (
        "app/src/map/system/layers/HighlightLayer.ts",
        600,
        "To be split: the class that draws the walk marks moves to a file of its own.",
    ),
    (
        "app/src/map/system/layers/LabelsLayer.ts",
        700,
        "To be split: the wormholes' labels move to a file of their own, as the structures' labels did.",
    ),
    (
        "app/src/map/system/structures.ts",
        600,
        "To be split into a file for each kind it builds: megastructures, starbases, ambient objects and fleets.",
    ),
    (
        "app/src/panels/",
        60,
        "The components and hooks that several panels share; the form fields are to move to a folder of their own.",
    ),
    (
        "app/src/panels/chrome/",
        40,
        "To be split by subject: the tools, the layers and the notices each move to a folder of their own.",
    ),
    (
        "app/src/panels/chrome/ShapeOptions.tsx",
        800,
        "The Shape tool's whole panel; its sections can each move to a file of their own.",
    ),
    (
        "app/src/panels/chrome/chrome.css",
        1300,
        "To be split: the styles of the tool options, the layers and the notices each move to a sheet of their own.",
    ),
    ("app/src/panels/file/OpenDetails.tsx", 600, FIRST_DAY),
    (
        "app/src/panels/file/open.css",
        900,
        "The styles of opening a file, from the launch screen to the choices made on the way; the export report's can move out.",
    ),
    (
        "app/src/panels/inspector/entity/",
        100,
        "To be split by subject: bodies, empires, leaders, megastructures and the pickers each move to a folder of their own.",
    ),
    (
        "app/src/panels/inspector/entity/entity.css",
        1000,
        "To be split into a sheet for each subject's pages.",
    ),
    (
        "app/src/panels/inspector/galaxy/PrepareSection.tsx",
        600,
        FIRST_DAY,
    ),
    (
        "app/src/panels/inspector/inspector.css",
        1200,
        "To be split: the resource and flag styles move beside their components.",
    ),
    (
        "app/src/panels/inspector/selection/BodySelectionFields.tsx",
        600,
        FIRST_DAY,
    ),
    (
        "app/src/panels/overlays/overlays.css",
        1000,
        "To be split: the styles of the add dialogs move with them to a folder of their own.",
    ),
    (
        "app/src/panels/panels.css",
        1200,
        "To be split: the script colours, the game's text colours and the field styles move out.",
    ),
    (
        "app/src/store/",
        120,
        "To be split by subject into folders, leaving at the root the stores that every layer reads.",
    ),
    (
        "app/src/store/bindStores.ts",
        900,
        "To be split by what follows: the session, the map, the inspector and the tools.",
    ),
    (
        "app/src/store/editorStore.ts",
        800,
        "To be split: each edit becomes a plain function, leaving the selection, hover and history in the store.",
    ),
    (
        "app/src/store/entityStore.ts",
        800,
        "To be shrunk: its caches become one cache type and a table with a row for each kind of read.",
    ),
    (
        "app/src/store/fileSessionStore.ts",
        800,
        "One subject: the open document, from opening it through the questions a save asks.",
    ),
    ("app/src/store/galaxyStore.ts", 600, FIRST_DAY),
    (
        "app/src/store/gameDataStore.ts",
        900,
        "To be split: the registries and their reads become a table of their own.",
    ),
    (
        "app/src/store/inspectorStore.ts",
        900,
        "The page stack and a table of what each kind of page does; the table can move out.",
    ),
    ("app/src/store/mapChromeStore.ts", 600, FIRST_DAY),
    ("app/src/store/symmetricEdits.ts", 600, FIRST_DAY),
    (
        "app/src/store/toolStore.shape.ts",
        900,
        "To be split: reading the remembered settings can move to lib/shapes, leaving the tool's slice.",
    ),
    (
        "app/src/test/builders.ts",
        1300,
        "To be split into a file for each subject, all re-exported from here so that no test changes its import.",
    ),
    (
        "crates/sgf-cli/src/cli.rs",
        600,
        "The command line's arguments: every command, what it takes and how each value is read.",
    ),
    (
        "crates/sgf-core/src/archive.rs",
        1100,
        "To be split into archive/: reading, writing, the meta member and the galaxy settings.",
    ),
    ("crates/sgf-core/src/archive/replace.rs", 700, FIRST_DAY),
    ("crates/sgf-core/src/backup.rs", 700, FIRST_DAY),
    ("crates/sgf-core/src/cst.rs", 600, FIRST_DAY),
    ("crates/sgf-core/src/document.rs", 700, FIRST_DAY),
    ("crates/sgf-core/src/emit/system.rs", 700, FIRST_DAY),
    ("crates/sgf-core/src/format/save/alloc.rs", 600, FIRST_DAY),
    (
        "crates/sgf-core/src/format/save/details/extract.rs",
        800,
        "Reads what the save's tables say about one system; split it by table if it grows.",
    ),
    (
        "crates/sgf-core/src/format/save/mod.rs",
        1100,
        "To be split: the version checks and the entity lookups can move out, leaving the format's own methods.",
    ),
    (
        "crates/sgf-core/src/format/save/write/",
        100,
        "To be split by subject: the map, bodies, megastructures, empires, leaders and fleets.",
    ),
    (
        "crates/sgf-core/src/format/save/write/add_body.rs",
        800,
        "Writes a planet and its moons and takes them out again; the checks and the names can move out.",
    ),
    (
        "crates/sgf-core/src/format/save/write/add_megastructure.rs",
        700,
        "Writes one structure and takes it out again; connecting its gateway or relay can move out.",
    ),
    (
        "crates/sgf-core/src/format/save/write/add_ring_world.rs",
        700,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/add_system.rs",
        800,
        "Writes one new system; the checks of what was asked for can move out.",
    ),
    (
        "crates/sgf-core/src/format/save/write/delete_system.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/megastructure_links.rs",
        700,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/move_planet.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/place.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/precursor.rs",
        700,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/remove_planet.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/remove_system.rs",
        700,
        "Takes out what adding a system wrote; giving the later systems their new ids can move out.",
    ),
    (
        "crates/sgf-core/src/format/save/write/restore.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/save/write/system_owner.rs",
        800,
        "One edit; what an empire holds in the system can move out, leaving the plan of the change.",
    ),
    (
        "crates/sgf-core/src/format/save/write/teardown.rs",
        700,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/format/scenario/index.rs",
        700,
        FIRST_DAY,
    ),
    ("crates/sgf-core/src/format/scenario/mod.rs", 700, FIRST_DAY),
    (
        "crates/sgf-core/src/format/scenario/paint.rs",
        600,
        FIRST_DAY,
    ),
    ("crates/sgf-core/src/keys.rs", 600, FIRST_DAY),
    (
        "crates/sgf-core/src/keys/paths.rs",
        1000,
        "A table with a row for each path in a save that the editor reads or writes.",
    ),
    ("crates/sgf-core/src/library.rs", 600, FIRST_DAY),
    ("crates/sgf-core/src/message.rs", 600, FIRST_DAY),
    (
        "crates/sgf-core/src/ops/edit.rs",
        700,
        "Edits the text of one entry, with its unit tests; what tells a statement's lines apart can move out.",
    ),
    (
        "crates/sgf-core/src/ops/error.rs",
        1200,
        "One enum of refusals with their messages; those of megastructures are to move out, and variants that no caller handles differently are to be merged.",
    ),
    (
        "crates/sgf-core/src/ops/op.rs",
        1900,
        "One enum with a variant for each op and its docs; what each op reaches is to move to ops/reach.rs.",
    ),
    (
        "crates/sgf-core/src/ops/payload.rs",
        1400,
        "To be split by subject: the map, bodies, megastructures, empires, leaders and what an inverse carries back.",
    ),
    ("crates/sgf-core/src/overlay.rs", 600, FIRST_DAY),
    ("crates/sgf-core/src/prepare/mod.rs", 600, FIRST_DAY),
    (
        "crates/sgf-core/src/projections/galaxy/mod.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-core/src/scan.rs",
        800,
        "One scanner and the index it builds, with its unit tests.",
    ),
    ("crates/sgf-core/src/search.rs", 600, FIRST_DAY),
    ("crates/sgf-core/src/validate/mod.rs", 600, FIRST_DAY),
    (
        "crates/sgf-core/src/validate/references/read.rs",
        800,
        "Reads what the reference rules need, table by table.",
    ),
    (
        "crates/sgf-core/src/validate/references/rules.rs",
        900,
        "One function for each reference rule.",
    ),
    (
        "crates/sgf-core/src/views.rs",
        1000,
        "To be split into views/ by subject: capabilities, search, edit results, planet moves and errors.",
    ),
    (
        "crates/sgf-core/src/views/details.rs",
        1100,
        "To be split: the types for what a scenario leaves to chance move to views/spawn.rs.",
    ),
    (
        "crates/sgf-gamedata/src/",
        60,
        "To be split by subject: empires, initializers, generating, choices and construction.",
    ),
    ("crates/sgf-gamedata/src/body_effects.rs", 700, FIRST_DAY),
    ("crates/sgf-gamedata/src/condition.rs", 600, FIRST_DAY),
    (
        "crates/sgf-gamedata/src/construction.rs",
        1100,
        "One subject: what a type's construction does, as types, the reader of its scripts and the summaries of what it found.",
    ),
    (
        "crates/sgf-gamedata/src/construction/layout.rs",
        1500,
        "To be split into three: the run through the build chain, the planets it spawns and the rows it spawns.",
    ),
    (
        "crates/sgf-gamedata/src/details.rs",
        1200,
        "A scenario system's details; the example roll and the counts can move out.",
    ),
    ("crates/sgf-gamedata/src/flag_catalogue.rs", 600, FIRST_DAY),
    (
        "crates/sgf-gamedata/src/generate/megastructure.rs",
        1100,
        "The ops that add a structure; what fits at a spot can move out.",
    ),
    (
        "crates/sgf-gamedata/src/generate/mod.rs",
        1400,
        "To be split: the class picks, the roller and the deposits each move out.",
    ),
    (
        "crates/sgf-gamedata/src/generate/save.rs",
        800,
        "Rolls for a save; the types that say what to roll can move out.",
    ),
    (
        "crates/sgf-gamedata/src/initializers.rs",
        1100,
        "Reads the system initializers; the handling of inline scripts can move out.",
    ),
    ("crates/sgf-gamedata/src/install/layers.rs", 600, FIRST_DAY),
    ("crates/sgf-gamedata/src/install/mods.rs", 600, FIRST_DAY),
    (
        "crates/sgf-gamedata/src/install/script.rs",
        900,
        "Reads folders of definitions; the script maths can move out.",
    ),
    (
        "crates/sgf-gamedata/src/layouts.rs",
        1000,
        "The rules on which layouts can be built; the clusters and what a save says about DLC can move out.",
    ),
    (
        "crates/sgf-gamedata/src/lib.rs",
        800,
        "GameData, its errors and its load; the load can move out.",
    ),
    (
        "crates/sgf-gamedata/src/loc/localisation.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-gamedata/src/paragons/read.rs",
        1700,
        "To be split into three: the data types, the finder and the reader of one event.",
    ),
    ("crates/sgf-gamedata/src/pre_ftl.rs", 600, FIRST_DAY),
    (
        "crates/sgf-gamedata/src/precursor_intros.rs",
        900,
        "What a precursor's intro leaves on an empire; the reader of its effects can move out.",
    ),
    (
        "crates/sgf-gamedata/src/registries/",
        60,
        "One file for each of the game's registries, and the few that resolve them.",
    ),
    (
        "crates/sgf-gamedata/src/registries/megastructure_families.rs",
        800,
        "One subject: how the megastructure types link once every one is read.",
    ),
    (
        "crates/sgf-gamedata/src/registries/megastructures.rs",
        800,
        "One registry: the megastructure definitions and how each is read.",
    ),
    ("crates/sgf-gamedata/src/reload.rs", 600, FIRST_DAY),
    ("crates/sgf-gamedata/src/report.rs", 600, FIRST_DAY),
    (
        "crates/sgf-gamedata/src/scripts/claims.rs",
        800,
        "One walk of the events of a new game, and what it finds them giving away.",
    ),
    (
        "crates/sgf-gamedata/src/scripts/index.rs",
        800,
        "The index of what each script names; the reading of created countries can move out.",
    ),
    ("crates/sgf-gamedata/src/scripts/scan.rs", 700, FIRST_DAY),
    (
        "crates/sgf-gamedata/src/spawn_rolls.rs",
        1000,
        "One subject: what the game can roll for each body of a scenario system.",
    ),
    ("crates/sgf-gamedata/src/stated.rs", 700, FIRST_DAY),
    ("crates/sgf-gamedata/src/structures.rs", 600, FIRST_DAY),
    ("crates/sgf-gamedata/src/summary.rs", 700, FIRST_DAY),
    (
        "crates/sgf-gamedata/src/textures/mod.rs",
        800,
        "Plans, bakes and caches the textures; the disk cache can move out.",
    ),
    (
        "crates/sgf-gamedata/src/textures/model/assets.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-gamedata/src/textures/model/mod.rs",
        800,
        "One kind of texture: a model, from its key to its picture.",
    ),
    (
        "crates/sgf-gamedata/src/textures/model/raster.rs",
        600,
        FIRST_DAY,
    ),
    (
        "crates/sgf-gamedata/src/views/trait_effects.rs",
        1000,
        "To be split: judging whom a trait reaches is to move beside the trait effects registry.",
    ),
    ("server/reports/src/state.rs", 700, FIRST_DAY),
    ("workshop/uploader/src/changelog.rs", 600, FIRST_DAY),
    ("workshop/uploader/src/commands.rs", 700, FIRST_DAY),
];

fn is_test_file(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    if file.ends_with(".rs") {
        return file.contains("/tests/") || name == "tests.rs";
    }
    file.starts_with("app/src/test/")
        || file.contains("/__mocks__/")
        || file.contains("/fixtures/")
        || name.contains(".test.")
        || name.to_lowercase().contains("fixture")
}

struct Measured {
    size: usize,
    limit: usize,
    step: usize,
    unit: &'static str,
}

impl Measured {
    fn rounded(&self) -> usize {
        self.size.div_ceil(self.step) * self.step
    }
}

/// Every source file by its lines, and every folder by the production files directly in it.
fn measure() -> BTreeMap<String, Measured> {
    let mut measured = BTreeMap::new();
    let mut folders: BTreeMap<String, usize> = BTreeMap::new();
    for dir in ["crates", "app/src", "app/src-tauri", "workshop", "server"] {
        for file in files(dir, &[".rs", ".ts", ".tsx", ".css"]) {
            if file.contains("/locales/") || file.contains("/snapshots/") {
                continue;
            }
            let test = is_test_file(&file);
            if !test {
                let (folder, _) = file.rsplit_once('/').expect("under a source folder");
                *folders.entry(format!("{folder}/")).or_default() += 1;
            }
            let lines = Measured {
                size: read(&file).lines().count(),
                limit: if test { TEST_LINES } else { PRODUCTION_LINES },
                step: LINE_STEP,
                unit: "lines",
            };
            measured.insert(file, lines);
        }
    }
    for (folder, size) in folders {
        let count = Measured {
            size,
            limit: FOLDER_FILES,
            step: FILE_STEP,
            unit: "production files",
        };
        measured.insert(folder, count);
    }
    measured
}

/// A line of [`OVERSIZED`], as it is pasted.
fn entry(path: &str, size: usize, why: &str) -> String {
    let why = if why == FIRST_DAY {
        "FIRST_DAY".to_owned()
    } else {
        format!("{why:?}")
    };
    format!("    ({path:?}, {size}, {why}),")
}

fn unlisted(path: &str, m: &Measured) -> String {
    let Measured {
        size, limit, unit, ..
    } = m;
    if is_test_file(path) {
        return format!(
            "`{path}` has {size} {unit} and the limit for a test file is {limit}. Split it by what \
             it tests."
        );
    }
    let advice = if path.ends_with('/') {
        "If it holds two subjects, move one into a folder of its own."
    } else {
        "If it holds two subjects, move one out under its own name, as `paragons/looks.rs` was \
         taken out of `paragons.rs`."
    };
    format!(
        "`{path}` has {size} {unit} and the limit is {limit}. {advice} If it holds one, add a \
         line to the list with a reason of one sentence. Don't cut it to get under the number: \
         two files that are always read together are worse than one long one.\n{}",
        entry(path, m.rounded(), WHY)
    )
}

#[test]
fn files_and_folders_stay_within_their_limits() {
    let measured = measure();
    let mut problems = Vec::new();
    for (path, m) in &measured {
        if m.size > m.limit && !OVERSIZED.iter().any(|(listed, ..)| listed == path) {
            problems.push(unlisted(path, m));
        }
    }
    for &(path, recorded, why) in OVERSIZED {
        match measured.get(path) {
            Some(m) if m.size > recorded => problems.push(format!(
                "`{path}` has {} {} and its line records {recorded}. Move something out under \
                 its own name, or raise the number and say why in the reason.\n{}",
                m.size,
                m.unit,
                entry(path, m.rounded(), if why == FIRST_DAY { WHY } else { why })
            )),
            Some(_) if why == FIRST_DAY && recorded > FIRST_DAY_LINES => problems.push(format!(
                "`{path}` records {recorded}, and FIRST_DAY is only for {FIRST_DAY_LINES} lines or \
                 less. Give it a reason of its own."
            )),
            Some(m) if m.size > m.limit && m.rounded() < recorded => problems.push(format!(
                "`{path}` is down to {} {}. Lower its line to:\n{}",
                m.size,
                m.unit,
                entry(path, m.rounded(), why)
            )),
            Some(m) if m.size > m.limit => {}
            _ => problems.push(format!(
                "`{path}` is within its limit or gone. Delete its line."
            )),
        }
    }
    assert!(
        problems.is_empty(),
        "crates/sgf-core/tests/sizes.rs, OVERSIZED:\n\n{}",
        problems.join("\n\n")
    );
}
