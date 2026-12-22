//! What a leader trait's card says it does, read from a throwaway install, then from the real
//! Stellaris install when this machine has one.

use sgf_gamedata::GameData;
use sgf_gamedata::views::{LeaderTraitView, TraitAudience, TraitEffectsView};

use crate::common;

const LOC: &str = "\u{feff}l_english:
 THIS_LEADER_TXT:0 \"£leader£ §YThis Leader§!\"
 EMPIRE_EFFECTS_TXT:0 \"§YCouncil Effects§!\"
 PLANET_EFFECTS_TXT:0 \"Governor Effects\"
 FLEET_EFFECTS_TXT:0 \"Fleet Effects\"
 ARMY_EFFECTS_TXT:0 \"Army Effects\"
 SCIENCE_SHIP_EFFECTS_TXT:0 \"Science Ship Effects\"
 GALCOM_EFFECTS_TXT:0 \"$GALCOM_NAME|Y$ Effects\"
 GALACTIC_COMMUNITY:0 \"Galactic Community\"
 TRAIT_IMMORTAL_LEADERS:0 \"Leader Lifespan: §GImmortal§!\"
 NO_RETREAT_DESC:0 \"§RFleet cannot use Emergency FTL.§!\"
 MOD_SHIP_FIRE_RATE_MULT:0 \"Fire Rate\"
 MOD_LEADER_SPECIES_EXP_GAIN:0 \"Experience Gain\"
 mod_planet_crime_add:0 \"[GetCrimeDeviancy]\"
 PLANET_CRIME_TITLE:0 \"Crime\"
 mod_unread_add:0 \"[GetSomethingElse] Points\"
 MOD_PLANET_STABILITY_ADD:0 \"Stability\"
 mod_planet_guards_stability_add:0 \"£mod_planet_stability_add£ Produced per 100 [GetGuards]\"
 mod_planet_nameless_stability_add:0 \"£mod_planet_nothing_add£ Produced per 100 Guards\"
 mod_ship_hull_regen_add_perc:0 \"Hull Regen\"
 mod_endless_add:0 \"[GetEndless] Points\"
 guards:0 \"[guard.GetIcon] many [GetGuard]\"
 guard:0 \"Guards\"
 endless:0 \"[GetEndless]\"
 emptied:0 \"First line\\n§YOn death§!:\\n$t$[Unknown.GetName]\"
 per_level:0 \"$NAME$ for each war: $VALUE$\"
 texts:0 \"$PLANET_EFFECTS_TXT$:\\n$t$- Stability: §G+$@calm|1$§!\\n$t$Every 100 [Unknown.GetName]:\\n$tt$Never shown\\n$t$Share: $@calm|0%$\"
 t:0 \"    \"
 tt:0 \"        \"
 added:0 \"And a £unity£ note\"
 only:0 \"Only this\"
 in_war:0 \"While at war:\"
 on_council:0 \"No effect on the council\"
";

const SCRIPTED_LOC: &str = "defined_text = {
    name = GetCrimeDeviancy
    text = { trigger = { is_gestalt = yes } localization_key = PLANET_DEVIANCY }
    default = PLANET_CRIME_TITLE
}
defined_text = { name = GetGuards default = guards }
defined_text = { name = GetGuard default = guard }
defined_text = { name = GetEndless default = endless }
";

const CLASSES: &str = "official = { icon = 1 }
commander = { icon = 1 }
scientist = { icon = 1 can_research_tech = yes }
";

fn read(traits: &str) -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        ("localisation/english/a_l_english.yml", LOC),
        ("common/leader_classes/00.txt", CLASSES),
        ("common/scripted_variables/00.txt", "@calm = 0.5\n"),
        (
            "common/script_values/00.txt",
            "plain_value = { base = 2 modifier = { add = 5 is_ruler = yes } }\n\
             counted_value = { base = 1 complex_trigger_modifier = { trigger = count } }\n",
        ),
        ("common/scripted_loc/00.txt", SCRIPTED_LOC),
        (
            "common/scripted_triggers/00.txt",
            "rules_calm = { hidden_trigger = { owner? = { is_nomadic = no } } is_ruler = no }\n",
        ),
        ("common/traits/00.txt", traits),
    ])
}

/// The only trait.
fn view(body: &str) -> LeaderTraitView {
    let (_dir, gd) = read(&format!("a_trait = {{\n{body}\n}}\n"));
    gd.leader_trait_views().remove(0)
}

/// The effects of the only trait, as `heading (whom for) [classes]: line; line`.
fn card(body: &str) -> Vec<String> {
    view(body).effects.iter().map(shown).collect()
}

fn shown(group: &TraitEffectsView) -> String {
    let heading = group.heading.as_deref().unwrap_or("-");
    let who = (group.who.iter()).map(|who| format!("{who:?}"));
    let except = (group.except.iter()).map(|who| format!("not {who:?}"));
    let per_level = group.per_level.then(|| "per level".to_owned());
    let whom: Vec<String> = who.chain(except).chain(per_level).collect();
    let whom = match whom.is_empty() {
        true => String::new(),
        false => format!(" ({})", whom.join(", ")),
    };
    let classes = group.classes.join(" ");
    let lines = group.lines.join("; ");
    format!("{heading}{whom} [{classes}]: {lines}")
}

#[test]
fn modifiers_are_grouped_by_what_they_apply_to() {
    assert_eq!(
        card(
            "leader_class = { commander scientist }
            modifier = { ship_fire_rate_mult = 0.1 }
            self_modifier = { species_leader_exp_gain = -0.25 }
            councilor_modifier = { ship_fire_rate_mult = @calm }
            galcom_modifier = { ship_fire_rate_mult = 0.05 }
            planet_modifier = { planet_crime_add = -5 unread_add = 1 ship_fire_rate_mult = @missing }
            immortal_leaders = yes
            can_retreat = no"
        ),
        [
            "This Leader [commander scientist]: -25% Experience Gain; Leader Lifespan: §GImmortal§!",
            "Governor Effects [commander scientist]: -5 Crime",
            "Fleet Effects [scientist]: §RFleet cannot use Emergency FTL.§!",
            "Science Ship Effects [scientist]: +10% Fire Rate",
            "Fleet Effects [commander]: +10% Fire Rate; §RFleet cannot use Emergency FTL.§!",
            "Galactic Community Effects [commander scientist]: +5% Fire Rate",
            "Council Effects [commander scientist]: +50% Fire Rate",
        ]
    );
}

#[test]
fn a_custom_text_replaces_the_modifiers_and_an_added_one_follows_them() {
    let modifiers = "leader_class = { official }\nplanet_modifier = { planet_crime_add = 1 }";
    assert_eq!(
        card(&format!("{modifiers}\ncustom_tooltip = texts")),
        ["Governor Effects [official]: Stability: §G+0.5§!; Share: 50%"]
    );
    assert_eq!(
        card(&format!(
            "{modifiers}\ncustom_tooltip_with_modifiers = added"
        )),
        [
            "Governor Effects [official]: +1 Crime",
            "- [official]: And a £unity£ note"
        ]
    );
    assert_eq!(
        card(&format!(
            "{modifiers}\ntriggered_desc = {{ exclusive_trigger = {{ is_ruler = no }} text = only }}"
        )),
        ["- [official]: Only this"]
    );
}

#[test]
fn a_block_shows_only_its_own_text_unless_it_says_otherwise() {
    let block = |more: &str| {
        card(&format!(
            "leader_class = {{ official }}
            planet_modifier = {{ custom_tooltip = only {more} planet_crime_add = 1 }}"
        ))
    };
    assert_eq!(block(""), ["Governor Effects [official]: Only this"]);
    assert_eq!(
        block("show_only_custom_tooltip = no"),
        ["Governor Effects [official]: +1 Crime; Only this"]
    );
}

#[test]
fn a_triggered_modifier_says_who_it_is_for_or_is_left_out() {
    let block = |potential: &str| {
        card(&format!(
            "leader_class = {{ official }}
            triggered_planet_modifier = {{ potential = {{ {potential} }} planet_crime_add = 1 }}"
        ))
    };
    let usual = ["Governor Effects [official]: +1 Crime"];
    assert_eq!(block("is_ruler = no exists = owner"), usual);
    assert_eq!(block("leader_class = official"), usual);
    assert_eq!(block("leader_class = commander"), [""; 0]);
    for (potential, label) in [
        ("is_ruler = yes", TraitAudience::Ruler),
        ("owner = { is_gestalt = yes }", TraitAudience::Gestalt),
        (
            "owner = { has_authority = auth_hive_mind }",
            TraitAudience::HiveMind,
        ),
        (
            "owner = { has_origin = origin_wilderness }",
            TraitAudience::Wilderness,
        ),
        (
            "owner = { has_authority = auth_machine_intelligence }",
            TraitAudience::MachineIntelligence,
        ),
        (
            "owner = { is_individual_machine = yes }",
            TraitAudience::IndividualMachine,
        ),
        ("owner = { is_nomadic = yes }", TraitAudience::Nomadic),
        (
            "owner = { OR = { is_individual_machine = yes has_authority = auth_machine_intelligence } }",
            TraitAudience::Machine,
        ),
    ] {
        assert_eq!(
            block(potential),
            [format!("Governor Effects ({label:?}) [official]: +1 Crime")],
            "{potential}"
        );
    }
    assert_eq!(block("owner = { has_civic = civic_one }"), [""; 0]);
    assert_eq!(block("some_number > 3"), [""; 0]);
}

#[test]
fn a_condition_the_game_has_words_for_is_shown_with_them() {
    assert_eq!(
        card(
            "leader_class = { commander }
            triggered_modifier = {
                potential = { is_at_war = yes }
                trigger_true_key_override = in_war
                ship_fire_rate_mult = 0.1
            }
            triggered_self_modifier = {
                potential = { is_councilor = no }
                show_if_trigger_false = yes
                trigger_false_key_override = on_council
                species_leader_exp_gain = 0.1
            }"
        ),
        [
            "This Leader [commander]: +10% Experience Gain; No effect on the council",
            "Fleet Effects [commander]: While at war:; +10% Fire Rate",
        ]
    );
}

#[test]
fn a_multiplied_modifier_is_shown_only_where_the_number_is_known() {
    let by = |mult: &str| {
        card(&format!(
            "leader_class = {{ official }}
            triggered_planet_modifier = {{ planet_crime_add = 2 mult = {mult} }}"
        ))
    };
    assert_eq!(by("3"), ["Governor Effects [official]: +6 Crime"]);
    assert_eq!(
        by("value:plain_value"),
        ["Governor Effects [official]: +4 Crime"]
    );
    assert_eq!(
        by("trigger:has_total_skill"),
        ["Governor Effects (per level) [official]: +2 Crime"]
    );
    assert_eq!(by("value:counted_value"), [""; 0]);
    assert_eq!(by("owner.trigger:num_wars"), [""; 0]);
    assert_eq!(
        by("owner.trigger:num_wars fix_key = per_level"),
        ["Governor Effects [official]: Crime for each war: +2"]
    );
}

/// The crime lines of a trait with one block for each `(potential, amount)`.
fn blocks(of: &[(&str, i32)]) -> Vec<String> {
    let blocks = of.iter().map(|(potential, amount)| {
        format!(
            "triggered_planet_modifier = {{ potential = {{ {potential} }} planet_crime_add = {amount} }}\n"
        )
    });
    card(&format!(
        "leader_class = {{ official }}\n{}",
        blocks.collect::<String>()
    ))
}

#[test]
fn a_block_another_kind_of_empire_has_its_own_of_says_whom_it_leaves_out() {
    assert_eq!(
        blocks(&[
            ("owner = { is_nomadic = yes }", 2),
            ("owner = { is_nomadic = no }", 1),
        ]),
        [
            "Governor Effects (not Nomadic) [official]: +1 Crime",
            "Governor Effects (Nomadic) [official]: +2 Crime",
        ]
    );
    // One every empire has stays unlabelled beside one that adds to it.
    assert_eq!(
        blocks(&[("is_ruler = no", 1), ("owner = { is_gestalt = yes }", 2)]),
        [
            "Governor Effects [official]: +1 Crime",
            "Governor Effects (Gestalt) [official]: +2 Crime",
        ]
    );
    // So does one no other kind has anything beside.
    assert_eq!(
        blocks(&[("owner = { is_gestalt = no }", 1)]),
        ["Governor Effects [official]: +1 Crime"]
    );
    // What the others have too is said once.
    assert_eq!(
        blocks(&[
            ("owner = { is_gestalt = no }", 1),
            ("owner = { is_gestalt = yes }", 1),
        ]),
        ["Governor Effects [official]: +1 Crime"]
    );
}

#[test]
fn a_view_says_where_it_leaves_an_effect_out() {
    let unlisted = |body: &str| view(&format!("leader_class = {{ official }}\n{body}")).unlisted;
    let planet = |block: &str| unlisted(&format!("triggered_planet_modifier = {{ {block} }}"));
    let left_out = ["official"];
    assert_eq!(planet("planet_crime_add = 1"), [""; 0]);
    assert_eq!(
        planet("potential = { owner = { has_civic = a } } planet_crime_add = 1"),
        left_out
    );
    assert_eq!(
        planet("potential = { leader_class = commander } planet_crime_add = 1"),
        [""; 0]
    );
    assert_eq!(planet("planet_crime_add = @missing"), left_out);
    assert_eq!(planet("unread_add = 1"), left_out);
    assert_eq!(
        planet("planet_crime_add = 1 mult = trigger:num_wars"),
        left_out
    );
    assert_eq!(unlisted("custom_tooltip = texts"), left_out);
    assert_eq!(unlisted("custom_tooltip = missing"), left_out);
    assert_eq!(unlisted("custom_tooltip = added"), [""; 0]);
}

#[test]
fn an_ordinary_leader_empire_and_planet_have_nothing_special() {
    let usual = ["Governor Effects [official]: +1 Crime"];
    for potential in [
        "rules_calm = yes",
        "planet = { NOT = { has_modifier = slaves } NOT = { has_knights_zone = yes } }",
        "NOT = { owner = { has_technology = tech_a } }",
    ] {
        assert_eq!(blocks(&[(potential, 1)]), usual, "{potential}");
    }
    assert_eq!(blocks(&[("planet = { has_zone = zone_a }", 1)]), [""; 0]);
}

#[test]
fn a_block_that_scales_by_the_unknown_is_read_from_the_games_preview_of_it() {
    let body = "leader_class = { official }
        triggered_planet_modifier = {
            potential = { NOT = { exists = owner } }
            planet_crime_add = 3
        }
        triggered_planet_modifier = {
            potential = { exists = owner }
            planet_crime_add = 1
            mult = owner.oath
        }";
    let view = view(body);
    let effects: Vec<String> = view.effects.iter().map(shown).collect();
    assert_eq!(effects, ["Governor Effects [official]: +3 Crime"]);
    assert_eq!(view.unlisted, [""; 0]);
}

#[test]
fn a_modifier_is_named_by_its_icon_and_the_names_its_text_calls() {
    let line = |modifier: &str| {
        card(&format!(
            "leader_class = {{ official }} planet_modifier = {{ {modifier} }}"
        ))
    };
    assert_eq!(
        line("planet_guards_stability_add = 1"),
        ["Governor Effects [official]: +1 Stability Produced per 100 many Guards"]
    );
    assert_eq!(line("planet_nameless_stability_add = 1"), [""; 0]);
    assert_eq!(line("endless_add = 1"), [""; 0]);
    assert_eq!(
        line("ship_hull_regen_add_perc = 0.005"),
        ["Governor Effects [official]: +0.5 Hull Regen"]
    );
}

#[test]
fn a_line_that_heads_nothing_left_is_left_out() {
    assert_eq!(
        card("leader_class = { official }\ncustom_tooltip = emptied"),
        ["- [official]: First line"]
    );
}

#[test]
fn the_real_install_shows_no_raw_key_in_a_trait_and_leaves_few_without_effects() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut without = Vec::new();
    for view in gd.leader_trait_views() {
        if view.effects.is_empty() {
            without.push(view.key.clone());
        }
        for group in &view.effects {
            assert!(!group.lines.is_empty() && !group.classes.is_empty());
            let last = group.lines.last().expect("a line");
            assert!(!last.ends_with(':'), "{}: {last}", view.key);
            for line in group.lines.iter().chain(&group.heading) {
                // Every other piece is the name of an icon.
                let words: String = line.split('£').step_by(2).collect();
                assert!(
                    !words.trim().is_empty() && !words.contains(['$', '[', ']', '@', '_', '\n']),
                    "{}: {line}",
                    view.key
                );
            }
        }
    }
    assert!(without.len() < 10, "{without:?}");
}

#[test]
fn the_real_install_gives_these_cards() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views = gd.leader_trait_views();
    let card = |key: &str, class: &str| -> Vec<String> {
        let view = (views.iter().find(|view| view.key == key)).expect("the trait");
        (view.effects.iter())
            .filter(|group| group.classes.iter().any(|each| each == class))
            .map(|group| {
                let classes = vec![class.to_owned()];
                shown(&TraitEffectsView {
                    classes,
                    ..group.clone()
                })
            })
            .collect()
    };
    assert_eq!(
        card("leader_trait_engineer", "commander"),
        ["Military Fleet Effects [commander]: +0.5 Hull Regen Rating; +1 Armor Regen Rating",]
    );
    assert_eq!(
        card("leader_trait_judicial_subjugation", "official"),
        [
            "Planet Governor Effects [official]: -30 Crime; +5 Stability; -10% Happiness",
            "Sector Governor Effects [official]: -15 Crime; +2 Stability; -5% Happiness",
        ]
    );
    assert_eq!(
        card("subclass_commander_governor", "commander"),
        [
            "Planet Governor Effects [commander]: +1 Stability Produced per 100 Soldiers",
            "Sector Governor Effects [commander]: +0.5 Stability Produced per 100 Soldiers",
            "- [commander]: §GVeteran Class focused on Governor Traits§!",
        ]
    );
    assert_eq!(
        card("leader_trait_arbiter", "commander"),
        [
            "Planet Governor Effects (not IndividualMachine) [commander]: +25% Workers Pop Resource Output; +25% Job Efficiency for Slaves; -35% Pop Upkeep; -10% Happiness; -5% Pop Growth Speed",
            "Planet Governor Effects (IndividualMachine) [commander]: +25% Workers Pop Resource Output; +25% Job Efficiency for Slaves; -35% Pop Upkeep; -10% Happiness; -5% Mechanical Pop Assembly Speed",
            "Sector Governor Effects (not IndividualMachine) [commander]: +12.5% Workers Pop Resource Output; +12.5% Job Efficiency for Slaves; -17.5% Pop Upkeep; -5% Happiness; -2.5% Pop Growth Speed",
            "Sector Governor Effects (IndividualMachine) [commander]: +12.5% Workers Pop Resource Output; +12.5% Job Efficiency for Slaves; -17.5% Pop Upkeep; -5% Happiness; -2.5% Mechanical Pop Assembly Speed",
        ]
    );
    assert_eq!(
        card("leader_trait_homesteader", "commander"),
        [
            "Home Planet Effects (not Gestalt) [commander]: +200 Farmer Jobs",
            "Home Planet Effects (Gestalt) [commander]: +200 Agri-Drone Jobs",
            "Planet Governor Effects [commander]: +5% Food Produced from Farmers",
            "Sector Governor Effects [commander]: +2.5% Food Produced from Farmers",
        ]
    );
    assert_eq!(
        card("leader_trait_honored_warmaster", "commander"),
        [
            "Planet Governor Effects [commander]: +400 Soldier Jobs; +20% Job Efficiency for Soldier jobs",
            "Sector Governor Effects [commander]: +200 Soldier Jobs; +10% Job Efficiency for Soldier jobs",
        ]
    );
}
