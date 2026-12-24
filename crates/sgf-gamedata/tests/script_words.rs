//! The script words that set flags and fire events, in every form the game writes them: read
//! from hand-written scripts, then checked against the real Stellaris install and a 4.6 save.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use sgf_core::cst::{self, Node};
use sgf_core::ops::{
    ConstructionModifier, MegastructurePlace, ModifierHost, Op, PreFtlRemains, PrecursorFlag,
    PrecursorScope, TimedModifier,
};
use sgf_core::session::Session;
use sgf_core::views::details::{ConstructionSite, SiteBody};
use sgf_gamedata::body_effects::LeftOut;
use sgf_gamedata::construction::layout::{Plan, lay_out};
use sgf_gamedata::flag_catalogue::{FlagAction, FlagLevel, Lasts};
use sgf_gamedata::generate::{HostMoons, megastructure_op};
use sgf_gamedata::install::discovery::find_install;
use sgf_gamedata::layouts::{Eligibility, Unsupported};
use sgf_gamedata::scripts::chain::{self, Chain};
use sgf_gamedata::scripts::fires_event;
use sgf_gamedata::{Diagnostic, GameData};

use crate::common;
use crate::common::layouts::{self, FILES};

/// The flags of what the editor adds and removes no flags on.
const FLAGS_NOT_EDITED: [&str; 20] = [
    "ambient_object",
    "archaeology",
    "army",
    "astral_rift",
    "deposit",
    "design",
    "espionage_operation",
    "federation",
    "first_contact",
    "ideology",
    "megastructure",
    "mission",
    "pop_group",
    "relation",
    "situation",
    "spynetwork",
    "starbase",
    "storm",
    "war",
    // Whether a scope has any flag at all.
    "any",
];
/// `has_policy_flag` asks what a policy's chosen option lists; no save holds it as a flag.
const POLICY: &str = "policy";
/// Words that end as an event's do, and neither define an event nor fire one where they stand.
const NOT_EVENTS: [&str; 15] = [
    // Which event a rift fires next, and which one a dig site no longer can.
    "set_next_astral_rift_event",
    "expire_site_event",
    // An entry of the empire's timeline.
    "add_timeline_event",
    // Whether an event's window is open.
    "has_active_event",
    // What an event says of itself.
    "is_advisor_event",
    "is_test_event",
    // The event an anomaly, a first contact's stage and a patron's covenant lead to, as fields
    // of their definitions.
    "anomaly_event",
    "covenant_event",
    "stage_event",
    // A planet class whose colonies an event founds.
    "colonizable_by_event",
    // The names of alerts, a casus belli and a country type.
    "alert_astral_rift_event",
    "alert_espionage_event",
    "alert_site_event",
    "cb_event",
    "global_event",
];
/// The file a hand-written install needs to be taken for one.
const COMMON: (&str, &str) = ("common/planet_classes/fx.txt", "pc_fx = { }\n");

/// The folders whose definitions are words of their own, each read by its body.
const SCRIPTED: [&str; 3] = [
    "common/scripted_effects",
    "common/scripted_triggers",
    "common/on_actions",
];

fn text(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_flag_set_on_a_carrier_is_a_planet_flag() {
    let (_dir, gd) = common::hand_written(&[
        COMMON,
        (
            "events/fx.txt",
            "namespace = fx
carrier_event = {
	id = fx.1
	trigger = { has_carrier_flag = fx_tested }
	immediate = {
		set_carrier_flag = fx_set
		set_timed_carrier_flag = { flag = fx_timed days = 30 }
		remove_carrier_flag = fx_removed
	}
}
",
        ),
    ]);
    let actions = |name: &str| -> Vec<FlagAction> {
        let view = gd.flag(FlagLevel::Planet, name);
        let view = view.unwrap_or_else(|| panic!("{name} is a planet flag"));
        view.sites.into_iter().map(|site| site.action).collect()
    };
    assert_eq!(
        actions("fx_set"),
        [FlagAction::Set {
            lasts: Lasts::Permanent
        }]
    );
    assert_eq!(
        actions("fx_timed"),
        [FlagAction::Set {
            lasts: Lasts::Days { days: 30 }
        }]
    );
    assert_eq!(actions("fx_removed"), [FlagAction::Remove]);
    assert!(matches!(
        actions("fx_tested")[..],
        [FlagAction::Test { .. }]
    ));
}

/// A structure at body 11, whose system also holds a star.
fn site(flags: &[&str]) -> ConstructionSite {
    let body = |id: u32, star: bool| SiteBody {
        id,
        star,
        class: "pc_molten".to_owned(),
        ..SiteBody::default()
    };
    ConstructionSite {
        system: 1,
        bodies: vec![
            body(10, true),
            SiteBody {
                flags: text(flags),
                ..body(11, false)
            },
        ],
        ..ConstructionSite::default()
    }
}

/// What the finished structure `fx_forge`, whose completion runs `effects` on its planet,
/// leaves on the planet that has `flags`, and what the replay says it cannot tell.
fn built(effects: &str, events: &str, flags: &[&str]) -> (Vec<String>, Vec<String>) {
    let stage = format!(
        "fx_forge = {{\n\ton_build_complete = {{ fromfrom.planet = {{ {effects} }} }}\n}}\n"
    );
    let events = format!("namespace = fx\n{events}\n");
    let (_dir, gd) = common::hand_written(&[
        ("common/megastructures/fx.txt", &stage),
        ("events/fx.txt", &events),
    ]);
    let forge = gd.megastructures.get("fx_forge").expect("fx_forge");
    let built = forge.construction.replay(&gd, &site(flags), Some(11), true);
    let modifiers = built.construction.modifiers.into_iter().map(|made| {
        let ConstructionModifier {
            on: ModifierHost::Body { body: 11 },
            timed: TimedModifier { modifier, .. },
        } = made
        else {
            panic!("{made:?}");
        };
        modifier
    });
    (modifiers.collect(), built.unsure)
}

#[test]
fn a_structure_follows_or_names_every_kind_of_event_it_fires() {
    for kind in ["carrier_event", "system_event", "starbase_event"] {
        let fires = format!("{kind} = {{ id = fx.1 }}");
        let event =
            format!("{kind} = {{\n\tid = fx.1\n\timmediate = {{ add_modifier = fx_mark }}\n}}");
        assert_eq!(
            built(&fires, &event, &[]),
            (text(&["fx_mark"]), Vec::new()),
            "{kind}"
        );
        assert_eq!(
            built(&fires, "", &[]),
            (
                Vec::new(),
                text(&["fx_forge: event fx.1, which the install does not define"])
            ),
            "{kind}"
        );
    }
}

/// What the structure `fx_core`, whose completion runs `effects` on its system, leaves out of
/// the add, `events` being what the install defines.
fn left_out(effects: &str, events: &str) -> Vec<String> {
    let stage = format!("fx_core = {{\n\ton_build_complete = {{ {effects} }}\n}}\n");
    let events = format!("namespace = fx\n{events}\n");
    let (_dir, gd) = common::hand_written(&[
        ("common/megastructures/fx.txt", &stage),
        ("events/fx.txt", &events),
    ]);
    let core = gd.megastructures.get("fx_core").expect("fx_core");
    let unfollowed = core.construction.unfollowed.iter();
    unfollowed.map(|line| line.what.clone()).collect()
}

/// How many effects the add of `kind` on `body` of the 4.5 sample's Alari says it couldn't judge,
/// and how many it can't add.
fn counts(gd: &GameData, session: &Session, kind: &str, body: u32) -> (usize, usize) {
    let place = MegastructurePlace::Body { body };
    let planned =
        megastructure_op(gd, session, 169, kind, place, false, HostMoons::Keep).expect(kind);
    let Op::AddMegastructure { spec, .. } = &planned.op else {
        panic!("{:?}", planned.op);
    };
    let counts = (planned.unsure.len(), planned.unwritten.len());
    assert_eq!(spec.left_out as usize, counts.0 + counts.1, "{kind}");
    counts
}

/// [`counts`] for a structure whose completion runs `effects` on its system.
fn counted(effects: &str, events: &str) -> (usize, usize) {
    let stage = format!("fx_core = {{\n\ton_build_complete = {{ {effects} }}\n}}\n");
    let events = format!("namespace = fx\n{events}\n");
    let (_dir, gd) = common::hand_written(&[
        ("common/megastructures/fx.txt", &stage),
        ("events/fx.txt", &events),
    ]);
    counts(&gd, &common::open_4_5(), "fx_core", 6)
}

#[test]
fn an_add_counts_what_it_cannot_write_apart_from_what_it_cannot_judge() {
    let nebula = |trigger: &str| {
        let event = format!(
            "system_event = {{ id = fx.3 {trigger} immediate = {{ \
                create_nebula = {{ radius = 35 effect = {{ fx_cloaking = yes }} }} }} }}"
        );
        counted("system_event = { id = fx.3 }", &event)
    };
    assert_eq!(nebula(""), (0, 1));
    assert_eq!(nebula("trigger = { is_inside_nebula = no }"), (1, 0));

    let fleet = "create_fleet = { name = fx }";
    let guarded = |limit: &str| format!("if = {{ limit = {{ {limit} }} {fleet} }}");
    let on_body = |effects: &str| format!("fromfrom.planet = {{ {effects} }}");
    for (effects, expected) in [
        (guarded("fx_unheard_of = yes"), (1, 0)),
        (on_body(&guarded("fx_unheard_of = yes")), (1, 0)),
        (on_body(&guarded("has_planet_flag = fx_absent")), (0, 0)),
        (
            on_body(&guarded("NOT = { has_planet_flag = fx_absent }")),
            (0, 1),
        ),
        (
            on_body(&format!(
                "set_planet_flag = fx_set {}",
                guarded("has_planet_flag = fx_set")
            )),
            (0, 1),
        ),
        (
            on_body(&format!(
                "if = {{ limit = {{ has_planet_flag = fx_absent }} solar_system = {{ {fleet} }} }}"
            )),
            (0, 0),
        ),
        (format!("random_list = {{ 1 = {{ {fleet} }} }}"), (1, 0)),
        (
            format!("{} {fleet}", guarded("fx_unheard_of = yes")),
            (0, 1),
        ),
        (
            "spawn_megastructure = { type = fx_other }".to_owned(),
            (0, 1),
        ),
    ] {
        assert_eq!(counted(&effects, ""), expected, "{effects}");
    }
}

/// An Arc Furnace moves the aura of a consecrated world to itself, and does nothing else the
/// editor leaves out.
#[test]
fn the_games_own_structures_count_only_what_their_build_would_do() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut session = common::open_4_5();
    assert_eq!(counts(gd, &session, "orbital_arc_furnace_1", 1), (0, 0));
    assert_eq!(counts(gd, &session, "grand_archive_0", 1), (0, 0));
    assert_eq!(
        counts(gd, &session, "dyson_sphere_disco_restored", 1),
        (0, 1)
    );
    session
        .apply(Op::AddBodyModifier {
            body: 1,
            modifier: "consecrated_world".to_owned(),
            days: vec![-1],
            feature: None,
            flags: Vec::new(),
        })
        .expect("the modifier");
    assert_eq!(counts(gd, &session, "orbital_arc_furnace_1", 1), (1, 0));
}

/// The shape of the nebula generator of the Workshop mod 1199002146, `AAR_evt_NEBULA.3`.
#[test]
fn a_nebula_a_structures_event_makes_is_listed_as_left_out() {
    let event = "system_event = {
	id = fx.3
	hide_window = yes
	is_triggered_only = yes
	trigger = { is_inside_nebula = no }
	immediate = {
		create_nebula = {
			radius = 35
			effect = {
				nebula_cloaking_effect = yes
				random_list = {
					10 = { create_nebula_1 = yes }
					10 = { create_nebula_2 = yes }
				}
			}
		}
	}
}";
    assert_eq!(
        left_out("system_event = { id = fx.3 }", event),
        ["fx.3: create_nebula"]
    );
}

#[test]
fn an_effect_block_the_walk_does_not_know_is_listed_wherever_it_stands() {
    for kind in [
        "create_fleet",
        "create_ambient_object",
        "create_country",
        "fx_unheard_of",
    ] {
        let made = format!("{kind} = {{ name = fx effect = {{ create_ship = {{ name = fx }} }} }}");
        for within in [
            "",
            "from =",
            "random_system_planet =",
            "switch = { trigger = x fx_case =",
        ] {
            let closing = if within.starts_with("switch") {
                "}"
            } else {
                ""
            };
            let effects = match within {
                "" => made.clone(),
                _ => format!("{within} {{ {made} }} {closing}"),
            };
            assert_eq!(
                left_out(&effects, ""),
                [format!("fx_core: {kind}")],
                "{effects}"
            );
        }
    }
    let quiet = "from = { create_message = { type = fx } set_variable = { which = fx value = 1 } } \
        every_system_planet = { limit = { is_star = yes } prev = { } }";
    assert_eq!(left_out(quiet, ""), Vec::<String>::new());
}

/// `from` in the event is what `scopes` names, here the planet the structure stands on, and not
/// the system the event was fired from.
#[test]
fn an_event_reads_its_scopes_from_what_fires_it() {
    let event = "country_event = {
	id = fx.1
	immediate = { from = { add_modifier = fx_mark } }
}";
    let fired = |scopes: &str| {
        let fires = format!("root.from = {{ country_event = {{ id = fx.1 {scopes} }} }}");
        built(&fires, event, &[])
    };
    assert_eq!(
        fired("scopes = { from = root.fromfrom.planet fromfrom = root }"),
        (text(&["fx_mark"]), Vec::new())
    );
    assert_eq!(
        fired("scopes = { fromfrom = root }"),
        (
            Vec::new(),
            text(&["fx.1: AddModifier { modifier: \"fx_mark\", days: -1 } on from"])
        )
    );
    for scopes in [
        "scopes = { from = event_target:fx }",
        "scopes = { from = prev }",
    ] {
        assert_eq!(
            fired(scopes),
            (
                Vec::new(),
                text(&["fx.1: AddModifier { modifier: \"fx_mark\", days: -1 } on from"])
            ),
            "{scopes}"
        );
    }
}

/// A scope the walk cannot name puts only the effects that land on it in doubt.
#[test]
fn an_event_is_followed_past_a_scope_the_walk_cannot_name() {
    let fired = |effects: &str| {
        let event = format!("country_event = {{ id = fx.1 immediate = {{ {effects} }} }}");
        let fires = "fromfrom.planet = { country_event = { id = fx.1 \
            scopes = { from = root fromfrom = prev } } }";
        counted(fires, &event)
    };
    let fleet = "create_fleet = { name = fx }";
    assert_eq!(fired("set_country_flag = fx_opened"), (0, 0));
    assert_eq!(fired("add_modifier = fx_mark"), (0, 0));
    assert_eq!(fired(fleet), (0, 1));
    assert_eq!(fired(&format!("from = {{ {fleet} }}")), (0, 1));
    assert_eq!(fired(&format!("fromfrom = {{ {fleet} }}")), (1, 0));
    assert_eq!(
        fired(&format!("fromfrom.solar_system = {{ {fleet} }}")),
        (1, 0)
    );
    assert_eq!(fired("fromfrom = { add_modifier = fx_mark }"), (1, 0));
}

/// At most one case of a `switch` runs, whatever its key.
#[test]
fn an_effect_in_a_switch_case_cannot_be_told() {
    let fleet = "create_fleet = { name = fx effect = { create_ship = { name = fx } } }";
    for case in ["fx_case", "default", "1", "0.5"] {
        let switch =
            |effects: &str| format!("switch = {{ trigger = fx_asked {case} = {{ {effects} }} }}");
        assert_eq!(
            left_out(&switch(fleet), ""),
            ["fx_core: create_fleet"],
            "{case}"
        );
        assert_eq!(counted(&switch(fleet), ""), (1, 0), "{case}");
        let nested = format!("from = {{ {fleet} }}");
        assert_eq!(counted(&switch(&nested), ""), (1, 0), "{case}");
        let marked = switch("add_modifier = fx_mark");
        assert_eq!(counted(&marked, ""), (1, 0), "{case}");
        let on_planet = format!("fromfrom.planet = {{ {marked} }}");
        assert_eq!(counted(&on_planet, ""), (1, 0), "{case}");
    }
}

#[test]
fn a_structure_asks_for_a_carrier_flag_as_for_a_planet_flag() {
    let marked = |word: &str, flags: &[&str]| {
        let effects =
            format!("if = {{ limit = {{ {word} = fx_scarred }} add_modifier = fx_mark }}");
        built(&effects, "", flags)
    };
    for word in ["has_carrier_flag", "has_planet_flag"] {
        assert_eq!(
            marked(word, &["fx_scarred"]),
            (text(&["fx_mark"]), Vec::new()),
            "{word}"
        );
        assert_eq!(marked(word, &[]), (Vec::new(), Vec::new()), "{word}");
    }
    for set in [
        "set_carrier_flag = fx_scarred",
        "set_timed_carrier_flag = { flag = fx_scarred days = 30 }",
    ] {
        let effects = format!(
            "{set} if = {{ limit = {{ has_carrier_flag = fx_scarred }} add_modifier = fx_mark }}"
        );
        assert_eq!(
            built(&effects, "", &[]),
            (text(&["fx_mark"]), Vec::new()),
            "{set}"
        );
    }
}

#[test]
fn a_structure_says_which_effects_it_leaves_to_chance() {
    for (key, effects) in [
        (
            "random_list",
            "random_list = { 50 = { add_modifier = fx_mark } 50 = { } }",
        ),
        (
            "locked_random_list",
            "locked_random_list = { 50 = { add_modifier = fx_mark } 50 = { } }",
        ),
        ("random", "random = { chance = 50 add_modifier = fx_mark }"),
    ] {
        let (modifiers, unsure) = built(effects, "", &[]);
        assert_eq!(modifiers, Vec::<String>::new(), "{key}");
        assert_eq!(unsure.len(), 1, "{key}: {unsure:?}");
        assert!(
            unsure[0].contains("fx_mark") && unsure[0].ends_with(&format!(" in a {key}")),
            "{unsure:?}"
        );
    }
}

#[test]
fn a_script_file_that_cannot_be_parsed_is_a_diagnostic() {
    let broken = "namespace = fx\ncountry_event = {\n\tid = fx.1\n";
    let files = [
        "events/fx.txt",
        "common/on_actions/fx.txt",
        "common/scripted_effects/fx.txt",
    ];
    for file in files {
        let (_dir, gd) = common::hand_written(&[COMMON, (file, broken)]);
        let found: Vec<(&Path, usize)> = gd
            .diagnostics
            .iter()
            .filter_map(|d| match d {
                Diagnostic::ParseError { file, offset, .. } => Some((file.as_path(), *offset)),
                _ => None,
            })
            .collect();
        assert_eq!(found.len(), 1, "{file}: {found:?}");
        assert!(found[0].0.ends_with(file), "{found:?}");
        assert_eq!(found[0].1, broken.find('{').expect("a brace"), "{file}");
    }
}

#[test]
fn a_government_type_is_told_by_its_folder_and_needs_no_weight() {
    let (_dir, gd) = common::hand_written(&[
        (
            "common/governments/fx.txt",
            "gov_weighed = { weight = { base = 10 } }\ngov_plain = { ruler_title = RT_KING }\n",
        ),
        (
            "common/governments/civics/fx.txt",
            "civic_weighed = { weight = { base = 10 } }\n",
        ),
        (
            "common/governments/authorities/fx.txt",
            "auth_plain = { }\n",
        ),
    ]);
    let types: Vec<(&str, f64)> = gd
        .governments
        .iter()
        .map(|def| (def.key.as_str(), def.weight.base))
        .collect();
    assert_eq!(types, [("gov_weighed", 10.0), ("gov_plain", 0.0)]);
}

const LAYOUTS: &str = "common/solar_system_initializers/00_fx.txt";

/// An install whose one layout, `fx_layout`, has a planet whose `init_effect` runs `body`, and
/// runs `system` itself.
fn layout(body: &str, system: &str) -> (tempfile::TempDir, GameData) {
    let text = format!(
        "fx_layout = {{
	class = rl_single
	usage = misc_system_init
	usage_odds = 5
	planet = {{ count = 1 class = star orbit_distance = 0 }}
	change_orbit = 40
	planet = {{ count = 1 class = pc_rock orbit_distance = 20 init_effect = {{ {body} }} }}
	init_effect = {{ {system} }}
}}
"
    );
    let files: Vec<(&str, &str)> = FILES
        .iter()
        .map(|&(rel, held)| (rel, if rel == LAYOUTS { &text } else { held }))
        .collect();
    common::hand_written(&files)
}

#[test]
fn a_layouts_carrier_flag_is_stated_of_its_body() {
    let (_dir, gd) = layout(
        "set_carrier_flag = fx_carried
		if = { limit = { always = yes } set_carrier_flag = fx_maybe }",
        "",
    );
    let init = gd.initializers.get("fx_layout").expect("fx_layout");
    let stated = &init.planets[1].stated;
    assert_eq!(stated.flags, ["fx_carried"]);
    let unread: Vec<(&str, u32)> = stated
        .script
        .iter()
        .map(|raw| (raw.key.as_str(), raw.modelled))
        .collect();
    assert_eq!(unread, [("if", 1)], "the flag behind the check is counted");
}

#[test]
fn a_layout_may_fire_any_event_and_leave_to_chance_what_a_new_system_is_built_without() {
    for kind in [
        "country_event",
        "carrier_event",
        "system_event",
        "starbase_event",
    ] {
        let fires = format!("{kind} = {{ id = fx.1 }}");
        for (body, system) in [(fires.as_str(), ""), ("", fires.as_str())] {
            let (_dir, gd) = layout(body, system);
            assert_eq!(
                layouts::of(&gd, "fx_layout"),
                Eligibility::Special,
                "{kind}, in the body: {}",
                system.is_empty()
            );
        }
    }
    for (chance, effect) in [
        ("random_list = { 50 = {", "} }"),
        ("locked_random_list = { 50 = {", "} }"),
        ("random = { chance = 50", "}"),
    ] {
        let (_dir, gd) = layout(&format!("{chance} set_carrier_flag = fx {effect}"), "");
        assert_eq!(
            layouts::of(&gd, "fx_layout"),
            Eligibility::Special,
            "{chance}"
        );
        let (_dir, gd) = layout(&format!("{chance} fx_unknown = yes {effect}"), "");
        assert_eq!(
            layouts::of(&gd, "fx_layout"),
            Eligibility::Unsupported(Unsupported::Effect("fx_unknown".to_owned())),
            "{chance}"
        );
    }
}

/// A counted `while` is built turn by turn, so what it plants is not also left out.
#[test]
fn what_a_counted_loop_plants_is_not_left_out() {
    let plants = "create_archaeological_site = fx_site add_anomaly = { category = fx_find }";
    for (block, out) in [
        ("while = { count = 2", Vec::new()),
        (
            "random_list = { 50 =",
            vec![LeftOut::DigSite, LeftOut::Anomaly],
        ),
    ] {
        let body = match block.ends_with('=') {
            true => format!("{block} {{ {plants} }} }}"),
            false => format!("{block} {plants} }}"),
        };
        let (_dir, gd) = layout(&body, "");
        let init = gd.initializers.get("fx_layout").expect("fx_layout");
        assert_eq!(init.planets[1].left_out, out, "{block}");
    }
}

/// The chain of `fx_layout`, whose planet runs `body` and whose own effects are `system`.
fn chained(body: &str, system: &str) -> Chain {
    let (_dir, gd) = layout(body, system);
    chain::walk(&gd.scripts, &gd.initializers, "fx_layout")
}

#[test]
fn a_layouts_chain_reads_every_word_that_sets_a_planet_flag() {
    for set in [
        "set_planet_flag = fx_set",
        "set_carrier_flag = fx_set",
        "set_timed_planet_flag = { flag = fx_set days = 30 }",
        "set_timed_carrier_flag = { flag = fx_set days = 30 }",
    ] {
        assert_eq!(chained(set, "").planet_flags, ["fx_set"], "{set}");
    }
}

/// `effect` in each block that runs it by chance and keeps the scope it stands in.
fn by_chance(effect: &str) -> [String; 3] {
    [
        format!("random_list = {{ 50 = {{ {effect} }} }}"),
        format!("locked_random_list = {{ 50 = {{ {effect} }} }}"),
        format!("random = {{ chance = 50 {effect} }}"),
    ]
}

#[test]
fn a_target_saved_by_chance_names_the_layouts_system() {
    for effects in by_chance("save_event_target_as = fx_here") {
        assert_eq!(
            chained("", &effects).system_targets,
            ["fx_here"],
            "{effects}"
        );
    }
}

#[test]
fn a_wormhole_spawned_by_chance_stands_in_the_layouts_system() {
    for effects in by_chance("spawn_natural_wormhole = { bypass_type = wormhole }") {
        let (_dir, gd) = layout("", &effects);
        let init = gd.initializers.get("fx_layout").expect("fx_layout");
        assert_eq!(init.bypasses.own.len(), 1, "{effects}");
    }
}

#[test]
fn a_structure_spawned_by_chance_stands_in_the_layouts_system() {
    for effects in by_chance("spawn_megastructure = { type = fx_gate }") {
        let (_dir, gd) = layout("", &effects);
        let init = gd.initializers.get("fx_layout").expect("fx_layout");
        let rows: Vec<(&str, bool)> = init
            .megastructures
            .iter()
            .map(|row| (row.kind.as_str(), row.always))
            .collect();
        assert_eq!(rows, [("fx_gate", false)], "{effects}");
    }
}

#[test]
fn a_day_one_claim_and_spawn_by_chance_stay_on_the_system_looped_over() {
    let effect = "spawn_natural_wormhole = { bypass_type = wormhole } \
        create_starbase = { owner = event_target:fx_owner size = starbase_outpost }";
    for effects in by_chance(effect) {
        let event = format!(
            "namespace = fx
event = {{
	id = fx.1
	immediate = {{ every_system = {{ limit = {{ has_star_flag = fx_star }} {effects} }} }}
}}
"
        );
        let (_dir, gd) = common::hand_written(&[
            COMMON,
            (
                "common/on_actions/00_fx.txt",
                "on_game_start = {\n\tevents = { fx.1 }\n}\n",
            ),
            ("events/fx.txt", &event),
        ]);
        let claims = gd.scripts.claims();
        let owned: Vec<&[String]> = claims
            .all()
            .iter()
            .map(|claim| &claim.required_flags[..])
            .collect();
        assert_eq!(owned, [["fx_star".to_owned()]], "{effects}");
        let spawned: Vec<(&[String], bool)> = claims
            .placements()
            .all()
            .iter()
            .map(|placed| (&placed.required_flags[..], placed.sited))
            .collect();
        assert_eq!(spawned, [(&["fx_star".to_owned()][..], true)], "{effects}");
    }
}

#[test]
fn a_spawned_planet_loses_the_flags_removed_by_either_word() {
    for word in ["remove_planet_flag", "remove_carrier_flag"] {
        let stage = format!(
            "fx_core = {{
	on_build_complete = {{
		spawn_planet = {{
			class = pc_rock
			location = fromfrom.planet
			orbit_location = yes
			orbit_distance_offset = 5
			size = 10
			init_effect = {{ set_planet_flag = fx_gone set_carrier_flag = fx_kept {word} = fx_gone }}
		}}
	}}
}}
"
        );
        let (_dir, gd) = common::hand_written(&[("common/megastructures/fx.txt", &stage)]);
        let laid = lay_out(&gd, "fx_core", &Plan::default()).expect("fx_core");
        let [planet] = &laid.planets[..] else {
            panic!("{word}: {laid:?}");
        };
        let flags: Vec<String> = planet
            .flags
            .iter()
            .map(|flag| format!("{flag:?}"))
            .collect();
        assert_eq!(flags.len(), 1, "{word}: {flags:?}");
        assert!(flags[0].contains("fx_kept"), "{word}: {flags:?}");
        assert_eq!(planet.unfollowed, Vec::<String>::new(), "{word}");
    }
}

#[test]
fn a_marker_modifier_set_beside_a_carrier_flag_is_offered_with_it() {
    let (_dir, gd) = common::hand_written(&[
        (
            "common/static_modifiers/00_fx.txt",
            "fx_marker = {
	icon = \"gfx/interface/icons/planet_modifiers/pm_fx.dds\"
	icon_frame = 1
}
",
        ),
        (
            "common/scripted_effects/00_fx.txt",
            "fx_mark = {
	set_carrier_flag = fx_marked
	add_modifier = { modifier = fx_marker }
}
",
        ),
    ]);
    let choices = gd.modifier_choices();
    let choice = choices.iter().find(|choice| choice.modifier == "fx_marker");
    assert_eq!(
        choice.map(|choice| &choice.flags),
        Some(&text(&["fx_marked"]))
    );
}

/// The intro of `precursor_1`, an event of `kind`, whose `immediate` runs `effects`.
fn intro(kind: &str, effects: &str) -> (tempfile::TempDir, GameData) {
    let events = format!(
        "namespace = fx
{kind} = {{
	id = fx.1
	trigger = {{ solar_system = {{ has_star_flag = precursor_1 }} }}
	immediate = {{ {effects} }}
}}
"
    );
    common::hand_written(&[
        (
            "common/precursor_civilizations/00_fx.txt",
            "precursor_1 = {\n}\n",
        ),
        (
            "common/on_actions/00_fx.txt",
            "on_survey_planet = {\n\trandom_events = { 6 = fx.1 }\n}\n",
        ),
        ("events/fx.txt", &events),
    ])
}

#[test]
fn an_intro_sets_the_carrier_flag_on_the_planet_surveyed() {
    for (kind, scope) in [("ship_event", "from"), ("carrier_event", "root")] {
        let (_dir, gd) = intro(kind, &format!("{scope} = {{ set_carrier_flag = fx_seen }}"));
        let start = gd.precursor_start("precursor_1").expect("a start");
        assert_eq!(
            start.planet.flags,
            [PrecursorFlag {
                holder: PrecursorScope::Planet,
                name: "fx_seen".to_owned(),
                suffix: None,
            }],
            "{kind}"
        );
    }
}

#[test]
fn an_intro_treats_every_kind_of_event_and_chance_alike() {
    for kind in ["planet_event", "carrier_event", "system_event"] {
        let fires = |days: &str| format!("from = {{ {kind} = {{ id = fx.2 {days} }} }}");
        let (_dir, gd) = intro("ship_event", &fires("days = 30"));
        let replay = gd.precursor_intro("precursor_1").expect("an intro");
        assert_eq!(replay.skipped, [format!("{kind} fx.2, delayed")]);
        let (_dir, gd) = intro("ship_event", &fires(""));
        let replay = gd.precursor_intro("precursor_1").expect("an intro");
        assert_eq!(
            replay.skipped,
            [format!("{kind} fx.2 on the planet surveyed")]
        );
        assert!(gd.add_precursor(0, "precursor_1").is_ok(), "{kind}");
    }
    for chance in ["random_list = { 50", "while = { count = 2 hidden_effect"] {
        let effects = format!("{chance} = {{ set_global_flag = fx_rolled }} }}");
        let (_dir, gd) = intro("ship_event", &effects);
        let replay = gd.precursor_intro("precursor_1").expect("an intro");
        assert_eq!(
            replay.unknown,
            ["set_global_flag fx_rolled behind a condition"],
            "{chance}"
        );
    }
}

#[test]
fn an_intros_event_on_the_surveying_ship_is_left_out_and_named() {
    let (_dir, gd) = intro("ship_event", "ship_event = { id = fx.2 }");
    let replay = gd.precursor_intro("precursor_1").expect("an intro");
    assert_eq!(replay.skipped, ["ship_event fx.2 on the surveying ship"]);
    assert!(gd.add_precursor(0, "precursor_1").is_ok());
}

/// A tomb world's chance effects are named one by one, and its tooltips not at all.
#[test]
fn what_a_tomb_world_leaves_to_chance_is_named() {
    let (_dir, gd) = common::hand_written(&[
        COMMON,
        (
            "common/scripted_effects/fx.txt",
            "nuke_pre_ftls_effect = {
	set_carrier_flag = fx_nuked
	tooltip = { add_deposit = d_told }
	locked_random_list = {
		50 = { add_deposit = d_rolled }
		50 = { }
	}
	random = { chance = 5 add_deposit = d_lucky }
}
",
        ),
    ]);
    let edit = gd.delete_pre_ftl(&common::open_4_5(), 37, true);
    let Op::DeletePreFtl {
        leave: PreFtlRemains::TombWorld(world),
        ..
    } = edit.op
    else {
        panic!("{:?}", edit.op);
    };
    assert_eq!(world.flags, ["fx_nuked"]);
    assert_eq!(world.deposits, Vec::<String>::new());
    assert_eq!(
        edit.left_out,
        [
            "add_deposit d_rolled behind a condition",
            "add_deposit d_lucky behind a condition",
        ]
    );
}

/// Every script file below `dir`.
fn scripts(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a script folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            scripts(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "txt") {
            out.push(path);
        }
    }
}

/// Where the install first uses each word it writes as a key.
struct Words {
    /// Every key, with the first file it is in.
    keys: BTreeMap<String, String>,
    /// The key each block of `events/` that has an `id` opens with.
    events: BTreeSet<String>,
    /// The names [`SCRIPTED`] defines.
    scripted: BTreeSet<String>,
}

fn words() -> Words {
    fn keys(node: &Node, src: &[u8], file: &Path, out: &mut BTreeMap<String, String>) {
        for child in node.children() {
            // An `event_target:` names a target, whatever its ending.
            if let Some(key) = child.key_str(src).filter(|key| !key.contains(':'))
                && (key.ends_with("_flag") || key.ends_with("_event"))
                && !out.contains_key(key)
            {
                out.insert(key.to_owned(), file.display().to_string());
            }
            keys(child, src, file, out);
        }
    }
    let mut found = Words {
        keys: BTreeMap::new(),
        events: BTreeSet::new(),
        scripted: BTreeSet::new(),
    };
    let install = find_install(None).expect("an install");
    for folder in ["common", "events", "map"].into_iter().chain(SCRIPTED) {
        let mut files = Vec::new();
        scripts(&install.join(folder), &mut files);
        for file in files {
            let src = fs::read(&file).expect("a script");
            let Ok(root) = cst::parse_script(&src, 0) else {
                continue;
            };
            if SCRIPTED.contains(&folder) {
                let defined = root.children().iter().filter_map(|def| def.key_str(&src));
                found.scripted.extend(defined.map(str::to_owned));
                continue;
            }
            keys(&root, &src, &file, &mut found.keys);
            if folder == "events" {
                let blocks = root.children().iter();
                let events = blocks.filter(|block| block.find("id", &src).is_some());
                found
                    .events
                    .extend(events.filter_map(|event| Some(event.key_str(&src)?.to_owned())));
            }
        }
    }
    found
}

#[test]
fn the_install_writes_no_flag_or_event_word_the_reader_does_not_know() {
    if !common::have_install() {
        return;
    }
    let words = words();
    let scripted = |key: &str| words.scripted.contains(key);
    let mut unknown = BTreeMap::new();
    let mut unused: BTreeSet<&str> = FLAGS_NOT_EDITED.into_iter().chain([POLICY]).collect();
    for (key, file) in &words.keys {
        let Some(rest) = key.strip_suffix("_flag") else {
            continue;
        };
        let holder = ["set_timed_", "set_", "has_", "remove_"]
            .iter()
            .find_map(|verb| rest.strip_prefix(verb));
        let written = holder.filter(|holder| !scripted(key) && !holder.contains('$'));
        let Some(holder) = written else {
            continue;
        };
        let ignored =
            unused.remove(holder) || holder == POLICY || FLAGS_NOT_EDITED.contains(&holder);
        if !ignored && FlagLevel::of_script(holder).is_none() {
            unknown.insert(key, file);
        }
    }
    assert_eq!(unknown, BTreeMap::new());
    assert_eq!(
        unused,
        BTreeSet::new(),
        "ignored, and the game no longer writes it"
    );

    let unread: Vec<&String> = words
        .events
        .iter()
        .filter(|key| !fires_event(key))
        .collect();
    assert_eq!(unread, Vec::<&String>::new());
    let mut unused: BTreeSet<&str> = NOT_EVENTS.into_iter().collect();
    let unknown: BTreeMap<&String, &String> = words
        .keys
        .iter()
        .filter(|(key, _)| key.ends_with("_event") && !scripted(key) && !fires_event(key))
        .filter(|(key, _)| !(unused.remove(key.as_str()) || NOT_EVENTS.contains(&key.as_str())))
        .collect();
    assert_eq!(unknown, BTreeMap::new());
    assert_eq!(
        unused,
        BTreeSet::new(),
        "ignored, and the game no longer writes it"
    );
}

/// Every flag a new 4.6 game holds is in the catalogue, but for the two kinds the game sets
/// itself: a system's region of `common/resource_regions`, and an origin only one empire may
/// have, marked as used.
#[test]
fn the_catalogue_knows_each_flag_the_4_6_sample_holds() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let session = common::open_4_6();
    let graph = session.graph();
    let mut held: BTreeSet<(FlagLevel, String)> = BTreeSet::new();
    let mut hold = |level: FlagLevel, flags: &[sgf_core::views::Flag]| {
        held.extend(flags.iter().map(|flag| (level, flag.name.clone())));
    };
    hold(FlagLevel::Global, &graph.global_flags);
    for country in &graph.countries {
        hold(FlagLevel::Country, &country.flags);
    }
    let details = session.details().expect("details");
    for system in graph.systems.values() {
        hold(FlagLevel::System, &system.flags);
        for planet in details
            .raw(system.id)
            .into_iter()
            .flat_map(|raw| &raw.planets)
        {
            hold(FlagLevel::Planet, &planet.flags);
        }
    }
    assert!(held.contains(&(FlagLevel::Planet, "ancient_history_planet".to_owned())));
    let missing: Vec<&(FlagLevel, String)> = held
        .iter()
        .filter(|(level, name)| !gd.flag_catalogue.contains(*level, name))
        .filter(|(level, name)| match level {
            FlagLevel::System => !name.starts_with("resource_region_"),
            FlagLevel::Global => name != "origin_shattered_ring_used",
            _ => true,
        })
        .collect();
    assert_eq!(missing, Vec::<&(FlagLevel, String)>::new());
}
