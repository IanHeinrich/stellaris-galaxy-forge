//! The paragons an install defines: read from throwaway scripts in each shape the base game
//! writes them in, then who the real one says can be added.

use std::collections::BTreeMap;

use sgf_core::projections::name::NameTemplate;
use sgf_core::views::leader_roster::{NewParagon, ParagonSpecies};
use sgf_gamedata::GameData;
use sgf_gamedata::paragons::{ParagonOffer, ParagonRefusal, ParagonVersion, ParagonView};

use crate::common;

const LOC: &str = "\u{feff}l_english:
 ada:0 \"Ada of the Reach\"
 ada_desc:0 \"Found adrift.\"
 ada_says:0 \"Onward.\"
";

const CLASSES: &str = "official = { }\ncommander = { }\nscientist = { }\n";
const TIERS: &str = "tier_plain = { tier = 1 }\ntier_known = { tier = 2 }\n";
/// `AQU` needs a DLC, `ROB` is a machine and `HID` is never rolled, so `NOR` is the one normal
/// class any game can roll.
const SPECIES: &str = "AQU = { archetype = BIOLOGICAL randomized = { has_dlc = aquatics } }
HID = { archetype = BIOLOGICAL randomized = no }
NOR = { archetype = BIOLOGICAL leader_age_min = 30 leader_age_max = 30 }
ROB = { archetype = ROBOT leader_age_min = 7 leader_age_max = 7 }
";

/// `sgf_creator` makes a leader in a country of their own and `sgf_hire` takes on a copy, as
/// the base game's `ethic_leader_creator` and `ethic_leader_hire_effect` do.
const EFFECTS: &str = r#"
sgf_creator = {
	create_country = {
		name = UNKNOWN
		type = global_event
		effect = { save_event_target_as = waiting }
	}
	event_target:waiting = {
		create_species = {
			name = UNKNOWN
			class = $SPECIES$
			portrait = $PORTRAIT$
			name_list = $NAME_LIST|random_class$
			traits = { trait = "trait_enduring" }
			effect = { save_event_target_as = its_species }
		}
		create_leader = {
			class = $CLASS$
			tier = $TIER|tier_known$
			species = event_target:its_species
			name = $NAME$
			skill = 4
			[[GENDER]
				gender = $GENDER$
			]
			background_ethic = ethic_$ETHIC$
			custom_description = $NAME$_desc
			custom_catch_phrase = $NAME$_says
			immortal = $IMMORTAL$
			hide_age = $HIDEAGE|IMMORTAL$
			randomize_traits = no
			effect = {
				save_event_target_as = offered
				set_leader_flag = in_window
				set_variable = { which = leader_pending_negative_traits_unmodified value = 1 }
			}
		}
	}
	event_target:offered = {
		set_owner = root
		exile_leader_as = offered_exile
	}
}
sgf_hire = {
	clone_leader = {
		target = event_target:offered
		effect = { set_owner = root }
	}
	last_created_leader = {
		save_global_event_target_as = $GLOBAL$
		set_leader_flag = $GLOBAL$
		leader_event = { id = fx.90 }
	}
	remove_country_flag = offering
	set_timed_country_flag = { flag = leader_recruited_recently days = 10 }
	change_variable = { which = paragon_chance_negative value = 1 }
}
sgf_beasts = {
	create_species = {
		class = $SPECIES$
		portrait = beast
		effect = { save_event_target_as = beast_species }
	}
	create_leader = {
		class = commander
		tier = tier_known
		species = event_target:beast_species
		name = $NAME$
		custom_description = $NAME$_desc
		randomize_traits = no
		set_age = 39
		effect = { save_global_event_target_as = $NAME$_target }
	}
}
sgf_turn_back = {
	delete_fleet = { target = event_target:turncoat_fleet }
	create_species = { class = ROB portrait = goo }
	create_leader = {
		class = official
		tier = tier_known
		species = last_created_species
		name = turncoat
		custom_description = turncoat_desc
		randomize_traits = no
	}
}
"#;

/// The event every hire fires, which only leaves a mark on the empire.
const MARK: &str = "
leader_event = {
	id = fx.90
	hide_window = yes
	is_triggered_only = yes
	immediate = { owner = { set_country_flag = scientist_level_4 } }
}
";

fn install(events: &str) -> (tempfile::TempDir, GameData) {
    install_with(events, "")
}

/// [`install`], with `effects` beside [`EFFECTS`].
fn install_with(events: &str, effects: &str) -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        ("localisation/english/fx_l_english.yml", LOC),
        ("common/leader_classes/00_classes.txt", CLASSES),
        ("common/leader_tiers/00_tiers.txt", TIERS),
        ("common/species_classes/00_classes.txt", SPECIES),
        ("common/scripted_effects/00_effects.txt", EFFECTS),
        ("common/scripted_effects/01_more.txt", effects),
        (
            "common/on_actions/00_on_actions.txt",
            "on_country_ethos_changed = { events = { fx.80 } }\n",
        ),
        ("events/fx.txt", &format!("{MARK}{events}")),
    ])
}

/// Event `id` making `name` through `sgf_creator` with `params` and then `made`, and hiring them
/// with `hire` beside `sgf_hire`.
fn window(id: &str, name: &str, params: &str, made: &str, hire: &str) -> String {
    format!(
        "country_event = {{
	id = {id}
	immediate = {{
		hidden_effect = {{
			sgf_creator = {{ NAME = {name} {params} }}
			last_created_leader = {{ {made} }}
		}}
		set_global_flag = {name}_met
	}}
	option = {{
		name = HIRE
		tag = hire_leader
		allow = {{ is_gestalt = no }}
		hidden_effect = {{ sgf_hire = {{ GLOBAL = {name}_target }} }}
		{hire}
	}}
	option = {{
		name = DISMISS
		tag = dismiss_leader
		hidden_effect = {{ event_target:offered = {{ kill_leader = yes }} }}
		remove_global_flag = {name}_met
	}}
}}
"
    )
}

const PLAIN: &str = "CLASS = official SPECIES = NOR PORTRAIT = face ETHIC = pacifist IMMORTAL = no";

fn paragon<'v>(views: &'v [ParagonView], key: &str) -> &'v ParagonView {
    let mut found = views.iter().filter(|view| view.key == key);
    let view = found.next().unwrap_or_else(|| panic!("no {key}"));
    assert!(found.next().is_none(), "{key} is listed once");
    view
}

fn only<'v>(views: &'v [ParagonView], key: &str) -> &'v ParagonVersion {
    match paragon(views, key).versions.as_slice() {
        [version] => version,
        versions => panic!("{key}: {versions:?}"),
    }
}

fn added(version: &ParagonVersion) -> (&NewParagon, bool, &[String]) {
    match &version.offer {
        ParagonOffer::Add {
            paragon,
            minds_ethics,
            left_out,
        } => (paragon, *minds_ethics, left_out),
        ParagonOffer::Refused { reason } => panic!("refused: {reason:?}"),
    }
}

fn refusal(version: &ParagonVersion) -> Option<ParagonRefusal> {
    match version.offer {
        ParagonOffer::Add { .. } => None,
        ParagonOffer::Refused { reason } => Some(reason),
    }
}

#[test]
fn a_leader_made_by_a_scripted_effect_is_read_whole() {
    let (_dir, gd) = install(&window(
        "fx.1",
        "ada",
        "CLASS = official SPECIES = random_non_machine PORTRAIT = face GENDER = female \
         ETHIC = pacifist IMMORTAL = no",
        "add_trait = { trait = governor } add_trait = kindly set_age = 61",
        "set_global_flag = ada_hired set_country_flag = has_ada paint_it = blue",
    ));
    let views = gd.paragon_views();
    let ada = paragon(&views, "ada");
    assert_eq!(
        (ada.name.as_str(), &ada.source),
        ("Ada of the Reach", &None)
    );
    let version = only(&views, "ada");
    assert_eq!(version.portrait.as_deref(), Some("face"));
    assert_eq!(version.description.as_deref(), Some("Found adrift."));
    assert_eq!(version.catch_phrase.as_deref(), Some("Onward."));
    let (read, minds_ethics, left_out) = added(version);
    let text = |text: &str| Some(text.to_owned());
    let texts = |texts: &[&str]| {
        texts
            .iter()
            .map(|&text| text.to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        *read,
        NewParagon {
            class: "official".to_owned(),
            tier: "tier_known".to_owned(),
            portrait: "face".to_owned(),
            name: NameTemplate::plain("ada"),
            age: 61,
            level: 4,
            gender: text("female"),
            traits: texts(&["governor", "kindly"]),
            ethic: text("ethic_pacifist"),
            species: ParagonSpecies {
                class: "NOR".to_owned(),
                name_list: None,
                traits: texts(&["trait_enduring"]),
            },
            custom_description: text("ada_desc"),
            custom_catch_phrase: text("ada_says"),
            immortal: false,
            event_leader: false,
            hide_age: false,
            flags: texts(&["in_window", "ada_target"]),
            event_target: text("ada_target"),
            global_flags: texts(&["ada_met", "ada_hired"]),
        }
    );
    assert!(!minds_ethics);
    assert_eq!(left_out, ["paint_it blue", "set_country_flag has_ada"]);
}

/// Of the leaders whose age the script leaves to the game, one of `ROB` is always seven.
#[test]
fn parameters_left_out_take_their_defaults_and_an_unsaid_age_that_of_the_species() {
    let immortal =
        "CLASS = commander SPECIES = ROB PORTRAIT = face ETHIC = pacifist IMMORTAL = yes";
    let events = [
        window("fx.1", "ada", immortal, "", ""),
        window("fx.2", "bob", &format!("{immortal} HIDEAGE = no"), "", ""),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for (key, hides) in [("ada", true), ("bob", false)] {
        let (read, ..) = added(only(&views, key));
        assert_eq!((read.immortal, read.hide_age), (true, hides), "{key}");
        assert_eq!((read.age, &read.gender), (7, &None), "{key}");
    }
}

/// One written out in an event, in a branch, whom the event it fires hires by handing over.
#[test]
fn a_leader_made_in_an_earlier_event_is_found_from_the_one_that_hires() {
    let (_dir, gd) = install(
        "
country_event = {
	id = fx.1
	immediate = { IF = {
		limit = { NOT = { has_global_flag = made } }
		create_species = {
			class = NOR
			portrait = face
			traits = random
			effect = { save_event_target_as = own_species }
		}
		create_leader = {
			class = scientist
			tier = tier_known
			event_leader = yes
			species = event_target:own_species
			name = \"ada\"
			custom_description = ada_desc
			randomize_traits = no
			leader_age_min = 50
			leader_age_max = 52
			skill = 1
			traits = { trait = gone }
		}
		last_created_leader = {
			remove_all_traits = yes
			add_skill = 2
			add_trait = { trait = careful }
			save_global_event_target_as = found_one
			set_leader_flag = found_one
		}
	} }
	option = { country_event = { id = fx.2 days = 3 } }
}
country_event = {
	id = fx.2
	option = {
		tag = hire_leader
		event_target:found_one = { set_owner = root }
	}
}
",
    );
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert_eq!((read.class.as_str(), read.level), ("scientist", 3));
    assert_eq!(read.traits, ["careful"]);
    assert!((50..=52).contains(&read.age), "{}", read.age);
    assert!(read.event_leader);
    assert!(read.species.traits.is_empty());
    assert_eq!(read.flags, ["found_one"]);
    assert_eq!(read.event_target.as_deref(), Some("found_one"));
    assert!(left_out.is_empty(), "{left_out:?}");
}

#[test]
fn the_same_person_in_two_classes_is_two_versions() {
    let commander = PLAIN.replace("official", "commander");
    let events = [
        window("fx.1", "ada", PLAIN, "", "create_ship = { name = Reach }"),
        window("fx.2", "ada", PLAIN, "", ""),
        window("fx.3", "ada", &commander, "", ""),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    let versions = &paragon(&views, "ada").versions;
    let classes: Vec<_> = versions
        .iter()
        .map(|version| (version.class.as_str(), refusal(version)))
        .collect();
    assert_eq!(classes, [("official", None), ("commander", None)]);
}

#[test]
fn each_reason_comes_from_what_the_script_does() {
    let hiring = |name: &str, hire: &str| window(&format!("fx.{name}"), name, PLAIN, "", hire);
    let beast = "
country_event = {
	id = fx.beast
	immediate = { sgf_beasts = { SPECIES = NOR NAME = beast } }
	option = {
		tag = hire_leader
		create_fleet = { effect = {
			set_owner = root
			create_ship = { name = Reach }
			assign_leader = event_target:beast_target
		} }
	}
}
country_event = {
	id = fx.either
	immediate = {
		random_list = {
			50 = { sgf_beasts = { SPECIES = NOR NAME = either } }
			50 = { sgf_beasts = { SPECIES = HID NAME = either } }
		}
	}
	option = {
		tag = hire_leader
		event_target:either_target = { set_owner = root }
	}
}
country_event = {
	id = fx.guest
	immediate = { create_leader = {
		class = official
		tier = tier_known
		species = event_target:someone_elses
		name = guest
		custom_description = guest_desc
		randomize_traits = no
		effect = { save_event_target_as = guest_target }
	} }
	option = {
		tag = hire_leader
		event_target:guest_target = { set_owner = root }
	}
}
country_event = { id = fx.70 option = { name = OK } }
country_event = {
	id = fx.71
	hide_window = yes
	immediate = { set_country_flag = reward_ready }
}
";
    let events = [
        hiring("told", "country_event = { id = fx.70 }"),
        hiring("promised", "country_event = { id = fx.71 days = 90 }"),
        hiring("sent", "enable_special_project = { name = SENT }"),
        hiring("counting", "set_variable = { which = tally value = 1 }"),
        hiring("adding", "change_variable = { which = tally value = 1 }"),
        hiring("digging", "random_owned_planet = { add_deposit = d_pit }"),
        window("fx.rolled", "rolled", PLAIN, "add_trait = random_trait", ""),
        beast.to_owned(),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for (key, reason) in [
        ("told", ParagonRefusal::Story),
        ("promised", ParagonRefusal::Story),
        ("sent", ParagonRefusal::Story),
        ("counting", ParagonRefusal::State),
        ("adding", ParagonRefusal::State),
        ("digging", ParagonRefusal::State),
        ("rolled", ParagonRefusal::Unreadable),
        ("beast", ParagonRefusal::Ship),
        ("either", ParagonRefusal::LooksVary),
        ("guest", ParagonRefusal::Unreadable),
        ("turncoat", ParagonRefusal::ChangesForm),
    ] {
        assert_eq!(refusal(only(&views, key)), Some(reason), "{key}");
    }
    assert_eq!(views.len(), 11);
}

/// Whatever tidies up after an offer is said when it acts on anything else.
#[test]
fn what_a_hire_does_to_others_is_said() {
    let hire = "
		random_owned_leader = { kill_leader = yes }
		random_owned_leader = { if = { limit = { is_robot = yes } add_trait = { trait = proud } } }
		set_timed_country_flag = { flag = parade days = 30 }
		clear_global_event_target = lighthouse
		remove_global_flag = ada_met
		remove_global_flag = drought
		if = { limit = { is_ai = yes } remove_global_flag = plague }
		country_event = { id = fx.71 }
";
    let marks = "
country_event = {
	id = fx.71
	hide_window = yes
	immediate = { set_country_flag = welcomed }
}
";
    let events = window("fx.1", "ada", PLAIN, "", hire) + marks;
    let (_dir, gd) = install(&events);
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert!(read.global_flags.is_empty(), "{:?}", read.global_flags);
    assert_eq!(
        left_out,
        [
            "kill_leader",
            "add_trait proud behind a condition",
            "set_timed_country_flag parade",
            "clear_global_event_target lighthouse",
            "set_country_flag welcomed",
            "remove_global_flag drought",
            "remove_global_flag plague behind a condition",
        ]
    );
}

#[test]
fn what_only_some_games_do_to_a_leader_leaves_them_unread() {
    let maybe = |effect: &str| format!("if = {{ limit = {{ is_ai = yes }} {effect} }}");
    let offer = |id, name, made: &str, hire: &str| window(id, name, PLAIN, made, hire);
    let clone = "clone_leader = { target = event_target:offered tier = tier_plain }";
    let once_let_go = offer("fx.4", "let_go", "", "").replace(
        "remove_global_flag = let_go_met",
        &maybe("remove_global_flag = let_go_met"),
    );
    let events = [
        offer("fx.1", "flagged", "", &maybe("set_global_flag = seen")),
        offer(
            "fx.2",
            "cleared",
            "",
            &maybe("remove_global_flag = cleared_met"),
        ),
        offer(
            "fx.3",
            "named",
            &maybe("save_global_event_target_as = her"),
            "",
        ),
        once_let_go,
        offer("fx.5", "raised", "", &maybe(clone)),
        offer("fx.6", "skilled", "add_skill = { min = 1 max = 3 }", ""),
        offer("fx.7", "aged", "set_age = old", ""),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for key in ["flagged", "cleared", "named", "let_go", "skilled", "aged"] {
        let reason = refusal(only(&views, key));
        assert_eq!(reason, Some(ParagonRefusal::Unreadable), "{key}");
    }
    assert!(!views.iter().any(|view| view.key == "raised"));
}

#[test]
fn a_level_is_lowered_no_further_than_the_first() {
    let events = [
        window("fx.1", "ada", PLAIN, "add_skill = -1", ""),
        window("fx.2", "bob", PLAIN, "add_skill = -9", ""),
        window("fx.3", "cy", PLAIN, "add_skill = 99999999999", ""),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    let level = |key| added(only(&views, key)).0.level;
    assert_eq!((level("ada"), level("bob"), level("cy")), (3, 1, u32::MAX));
}

/// An event makes a leader and another hires them, `options` and `between` coming before that.
fn in_two_events(options: &str, between: &str) -> Option<ParagonRefusal> {
    let events = format!(
        "
country_event = {{
	id = fx.1
	immediate = {{
		sgf_beasts = {{ SPECIES = NOR NAME = beast }}
		event_target:beast_target = {{ add_trait = tame }}
	}}
	{options}
}}
{between}
country_event = {{
	id = fx.3
	option = {{
		tag = hire_leader
		event_target:beast_target = {{ set_owner = root }}
	}}
}}
"
    );
    let (_dir, gd) = install(&events);
    let views = gd.paragon_views();
    refusal(only(&views, "beast"))
}

#[test]
fn what_one_answer_or_a_later_event_does_to_a_leader_leaves_them_unread() {
    let unread = Some(ParagonRefusal::Unreadable);
    let feed = "event_target:beast_target = { add_trait = fed }";
    let answers = |first: &str, second: &str| {
        format!(
            "option = {{ {first} country_event = {{ id = fx.3 }} }}
	option = {{ {second} country_event = {{ id = fx.3 }} }}"
        )
    };
    assert_eq!(in_two_events(&answers("", ""), ""), None);
    assert_eq!(in_two_events(&answers(feed, ""), ""), unread);
    assert_eq!(in_two_events(&answers("", feed), ""), unread);

    let on = "option = { country_event = { id = fx.2 } }";
    let between = |does: &str| {
        format!(
            "country_event = {{ id = fx.2 immediate = {{ {does} }}
	option = {{ country_event = {{ id = fx.3 }} }} }}"
        )
    };
    assert_eq!(in_two_events(on, &between("")), None);
    assert_eq!(in_two_events(on, &between(feed)), unread);
}

/// Followed to the walk's eighth call, either would run ten million statements and more.
#[test]
fn effects_that_call_each_other_or_too_many_others_end() {
    let ten = |call: &str| format!("10 = {{ {call} = yes }} ").repeat(10);
    let mut effects = format!(
        "sgf_ping = {{ sgf_beasts = {{ SPECIES = NOR NAME = $NAME$ }} random_list = {{ {} }} }}
sgf_pong = {{ random_list = {{ {} }} }}
sgf_wide_7 = {{ add_unity = 1 }}
",
        ten("sgf_pong"),
        ten("sgf_ping"),
    );
    for level in 0..7 {
        let next = ten(&format!("sgf_wide_{}", level + 1));
        effects += &format!("sgf_wide_{level} = {{ random_list = {{ {next} }} }}\n");
    }
    let event = |id: &str, makes: &str, name: &str| {
        format!(
            "country_event = {{
	id = {id}
	immediate = {{ {makes} }}
	option = {{ tag = hire_leader event_target:{name}_target = {{ set_owner = root }} }}
}}
"
        )
    };
    let events = [
        event("fx.1", "sgf_ping = { NAME = looped }", "looped"),
        event(
            "fx.2",
            "sgf_beasts = { SPECIES = NOR NAME = lost } sgf_wide_0 = yes",
            "lost",
        ),
    ];
    let (_dir, gd) = install_with(&events.concat(), &effects);
    let views = gd.paragon_views();
    assert_eq!(refusal(only(&views, "looped")), None);
    let lost = refusal(only(&views, "lost"));
    assert_eq!(lost, Some(ParagonRefusal::Unreadable));
}

/// A role a rolled leader fills, an ordinary leader and one no option hires. The `turncoat` of
/// [`EFFECTS`] needs no option.
#[test]
fn who_is_no_paragon_is_not_listed() {
    let events = [
        window("fx.1", "random", PLAIN, "", ""),
        window("fx.2", "bob", &format!("{PLAIN} TIER = tier_plain"), "", ""),
        window("fx.3", "enemy", PLAIN, "", "").replace("tag = hire_leader", ""),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    let listed: Vec<_> = views.iter().map(|view| view.key.as_str()).collect();
    assert_eq!(listed, ["turncoat"]);
}

#[test]
fn who_minds_a_change_of_ethics_has_a_flag_its_events_look_for() {
    let shift = "
country_event = {
	id = fx.80
	hide_window = yes
	immediate = { every_owned_leader = {
		limit = { has_leader_flag = devoted NOT = { has_leader_flag = in_window } }
		set_leader_flag = leaving
	} }
}
";
    let events = [
        window("fx.1", "ada", PLAIN, "set_leader_flag = devoted", ""),
        window("fx.2", "bob", PLAIN, "", ""),
        shift.to_owned(),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    let minds = |key| added(only(&views, key)).1;
    assert_eq!((minds("ada"), minds("bob")), (true, false));
}

#[test]
fn the_installs_paragons_are_all_judged() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    const MIND_ETHICS: [&str; 8] = [
        "NAME_babil",
        "NAME_ephari",
        "NAME_frulin",
        "NAME_hox",
        "NAME_hulaandi",
        "NAME_sybanus",
        "NAME_tahqeq",
        "NAME_tdec",
    ];
    const ADDED: [&str; 28] = [
        "NAME_Apostate",
        "NAME_Baol_leader",
        "NAME_Caretaker",
        "NAME_Mercedes",
        "NAME_Oracle",
        "NAME_authoritarian1",
        "NAME_authoritarian2",
        "NAME_egalitarian1",
        "NAME_egalitarian2",
        "NAME_leader_sidni",
        "NAME_materialist1",
        "NAME_materialist2",
        "NAME_militarist1",
        "NAME_militarist2",
        "NAME_nomadic_sage",
        "NAME_pacifist1",
        "NAME_pacifist2",
        "NAME_spiritualist1",
        "NAME_spiritualist2",
        "NAME_xenophile2",
        "NAME_xenophobe1",
        "NAME_xenophobe2",
        "ganthuata",
        "koborokra",
        "kronen",
        "morr",
        "ouwron",
        "zulyn",
    ];
    use ParagonRefusal::{ChangesForm, LooksVary, Ship, State, Story, Unreadable};
    const REFUSED: [(&str, ParagonRefusal); 19] = [
        ("NAME_Astrocreator_Azaryn", Ship),
        ("NAME_CaptainNess", Story),
        ("NAME_Exakeides", Story),
        ("NAME_Formless_leader", Story),
        ("NAME_Gray", ChangesForm),
        ("NAME_PrimalHunter", Ship),
        ("NAME_PrimalRancher", Ship),
        ("NAME_Reth_Unddol", Ship),
        ("NAME_S8751", Ship),
        ("NAME_Skrand_Sharpbeak", Ship),
        ("NAME_The_Beholder", Ship),
        ("NAME_Tuborek", Unreadable),
        ("NAME_nomadic_caregiver", State),
        ("NAME_nomadic_champion", State),
        ("NAME_nomadic_naturalist", Story),
        ("NAME_nomadic_princess", Story),
        ("NAME_nomadic_revenant", State),
        ("NAME_survivalist_scru", LooksVary),
        ("NAME_xenophile1", Ship),
    ];
    let expected: BTreeMap<&str, Option<ParagonRefusal>> = (ADDED.into_iter())
        .chain(MIND_ETHICS)
        .map(|key| (key, None))
        .chain(REFUSED.map(|(key, reason)| (key, Some(reason))))
        .collect();

    let views = gd.paragon_views();
    let mut judged = BTreeMap::new();
    let mut mind_ethics = Vec::new();
    for view in &views {
        assert_ne!(view.name, view.key, "their name is localised");
        for version in &view.versions {
            let reason = refusal(version);
            assert_eq!(*judged.entry(view.key.as_str()).or_insert(reason), reason);
            assert!(version.description.is_some(), "{}", view.key);
            if let ParagonOffer::Add {
                paragon,
                minds_ethics,
                ..
            } = &version.offer
            {
                assert!(
                    gd.portraits.get(&paragon.portrait).is_some(),
                    "{}",
                    view.key
                );
                assert!(gd.species_classes.get(&paragon.species.class).is_some());
                assert!(!paragon.traits.is_empty(), "{}", view.key);
                if *minds_ethics {
                    mind_ethics.push(view.key.as_str());
                }
            }
        }
    }
    assert_eq!(judged, expected);
    mind_ethics.sort_unstable();
    assert_eq!(mind_ethics, MIND_ETHICS);
    let sidni = &paragon(&views, "NAME_leader_sidni").versions;
    let classes: Vec<_> = sidni.iter().map(|version| version.class.as_str()).collect();
    assert_eq!(classes, ["official", "commander"]);

    let pinned: Vec<_> = [
        "NAME_Caretaker",
        "NAME_Mercedes",
        "NAME_leader_sidni",
        "NAME_tahqeq",
    ]
    .iter()
    .flat_map(|key| &paragon(&views, key).versions)
    .map(added)
    .collect();
    insta::with_settings!({snapshot_path => "snapshots/paragons", prepend_module_to_snapshot => false}, {
        insta::assert_debug_snapshot!("pinned", pinned);
    });
}
