//! The clap surface: `Cli`, `Command` and every subcommand's arguments.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use sgf_core::prepare::{PrepareChoice, PreparePreset, PrepareRow, RowChoice};
use sgf_gamedata::LoadOptions;

#[derive(Parser)]
#[command(name = "sgf", version = sgf_core::VERSION, about = "Stellaris Galaxy Forge")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Where an editing command writes; in place, backing up the original, when absent.
#[derive(Args)]
pub struct OutArg {
    /// Write here instead of in place (in place backs up the original).
    #[arg(short = 'o', long = "out")]
    pub path: Option<PathBuf>,
}

/// Which Stellaris install the command reads its definitions from.
#[derive(Args)]
pub struct InstallArg {
    /// Game root, instead of searching the Steam libraries.
    #[arg(long = "install", id = "install")]
    pub path: Option<PathBuf>,
    /// Read vanilla only, ignoring the enabled mods.
    #[arg(long)]
    pub no_mods: bool,
}

impl InstallArg {
    pub fn options(&self) -> LoadOptions {
        LoadOptions {
            install: self.path.clone(),
            mods: !self.no_mods,
            ..LoadOptions::default()
        }
    }
}

/// `3,7,9` as the system ids of one waystation network.
fn waystation_network(text: &str) -> Result<Vec<u32>, String> {
    text.split(',')
        .map(|id| {
            id.trim()
                .parse()
                .map_err(|_| format!("{id:?} is not a system id"))
        })
        .collect()
}

// One is parsed for each run, so its size costs nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
pub enum Command {
    /// Print the save header, section sizes and entity counts.
    Inspect {
        sav: PathBuf,
        /// Also summarise the galaxy: systems, lanes, components, nebulae, bypasses.
        #[arg(long)]
        galaxy: bool,
    },
    /// Check a save or scenario and print every issue; exits 1 if any is an error.
    Validate { doc: PathBuf },
    /// Check that a save is sound: it writes back byte for byte, `validate` finds no error and
    /// its cross-references hold. What of it is in a shape the editor doesn't know, such as a
    /// key it reads and the save lacks, is listed too.
    ///
    /// Exits 0 when it is, warnings allowed, 1 on a failed round trip or an error, and 2 when
    /// a file can't be read as a save.
    Check {
        sav: PathBuf,
        /// Report only the findings this save, such as the one before an edit, doesn't have.
        #[arg(long, value_name = "ORIGINAL")]
        against: Option<PathBuf>,
        /// Print the report as JSON, each issue as the app gets it.
        #[arg(long)]
        json: bool,
    },
    /// List the backups of a save or scenario, newest first: when each was replaced, the
    /// in-game date, the size and whether it is protected from being deleted.
    Backups { doc: PathBuf },
    /// Put a backup of a save or scenario back in its place. The file there becomes a backup
    /// first, so restoring that one undoes it.
    Restore {
        doc: PathBuf,
        /// The backup, by the file name `sgf backups` prints or by its path.
        backup: PathBuf,
    },
    /// Print a system's planets, deposits, starbase and fleet presence, and exit 1 if it is
    /// unknown. Without an id, print one line per system that has anything to show.
    Details { sav: PathBuf, id: Option<u32> },
    /// Write the save's galaxy as a static galaxy scenario script; the save is untouched.
    ExportScenario {
        sav: PathBuf,
        out: PathBuf,
        /// The scenario's `name`; the output file's stem by default.
        #[arg(long)]
        name: Option<String>,
        #[command(flatten)]
        install: InstallArg,
        /// Localise system names from the install instead of writing the save's own keys.
        #[arg(long)]
        gamedata: bool,
        /// Whose conventions the scenario follows; `paint-a-galaxy` needs that mod.
        #[arg(long, value_enum, default_value_t = Profile::Plain)]
        profile: Profile,
    },
    /// Write an empty static galaxy scenario script to start from.
    NewScenario {
        name: String,
        out: PathBuf,
        /// The galactic core's radius, written as `core_radius`.
        #[arg(long, default_value_t = 0.0)]
        core_radius: f64,
        /// Whose conventions the scenario follows; `paint-a-galaxy` needs that mod.
        #[arg(long, value_enum, default_value_t = Profile::Plain)]
        profile: Profile,
    },
    /// Print every place in a save that names something by its id, with how many ids it holds,
    /// how many of them are gone, and what an edit does with them.
    Links { sav: PathBuf },
    /// Print every key path of a save with its count, or the paths it adds to and drops
    /// from other saves.
    Shape {
        sav: PathBuf,
        /// Compare with this save, and repeat to compare with several: the paths none of them
        /// has are added, the ones all of them have that `sav` lacks are removed. Only the
        /// highest path of a new or missing block is listed.
        #[arg(long, value_name = "OTHER")]
        diff: Vec<PathBuf>,
        /// List the numbers that read as a day or an hour between 2200.01.01 and the save's
        /// date, and whether changing the date moves them.
        #[arg(long, conflicts_with = "diff")]
        dates: bool,
        /// Only these top-level sections, comma-separated.
        #[arg(long, value_delimiter = ',')]
        section: Vec<String>,
    },
    /// Load a save and write it out unchanged.
    Roundtrip {
        input: PathBuf,
        output: PathBuf,
        /// Re-read the output and assert gamestate and meta are byte-identical to the input.
        #[arg(long)]
        check: bool,
    },
    /// Apply the edits that files hold to a save or scenario, in the order given, then save.
    ///
    /// Each file holds one op as JSON, such as {"type":"MoveSystem","system":0,"x":-150,"y":60},
    /// or a {"type":"Batch","description":{"key":"ops.added","args":{"what":"..."}},"ops":[...]}
    /// of several that apply as one, its description a key of app/src/locales/en/ops.json. A
    /// refused op names its file and writes nothing. What an op needs from the install and the
    /// file leaves out, such as what deleting a megastructure takes back, is filled in as the
    /// app fills it in, and what the file gives is kept. Only the rules of the two classes of a
    /// SetBodyClass always come from the install, and a SetMegastructureType with its own kinds
    /// goes whole as the file gives it. Without an install every op does. An op that takes values
    /// from the install has to come first in its batch, or stand in a file of its own.
    #[command(verbatim_doc_comment)]
    Apply {
        sav: PathBuf,
        #[arg(required = true, value_name = "EDIT")]
        edits: Vec<PathBuf>,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// Add a nebula to a save or scenario.
    Nebula {
        #[command(subcommand)]
        command: NebulaCommand,
    },
    /// Change a save planet's class, such as to `pc_ocean`, with the rules the install gives
    /// each class.
    PlanetClass {
        sav: PathBuf,
        planet: u32,
        /// The new class, as `common/planet_classes` names it.
        class: String,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// Move a save's pre-FTL country to another age, such as `bronze_age`, with the government,
    /// flag and deposits the install's scripts give that age.
    PreFtlAge {
        sav: PathBuf,
        country: u32,
        /// The age, as `common/technology_ages` names it.
        age: String,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// Remove a pre-FTL country and its colony from a Stellaris 4.x save. Its planet stays as it
    /// is, or --tomb-world leaves it as a civilisation that destroys itself does.
    RemovePreFtl {
        sav: PathBuf,
        country: u32,
        #[arg(long)]
        tomb_world: bool,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// Roll a star system from the install's rules and add it to a Stellaris 4.x save:
    ///   sgf add-system game.sav --seed 7 --at -310,-95 --lane 169 -o out.sav
    /// --star-class sc_g rolls it around that star, or --layout trappist_initializer builds
    /// that layout (`sgf special-layouts` lists the special ones), with the anomalies and dig
    /// sites its script plants as the app writes them; --no-extras leaves those out, and the
    /// planet flags and event targets it saves are written either way. --then-reroll 8 rolls it
    /// again from seed 8, keeping its name, position and lanes. --print-spec prints the
    /// system as JSON, which an `AddSystemFromSpec` edit file for `sgf apply` holds as its
    /// `spec`. --cluster junk_ratlings adds a Special menu cluster instead, its home at --at
    /// and joined by --lane, and its other systems placed from the seed, with the lanes
    /// between them, as one edit. --arrangement binary_init_02 --stars pc_black_hole,pc_t_star
    /// builds a binary or trinary of those stars, filed under the class the builder's rule
    /// gives or --filed-as; --random-binary and --random-trinary roll one of the game's.
    /// --file reach.json adds the system `sgf save-system` wrote there and rolls nothing.
    #[command(verbatim_doc_comment)]
    AddSystem {
        sav: PathBuf,
        /// Remove this system again before saving if this command added it, as the app
        /// deletes a system added in the same session; the systems added after it take the
        /// ids below. Repeat for more; the file's own systems among them are left alone.
        #[arg(long, value_name = "ID")]
        then_remove: Vec<u32>,
        /// What the system is rolled from; the same seed gives the same system.
        #[arg(long, required_unless_present = "file")]
        seed: Option<u64>,
        /// Add the system this file holds, as `sgf save-system` wrote it, in place of a rolled
        /// one, named as it was unless --name is given.
        #[arg(
            long,
            conflicts_with_all = [
                "seed", "star_class", "layout", "cluster", "no_extras", "print_spec",
                "then_reroll", "keep_special", "arrangement", "stars", "filed_as", "no_planets",
                "random_binary", "random_trinary",
            ]
        )]
        file: Option<PathBuf>,
        /// Where the system stands, as `X,Y`.
        #[arg(long, value_parser = point, allow_hyphen_values = true)]
        at: (f64, f64),
        /// A system the new one is joined to by a hyperlane; repeatable.
        #[arg(long = "lane")]
        lanes: Vec<u32>,
        /// The system's name; one left in the save's pool of star names otherwise, or one of
        /// the install's star names no system of the save holds.
        #[arg(long)]
        name: Option<String>,
        /// The system's star class (`sc_g`), drawn among the layouts that make it.
        #[arg(long, conflicts_with = "layout")]
        star_class: Option<String>,
        /// The initializer to build the system from, plain or special.
        #[arg(long, group = "special")]
        layout: Option<String>,
        /// The Special menu cluster to add (`junk_ratlings`, `legendary_leader`), its home
        /// at --at.
        #[arg(
            long,
            group = "special",
            conflicts_with_all = ["star_class", "name", "print_spec", "then_reroll"]
        )]
        cluster: Option<String>,
        /// With --layout or --cluster, leave out the anomalies, dig sites and megastructures
        /// the layouts' scripts make.
        #[arg(long, requires = "special")]
        no_extras: bool,
        /// Print the spec as JSON and write nothing, so it takes no --then-remove or
        /// --then-reroll.
        #[arg(long, conflicts_with_all = ["then_remove", "then_reroll"])]
        print_spec: bool,
        /// Roll the system again from this seed before saving, around --star-class when
        /// given, keeping its name, position and lanes.
        #[arg(long, value_name = "SEED")]
        then_reroll: Option<u64>,
        /// On --then-reroll, build a system of a Special menu layout from that layout again.
        #[arg(long, requires = "then_reroll")]
        keep_special: bool,
        /// A plain layout of several stars (`binary_init_02`) to build the system in, its star
        /// slots taking --stars.
        #[arg(long, requires = "stars", conflicts_with_all = ["star_class", "special"])]
        arrangement: Option<String>,
        /// The planet class of each star of --arrangement, in its order:
        /// `pc_black_hole,pc_t_star`.
        #[arg(long, value_delimiter = ',', requires = "arrangement")]
        stars: Vec<String>,
        /// The star class to file the --stars system under, in place of the one the rule gives.
        #[arg(long, requires = "arrangement")]
        filed_as: Option<String>,
        /// Build the --stars system with its stars alone: no planets, moons or belts.
        #[arg(long, requires = "arrangement")]
        no_planets: bool,
        /// Roll a binary, drawn among the plain layouts of two stars at their odds.
        #[arg(
            long,
            conflicts_with_all = ["star_class", "special", "arrangement", "random_trinary"]
        )]
        random_binary: bool,
        /// Roll a trinary, drawn among the plain layouts of three stars at their odds.
        #[arg(long, conflicts_with_all = ["star_class", "special", "arrangement"])]
        random_trinary: bool,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// Write a system of a Stellaris 4.x save to a file of its own, which `sgf add-system --file`
    /// adds to any save: its stars, planets, moons and belts, without its colonies, starbases,
    /// fleets, megastructures and the like, which are listed:
    ///   sgf save-system game.sav --system 123 -o reach.json
    #[command(verbatim_doc_comment)]
    SaveSystem {
        sav: PathBuf,
        #[arg(long, value_name = "ID")]
        system: u32,
        /// The file to write; one already there is replaced.
        #[arg(short, long)]
        out: PathBuf,
        #[command(flatten)]
        install: InstallArg,
    },
    /// Roll a planet, or a moon of --moon-of, from the install's rules and add it to a system
    /// of a Stellaris 4.x save, --radius from what it orbits at --angle degrees. Its deposits
    /// are drawn, and so are the --class and --size left out:
    ///   sgf add-body game.sav 408 --moon-of 138 --radius 15 --angle 90 --seed 7
    #[command(verbatim_doc_comment)]
    AddBody {
        sav: PathBuf,
        system: u32,
        /// A planet class (`pc_desert`); drawn at the body's orbit when not given.
        #[arg(long)]
        class: Option<String>,
        /// Drawn from the class's range when not given.
        #[arg(long)]
        size: Option<u32>,
        /// The planet a new moon orbits.
        #[arg(long)]
        moon_of: Option<u32>,
        #[arg(long)]
        radius: f64,
        #[arg(long, allow_negative_numbers = true)]
        angle: f64,
        /// A name written as typed; the next free numeral or letter otherwise.
        #[arg(long)]
        name: Option<String>,
        /// What the body is rolled from; the same seed gives the same body.
        #[arg(long)]
        seed: u64,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// Add a finished megastructure of type KIND to a system of a Stellaris 4.x save, as the
    /// app adds one: on or around --body, beside --body at --at, or at its own point --at as
    /// `X,Y` about the star. It goes to the system's owner with what its build chain adds
    /// there, and changes its planet's class or size as the build does, unless --keep-planet:
    ///   sgf add-megastructure game.sav 169 think_tank_3 --body 6
    #[command(verbatim_doc_comment)]
    AddMegastructure {
        sav: PathBuf,
        system: u32,
        kind: String,
        /// The body it stands on or around, or beside with --at.
        #[arg(long, required_unless_present = "at")]
        body: Option<u32>,
        /// Its own point about the star, as `X,Y`.
        #[arg(long, value_parser = point, allow_hyphen_values = true)]
        at: Option<(f64, f64)>,
        /// Leave the planet's class and size as they are.
        #[arg(long)]
        keep_planet: bool,
        /// Leave the planet's moons where they are.
        #[arg(long)]
        keep_moons: bool,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// Copy save planets, each with its moons, and paste the copies as new bodies into
    /// system --to: one at --at when given as `RADIUS,ANGLE`, else each on the next free
    /// orbit past the system's reach. --from copies them from another save:
    ///   sgf copy-planet game.sav --body 99,402 --to 216 -o out.sav
    #[command(verbatim_doc_comment)]
    CopyPlanet {
        sav: PathBuf,
        /// The bodies to copy, comma-separated.
        #[arg(long = "body", value_delimiter = ',', required = true)]
        bodies: Vec<u32>,
        /// The system the copies go into.
        #[arg(long)]
        to: u32,
        /// Where a single copy goes, as `RADIUS,ANGLE` about the system's centre.
        #[arg(long, value_parser = point, allow_hyphen_values = true)]
        at: Option<(f64, f64)>,
        /// The save the bodies are copied from, instead of `sav`.
        #[arg(long)]
        from: Option<PathBuf>,
        #[command(flatten)]
        out: OutArg,
    },
    /// Write a synthetic Stellaris-shaped save with N systems, for stress-testing.
    Synth {
        #[arg(long)]
        systems: u32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// One waystation network, as system ids (`--waystations 3,7,9`); repeatable.
        #[arg(long, value_parser = waystation_network)]
        waystations: Vec<Vec<u32>>,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Find the Stellaris install and active mods; summarise what was read from them.
    Gamedata {
        #[command(flatten)]
        install: InstallArg,
        /// Localisation language folder.
        #[arg(long, default_value = "english")]
        lang: String,
        /// Instead of the summary, list what the install and mods define that the editor
        /// cannot show: planet classes with no name, disc or size, star classes with no map
        /// icon or with other than one star body, and the diagnostics by kind.
        #[arg(long)]
        report: bool,
        /// Rows --report prints per list, 20 unless given; 0 prints them all.
        #[arg(long, requires = "report")]
        limit: Option<usize>,
    },
    /// List the special systems of a save (leviathans, enclaves, landmarks …).
    Special {
        sav: PathBuf,
        #[command(flatten)]
        install: InstallArg,
        /// Classify from the save's flags alone, without reading the install.
        #[arg(long)]
        no_gamedata: bool,
    },
    /// Prepare a scenario for a new game: sort its systems into rows from the install's
    /// initializers, then write a preset's choices as one edit and save:
    ///   sgf prepare map.txt --preset fresh --row system_names=game_names -o new.txt
    /// --row sets one row's choice over the preset's; repeat it for more rows.
    #[command(verbatim_doc_comment)]
    Prepare {
        scenario: PathBuf,
        #[arg(long, value_parser = preset)]
        preset: PreparePreset,
        /// One row's choice, as `<row>=<choice>`; repeatable.
        #[arg(long = "row", value_parser = row_choice, value_name = "ROW=CHOICE")]
        rows: Vec<RowChoice>,
        /// What every draw takes: the layouts Plain system picks on a plain scenario, and
        /// the new seats and zones; the same seed gives the same edit.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Let the game roll the systems within two jumps of a seat too, instead of
        /// giving them Plain system.
        #[arg(long)]
        roll_around_seats: bool,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
    /// List the special layouts a system can be generated from, with how many systems of
    /// the save already have each.
    SpecialLayouts {
        sav: PathBuf,
        #[command(flatten)]
        install: InstallArg,
    },
    /// Decode a game texture by key (`star_class:g_star`, `flag:human/flag_human_9.dds`,
    /// `empire_flag:<bg>:<category>/<file>:<c0>,<c1>,<c2>,<c3>[:px<pixels>]`) to a PNG.
    Texture {
        key: String,
        #[arg(short, long)]
        out: PathBuf,
        #[command(flatten)]
        install: InstallArg,
    },
}

#[derive(Subcommand)]
pub enum NebulaCommand {
    /// Add a nebula centred on (x, y); every system it reaches joins it.
    Add {
        sav: PathBuf,
        #[arg(allow_negative_numbers = true)]
        x: f64,
        #[arg(allow_negative_numbers = true)]
        y: f64,
        #[arg(allow_negative_numbers = true)]
        radius: f64,
        /// The name key the statement carries; one from the save's pool or the install's
        /// nebula names otherwise, as the app names a new nebula.
        #[arg(long)]
        name: Option<String>,
        #[command(flatten)]
        install: InstallArg,
        #[command(flatten)]
        out: OutArg,
    },
}

/// Whose conventions `sgf export-scenario` and `sgf new-scenario` write in.
#[derive(Clone, Copy, ValueEnum)]
pub enum Profile {
    Plain,
    PaintAGalaxy,
}

/// `fresh`, the `--preset` of `sgf prepare`: a name the guide documents, or the preset's own.
fn preset(text: &str) -> Result<PreparePreset, String> {
    match text {
        "fresh" => Ok(PreparePreset::FreshStart),
        "shell" => Ok(PreparePreset::BareShell),
        _ => PreparePreset::parse(text)
            .ok_or_else(|| format!("{text} is none of faithful, fresh, shell")),
    }
}

/// `system_names=game_names`, one `--row` of `sgf prepare`.
fn row_choice(text: &str) -> Result<RowChoice, String> {
    let (row, choice) = text
        .split_once('=')
        .ok_or_else(|| format!("{text} is not ROW=CHOICE"))?;
    let rows = PrepareRow::ALL.map(PrepareRow::as_str).join(", ");
    let choices = PrepareChoice::ALL.map(PrepareChoice::as_str).join(", ");
    Ok(RowChoice {
        row: PrepareRow::parse(row).ok_or_else(|| format!("{row} is none of {rows}"))?,
        choice: PrepareChoice::parse(choice)
            .ok_or_else(|| format!("{choice} is none of {choices}"))?,
    })
}

/// `X,Y`, the `--at` of a generated system, or `RADIUS,ANGLE` of a copied planet.
fn point(text: &str) -> Result<(f64, f64), String> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| format!("{text} is not X,Y"))?;
    let coordinate = |part: &str| {
        part.trim()
            .parse::<f64>()
            .map_err(|_| format!("{part} is not a number"))
    };
    Ok((coordinate(x)?, coordinate(y)?))
}
