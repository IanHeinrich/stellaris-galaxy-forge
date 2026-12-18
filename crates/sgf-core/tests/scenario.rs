//! Static galaxy scenario scripts through the public API, on the grammar fixture: what
//! the projection reads, the effect blocks, the header and the scenario's own issues.
use std::collections::BTreeSet;
use std::fmt::Write as _;

use sgf_core::ops::Op;
use sgf_core::placements::Statement;
use sgf_core::session::Session;
use sgf_core::validate::IssueCode;
use sgf_core::views::{DocumentKind, GalaxyView};

use crate::common;
use common::fixture::{GRAMMAR, from_scenario_text};

/// Every distinct lane with its length, ascending.
fn lanes(session: &Session) -> Vec<(u32, u32, f64)> {
    let mut lanes: BTreeSet<(u32, u32, u64)> = BTreeSet::new();
    for system in session.graph().systems.values() {
        for lane in &system.lanes {
            let (a, b) = (system.id.min(lane.to), system.id.max(lane.to));
            lanes.insert((a, b, lane.length.to_bits()));
        }
    }
    lanes
        .into_iter()
        .map(|(a, b, length)| (a, b, f64::from_bits(length)))
        .collect()
}

#[test]
fn the_grammar_fixture_projects_into_the_galaxy() {
    let session = GRAMMAR.open();
    assert_eq!(session.kind(), DocumentKind::Scenario);
    assert_eq!(session.title(), "sgf_grammar");

    let g = session.graph();
    assert_eq!(g.order, [1, 2, 16, 111, 3018, 9, 512, 888]);
    assert_eq!(g.systems.len(), 8);

    assert_eq!((g.systems[&1].x, g.systems[&1].y), (0.0, 0.0));
    assert_eq!((g.systems[&2].x, g.systems[&2].y), (0.0, -56.0));
    assert_eq!((g.systems[&16].x, g.systems[&16].y), (-54.0, -88.5));
    // `x = { min = 20 max = 30 }`: the generator picks in the range, the map shows the middle.
    assert_eq!((g.systems[&111].x, g.systems[&111].y), (25.0, 18.0));
    assert_eq!((g.systems[&9].x, g.systems[&9].y), (-90.0, 90.0));

    assert_eq!(g.systems[&2].name.key, "Coruscant");
    assert!(g.systems[&2].name.literal);
    assert_eq!(g.systems[&111].name.key, "NAME_Corellia");
    assert!(!g.systems[&111].name.literal);
    assert_eq!(g.systems[&16].name, Default::default());

    assert_eq!(g.systems[&1].initializer, "misc_system_init_01");
    assert_eq!(g.systems[&2].initializer, "custom_starting_init_01");
    assert_eq!(g.systems[&3018].initializer, "random_empire_init_01");
    assert_eq!(g.systems[&16].initializer, "");

    // 1-2 is listed both ways and 1-16 twice; `prevent_hyperlane` is not a lane.
    assert_eq!(
        lanes(&session),
        [
            (1, 2, 56.0),
            (1, 16, 103.0),
            (16, 111, 132.0),
            (111, 3018, 58.0),
            (512, 888, 44.0),
            (512, 3018, 99.0),
        ]
    );
    for &(a, b, _) in &lanes(&session) {
        assert!(g.lane(a, b).is_some() && g.lane(b, a).is_some(), "{a}-{b}");
    }
    assert!(g.systems[&9].lanes.is_empty());

    assert_eq!(g.nebulae.len(), 2);
    assert_eq!(g.nebulae[0].name.key, "NAME_N_Heart_Galaxy");
    assert!(!g.nebulae[0].name.literal);
    assert_eq!(g.nebulae[0].radius, 60.0);
    assert_eq!(g.nebulae[0].systems, [1, 2, 111]);
    assert_eq!(g.nebulae[1].name.key, "Far Cloud");
    assert!(g.nebulae[1].name.literal);
    assert_eq!(g.nebulae[1].systems, [9]);
    assert_eq!(g.systems[&111].nebula, Some(0));
    assert_eq!(g.systems[&9].nebula, Some(1));
    assert_eq!(g.systems[&3018].nebula, None);

    assert_eq!(g.core_radius, 10.0);
    assert_eq!(g.galaxy_radius, 128.0);

    let issues = session.validate();
    assert!(
        issues
            .iter()
            .any(|i| i.code == IssueCode::CoordinateTransform),
        "{issues:?}"
    );

    let view = GalaxyView::from(session.graph());
    let mut report = String::new();
    writeln!(
        report,
        "radius {} core {} components {}",
        view.galaxy_radius, view.core_radius, view.components
    )
    .unwrap();
    for s in &view.systems {
        writeln!(
            report,
            "system {} \"{}\"{} ({}, {}) init={} nebula={:?} lanes={:?}",
            s.id,
            s.name.key,
            if s.name.literal { " literal" } else { "" },
            s.x,
            s.y,
            s.initializer,
            s.nebula,
            s.lanes.iter().map(|l| (l.to, l.length)).collect::<Vec<_>>()
        )
        .unwrap();
    }
    for n in &view.nebulae {
        writeln!(
            report,
            "nebula \"{}\" ({}, {}) r={} systems={:?}",
            n.name.key, n.x, n.y, n.radius, n.systems
        )
        .unwrap();
    }
    for issue in &issues {
        writeln!(
            report,
            "{} {}: {}",
            issue.severity, issue.code, issue.message
        )
        .unwrap();
    }
    common::snapshot("grammar_fixture", &report);
}

#[test]
fn a_bridge_is_refused_and_leaves_the_scenario_untouched() {
    let mut session = GRAMMAR.open();
    assert!(
        session
            .apply(Op::AddLane {
                a: 1,
                b: 9,
                bridge: true,
            })
            .is_err()
    );

    assert!(!session.doc().is_dirty());
    assert!(!session.is_dirty());
    assert_eq!(session.history().undo.len(), 0);
    assert_eq!(session.graph().systems[&1].x, 0.0);
}

#[test]
fn the_header_is_listed_in_file_order_and_survives_an_op_that_leaves_it_alone() {
    let mut session = GRAMMAR.open();
    let header = |session: &Session| GalaxyView::from(session.graph()).header;
    let before = header(&session);
    let keys: Vec<&str> = before.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "name",
            "priority",
            "default",
            "supports_shape",
            "num_empires",
            "num_empire_default",
            "fallen_empire_default",
            "fallen_empire_max",
            "marauder_empire_default",
            "marauder_empire_max",
            "advanced_empire_default",
            "colonizable_planet_odds",
            "primitive_odds",
            "num_wormhole_pairs",
            "num_wormhole_pairs_default",
            "num_gateways",
            "num_gateways_default",
            "num_hyperlanes_default",
            "random_hyperlanes",
            "core_radius",
            "crisis_strength",
            "extra_crisis_strength",
            "coordinate_transform",
        ]
    );
    assert_eq!(before[0].value, "\"sgf_grammar\"");
    assert_eq!(before[0].line, 6);
    assert_eq!(before[4].value, "{ min = 1 max = 2 }");
    let transform = &before[22];
    assert!(transform.value.starts_with('{'), "{transform:?}");
    assert!(transform.value.contains("mul = 1"), "{transform:?}");

    // The rebuild re-reads the header from the bytes standing now, so an op that writes
    // elsewhere leaves it whole and an undo does not strand a stale copy.
    session
        .apply(Op::MoveSystem {
            system: 2,
            x: 12.5,
            y: -60.25,
        })
        .expect("move a system");
    assert_eq!(header(&session), before);
    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(header(&session), before);
}

#[test]
fn a_spawn_weight_and_its_modifiers_reach_the_projection() {
    let session = GRAMMAR.open();
    // `base = 0` beside a modifier is still a stated base; a system with no block has none.
    assert_eq!(session.graph().systems[&2].spawn_weight, Some(0.0));
    assert_eq!(session.graph().systems[&3018].spawn_weight, Some(1.0));
    assert_eq!(session.graph().systems[&1].spawn_weight, None);
    assert_eq!(session.graph().systems[&16].spawn_weight, None);
    // A block of modifiers with no `base` states no base weight, so it reads as none
    // rather than as 0: the modifiers that would decide it are script we do not read.
    assert_eq!(session.graph().systems[&512].spawn_weight, None);

    assert_eq!(session.graph().systems[&2].spawn_modifiers.len(), 1);
    assert_eq!(session.graph().systems[&512].spawn_modifiers.len(), 1);
    assert_eq!(session.graph().systems[&3018].spawn_modifiers.len(), 0);
    assert_eq!(session.graph().systems[&16].spawn_modifiers.len(), 0);
}

#[test]
fn an_axis_written_as_a_range_is_warned_about_until_a_move_fixes_it() {
    let mut session = GRAMMAR.open();
    assert!(session.graph().systems[&111].position_range);
    assert!(!session.graph().systems[&2].position_range);
    let ranged = |session: &Session| {
        session
            .validate()
            .into_iter()
            .filter(|i| i.code == IssueCode::PositionRange)
            .map(|i| i.systems)
            .collect::<Vec<_>>()
    };
    assert_eq!(ranged(&session), [vec![111]]);

    session
        .apply(Op::MoveSystem {
            system: 111,
            x: 25.0,
            y: 18.0,
        })
        .expect("move the system with the ranged axis");
    assert!(!session.graph().systems[&111].position_range);
    assert!(ranged(&session).is_empty());
}

#[test]
fn every_effect_block_in_the_scenario_is_listed_in_one_pass() {
    let mut session = GRAMMAR.open();
    let effects = session.scenario_system_effects();
    assert_eq!(
        effects.iter().map(|&(id, ..)| id).collect::<Vec<_>>(),
        vec![3018]
    );
    assert!(effects[0].1.starts_with("effect = {"), "{effects:#?}");
    assert!(
        effects[0]
            .1
            .contains("log = \"Success system [This.GetName]\""),
        "{effects:#?}"
    );
    assert_eq!(effects[0].2, 47);
    assert_eq!(session.scenario_system_effect(16), None);
    for (id, text, line) in &effects {
        assert_eq!(
            session.scenario_system_effect(*id),
            Some((text.clone(), *line)),
            "system {id}"
        );
    }

    // A system added with no effect adds nothing to the list.
    session
        .apply(Op::AddSystem {
            system: None,
            x: 10.0,
            y: -20.0,
            name: Some("Effectless".to_owned()),
            initializer: None,
            spawn_weight: None,
            spawn_script: None,
        })
        .expect("add a system");
    assert_eq!(session.scenario_system_effects(), effects);

    session
        .apply(Op::RemoveSystem { system: 3018 })
        .expect("remove the system carrying the effect");
    assert!(
        session.scenario_system_effects().is_empty(),
        "{:#?}",
        session.scenario_system_effects()
    );

    assert!(common::open().scenario_system_effects().is_empty());
}

/// Kel holds two `effect` blocks, of which the game runs only the last; Ora holds one.
const TWO_EFFECTS: &str = "static_galaxy_scenario = {
	name = \"two effects\"
	system = { id = \"1\" name = \"Kel\" position = { x = 1 y = 2 } effect = { set_star_flag = painted_galaxy_wormhole_3 } effect = { set_star_flag = painted_galaxy_wormhole_4 } }
	system = { id = \"2\" name = \"Ora\" position = { x = 30 y = 40 } effect = { set_star_flag = painted_galaxy_wormhole_4 } }
}
";

#[test]
fn of_two_effect_blocks_the_last_is_read_edited_and_warned_about() {
    let mut session = from_scenario_text(TWO_EFFECTS);
    let (effect, line) = session.scenario_system_effect(1).expect("an effect");
    assert_eq!(
        effect,
        "effect = { set_star_flag = painted_galaxy_wormhole_4 }"
    );
    assert_eq!(line, 3);
    assert_eq!(session.graph().systems[&1].wormhole_pair, Some(4));

    let duplicates = |session: &Session| {
        session
            .validate()
            .into_iter()
            .filter(|i| i.code == IssueCode::DuplicateSystemEffect)
            .map(|i| (i.message.to_string(), i.systems))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        duplicates(&session),
        [(
            "Kel has 2 effect blocks. The game runs only the last, so move what you need into it."
                .to_owned(),
            vec![1]
        )]
    );

    session
        .apply(Op::SetWormholePair {
            a: 1,
            b: 2,
            pair: Some(5),
        })
        .expect("pair the two again");
    assert_eq!(
        common::text(&session),
        "static_galaxy_scenario = {
	name = \"two effects\"
	system = { id = \"1\" name = \"Kel\" position = { x = 1 y = 2 } effect = { set_star_flag = painted_galaxy_wormhole_3 } effect = { set_star_flag = painted_galaxy_wormhole_5 set_star_flag = empire_cluster } }
	system = { id = \"2\" name = \"Ora\" position = { x = 30 y = 40 } effect = { set_star_flag = painted_galaxy_wormhole_5 set_star_flag = empire_cluster } }
}
"
    );
    assert_eq!(session.graph().systems[&1].wormhole_pair, Some(5));
    assert_eq!(duplicates(&session).len(), 1);

    session.undo().expect("undo").expect("an edit to undo");
    assert_eq!(common::text(&session), TWO_EFFECTS);
    assert!(
        duplicates(&common::open()).is_empty(),
        "a save never raises it"
    );
}

/// Kel's last effect block places a ruined gateway, an ambient object at its own point and a
/// modifier among statements the reader keeps as written; the first block is not read.
const PLACEMENTS: &str = "static_galaxy_scenario = {
	name = \"placements\"
	system = { id = \"1\" name = \"Kel\" position = { x = 1 y = 2 } effect = { add_modifier = { modifier = ignored } } effect = {
		set_star_flag = painted_galaxy_wormhole_3
		spawn_megastructure = { type = \"gateway_ruined\" orbit_distance = 100 orbit_angle = 0 random_pos = no }
		create_ambient_object = { type = \"derelict_ship_object\" location = this }
		last_created_ambient_object = { set_location = { target = prev distance = 120 angle = 90 } }
		add_modifier = { modifier = \"pulsar_radiation\" days = -1 }
		spawn_megastructure = { type = \"dyson_sphere_ruined\" planet = star owner = root }
	} }
	system = { id = \"2\" name = \"Ora\" position = { x = 30 y = 40 } }
}
";

#[test]
fn the_last_effect_block_reads_into_placement_statements() {
    let session = from_scenario_text(PLACEMENTS);
    let (src, statements) = session.scenario_system_placements(1).expect("an effect");
    let text = |span: sgf_core::Span| std::str::from_utf8(span.slice(src)).expect("utf-8");
    let read: Vec<String> = statements
        .iter()
        .map(|placed| {
            let what = match &placed.statement {
                Statement::SpawnMegastructure(spawn) => {
                    format!("{} {:?}", spawn.kind, spawn.place)
                }
                Statement::AmbientObject(object) => format!(
                    "{} {:?}",
                    object.kind,
                    object.at.as_ref().map(|at| (at.distance, at.angle))
                ),
                Statement::SystemModifier(modifier) => {
                    format!("{} {:?}", modifier.modifier, modifier.days)
                }
                Statement::Foreign(span) => format!("foreign {}", text(*span)),
            };
            let id = placed.id.map(|id| format!(" #{id:x}")).unwrap_or_default();
            let editable = if placed.adopted { " editable" } else { "" };
            format!("{what}{id}{editable}")
        })
        .collect();
    // The spawn naming an owner is no shape the editor writes, so it stays as written.
    assert_eq!(
        read,
        [
            "foreign set_star_flag = painted_galaxy_wormhole_3",
            "gateway_ruined Free(Orbit { distance: Number(100.0), angle: Number(0.0) }) #58000040 editable",
            "derelict_ship_object Some((120.0, 90.0)) #78000040 editable",
            "pulsar_radiation Some(Number(-1.0)) editable",
            "dyson_sphere_ruined OnBody { target: \"star\", orbit: None } #58000041",
        ]
    );
    assert_eq!(
        text(statements[2].statement.span()),
        "create_ambient_object = { type = \"derelict_ship_object\" location = this }
		last_created_ambient_object = { set_location = { target = prev distance = 120 angle = 90 } }"
    );
    assert!(
        session.scenario_system_placements(2).is_none(),
        "no effect block"
    );
    assert!(
        common::open().scenario_system_placements(1).is_none(),
        "a save has none"
    );
}

/// Unpairing Kel and Ora empties both last blocks. Ora's goes; Kel's stays as `effect = { }`,
/// or the game would run the earlier block in its place.
#[test]
fn an_emptied_last_block_stays_while_an_earlier_one_would_run() {
    let mut session = from_scenario_text(TWO_EFFECTS);
    session
        .apply(Op::SetWormholePair {
            a: 1,
            b: 2,
            pair: None,
        })
        .expect("unpair");
    assert_eq!(
        common::text(&session),
        "static_galaxy_scenario = {
	name = \"two effects\"
	system = { id = \"1\" name = \"Kel\" position = { x = 1 y = 2 } effect = { set_star_flag = painted_galaxy_wormhole_3 } effect = { } }
	system = { id = \"2\" name = \"Ora\" position = { x = 30 y = 40 } }
}
"
    );
}

#[test]
fn a_new_system_is_never_given_the_null_id() {
    let text = format!(
        "static_galaxy_scenario = {{\n\tname = \"high ids\"\n\tsystem = {{ id = \"{}\" position = {{ x = 0 y = 0 }} }}\n}}\n",
        sgf_core::NULL_ID - 1
    );
    let mut session = from_scenario_text(text);
    assert_ne!(
        session.doc().scenario().unwrap().next_id(),
        sgf_core::NULL_ID
    );

    session
        .apply(Op::AddSystem {
            system: None,
            x: 10.0,
            y: 10.0,
            name: Some("Late".to_owned()),
            initializer: None,
            spawn_weight: None,
            spawn_script: None,
        })
        .expect("add a system beside one holding the highest id but one");
    assert!(
        !session.graph().systems.contains_key(&sgf_core::NULL_ID),
        "{:?}",
        session.graph().order
    );
}

#[test]
fn an_edit_undo_and_redo_keep_the_scenarios_own_issues() {
    let mut session = GRAMMAR.open();
    let transform = |issues: &[sgf_core::validate::Issue]| {
        issues
            .iter()
            .any(|i| i.code == IssueCode::CoordinateTransform)
    };
    let applied = session
        .apply(Op::MoveSystem {
            system: 1,
            x: 5.0,
            y: 5.0,
        })
        .expect("move");
    assert!(transform(&applied.issues), "apply: {:?}", applied.issues);
    let undone = session.undo().expect("undo").expect("an op to undo");
    assert!(transform(&undone.issues), "undo: {:?}", undone.issues);
    let redone = session.redo().expect("redo").expect("an op to redo");
    assert!(transform(&redone.issues), "redo: {:?}", redone.issues);
    assert_eq!(redone.issues, session.validate());
}
