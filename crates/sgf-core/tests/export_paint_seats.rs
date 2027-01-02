//! The Paint a Galaxy export profile's seats on the sample save: the Sol seat, home
//! initializers, a player that is not the United Nations of Earth, the capitals and
//! their neighbours, and the wormholes it flags.
use std::collections::BTreeSet;

use sgf_core::VERSION;
use sgf_core::export::{self, DroppedBypasses, ScenarioProfile};
use sgf_core::format::scenario::header_counts::{SeatCounts, seat_counts};
use sgf_core::format::scenario::paint::random_empire_start;
use sgf_core::projections::galaxy::{BypassLink, Galaxy, GalaxyGraph, PaintSpawnKind, SpawnScript};
use sgf_core::session::Session;
use sgf_core::validate::{IssueCode, Severity};

use crate::common;
use common::coded;
use common::export::{
    NAME, PLAIN_EXPORT, Painted, SAVE_FILE, default_capitals, exported_as, exported_graph_as, find,
    home_systems, no_names, no_sources, painted, seated,
};
use common::fixture::from_scenario_text;
use common::paint::left_out;

/// The systems within `jumps` lanes of any of `from`, `from` included.
fn within(galaxy: &Galaxy, from: &BTreeSet<u32>, jumps: usize) -> BTreeSet<u32> {
    let mut reached = from.clone();
    let mut frontier = from.clone();
    for _ in 0..jumps {
        let mut next = BTreeSet::new();
        for id in &frontier {
            for lane in &galaxy.systems[id].lanes {
                if reached.insert(lane.to) {
                    next.insert(lane.to);
                }
            }
        }
        frontier = next;
    }
    reached
}

/// The sample save with system `id`'s initializer blanked, since the save itself
/// names one on every system.
fn sample_without_initializer(id: u32) -> Session {
    common::open_edited(|gamestate| {
        let bytes = gamestate.as_bytes();
        let section = find(
            bytes,
            0,
            "
galactic_object=",
        );
        let entity = find(
            bytes,
            section,
            &format!(
                "
	{id}=
	{{"
            ),
        );
        let start = find(bytes, entity, "initializer=\"") + "initializer=\"".len();
        let end = find(bytes, start, "\"");
        gamestate.replace_range(start..end, "");
    })
}

/// The player is the United Nations of Earth, so its capital is the Sol seat, which only
/// the UNE weighs above zero. The game seated the UNE elsewhere while its seat named the
/// Sol initializer, the UNE's own, so the seat gets a generic start and the empire brings
/// its home. The Sol seat is the one reserved seat and the player's, so the player is set
/// aside once: 16 of the 17 seats are open, and the setup's 13 empires stand.
#[test]
fn the_une_player_takes_the_sol_seat_on_a_generic_start() {
    let Painted {
        save,
        text,
        report,
        reopened,
    } = painted();
    let galaxy: &Galaxy = reopened.graph();
    let player = save
        .graph()
        .countries
        .iter()
        .find(|c| c.id == 0)
        .and_then(|c| c.capital_system)
        .expect("the capital of country 0");
    assert_eq!(save.graph().player_country, Some(0));
    assert_eq!(report.player_seat, Some(player));
    assert_eq!(report.player_seat_kind, Some(PaintSpawnKind::Sol));
    assert_eq!(player, 217);
    assert!(
        save.graph()
            .countries
            .iter()
            .find(|c| c.id == 0)
            .expect("country 0")
            .flags
            .iter()
            .any(|flag| flag.name == "human_1")
    );
    assert_eq!(
        galaxy.systems[&player].spawn_script,
        Some(SpawnScript::PaintAGalaxy {
            kind: PaintSpawnKind::Sol,
            random_value: 0,
            player: true,
        })
    );
    assert_eq!(galaxy.systems[&player].initializer, "random_empire_init_05");
    assert!(
        text.contains(
            "	system = { id = \"217\" name = \"NAME_Sol\" position = { x = 397.39 y = -180.25 } initializer = random_empire_init_05 spawn_weight = { base = 0 add = value:painted_galaxy_spawn_weight|SOL|yes|RANDOM_MODULO|1|RANDOM_VALUE|0| modifier = { add = 100000 has_country_flag = human_1 } } }
"
        ),
        "{text}"
    );
    assert_eq!(text.matches("modifier = {").count(), 1);

    let seats = seat_counts(galaxy);
    assert_eq!(
        seats,
        SeatCounts {
            seats: 17,
            reserved: 1,
            player_on_reserved: true,
        }
    );
    assert_eq!(seats.safe(), 16);
    let seated_as = |kind: PaintSpawnKind, player: bool| -> Vec<u32> {
        galaxy
            .systems
            .values()
            .filter(|s| {
                matches!(
                    &s.spawn_script,
                    Some(SpawnScript::PaintAGalaxy { kind: k, player: p, .. }) if *k == kind && *p == player
                )
            })
            .map(|s| s.id)
            .collect()
    };
    assert_eq!(seated_as(PaintSpawnKind::Sol, true), [player]);
    assert_eq!(seated_as(PaintSpawnKind::Enabled, false).len(), 16);

    let issues = reopened.validate();
    assert!(
        !issues
            .iter()
            .any(|i| i.code == IssueCode::PlayerSeatDuplicate),
        "{issues:?}"
    );
}

/// The export gives every seat whose initializer was an empire's home a generic start,
/// so each is reported as information only. Every seat stands on one of the game's random
/// empire starts, which set what Paint a Galaxy's homeworld fix needs, so the export
/// writes no home system effect.
#[test]
fn every_home_initializer_on_a_seat_is_replaced_by_a_generic_start() {
    let Painted {
        text,
        report,
        reopened,
        ..
    } = painted();
    assert_eq!(report.home_initializers.len(), 4);
    assert!(report.home_initializers.iter().all(|h| h.replaced));
    let reported = report.issues(ScenarioProfile::PaintAGalaxy);
    let homes = coded(&reported, IssueCode::HomeInitializer);
    assert_eq!(homes.len(), 4);
    assert!(
        homes.iter().all(|i| i.severity == Severity::Info),
        "{homes:?}"
    );
    for home in &report.home_initializers {
        assert_eq!(
            reopened.graph().systems[&home.system].initializer,
            random_empire_start(home.system)
        );
    }
    let seats: Vec<(u32, &str)> = reopened
        .graph()
        .systems
        .values()
        .filter(|s| s.spawn_script.is_some())
        .map(|s| (s.id, s.initializer.as_str()))
        .collect();
    assert_eq!(seats.len(), 17);
    assert!(
        seats
            .iter()
            .all(|(_, i)| i.starts_with("random_empire_init_")),
        "{seats:?}"
    );
    assert_eq!(home_systems(text), BTreeSet::new());
    assert!(reopened.graph().systems.values().all(|s| !s.home_system));
}

/// The sample with the player's `human_1` country flag taken out: a player that is not
/// the United Nations of Earth.
fn sample_without_une_flag() -> Session {
    common::open_edited(|gamestate| {
        let flag = "\t\t\thuman_1=62808000\n";
        assert!(gamestate.contains(flag), "the UNE flag in the sample");
        *gamestate = gamestate.replacen(flag, "", 1);
    })
}

#[test]
fn a_player_that_is_not_the_une_gets_a_first_player_seat() {
    let save = sample_without_une_flag();
    assert_eq!(save.graph().player_country, Some(0));
    assert!(
        save.graph()
            .countries
            .iter()
            .find(|c| c.id == 0)
            .expect("country 0")
            .flags
            .iter()
            .all(|flag| flag.name != "human_1")
    );
    let (text, report) = exported_as(&save, NAME, ScenarioProfile::PaintAGalaxy);
    let text = String::from_utf8(text).expect("utf-8");
    assert_eq!(report.player_seat, Some(217));
    assert_eq!(report.player_seat_kind, Some(PaintSpawnKind::Preferred));
    assert!(
        text.contains(
            "	system = { id = \"217\" name = \"NAME_Sol\" position = { x = 397.39 y = -180.25 } initializer = random_empire_init_05 spawn_weight = { base = 0 add = value:painted_galaxy_spawn_weight|PREFERRED|yes|RANDOM_MODULO|10|RANDOM_VALUE|7| modifier = { add = 100000 has_country_flag = painted_galaxy_host } } }
"
        ),
        "{text}"
    );
    assert_eq!(text.matches("modifier = {").count(), 1);
    // Every seat but the host's is open, and the header counts say so.
    assert!(
        text.contains(
            "	num_empires = { min = 0 max = 16 }
	num_empire_default = 13
"
        ),
        "{}",
        &text[..1200]
    );
    let reopened = from_scenario_text(text);
    assert_eq!(
        reopened.graph().systems[&217].spawn_script,
        Some(SpawnScript::PaintAGalaxy {
            kind: PaintSpawnKind::Preferred,
            random_value: 7,
            player: true,
        })
    );
    // The player's 1st Player seat is held for the host, so 16 are left to the AI.
    let seats = seat_counts(reopened.graph());
    assert_eq!(
        seats,
        SeatCounts {
            seats: 17,
            reserved: 1,
            player_on_reserved: true,
        }
    );
    assert_eq!(seats.safe(), 16);
    let issues = reopened.validate();
    assert!(
        !issues
            .iter()
            .any(|i| i.code == IssueCode::PlayerSeatDuplicate),
        "{issues:?}"
    );
}

#[test]
fn the_paint_a_galaxy_profile_seats_the_capitals_fills_their_neighbours_and_flags_wormholes() {
    let committed = common::open();
    let capitals = default_capitals(committed.graph());
    let first = *capitals.first().expect("a playable capital");
    let neighbour = committed.graph().systems[&first]
        .lanes
        .iter()
        .map(|lane| lane.to)
        .find(|to| !capitals.contains(to))
        .expect("a neighbour that is not a capital");
    let save = sample_without_initializer(neighbour);
    assert_eq!(save.graph().systems[&neighbour].initializer, "");
    assert_eq!(default_capitals(save.graph()), capitals);
    let (text, report) = exported_as(&save, NAME, ScenarioProfile::PaintAGalaxy);
    let text = String::from_utf8(text).expect("utf-8");
    // Every pair's ends are written, so the comment lines above the mod's own say
    // nothing was dropped.
    assert_eq!(report.dropped, DroppedBypasses::default());
    assert_eq!(report.dropped_summary, None);
    assert!(
        report
            .issues(ScenarioProfile::PaintAGalaxy)
            .iter()
            .all(|issue| issue.code != IssueCode::ExportDropped),
        "{:?}",
        report.issues(ScenarioProfile::PaintAGalaxy)
    );
    let systems = text
        .lines()
        .filter(|line| line.starts_with("\tsystem = "))
        .count();
    assert!(
        text.starts_with(&format!(
            "#\u{200B} created by Stellaris Galaxy Forge {VERSION} (converted from save {SAVE_FILE})
# Systems: {systems} · Empire seats: {} · Nebulae: 9
# Written by Stellaris Galaxy Forge for the Paint a Galaxy mod (Steam Workshop 3532904115), which this map requires.
static_galaxy_scenario = {{
	name = \"{NAME}\"
	priority = 10
",
            capitals.len()
        )),
        "{}",
        &text[..400]
    );

    assert_eq!(capitals.len(), 17, "{capitals:?}");
    assert_eq!(
        text.matches("value:painted_galaxy_spawn_weight|").count(),
        capitals.len()
    );

    let reopened = from_scenario_text(text);
    let missing = left_out(save.graph(), reopened.graph(), &report);
    assert!(!missing.contains(&neighbour));
    let review: BTreeSet<u32> = report.home_initializers.iter().map(|h| h.system).collect();
    for (i, id) in capitals.iter().enumerate() {
        let system = &reopened.graph().systems[id];
        let player = report.player_seat == Some(*id);
        let (kind, random_value) = if player {
            (PaintSpawnKind::Sol, 0)
        } else {
            (PaintSpawnKind::Enabled, (i % 10) as u8)
        };
        assert_eq!(
            system.spawn_script,
            Some(SpawnScript::PaintAGalaxy {
                kind,
                random_value,
                player,
            }),
            "{id}"
        );
        assert!(!system.initializer.is_empty(), "{id}");
        let expected = match save.graph().systems[id].initializer.as_str() {
            own if own.is_empty() || review.contains(id) || player => {
                random_empire_start(*id).to_owned()
            }
            own => own.to_owned(),
        };
        assert_eq!(system.initializer, expected, "{id}");
    }

    let near = within(save.graph(), &capitals, 2);
    let mut filled = 0;
    for id in save.graph().order.iter().filter(|id| !missing.contains(id)) {
        let written = &reopened.graph().systems[id];
        let own = &save.graph().systems[id].initializer;
        let filler = own.is_empty() && near.contains(id) && !capitals.contains(id);
        assert_eq!(
            written.initializer == "painted_galaxy_rl_basic",
            filler,
            "{id}: {:?}",
            written.initializer
        );
        if filler {
            filled += 1;
            let (effect, _) = reopened.scenario_system_effect(*id).expect("a flag");
            assert!(
                effect.contains("set_star_flag = painted_galaxy_automatic_initializer"),
                "{id}: {effect}"
            );
        } else if !capitals.contains(id) {
            assert_eq!(written.initializer, *own, "{id}");
        }
        assert_eq!(
            written.spawn_script.is_some(),
            capitals.contains(id),
            "{id}"
        );
    }
    assert_eq!(filled, 1, "the one blanked neighbour is filled");

    let mut pairs = 0;
    for link in &save.graph().bypasses {
        let BypassLink::Wormhole { a, b } = link else {
            continue;
        };
        pairs += 1;
        for end in [a, b] {
            let (effect, _) = reopened
                .scenario_system_effect(*end)
                .expect("wormhole flags");
            assert!(
                effect.contains(&format!("set_star_flag = painted_galaxy_wormhole_{pairs} "))
                    && effect.contains("set_star_flag = empire_cluster"),
                "{end}: {effect}"
            );
        }
    }
    assert_eq!(pairs, 6);
}

#[test]
fn the_paint_a_galaxy_profile_writes_no_base_weight_on_a_home_that_is_no_capital() {
    let mut graph = common::open().graph().clone();
    let capitals = default_capitals(&graph);
    let country = graph
        .countries
        .iter_mut()
        .find(|c| c.country_type == "default" && c.capital_system.is_some())
        .expect("a playable country with a capital");
    let home = country.capital_system.take().expect("its capital");
    assert!(
        graph.systems[&home]
            .flags
            .iter()
            .any(|f| f.name == "empire_home_system")
    );
    assert_eq!(default_capitals(&graph).len(), capitals.len() - 1);

    let options = export::options_for(&graph, NAME);
    assert_eq!(options.num_empires, (0, capitals.len() as u32 - 1));
    let (plain, _) = export::scenario_text(
        &graph,
        &options,
        &no_names,
        &no_sources,
        ScenarioProfile::Plain,
    );
    let plain = String::from_utf8(plain).expect("utf-8");
    assert_eq!(
        seated(&plain),
        capitals,
        "the plain profile still seats the flagged home"
    );

    let (paint, _) = export::scenario_text(
        &graph,
        &options,
        &no_names,
        &no_sources,
        ScenarioProfile::PaintAGalaxy,
    );
    let paint = String::from_utf8(paint).expect("utf-8");
    assert!(!paint.contains("spawn_weight = { base = 1 }"), "{paint}");
    assert_eq!(
        paint
            .matches("spawn_weight = { base = 0 add = value:painted_galaxy_spawn_weight|")
            .count(),
        capitals.len() - 1
    );
    assert_eq!(
        paint.matches(" spawn_weight = {").count(),
        capitals.len() - 1
    );
    let reopened = from_scenario_text(paint);
    assert_eq!(reopened.graph().systems[&home].spawn_weight, None);
    assert_eq!(reopened.graph().systems[&home].spawn_script, None);
}

/// An overlord's capital builds a gateway, and so may an empire on an L-Gate system. The plain
/// profile keeps those starts, and Paint a Galaxy writes a generic one over them. It also leaves
/// out the systems a fallen empire owns.
#[test]
fn a_bypass_is_left_out_when_the_export_writes_no_initializer_that_builds_it() {
    let mut graph = common::open().graph().clone();
    let capitals: Vec<u32> = default_capitals(&graph).into_iter().collect();
    let player = graph.player_country;
    let players = (graph.countries.iter())
        .find(|c| Some(c.id) == player)
        .and_then(|c| c.capital_system);
    let [overlord, lgate] = *(capitals.iter().filter(|id| Some(**id) != players))
        .copied()
        .take(2)
        .collect::<Vec<_>>()
    else {
        panic!("two capitals besides the player's");
    };
    let kept = painted().reopened;
    let kept = &kept.graph().systems;
    let plain = from_scenario_text(String::from_utf8(PLAIN_EXPORT.0.clone()).expect("utf-8"));
    let generic = |id: &u32| graph.systems[id].initializer.starts_with("basic_init");
    let colony = *(kept.keys())
        .find(|id| graph.systems.contains_key(id) && generic(id))
        .expect("an ordinary system the export keeps");
    let fallen = *(plain.graph().systems.keys())
        .find(|id| !kept.contains_key(id) && graph.systems[id].owner.is_some())
        .expect("a system of a fallen empire");
    for (system, initializer) in [
        (overlord, "overlord_system_init"),
        (colony, "overlord_system_8_init"),
        (fallen, "abandoned_gateways_01"),
        (lgate, "distantstars_init_00"),
    ] {
        initializer.clone_into(&mut graph.systems.get_mut(&system).expect("it").initializer);
    }
    let dropped = |graph: &GalaxyGraph, profile| exported_graph_as(graph, NAME, profile).1.dropped;
    let plain = dropped(&graph, ScenarioProfile::Plain);
    let paint = dropped(&graph, ScenarioProfile::PaintAGalaxy);
    for system in [overlord, colony, fallen] {
        let active = true;
        graph.bypasses.push(BypassLink::Gateway { system, active });
    }
    graph.bypasses.push(BypassLink::LGate { system: lgate });
    assert_eq!(dropped(&graph, ScenarioProfile::Plain), plain);
    assert_eq!(
        dropped(&graph, ScenarioProfile::PaintAGalaxy),
        DroppedBypasses {
            gateways: paint.gateways + 2,
            lgates: paint.lgates + 1,
            ..paint
        }
    );
}
