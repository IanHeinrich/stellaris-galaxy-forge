//! How much of each sample save our readers find: every list a page shows, counted across the
//! whole galaxy, against what `scripts/sample_counts.py` counts in the save's text.
//!
//! `testdata/README.md` says how to add a sample.

use std::collections::BTreeSet;
use std::path::Path;

use serde::Serialize;
use serde_json::{Value, json};
use sgf_core::entity::views::{EntityAddr, EntityKind, PlanetPageColony};
use sgf_core::entity::{
    PlanetPage, get_entity, get_government, get_leader_candidates, get_leaders, get_planet_page,
    get_species, get_stored_resources,
};
use sgf_core::projections::galaxy::BypassLink;
use sgf_core::session::Session;
use sgf_core::views::details::FleetSummary;

use crate::common;

/// The script's output for the four samples. Never copy a number here from a failing test.
///
/// `0 of 37` is a known fault: we read 0 and the save has 37. The test fails once the reader is
/// mended, and the cell then becomes the script's number alone.
///
/// - 3.x keeps a colony, a moon, a ring, a timed modifier, a ship's design and a country's surveys
///   where we don't look, and doesn't mark which fleets are military.
/// - `orders at a body`: an order to orbit names its planet in `orbitable`, which isn't read.
const COUNTS: &str = "
                            | 3.4          | 4.4-early    | 4.5-day-one  | 4.6-day-one
systems                     | 592          | 791          | 601          | 600
lane ends                   | 1672         | 2188         | 1704         | 1646
relay lane ends             | 200          | 252          | 204          | 208
belts                       | 327          | 482          | 343          | 356
orbit lines                 | 0            | 0            | 2            | 11
ambient objects             | 202          | 1068         | 361          | 268
system flags                | 1033         | 1368         | 1815         | 1713
nebulae                     | 6            | 9            | 9            | 7
nebula members              | 24           | 30           | 31           | 24
bodies the systems list     | 6112         | 8403         | 6374         | 6348
bodies                      | 6112         | 8403         | 6374         | 6348
moons                       | 0 of 1356    | 1827         | 1426         | 1399
bodies around another       | 1453         | 2027         | 1593         | 1506
rings                       | 0 of 641     | 817          | 659          | 671
deposits                    | 3315         | 4391         | 3550         | 2637
deposits that swap          | 277          | 134          | 133          | 108
planet modifiers            | 404          | 449          | 367          | 323
timed modifiers             | 0 of 398     | 490          | 430          | 357
permanent modifiers         | 0 of 392     | 480          | 389          | 344
anomalies                   | 9            | 19           | 12           | 11
anomalies found             | 0            | 10           | 3            | 0
bodies naming a surveyor    | 39           | 1117         | 118          | 32
bodies surveyed, by country | 0 of 516     | 1976         | 604          | 375
body flags                  | 271          | 543          | 431          | 284
orbital stations            | 117          | 323          | 178          | 78
bodies with a model         | 10           | 13           | 7            | 4
bodies with a picture       | 0            | 6            | 6            | 0
blockers being cleared      | 3            | 1            | 0            | 0
dig sites                   | 3            | 5            | 4            | 4
bodies with an owner        | 37           | 42           | 31           | 21
colonies                    | 0 of 37      | 42           | 31           | 21
pops                        | 0 of 1098    | 175298       | 118442       | 71000
species on colonies         | 0 of 46      | 49           | 37           | 27
designations                | 0 of 37      | 42           | 31           | 21
designations set by hand    | 0            | 3            | 9            | 0
district types              | 0 of 86      | 126          | 99           | 59
district levels             | 0 of 285     | 425          | 305          | 191
zones                       | 0            | 131          | 101          | 83
buildings                   | 0 of 143     | 262          | 215          | 201
fleets                      | 343          | 807          | 525          | 343
ships                       | 1622         | 2880         | 2309         | 1984
ships with a size           | 0 of 1622    | 2880         | 2309         | 1984
military fleets             | 0 of 95      | 178          | 168          | 152
military power              | 0 of 888796  | 2453435      | 2161297      | 1826425
fleets with an order        | 89           | 199          | 158          | 103
orders at a body            | 19 of 22     | 74 of 77     | 27 of 31     | 0
station fleets              | 213          | 507          | 297          | 180
guardians                   | 4            | 5            | 6            | 5
starbases                   | 39           | 113          | 46           | 32
starbase modules            | 87           | 107          | 81           | 62
starbase buildings          | 55           | 88           | 67           | 59
starbases with a type       | 0            | 36           | 27           | 16
starbase hull points        | 1694692      | 3125708      | 2245875      | 1893875
megastructures              | 9            | 25           | 14           | 15
megastructures at a body    | 1            | 2            | 2            | 3
gateways                    | 6            | 8            | 4            | 3
L-Gates                     | 2            | 6            | 4            | 6
wormhole ends               | 12           | 12           | 14           | 4
shroud tunnels              | 1            | 1            | 1            | 1
natural wormholes           | 13           | 13           | 15           | 5
waystations                 | 0            | 0            | 3            | 0
countries                   | 52           | 57           | 56           | 45
colonies owned              | 37           | 42           | 35           | 22
sectors                     | 13           | 20           | 11           | 1
country flags               | 234          | 643          | 269          | 120
global flags                | 8            | 13           | 12           | 8
countries with ethics       | 35           | 33           | 33           | 22
ethics                      | 75           | 66           | 66           | 46
civics                      | 61           | 56           | 54           | 34
council seats               | 0            | 64           | 49           | 12
countries with a store      | 13           | 20           | 14           | 5
resources stored            | 115          | 219          | 160          | 27
leaders                     | 257          | 358          | 296          | 79
leader traits               | 202          | 533          | 288          | 182
leaders with a design       | 1            | 3            | 2            | 1
leaders on a council        | 0            | 64           | 41           | 12
leaders posted              | 257          | 124          | 62           | 11
leaders for hire            | 159          | 144          | 85           | 33
species                     | 62           | 70           | 65           | 58
species traits              | 245          | 414          | 390          | 345
";

/// Built from the 4.4 sample to be faulty, so its counts say nothing new.
const NOT_COUNTED: &str = "issues";

const TESTDATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");

/// What we read of a list, and how many the save has.
#[derive(Clone, Copy)]
struct Cell {
    read: u64,
    held: u64,
}

fn cell(text: &str) -> Cell {
    let number = |text: &str| -> u64 {
        text.parse()
            .unwrap_or_else(|e| panic!("the count {text:?}: {e}"))
    };
    match text.split_once(" of ") {
        Some((read, held)) => {
            let fault = Cell {
                read: number(read),
                held: number(held),
            };
            assert_ne!(fault.read, fault.held, "{text:?} is no fault");
            fault
        }
        None => Cell {
            read: number(text),
            held: number(text),
        },
    }
}

/// The samples of [`COUNTS`], and each row's name and cells.
fn table() -> (Vec<&'static str>, Vec<(&'static str, Vec<Cell>)>) {
    let mut lines = COUNTS.trim_matches('\n').lines().map(|line| {
        let mut cells = line.split('|').map(str::trim);
        let name = cells.next().expect("a row's name");
        (name, cells.collect::<Vec<_>>())
    });
    let (_, samples) = lines.next().expect("the samples");
    let rows = lines
        .map(|(name, cells)| {
            assert_eq!(cells.len(), samples.len(), "{name}");
            (name, cells.into_iter().map(cell).collect())
        })
        .collect();
    (samples, rows)
}

#[test]
fn every_sample_save_has_a_column() {
    let saves: BTreeSet<String> = std::fs::read_dir(TESTDATA)
        .expect("read testdata")
        .map(|entry| entry.expect("a file").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "sav"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|name| name != NOT_COUNTED)
        .collect();
    let columns: BTreeSet<String> = table().0.into_iter().map(str::to_owned).collect();
    assert_eq!(columns, saves);
}

#[test]
fn we_read_as_much_as_each_sample_holds() {
    let (samples, rows) = table();
    let mut wrong = Vec::new();
    for (column, sample) in samples.into_iter().enumerate() {
        let path = Path::new(TESTDATA).join(format!("{sample}.sav"));
        let read = read(Session::open(&path).unwrap_or_else(|e| panic!("{sample}: {e}")));
        let names: Vec<&str> = read.iter().map(|(name, _)| *name).collect();
        let expected: Vec<&str> = rows.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, expected);
        for ((name, found), (_, cells)) in read.into_iter().zip(&rows) {
            let Cell { read, held } = cells[column];
            if found == read {
                continue;
            }
            wrong.push(match found == held {
                true => format!("{sample}: {name}: mended, so write {held} for {read} of {held}"),
                false => format!("{sample}: {name}: read {found}, not {read}; the save has {held}"),
            });
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

fn total<T>(items: &[T], of: impl Fn(&T) -> usize) -> u64 {
    items.iter().map(|item| of(item) as u64).sum()
}

fn how_many<T>(items: &[T], of: impl Fn(&T) -> bool) -> u64 {
    items.iter().filter(|item| of(item)).count() as u64
}

/// The ids of the living rows of the save's `section`.
fn live(session: &Session, section: &str, kind: EntityKind) -> Vec<u32> {
    let rows = session.doc().index().entities(section).iter();
    rows.map(|row| u32::try_from(row.id).expect("an id"))
        .filter(|&id| get_entity(session.doc(), EntityAddr::new(kind, id), &[]).is_ok())
        .collect()
}

/// What we read of each row of [`COUNTS`], in its order.
fn read(mut session: Session) -> Vec<(&'static str, u64)> {
    session.warm_details().expect("build details");
    let mut rows = systems(&session);
    rows.extend(bodies(&session));
    rows.extend(fleets(&session));
    rows.extend(structures(&session));
    rows.extend(empires(&session));
    rows
}

fn systems(session: &Session) -> Vec<(&'static str, u64)> {
    let graph = session.graph();
    let systems: Vec<_> = graph.systems.values().collect();
    let details = session.details().expect("details");
    let raw: Vec<_> = systems.iter().filter_map(|s| details.raw(s.id)).collect();
    let ambient = |id: u32| {
        let system = get_entity(session.doc(), EntityAddr::new(EntityKind::System, id), &[]);
        let contents = system.expect("a system").contents;
        let row = contents.iter().find(|row| row.label == "Ambient objects");
        row.map_or(0, |row| row.count as usize)
    };
    vec![
        ("systems", systems.len() as u64),
        ("lane ends", total(&systems, |s| s.lanes.len())),
        (
            "relay lane ends",
            total(&systems, |s| s.lanes.iter().filter(|l| l.bridge).count()),
        ),
        ("belts", total(&raw, |s| s.belts.len())),
        ("orbit lines", total(&raw, |s| s.orbit_lines.len())),
        ("ambient objects", total(&systems, |s| ambient(s.id))),
        ("system flags", total(&systems, |s| s.flags.len())),
        ("nebulae", graph.nebulae.len() as u64),
        ("nebula members", total(&graph.nebulae, |n| n.systems.len())),
        (
            "bodies the systems list",
            total(&systems, |s| s.planet_count as usize),
        ),
    ]
}

fn bodies(session: &Session) -> Vec<(&'static str, u64)> {
    let details = session.details().expect("details");
    let raw = session.graph().order.iter();
    let raw: Vec<_> = raw
        .filter_map(|&id| details.raw(id))
        .flat_map(|system| &system.planets)
        .collect();
    let pages: Vec<PlanetPage> = raw
        .iter()
        .map(|body| get_planet_page(session.doc(), body.id).expect("a body's page"))
        .collect();
    let colonies: Vec<&PlanetPageColony> = pages.iter().filter_map(|p| p.colony.as_ref()).collect();
    let surveyed = |country: u32| {
        let known = session.map_knowledge(country, None);
        known.expect("a country").bodies_surveyed as usize
    };
    vec![
        ("bodies", raw.len() as u64),
        ("moons", how_many(&raw, |b| b.moon)),
        (
            "bodies around another",
            how_many(&raw, |b| b.parent.is_some()),
        ),
        ("rings", how_many(&raw, |b| b.ring)),
        ("deposits", total(&pages, |p| p.deposits.len())),
        (
            "deposits that swap",
            total(&pages, |p| {
                let deposits = p.deposits.iter();
                deposits.filter(|d| d.swap_type.is_some()).count()
            }),
        ),
        (
            "planet modifiers",
            total(&pages, |p| p.planet_modifiers.len()),
        ),
        (
            "timed modifiers",
            total(&pages, |p| p.timed_modifiers.len()),
        ),
        (
            "permanent modifiers",
            total(&raw, |b| b.permanent_modifiers.len()),
        ),
        ("anomalies", how_many(&pages, |p| p.anomaly.is_some())),
        (
            "anomalies found",
            total(&pages, |p| {
                p.anomaly.as_ref().map_or(0, |a| a.found_by.len())
            }),
        ),
        (
            "bodies naming a surveyor",
            how_many(&pages, |p| p.surveyed_by.is_some()),
        ),
        (
            "bodies surveyed, by country",
            total(&session.graph().countries, |c| surveyed(c.id)),
        ),
        ("body flags", total(&raw, |b| b.flags.len())),
        (
            "orbital stations",
            how_many(&pages, |p| p.station.is_some()),
        ),
        (
            "bodies with a model",
            how_many(&pages, |p| p.entity_name.is_some()),
        ),
        (
            "bodies with a picture",
            how_many(&pages, |p| p.landscape.is_some()),
        ),
        (
            "blockers being cleared",
            total(&pages, |p| p.clearing.len()),
        ),
        ("dig sites", how_many(&pages, |p| p.dig_site.is_some())),
        (
            "bodies with an owner",
            how_many(&pages, |p| p.owner.is_some()),
        ),
        ("colonies", colonies.len() as u64),
        ("pops", total(&colonies, |c| c.pops as usize)),
        ("species on colonies", total(&colonies, |c| c.species.len())),
        (
            "designations",
            how_many(&colonies, |c| c.final_designation.is_some()),
        ),
        (
            "designations set by hand",
            how_many(&colonies, |c| c.designation.is_some()),
        ),
        ("district types", total(&colonies, |c| c.districts.len())),
        (
            "district levels",
            total(&colonies, |c| {
                c.districts.iter().map(|d| d.level as usize).sum()
            }),
        ),
        ("zones", total(&colonies, |c| c.zones.len())),
        ("buildings", total(&colonies, |c| c.buildings.len())),
    ]
}

/// Whether the Order row of fleet `id`'s page links to a planet.
fn ordered_to_a_body(session: &Session, id: u32) -> bool {
    let fleet = get_entity(session.doc(), EntityAddr::new(EntityKind::Fleet, id), &[]);
    let overview = fleet.expect("a fleet").overview;
    let order = overview.iter().find(|row| row.label == "Order");
    order
        .and_then(|row| row.link)
        .is_some_and(|link| link.kind == EntityKind::Planet)
}

fn fleets(session: &Session) -> Vec<(&'static str, u64)> {
    let details = session.details().expect("details");
    let systems = session.graph().order.iter();
    let fleets: Vec<&FleetSummary> = systems
        .filter_map(|&id| details.raw(id))
        .flat_map(|system| &system.fleets)
        .collect();
    let military = fleets.iter().filter(|f| f.military);
    let power: f64 = military.map(|f| f.military_power).sum();
    vec![
        ("fleets", fleets.len() as u64),
        ("ships", total(&fleets, |f| f.ships as usize)),
        (
            "ships with a size",
            total(&fleets, |f| {
                f.ship_sizes.iter().map(|s| s.count as usize).sum()
            }),
        ),
        ("military fleets", how_many(&fleets, |f| f.military)),
        ("military power", power.round() as u64),
        (
            "fleets with an order",
            how_many(&fleets, |f| f.order.is_some()),
        ),
        (
            "orders at a body",
            how_many(&fleets, |f| ordered_to_a_body(session, f.id)),
        ),
        ("station fleets", how_many(&fleets, |f| f.station)),
        ("guardians", how_many(&fleets, |f| f.boss)),
    ]
}

fn structures(session: &Session) -> Vec<(&'static str, u64)> {
    let graph = session.graph();
    let details = session.details().expect("details");
    let systems: Vec<_> = graph
        .order
        .iter()
        .filter_map(|&id| details.raw(id))
        .collect();
    let starbases: Vec<_> = systems.iter().flat_map(|s| &s.starbases).collect();
    let megastructures: Vec<_> = systems.iter().flat_map(|s| &s.megastructures).collect();
    let hull: f64 = starbases.iter().map(|s| s.max_hull).sum();
    let bypasses =
        |of: fn(&BypassLink) -> bool| graph.bypasses.iter().filter(|link| of(link)).count() as u64;
    vec![
        ("starbases", starbases.len() as u64),
        ("starbase modules", total(&starbases, |s| s.modules.len())),
        (
            "starbase buildings",
            total(&starbases, |s| s.buildings.len()),
        ),
        (
            "starbases with a type",
            how_many(&starbases, |s| !s.kind.is_empty()),
        ),
        ("starbase hull points", hull.round() as u64),
        ("megastructures", megastructures.len() as u64),
        (
            "megastructures at a body",
            how_many(&megastructures, |m| m.planet.is_some()),
        ),
        (
            "gateways",
            bypasses(|b| matches!(b, BypassLink::Gateway { .. })),
        ),
        (
            "L-Gates",
            bypasses(|b| matches!(b, BypassLink::LGate { .. })),
        ),
        (
            "wormhole ends",
            2 * bypasses(|b| matches!(b, BypassLink::Wormhole { .. })),
        ),
        (
            "shroud tunnels",
            bypasses(|b| matches!(b, BypassLink::Other { kind, .. } if kind == "shroud_tunnel")),
        ),
        ("natural wormholes", total(&systems, |s| s.wormholes.len())),
        ("waystations", graph.waystations.len() as u64),
    ]
}

fn empires(session: &Session) -> Vec<(&'static str, u64)> {
    let (doc, graph) = (session.doc(), session.graph());
    let countries = &graph.countries;
    let governments: Vec<_> = countries
        .iter()
        .filter_map(|c| get_government(doc, c.id).expect("a country"))
        .collect();
    let stores: Vec<_> = countries
        .iter()
        .filter_map(|c| get_stored_resources(doc, c.id).expect("a country"))
        .collect();
    let leaders: Vec<_> = countries
        .iter()
        .flat_map(|c| get_leaders(doc, graph, c.id).expect("a country"))
        .collect();
    let species: Vec<_> = live(session, "species_db", EntityKind::Species)
        .into_iter()
        .map(|id| get_species(doc, id).expect("a species"))
        .collect();
    vec![
        ("countries", countries.len() as u64),
        (
            "colonies owned",
            total(countries, |c| c.colony_count as usize),
        ),
        (
            "sectors",
            live(session, "sectors", EntityKind::Sector).len() as u64,
        ),
        ("country flags", total(countries, |c| c.flags.len())),
        ("global flags", graph.global_flags.len() as u64),
        ("countries with ethics", governments.len() as u64),
        ("ethics", total(&governments, |g| g.ethics.len())),
        ("civics", total(&governments, |g| g.civics.len())),
        ("council seats", total(&governments, |g| g.seats.len())),
        ("countries with a store", stores.len() as u64),
        ("resources stored", total(&stores, Vec::len)),
        ("leaders", leaders.len() as u64),
        ("leader traits", total(&leaders, |l| l.traits.len())),
        (
            "leaders with a design",
            how_many(&leaders, |l| l.design.is_some()),
        ),
        (
            "leaders on a council",
            how_many(&leaders, |l| l.council_seat.is_some()),
        ),
        (
            "leaders posted",
            how_many(&leaders, |l| l.posting.is_some()),
        ),
        (
            "leaders for hire",
            total(countries, |c| {
                let pool = get_leader_candidates(doc, c.id).expect("a country");
                pool.leaders.len()
            }),
        ),
        ("species", species.len() as u64),
        ("species traits", total(&species, |s| s.traits.len())),
    ]
}

/// `found` as the app receives it, without the keys `left_out`.
fn fields(found: impl Serialize, left_out: &[&str]) -> Value {
    let mut found = serde_json::to_value(found).expect("a view");
    let object = found.as_object_mut().expect("an object");
    for key in left_out {
        object.remove(*key).expect("a key it has");
    }
    found
}

fn name(key: &str) -> Value {
    json!({"key": key, "literal": false, "variables": []})
}

/// The 4.4 sample's Earth and the 4.6 sample's capital, copied from the save's text.
#[test]
fn a_colonys_page_holds_what_the_save_says() {
    let earth = get_planet_page(&common::load(), 3).expect("Earth");
    let expected = json!({
        "id": 3,
        "name": name("NAME_Earth"), "name_key": "NAME_Earth",
        "class": "pc_continental", "size": 18,
        "entity_name": "continental_planet_earth_entity", "landscape": null,
        "orbit": 90.0, "system": 217, "parent": 0,
        "moons": [{
            "id": 4, "name": name("NAME_Luna"), "name_key": "NAME_Luna",
            "class": "pc_barren_cold", "size": 5,
        }],
        "deposits": [
            {"id": 594, "kind": "d_mesopotamian_urban_corridor", "swap_type": null},
            {"id": 595, "kind": "d_boswash_metropolitan_axis", "swap_type": null},
            {"id": 596, "kind": "d_mauritanian_security_zone", "swap_type": null},
            {"id": 597, "kind": "d_great_albertan_crater", "swap_type": null},
            {"id": 598, "kind": "d_scandinavian_reclamation_sector", "swap_type": null},
            {"id": 599, "kind": "d_saharan_irrigation_project", "swap_type": null},
            {"id": 600, "kind": "d_pearl_river_agglomerate", "swap_type": null},
            {"id": 601, "kind": "d_great_pacific_garbage_patch", "swap_type": "d_pacific_algae_tracts"},
            {"id": 602, "kind": "d_failing_infrastructure_earth", "swap_type": "d_delhi_sprawl"},
            {"id": 603, "kind": "d_decrepit_dwellings", "swap_type": null},
        ],
        "planet_modifiers": [],
        "timed_modifiers": [{"modifier": "prosp_uni_mod", "days": 4725}],
        "surveyed_by": null, "surveyors": [0], "station": null,
        "owner": 0, "controller": 0,
        "colony": {
            "id": 0, "colonised": "2016.05.09",
            "final_designation": "col_capital", "designation": null,
            "pops": 5445,
            "species": [
                {"id": 2_868_903_937_u32, "name": name("PRESCRIPTED_species_name_humans1"), "pops": 5445},
            ],
            "districts": [
                {"kind": "district_city", "level": 3}, {"kind": "district_generator", "level": 3},
                {"kind": "district_mining", "level": 2}, {"kind": "district_farming", "level": 4},
            ],
            "zones": ["zone_default", "zone_research_unity", "zone_industrial"],
            "buildings": [
                "building_capital", "building_holo_theatres",
                "building_commercial_zone", "building_factory_1",
            ],
        },
        "flags": 1,
        "anomaly": null, "terraforming": false, "clearing": [], "dig_site": null,
    });
    assert_eq!(fields(earth, &["label"]), expected);

    let korinth = get_planet_page(&common::load_4_6(), 3).expect("the capital");
    let expected = json!({
        "id": 3,
        "name": name("SPEC_Korinth_planet"), "name_key": "SPEC_Korinth_planet",
        "class": "pc_volcanic", "size": 20,
        "entity_name": null, "landscape": null,
        "orbit": 100.0, "system": 459, "parent": 553_648_128,
        "moons": [],
        "deposits": [
            {"id": 54, "kind": "d_decrepit_dwellings", "swap_type": null},
            {"id": 55, "kind": "d_failing_infrastructure", "swap_type": null},
            {"id": 56, "kind": "d_failing_infrastructure", "swap_type": null},
            {"id": 57, "kind": "d_volcanic_rich_mountain", "swap_type": null},
            {"id": 58, "kind": "d_volcanic_mineral_layers", "swap_type": null},
            {"id": 59, "kind": "d_volcanic_ore_veins", "swap_type": null},
            {"id": 60, "kind": "d_volcanic_mineral_hills", "swap_type": null},
            {"id": 61, "kind": "d_volcanic_lava_river", "swap_type": null},
            {"id": 62, "kind": "d_volcanic_intraplate", "swap_type": null},
            {"id": 63, "kind": "d_volcanic_tranquil_flatlands", "swap_type": null},
            {"id": 64, "kind": "d_volcanic_basalt_plains", "swap_type": null},
            {"id": 65, "kind": "d_andisol_soil", "swap_type": null},
        ],
        "planet_modifiers": [],
        "timed_modifiers": [],
        "surveyed_by": null, "surveyors": [0], "station": null,
        "owner": 0, "controller": 0,
        "colony": {
            "id": 553_648_128, "colonised": "2016.05.09",
            "final_designation": "col_capital", "designation": null,
            "pops": 4800,
            "species": [{"id": 1_090_519_041, "name": name("SPEC_Bebaki"), "pops": 4800}],
            "districts": [
                {"kind": "district_city", "level": 4}, {"kind": "district_geothermal", "level": 2}, {"kind": "district_melting", "level": 2},
            ],
            "zones": ["zone_default", "zone_research_unity", "zone_industrial"],
            "buildings": [
                "building_capital", "building_stronghold",
                "building_precinct_house", "building_hydroponics_farm",
                "building_astrometeorology_observation_center",
                "building_temple",
                "building_factory_1",
            ],
        },
        "flags": 3,
        "anomaly": null, "terraforming": false, "clearing": [], "dig_site": null,
    });
    assert_eq!(fields(korinth, &["label"]), expected);
}

/// Three fleets with an order, copied from the save's text. `fleet_orders.rs` has the planet
/// each order is aimed at.
#[test]
fn a_fleet_with_an_order_holds_what_the_save_says() {
    let found = |session: &mut Session, system: u32, fleet: u32| {
        session.warm_details().expect("build details");
        let details = session.details().expect("details");
        let mut fleets = details.raw(system).expect("the system").fleets.iter();
        let fleet = fleets.find(|f| f.id == fleet).expect("the fleet");
        assert_eq!(fleet.name.key, fleet.name_key);
        fields(fleet, &["name"])
    };
    let one_ship = |id: u32, name_key: &str, owner: u32, size: &str, order: &str, at: Value| {
        json!({
            "id": id,
            "name_key": name_key,
            "owner": owner,
            "military": false,
            "military_power": 0.0,
            "ships": 1,
            "planet_killer": false,
            "disabled_ships": 0,
            "ship_sizes": [{"key": size, "count": 1}],
            "order": order,
            "works": [],
            "at": at,
        })
    };

    let mut session = common::open();
    let mut surveying = one_ship(
        5,
        "PREFIX_NAME_FORMAT",
        1,
        "science",
        "survey_planet_order",
        json!([110.24864, -9.29201]),
    );
    surveying["heading"] = json!([104.28665, -9.0186]);
    assert_eq!(found(&mut session, 674, 5), surveying);
    let building = one_ship(
        6,
        "PREFIX_NAME_FORMAT",
        1,
        "constructor",
        "build_orbital_station_order",
        json!([15.91178, -18.89923]),
    );
    assert_eq!(found(&mut session, 445, 6), building);

    let mut orbiting = one_ship(
        1,
        "HUM1_SHIP_LimpoktheBaneful",
        0,
        "science",
        "survey_planet_order",
        json!([36.13754, 53.67471]),
    );
    orbiting["orbits"] = json!(1122);
    assert_eq!(found(&mut common::open_4_5(), 59, 1), orbiting);
}
