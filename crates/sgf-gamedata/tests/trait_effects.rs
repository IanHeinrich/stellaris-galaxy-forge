//! What a leader trait's card says it does, read from a throwaway install, then from the real
//! Stellaris install when this machine has one.

use sgf_gamedata::GameData;
use sgf_gamedata::views::{TraitCondition, TraitEffectsView};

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
 per_level:0 \"$NAME$ for each war: $VALUE$\"
 texts:0 \"$PLANET_EFFECTS_TXT$:\\n$t$- Stability: §G+$@calm|1$§!\\n$t$Every 100 [Unknown.GetName]:\\n$tt$Never shown\\n$t$Share: $@calm|0%$\"
 t:0 \"    \"
 tt:0 \"        \"
 added:0 \"And a £unity£ note\"
 only:0 \"Only this\"
 in_war:0 \"While at war:\"
 on_council:0 \"No effect on the council\"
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
        ("common/traits/00.txt", traits),
    ])
}

/// The effects of the only trait, as `heading (condition) [classes]: line; line`.
fn card(body: &str) -> Vec<String> {
    let (_dir, gd) = read(&format!("a_trait = {{\n{body}\n}}\n"));
    let views = gd.leader_trait_views();
    views[0].effects.iter().map(shown).collect()
}

fn shown(group: &TraitEffectsView) -> String {
    let heading = group.heading.as_deref().unwrap_or("-");
    let when = group.when.map(|when| format!(" ({when:?})"));
    let classes = group.classes.join(" ");
    let lines = group.lines.join("; ");
    format!("{heading}{} [{classes}]: {lines}", when.unwrap_or_default())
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
            "Fleet Effects [commander]: +10% Fire Rate; §RFleet cannot use Emergency FTL.§!",
            "This Leader [commander scientist]: -25% Experience Gain; Leader Lifespan: §GImmortal§!",
            "Council Effects [commander scientist]: +50% Fire Rate",
            "Galactic Community Effects [commander scientist]: +5% Fire Rate",
            "Governor Effects [commander scientist]: -5 Crime",
            "Science Ship Effects [scientist]: +10% Fire Rate",
            "Fleet Effects [scientist]: §RFleet cannot use Emergency FTL.§!",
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
        ("is_ruler = yes", TraitCondition::Ruler),
        ("owner = { is_gestalt = yes }", TraitCondition::Gestalt),
        (
            "owner = { has_authority = auth_hive_mind }",
            TraitCondition::HiveMind,
        ),
        (
            "owner = { has_origin = origin_wilderness }",
            TraitCondition::Wilderness,
        ),
        (
            "owner = { has_authority = auth_machine_intelligence }",
            TraitCondition::MachineIntelligence,
        ),
        (
            "owner = { is_individual_machine = yes }",
            TraitCondition::IndividualMachine,
        ),
        ("owner = { is_nomadic = yes }", TraitCondition::Nomadic),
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
            "Fleet Effects [commander]: While at war:; +10% Fire Rate",
            "This Leader [commander]: +10% Experience Gain; No effect on the council",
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
        ["Governor Effects (SkillLevel) [official]: +2 Crime"]
    );
    assert_eq!(by("value:counted_value"), [""; 0]);
    assert_eq!(by("owner.trigger:num_wars"), [""; 0]);
    assert_eq!(
        by("owner.trigger:num_wars fix_key = per_level"),
        ["Governor Effects [official]: Crime for each war: +2"]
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
