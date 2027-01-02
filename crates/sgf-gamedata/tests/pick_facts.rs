//! What the rows of the Add a system window say of a system before it is rolled, held against
//! what its rolls give: how many planets it has, and whether another seed gives another system.

use crate::common;

use std::collections::HashSet;

use sgf_core::session::Session;
use sgf_core::views::details::BodyRole;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::multi_star::arrangements;
use sgf_gamedata::generate::summary::{Span, add_system_picks};
use sgf_gamedata::generate::{PlacedSystem, Placing, StarCount, SystemPick};

use common::{INSTALL, PLAYSET, SPOT, open_4_6};

/// A row of the window, how many planets it says it has, and whether it says a seed changes it;
/// `None` for a row every seed changes.
struct Row {
    placing: Placing,
    planets: Span,
    varies: Option<bool>,
}

fn rows(gd: &GameData, session: &Session) -> Vec<Row> {
    let picks = add_system_picks(gd, session);
    let system = |pick| Placing::System { pick };
    let mut rows: Vec<Row> = Vec::new();
    for star in picks.star_classes {
        rows.push(Row {
            placing: system(SystemPick::Class {
                star_class: star.key,
            }),
            planets: star.summary.planets,
            varies: None,
        });
    }
    let arrangements = arrangements(gd);
    for count in 2..=4u8 {
        let offered = arrangements.iter().filter(|a| a.stars == u32::from(count));
        let spans: Vec<Span> = offered.map(|a| a.planets).collect();
        let Some(min) = spans.iter().map(|span| span.min).min() else {
            continue;
        };
        let max = spans.iter().map(|span| span.max).max().expect("a span");
        rows.push(Row {
            placing: system(SystemPick::Stars {
                count: StarCount::try_from(count).expect("a count"),
            }),
            planets: Span { min, max },
            varies: None,
        });
    }
    for special in picks.special {
        rows.push(Row {
            placing: system(SystemPick::Layout {
                layout: special.layout.key,
            }),
            planets: special.summary.planets,
            varies: Some(special.varies),
        });
    }
    for cluster in picks.clusters {
        rows.push(Row {
            placing: Placing::Cluster {
                cluster: cluster.cluster.key,
            },
            planets: cluster.summary.planets,
            varies: None,
        });
    }
    rows
}

/// The planets of `systems`: no star, moon or asteroid.
fn planets(gd: &GameData, systems: &[PlacedSystem]) -> u32 {
    let asteroid = |class: &str| {
        gd.bodies
            .planet_classes
            .get(class)
            .is_some_and(|c| c.asteroid)
    };
    systems
        .iter()
        .flat_map(|system| &system.details.planets)
        .filter(|body| body.role == BodyRole::Planet && !asteroid(&body.class))
        .count() as u32
}

/// What a player sees of `systems`: each one's name and star, and each body's class, size, place,
/// ring and name.
fn seen(systems: &[PlacedSystem]) -> String {
    systems
        .iter()
        .map(|PlacedSystem { node, details, .. }| {
            let bodies: Vec<_> = details
                .planets
                .iter()
                .map(|b| (&b.class, b.size, b.orbit, &b.layout, b.ring, &b.name_key))
                .collect();
            format!(
                "{:?} {} {bodies:?} {:?}",
                node.name, node.star_class, details.belts
            )
        })
        .collect()
}

fn open(gd: &GameData) -> Session {
    let mut session = open_4_6();
    session.set_star_classes(gd.session_star_classes());
    session
}

/// How `row` misstates what `seeds` rolls of it give.
fn misstated(gd: &GameData, session: &Session, row: &Row, seeds: u64) -> Vec<String> {
    let Row {
        placing,
        planets: said,
        varies,
    } = row;
    let mut wrong = Vec::new();
    let mut looks: HashSet<String> = HashSet::new();
    for seed in 1..=seeds {
        let systems = match placing.shown(gd, session, seed, SPOT, true) {
            Ok(systems) => systems,
            Err(e) => {
                wrong.push(format!("{placing:?} at seed {seed}: {e}"));
                continue;
            }
        };
        let held = planets(gd, &systems);
        if held < said.min || held > said.max {
            wrong.push(format!(
                "{placing:?} at seed {seed}: {held} planets, said {said:?}"
            ));
        }
        looks.insert(seen(&systems));
    }
    if varies.is_some_and(|said| said != (looks.len() > 1)) {
        wrong.push(format!(
            "{placing:?}: {} looks, said {varies:?}",
            looks.len()
        ));
    }
    wrong
}

/// Rolls every row of `gd`'s window at `seeds` seeds, and holds what it says against the rolls.
fn assert_rows_hold(gd: &GameData, seeds: u64) {
    let rows = rows(gd, &open(gd));
    const THREADS: usize = 8;
    let wrong = common::parallel(THREADS, |thread| {
        let session = open(gd);
        let mine = rows.iter().skip(thread).step_by(THREADS);
        mine.flat_map(|row| misstated(gd, &session, row, seeds))
            .collect::<Vec<String>>()
    })
    .concat();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A layout of the menu with `planets` about a star of one size, its name fixed or drawn.
fn layout(key: &str, named: bool, planets: &str) -> String {
    let name = if named { "name = \"NAME_Fx\"" } else { "" };
    format!(
        "{key} = {{ {name} class = sc_pole usage = misc_system_init usage_odds = 1 max_instances = 1 \
         planet = {{ class = star orbit_distance = 0 orbit_angle = 0 }} {planets} }}\n"
    )
}

#[test]
fn a_layout_says_how_many_planets_it_gives_and_whether_a_seed_changes_it() {
    let husk = |more: &str| {
        format!("planet = {{ class = pc_husk orbit_distance = 60 size = 10 has_ring = no {more} }}")
    };
    let mixed = "planet = { class = rl_mixed count = 4 orbit_distance = 20 orbit_angle = 40 \
                 moon = { class = pc_husk count = { min = 0 max = 1 } orbit_distance = 5 } }";
    let companion = "planet = { class = pc_pole orbit_distance = 200 orbit_angle = 90 \
                     planet = { class = pc_husk count = 2 size = 10 orbit_distance = 20 orbit_angle = 90 } }";
    let cases = [
        ("fx_a_still", true, husk("orbit_angle = 90"), (1, 1), false),
        (
            "fx_b_unnamed",
            false,
            husk("orbit_angle = 90"),
            (1, 1),
            true,
        ),
        ("fx_c_turned", true, husk(""), (1, 1), true),
        (
            "fx_d_moons",
            true,
            husk(
                "orbit_angle = 90 moon = { class = pc_husk count = { min = 0 max = 1 } size = 5 orbit_distance = 5 orbit_angle = 1 }",
            ),
            (1, 1),
            true,
        ),
        (
            "fx_e_sizes",
            true,
            husk("orbit_angle = 90").replace("size = 10", ""),
            (1, 1),
            true,
        ),
        ("fx_f_companion", true, companion.to_owned(), (2, 2), false),
        ("fx_g_mixed", true, mixed.to_owned(), (0, 4), true),
    ];
    let planets = "random_list = { name = \"rl_mixed\" planets = { pc_rock pc_boulder } }\n\
                   pc_boulder = { asteroid = yes spawn_odds = 0 planet_size = 5 }\n";
    let mut files: Vec<(&str, &str)> = common::layouts::FILES.to_vec();
    let written: String = cases
        .iter()
        .map(|(key, name, planets, ..)| layout(key, *name, planets))
        .collect();
    files.push(("common/planet_classes/01_mixed.txt", planets));
    files.push(("common/solar_system_initializers/01_cases.txt", &written));
    let (_dir, gd) = common::hand_written(&files);
    let picks = add_system_picks(&gd, &open(&gd)).special;
    let said: Vec<(&str, (u32, u32), bool)> = cases
        .iter()
        .map(|(key, ..)| {
            let pick = picks.iter().find(|pick| pick.layout.key == *key);
            let pick = pick.unwrap_or_else(|| panic!("{key} is offered"));
            let Span { min, max } = pick.summary.planets;
            (*key, (min, max), pick.varies)
        })
        .collect();
    let expected: Vec<(&str, (u32, u32), bool)> = cases
        .iter()
        .map(|(key, _, _, planets, varies)| (*key, *planets, *varies))
        .collect();
    assert_eq!(said, expected);
    assert_rows_hold(&gd, 40);
}

#[test]
fn every_row_says_what_its_rolls_give() {
    let Some(gd) = INSTALL.as_ref() else { return };
    assert_rows_hold(gd, 40);
}

#[test]
fn every_row_of_the_playset_says_what_its_rolls_give() {
    let Some(gd) = PLAYSET.as_ref() else { return };
    assert_rows_hold(gd, 20);
}
