//! `sgf save-system`, a system of a save written to a file of its own, and `sgf add-system
//! --file`, which adds that system to a save.

use std::path::Path;

use sgf_core::ops::{BodyKind, BodySpec, LaneEnd};
use sgf_core::saved_system::{KeptSystem, LeftBehind, LeftKind, SavedSystem, today};
use sgf_core::session::Session;
use sgf_core::whole_file;
use sgf_gamedata::saved_systems::{self, MissingContent, MissingKind, is_asteroid};
use sgf_gamedata::{GameData, LoadOptions};

use super::add_system::{added_spec, print_summary, remove_added};
use super::{Outcome, Run, mutate, named_or_found, saves_only};

/// Write system `system` of the save at `sav` to `out`, then say what was kept and what was not.
pub fn save(sav: &Path, system: u32, out: &Path, opts: &LoadOptions) -> Run {
    if let Some(outcome) = saves_only("save-system", sav) {
        return Ok(outcome);
    }
    let mut session = Session::open(sav)?;
    let gd = named_or_found(
        opts,
        "leaving its megastructures behind, keeping what they added, and naming no mods",
    )?;
    GameData::fit(gd.as_ref(), &mut session);
    let (saved, left) = saved_systems::keep(gd.as_ref(), &session, system, today())?;
    whole_file::write_out(out, saved.to_json().as_bytes())
        .map_err(|e| format!("{}: {e}", out.display()))?;
    println!("kept {}", contents(&saved.system, gd.as_ref()));
    for left in &left {
        println!("left behind: {}", left_line(left));
    }
    println!("wrote {}", out.display());
    Ok(Outcome::Ok)
}

/// What `add-system --file` adds and where it puts it.
pub struct AddFile<'a> {
    pub file: &'a Path,
    pub at: (f64, f64),
    pub lanes: &'a [u32],
    pub name: Option<String>,
}

/// Add the system a file holds to the save at `sav`, warning of what the install lacks of it,
/// then remove the systems among `then_remove` this command added.
pub fn add(
    sav: &Path,
    out: Option<&Path>,
    adding: AddFile<'_>,
    then_remove: &[u32],
    opts: &LoadOptions,
) -> Run {
    let saved = SavedSystem::read(adding.file)
        .map_err(|e| e.message(&adding.file.display().to_string()).to_string())?;
    let mut session = Session::open(sav)?;
    let gd = named_or_found(opts, "adding the system without its dig sites and flags")?;
    GameData::fit(gd.as_ref(), &mut session);
    let lanes: Vec<(LaneEnd, LaneEnd)> = adding
        .lanes
        .iter()
        .map(|&system| (LaneEnd::Held { system }, LaneEnd::New { index: 0 }))
        .collect();
    let op = saved_systems::add_op(
        gd.as_ref(),
        &session,
        &saved,
        adding.at,
        adding.name,
        &lanes,
    )?;
    let missing = gd.map_or_else(Vec::new, |gd| saved_systems::missing(&gd, &saved));
    for missing in &missing {
        eprintln!("warning: {}", missing_line(missing));
    }
    if let Some(spec) = added_spec(&op) {
        print_summary(spec, &adding.file.display().to_string());
    }
    let mut issues = mutate::apply(&mut session, vec![op])?;
    remove_added(&mut session, then_remove, &mut issues)?;
    mutate::save(session, out, &issues)
}

/// `Lachium sc_g (basic_init_01): 1 star, 5 planets, 2 moons, 0 asteroids, 1 belt, 1 anomaly, 0 dig
/// sites, 1 habitat, 9 ring world sections, 2 megastructures`.
fn contents(system: &KeptSystem, gd: Option<&GameData>) -> String {
    // What stands at the centre is the system's star, whatever its class.
    let (mut stars, mut planets, mut moons, mut asteroids) = (1, 0, 0, 0);
    let mut count = |body: &BodySpec, moon: bool| match body.kind {
        BodyKind::Star => stars += 1,
        BodyKind::Asteroid => asteroids += 1,
        // One with a name of its own is kept as a planet.
        BodyKind::Planet if is_asteroid(gd, &body.class) => asteroids += 1,
        BodyKind::Planet if moon => moons += 1,
        BodyKind::Planet => planets += 1,
    };
    for body in system.star.moons.iter().chain(&system.planets) {
        count(body, false);
        for under in &body.moons {
            count(under, body.kind != BodyKind::Star);
            for moon in &under.moons {
                count(moon, true);
            }
        }
    }
    format!(
        "{} {} ({}): {}, {}, {}, {}, {}, {}, {}, {}, {}, {}",
        system.name.text(),
        system.star_class,
        system.initializer,
        counted(stars, "star", "stars"),
        counted(planets, "planet", "planets"),
        counted(moons, "moon", "moons"),
        counted(asteroids, "asteroid", "asteroids"),
        counted(as_count(system.belts.len()), "belt", "belts"),
        counted(as_count(system.anomalies.len()), "anomaly", "anomalies"),
        counted(as_count(system.dig_sites.len()), "dig site", "dig sites"),
        counted(as_count(system.habitats.len()), "habitat", "habitats"),
        counted(
            as_count(system.sections.len()),
            "ring world section",
            "ring world sections"
        ),
        counted(
            as_count(system.megastructures.len()),
            "megastructure",
            "megastructures"
        ),
    )
}

fn as_count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn counted(n: u32, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `2 colonies`.
fn left_line(left: &LeftBehind) -> String {
    let (one, many) = match left.kind {
        LeftKind::Colony => ("colony", "colonies"),
        LeftKind::Starbase => ("starbase", "starbases"),
        LeftKind::Fleet => ("fleet", "fleets"),
        LeftKind::Megastructure => ("megastructure", "megastructures"),
        LeftKind::Habitat => ("habitat", "habitats"),
        LeftKind::RingSection => ("ring world section", "ring world sections"),
        LeftKind::Anomaly => ("anomaly", "anomalies"),
        LeftKind::DigSite => ("dig site", "dig sites"),
        LeftKind::Wormhole => ("wormhole", "wormholes"),
        LeftKind::AstralRift => ("astral rift", "astral rifts"),
        LeftKind::SystemModifier => ("system modifier", "system modifiers"),
        LeftKind::Body => ("other body", "other bodies"),
        LeftKind::AmbientObject => ("ambient object", "ambient objects"),
    };
    counted(left.count, one, many)
}

/// `planet class pc_not_here is not in your game data (from Far Stars)`.
fn missing_line(missing: &MissingContent) -> String {
    let kind = match missing.kind {
        MissingKind::StarClass => "star class",
        MissingKind::PlanetClass => "planet class",
        MissingKind::Deposit => "deposit",
        MissingKind::Modifier => "modifier",
        MissingKind::PlanetFeature => "planet feature",
        MissingKind::AsteroidBelt => "asteroid belt",
        MissingKind::Anomaly => "anomaly",
        MissingKind::DigSite => "dig site",
        MissingKind::Megastructure => "megastructure",
    };
    let from = missing
        .source
        .as_ref()
        .map_or_else(String::new, |source| format!(" (from {source})"));
    format!("{kind} {} is not in your game data{from}", missing.key)
}
