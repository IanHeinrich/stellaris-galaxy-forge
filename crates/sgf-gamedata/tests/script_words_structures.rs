//! What a finished structure runs, through each word that fires an event or sets a flag: what the
//! add writes, and what it counts as left out.

use sgf_core::ops::{ConstructionModifier, MegastructurePlace, ModifierHost, Op, TimedModifier};
use sgf_core::session::Session;
use sgf_core::views::details::{ConstructionSite, SiteBody};
use sgf_gamedata::GameData;
use sgf_gamedata::generate::{HostMoons, megastructure_op};

use crate::common;
use crate::script_words::text;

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
    let forge = gd
        .structures
        .megastructures
        .get("fx_forge")
        .expect("fx_forge");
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
    let core = gd
        .structures
        .megastructures
        .get("fx_core")
        .expect("fx_core");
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
