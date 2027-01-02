//! The traits a species can have, read from a throwaway install, then from the real Stellaris
//! install when this machine has one.

use sgf_gamedata::GameData;
use sgf_gamedata::textures::TextureView;
use sgf_gamedata::views::{ClimateTrait, SpeciesTraitKind, SpeciesTraitView};

use crate::common;

const LOC: &str = "\u{feff}l_english:
 trait_clever:0 \"Clever\"
 trait_clever_desc:0 \"§LQuick to learn.§!\"
 trait_robot_clever:0 \"$trait_clever$\"
 MOD_POP_HAPPINESS:0 \"Happiness\"
 MOD_LEADER_LIFESPAN_ADD:0 \"Leader Lifespan\"
 mod_pc_dry_habitability:0 \"Dry Habitability\"
 mod_unread_add:0 \"[GetSomethingElse] Points\"
 TRAIT_INFERTILE:0 \"§RCannot reproduce naturally§!\"
 TRAIT_IMPROVES_LEADERS:0 \"Leaders from this species have additional traits\"
 TRAIT_FORCED_HAPPINESS:0 \"§YNot Affected by Happiness§!\"
 TRAIT_IMMORTAL_LEADERS:0 \"$MOD_LEADER_LIFESPAN_ADD$: §GImmortal§!\"
 eats:0 \"£food£ Upkeep per 100 Pops: §R+$@appetite|*0$§!\"
 crowds:0 \"Usage: $@crowd|*0$\"
 only:0 \"Only this\"
 lives_on:0 \"Leader Lifespan: §GImmortal§!\"
";

const CLASSES: &str = "MAM = { archetype = BIOLOGICAL trait = \"trait_flesh\" }
PLANT = { archetype = BIOLOGICAL trait = \"trait_flesh\" }
ROCK = { archetype = LITHOID trait = trait_stone }
ROBOT = { archetype = ROBOT }
CHIMERA = { archetype = MIXED }
ODD = { archetype = NOWHERE }
SHIPS = { }
";

const ARCHETYPES: &str = "BIOLOGICAL = { }
LITHOID = { inherit_trait_points_from = BIOLOGICAL }
ROBOT = { robotic = yes }
MIXED = { inherit_traits_from = { BIOLOGICAL ROBOT } }
";

fn install(traits: &str) -> Vec<(&'static str, String)> {
    let text = str::to_owned;
    vec![
        ("localisation/english/a_l_english.yml", text(LOC)),
        ("common/species_classes/00.txt", text(CLASSES)),
        ("common/species_archetypes/00.txt", text(ARCHETYPES)),
        (
            "common/planet_classes/00.txt",
            text("pc_dry = { colonizable = yes }\n"),
        ),
        (
            "common/scripted_variables/00.txt",
            text("@price = 3\n@appetite = 1.0\n@crowd = 25000\n"),
        ),
        (
            "common/scripted_triggers/00.txt",
            text("modded_in = { always = yes }\n"),
        ),
        (
            "common/inline_scripts/traits/dry.txt",
            text(
                "bound_to_planet_classes = { $CLASS$ }\nhidden = yes\nmodifier = { $CLASS$_habitability = 0.8 }\n",
            ),
        ),
        ("common/traits/00.txt", text(traits)),
    ]
}

fn read(traits: &str) -> (tempfile::TempDir, GameData) {
    let files = install(traits);
    let files: Vec<(&str, &str)> = files.iter().map(|(at, text)| (*at, &**text)).collect();
    common::hand_written(&files)
}

/// The traits of an install, with those `traits` a mod adds or replaces in its file `at`.
fn modded(base: &str, at: &str, traits: &str) -> Vec<SpeciesTraitView> {
    let files = install(base);
    let files: Vec<(&str, &str)> = files.iter().map(|(at, text)| (*at, &**text)).collect();
    let added = [(at, traits)];
    let (_dir, gd) = common::hand_written_with_mods(&files, &[("a_mod", &added)]);
    gd.species_trait_views()
}

fn views(traits: &str) -> Vec<SpeciesTraitView> {
    read(traits).1.species_trait_views()
}

/// The only trait.
fn view(body: &str) -> SpeciesTraitView {
    views(&format!("trait_one = {{\n{body}\n}}\n")).remove(0)
}

fn get<'a>(views: &'a [SpeciesTraitView], key: &str) -> &'a SpeciesTraitView {
    (views.iter().find(|view| view.key == key)).unwrap_or_else(|| panic!("{key} is read"))
}

/// What the card of the only trait lists, and whether it does more.
fn card(body: &str) -> (Vec<String>, bool) {
    shown(&view(body))
}

fn shown(view: &SpeciesTraitView) -> (Vec<String>, bool) {
    let plain = (view.effects.iter()).all(|group| {
        group.heading.is_none()
            && group.who.is_empty()
            && group.except.is_empty()
            && group.classes.is_empty()
            && !group.per_level
    });
    assert!(plain && view.effects.len() < 2, "{:?}", view.effects);
    let lines = view.effects.iter().flat_map(|group| group.lines.clone());
    (lines.collect(), view.unlisted)
}

#[test]
fn every_trait_with_no_leader_class_is_a_species_trait() {
    let (_dir, gd) = read(
        "trait_clever = { cost = 2 }
        leader_trait_bold = { leader_class = all }
        trait_robot_clever = { cost = 2 }
        trait_auto_dry = { inline_script = { script = traits/dry CLASS = pc_dry } }
        trait_unnamed_thing = { }",
    );
    let views = gd.species_trait_views();
    let names: Vec<(&str, &str)> = (views.iter())
        .map(|view| (view.key.as_str(), view.name.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("trait_clever", "Clever"),
            ("trait_robot_clever", "Clever"),
            ("trait_auto_dry", "Auto Dry"),
            ("trait_unnamed_thing", "Unnamed Thing"),
        ]
    );
    assert_eq!(views[0].description.as_deref(), Some("Quick to learn."));
    assert_eq!(gd.leader_trait_views().len(), 1);
    let dry = get(&views, "trait_auto_dry");
    assert!(dry.hidden && !views[0].hidden);
    assert_eq!(dry.kind, SpeciesTraitKind::Climate);
    assert_eq!(shown(dry).0, ["§G+80%§! Dry Habitability"]);
}

#[test]
fn a_mods_trait_names_its_mod() {
    let views = modded(
        "trait_clever = { cost = 2 }",
        "common/traits/zz.txt",
        "trait_added = { cost = 1 }",
    );
    assert_eq!(get(&views, "trait_clever").source, None);
    let source = get(&views, "trait_added").source.as_deref();
    assert_eq!(source, Some("a_mod"));
}

#[test]
fn what_a_trait_costs_sorts_it() {
    use SpeciesTraitKind::{Climate, Negative, Other, Positive};

    let sorted = |body: &str| {
        let view = view(body);
        (view.kind, view.cost)
    };
    assert_eq!(sorted("cost = 2"), (Positive, Some(2.0)));
    assert_eq!(sorted("cost = @price"), (Positive, Some(3.0)));
    assert_eq!(
        sorted("cost = -1 tags = { positive }"),
        (Negative, Some(-1.0))
    );
    assert_eq!(sorted("cost = 0 tags = { positive }"), (Other, Some(0.0)));
    assert_eq!(sorted("tags = { negative }"), (Other, None));
    assert_eq!(
        sorted("cost = { base = 4 modifier = { add = -1 modded_in = yes } }"),
        (Positive, Some(4.0))
    );
    for climate in [
        "cost = 0 ideal_planet_class = pc_dry",
        "bound_to_planet_classes = { pc_dry }",
        "auto_mod_habitability = yes",
    ] {
        assert_eq!(sorted(climate).0, Climate, "{climate}");
    }
    assert_eq!(
        sorted("cost = 1 bound_to_planet_classes = { pc_dry }").0,
        Positive
    );
    let views = views("trait_pc_dry_preference = { } trait_pc_nowhere_preference = { }");
    assert_eq!(views[0].kind, Climate);
    assert_eq!(views[1].kind, Other);
}

/// Whose species are expected to have a preference, whichever trait it is of `views` that says so.
fn expected(views: &[SpeciesTraitView]) -> Vec<&str> {
    let mut out: Vec<&str> = (views.iter())
        .filter_map(|view| match view.climate.as_ref()? {
            ClimateTrait::Preference { expected_of } => Some(expected_of),
            ClimateTrait::Beside => None,
        })
        .flatten()
        .map(String::as_str)
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

#[test]
fn a_climate_trait_is_a_preference_or_stands_beside_one() {
    let sort = |body: &str| view(body).climate;
    let open = || {
        Some(ClimateTrait::Preference {
            expected_of: vec![],
        })
    };
    assert_eq!(sort("bound_to_planet_classes = { pc_dry }"), open());
    assert_eq!(sort("ideal_planet_class = pc_dry"), open());
    for beside in [
        "auto_mod_habitability = yes",
        "cost = 1 auto_mod_habitability = yes",
        "hidden = yes bound_to_planet_classes = { pc_dry }",
    ] {
        assert_eq!(sort(beside), Some(ClimateTrait::Beside), "{beside}");
    }
    assert_eq!(sort("cost = 1 bound_to_planet_classes = { pc_dry }"), None);
    assert_eq!(sort("hidden = yes"), None);
    let views = views("trait_pc_dry_preference = { cost = 1 }");
    assert_eq!(views[0].climate, open());
}

#[test]
fn a_class_is_expected_to_have_a_preference_the_game_offers_it_and_not_every_class() {
    let of = |allows: &str| {
        let traits = format!("trait_pc_dry_preference = {{ {allows} }}");
        expected(&views(&traits)).join(" ")
    };
    assert_eq!(
        of("allowed_archetypes = { BIOLOGICAL }"),
        "CHIMERA MAM PLANT"
    );
    assert_eq!(of("species_class = { ODD SHIPS }"), "ODD SHIPS");
    // Nothing settles it: open to every class, or to an archetype no file defines.
    assert_eq!(of(""), "");
    assert_eq!(of("allowed_archetypes = { NOWHERE }"), "");
    assert_eq!(
        of("allowed_archetypes = { BIOLOGICAL } archetype_override = { is_ai = yes }"),
        ""
    );
    assert_eq!(of("hidden = yes allowed_archetypes = { BIOLOGICAL }"), "");
}

#[test]
fn a_mods_climate_traits_count_as_the_games_do() {
    let base = "trait_pc_dry_preference = { allowed_archetypes = { BIOLOGICAL } }
        trait_auto = { auto_mod_habitability = yes allowed_archetypes = { BIOLOGICAL } }";
    let organic = ["CHIMERA", "MAM", "PLANT"];
    // One file more, and a file in place of the game's, which leaves only the mod's traits.
    let added = modded(
        base,
        "common/traits/zz.txt",
        "trait_metal_preference = { bound_to_planet_classes = { pc_dry }
            allowed_archetypes = { ROBOT } }
        trait_mod_auto = { auto_mod_habitability = yes allowed_archetypes = { LITHOID } }",
    );
    assert_eq!(expected(&added), ["CHIMERA", "MAM", "PLANT", "ROBOT"]);
    let auto = get(&added, "trait_mod_auto");
    assert_eq!(auto.climate, Some(ClimateTrait::Beside));
    assert_eq!(auto.source.as_deref(), Some("a_mod"));
    let replaced = modded(base, "common/traits/00.txt", base);
    assert!((replaced.iter()).all(|view| view.source.as_deref() == Some("a_mod")));
    assert_eq!(expected(&replaced), organic);
}

#[test]
fn opposites_go_both_ways_and_name_only_species_traits() {
    let views = views(
        "trait_fast = { opposites = { \"trait_slow\" trait_gone leader_trait_bold trait_fast } }
        trait_slow = { }
        trait_still = { opposites = { trait_fast trait_slow } }
        leader_trait_bold = { leader_class = all }",
    );
    assert_eq!(views[0].opposites, ["trait_slow", "trait_still"]);
    assert_eq!(views[1].opposites, ["trait_fast", "trait_still"]);
    assert_eq!(views[2].opposites, ["trait_fast", "trait_slow"]);
}

#[test]
fn a_trait_is_barred_only_from_the_classes_the_game_surely_refuses() {
    let barred = |body: &str| view(body).barred_classes;
    let none: [&str; 0] = [];
    assert_eq!(barred("cost = 1"), none);
    // MIXED takes the traits of BIOLOGICAL and ROBOT; what NOWHERE and no archetype take is
    // not known.
    assert_eq!(
        barred("allowed_archetypes = { BIOLOGICAL }"),
        ["ROBOT", "ROCK"]
    );
    assert_eq!(
        barred("allowed_archetypes = { LITHOID }"),
        ["CHIMERA", "MAM", "PLANT", "ROBOT"]
    );
    assert_eq!(
        barred("allowed_archetypes = { BIOLOGICAL } species_class = { PLANT }"),
        ["CHIMERA", "MAM", "ODD", "ROBOT", "ROCK", "SHIPS"]
    );
    assert_eq!(
        barred(
            "allowed_archetypes = { BIOLOGICAL } species_class = { PLANT }
            species_class_override = { has_ascended = yes }"
        ),
        ["ROBOT", "ROCK"]
    );
    assert_eq!(
        barred(
            "allowed_archetypes = { BIOLOGICAL }
            archetype_override = { from = { has_technology = tech_any } }"
        ),
        none
    );
    assert_eq!(
        view("species_class = { PLANT } portrait_override = { mam1 rep2 }").portraits,
        ["mam1", "rep2"]
    );
}

#[test]
fn the_game_puts_back_the_trait_a_class_is_given() {
    let views = views("trait_flesh = { } trait_stone = { } trait_metal = { }");
    assert_eq!(views[0].put_back_for, ["MAM", "PLANT"]);
    assert_eq!(views[1].put_back_for, ["ROCK"]);
    assert!(views[2].put_back_for.is_empty());
}

#[test]
fn a_card_lists_what_the_games_tooltip_does() {
    assert_eq!(
        card(
            "modifier = { pop_happiness = 0.1 leader_lifespan_add = -40 }
            custom_tooltip_with_modifiers = eats
            infertile = yes
            improves_leaders = yes
            immortal_leaders = no
            sapient = yes
            resources = { category = planet_pops_traits upkeep = { food = 1 } }"
        ),
        (
            vec![
                "§G+10%§! Happiness".to_owned(),
                "§R-40§! Leader Lifespan".to_owned(),
                "§RCannot reproduce naturally§!".to_owned(),
                "Leaders from this species have additional traits".to_owned(),
                "£food£ Upkeep per 100 Pops: §R+1§!".to_owned(),
            ],
            false
        )
    );
    // The trait's own text stands in for its modifiers.
    assert_eq!(
        card("modifier = { pop_happiness = 0.1 } custom_tooltip = only"),
        (vec!["Only this".to_owned()], false)
    );
    // One that says the same as the game's text for a flag is listed once.
    assert_eq!(
        card("immortal_leaders = yes custom_tooltip_with_modifiers = lives_on").0,
        ["Leader Lifespan: §GImmortal§!"]
    );
    assert_eq!(
        card("forced_happiness = yes").0,
        ["§YNot Affected by Happiness§!"]
    );
    assert_eq!(card("cost = 1"), (Vec::new(), false));
}

#[test]
fn a_card_says_when_it_leaves_something_out() {
    let none = Vec::<String>::new;
    let happy = vec!["§G+5%§! Happiness".to_owned()];
    let triggered = |when: &str| {
        card(&format!(
            "triggered_species_modifier = {{ {when} pop_happiness = 0.05 }}"
        ))
    };
    assert_eq!(triggered(""), (happy.clone(), false));
    assert_eq!(
        triggered("potential = { modded_in = yes }"),
        (happy.clone(), false)
    );
    assert_eq!(triggered("potential = { always = no }"), (none(), false));
    for unsure in [
        "potential = { exists = from from = { is_gestalt = no } }",
        "potential = { has_trait = trait_clever }",
        "mult = value:something",
    ] {
        assert_eq!(triggered(unsure), (none(), true), "{unsure}");
    }
    for untold in [
        "triggered_pop_group_modifier = { pop_happiness = 0.05 }",
        "triggered_planet_growth_habitability_modifier = { pop_happiness = 0.05 }",
        "triggered_planet_pop_group_modifier_for_species = { pop_happiness = 0.05 }",
        "country_modifier = { pop_happiness = 0.05 }",
        "resources = { category = planet_pops_traits upkeep = { food = 1 } }",
        "forced_integration = { species = other }",
        "sapient = no",
        "triggered_desc = { exclusive_trigger = { exists = from } text = only }",
        "triggered_desc = { trigger = { exists = from } text = only }",
        "modifier = { unread_add = 1 }",
        "modifier = { pop_happiness = @missing }",
        "custom_tooltip_with_modifiers = no_such_text",
        // The game shortens a number this large in a way that is not known.
        "custom_tooltip = crowds",
    ] {
        assert_eq!(card(untold), (none(), true), "{untold}");
    }
    // The trait's own text says what its pops eat, not what else it changes.
    for (more, unlisted) in [
        ("resources = { upkeep = { food = 1 } }", false),
        ("triggered_pop_group_modifier = { pop_happiness = 5 }", true),
        ("sapient = no", true),
    ] {
        for text in ["custom_tooltip", "custom_tooltip_with_modifiers"] {
            let shown = card(&format!("{text} = only {more}"));
            assert_eq!(shown, (vec!["Only this".to_owned()], unlisted), "{more}");
        }
    }
}

#[test]
fn a_text_that_shuts_out_the_others_is_all_a_card_says() {
    let with = |when: &str| {
        card(&format!(
            "modifier = {{ pop_happiness = 0.1 }}
            triggered_desc = {{ exclusive_trigger = {{ {when} }} text = only }}"
        ))
    };
    let happy = || vec!["§G+10%§! Happiness".to_owned()];
    assert_eq!(with("always = yes"), (vec!["Only this".to_owned()], false));
    assert_eq!(with("always = no"), (happy(), false));
    assert_eq!(with("exists = from"), (happy(), true));
}

#[test]
fn an_icon_is_the_one_named_or_the_one_of_the_traits_own_name() {
    let traits = "trait_plain = { }
        trait_named = { icon = \"gfx/interface/icons/traits/other.dds\" }
        trait_stacked = { icon = {
            layer = { icon = gfx/interface/icons/traits/other.dds }
            layer = { icon = gfx/interface/icons/traits/trait_plain.dds }
        } }
        trait_without = { }";
    let solid = |rgba: [u8; 4]| common::dds(4, &[vec![rgba; 16]]);
    let files = install(traits);
    let mut files: Vec<(&str, Vec<u8>)> = (files.into_iter())
        .map(|(at, text)| (at, text.into_bytes()))
        .collect();
    files.push((
        "gfx/interface/icons/traits/trait_plain.dds",
        solid([200, 0, 0, 255]),
    ));
    files.push((
        "gfx/interface/icons/traits/other.dds",
        solid([0, 200, 0, 255]),
    ));
    let (_dir, gd) = common::hand_written_bytes(&files);
    let (_cache, textures) = common::temp_textures();
    let views = gd.species_trait_views();
    assert_eq!(views[3].icon, None);
    for view in &views[..3] {
        let key = view.icon.as_deref().expect("an icon");
        let TextureView { error, .. } = gd.texture(&textures, key);
        assert_eq!(error, None, "{key}");
    }
}

#[test]
fn the_real_install_shows_no_raw_key_in_a_species_trait_and_bakes_its_icon() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views = gd.species_trait_views();
    assert!(views.len() > 300, "{}", views.len());
    let words = |text: &str| text.split('£').step_by(2).collect::<String>();
    let mut without = Vec::new();
    for view in &views {
        assert!(
            gd.leaders.leader_traits.get(&view.key).is_none(),
            "{}",
            view.key
        );
        assert!(!view.name.contains(['$', '§', '[', '_']), "{}", view.name);
        let (lines, _) = shown(view);
        if lines.is_empty() {
            without.push(view.key.as_str());
        }
        for line in &lines {
            assert!(
                !words(line).trim().is_empty()
                    && !words(line).contains(['$', '[', ']', '@', '_', '\n']),
                "{}: {line}",
                view.key
            );
        }
        for other in &view.opposites {
            let back = &get(&views, other).opposites;
            assert!(back.contains(&view.key), "{} and {other}", view.key);
        }
    }
    assert!(without.len() < 25, "{without:?}");
    let icons: Vec<String> = views.iter().filter_map(|view| view.icon.clone()).collect();
    assert_eq!(icons.len(), views.len());
    let (_cache, textures) = common::temp_textures();
    for icon in gd.textures(&textures, &icons) {
        assert_eq!(icon.error, None, "{}", icon.key);
    }
}

#[test]
fn the_real_install_gives_these_species_traits() {
    use SpeciesTraitKind::{Climate, Negative, Other, Positive};

    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views = gd.species_trait_views();
    let told = |key: &str| {
        let view = get(&views, key);
        (view.name.as_str(), view.kind, shown(view).0)
    };
    let one = |line: &str| vec![line.to_owned()];
    assert_eq!(
        told("trait_intelligent"),
        (
            "Intelligent",
            Positive,
            one("§G+10%§! Job Efficiency for Researcher jobs")
        )
    );
    assert_eq!(
        told("trait_organic"),
        (
            "Organic",
            Other,
            one("£food£ Food Upkeep per 100 £pop£ Pops: §R+1§!")
        )
    );
    let tundra = told("trait_pc_tundra_preference");
    assert_eq!((tundra.0, tundra.1), ("Tundra Preference", Climate));
    assert_eq!(tundra.2[0], "§G+80%§! Tundra Habitability");
    assert_eq!(told("trait_slow_breeders").1, Negative);
    for (key, unlisted) in [
        ("trait_organic", false),
        ("trait_lithoid", true),
        ("trait_presapient_stage", true),
    ] {
        assert_eq!(get(&views, key).unlisted, unlisted, "{key}");
    }
    let adjusted = get(&views, "trait_cyborg_climate_adjustment_dry");
    assert_eq!((adjusted.kind, &adjusted.climate), (Positive, &None));
    let auto = get(&views, "trait_auto_hab_preference");
    assert_eq!(auto.climate, Some(ClimateTrait::Beside));
    let expected = expected(&views);
    for class in ["MAM", "LITHOID", "ROBOT", "MACHINE"] {
        assert!(expected.contains(&class), "{class}");
    }
    assert!(!expected.contains(&"SWARM"));
    let cybernetic = get(&views, "trait_cybernetic");
    assert!(cybernetic.unlisted);
    assert!(
        (cybernetic.opposites.iter()).any(|key| key == "trait_psionic"),
        "{:?}",
        cybernetic.opposites
    );
    let given = |key: &str, class: &str| {
        let view = get(&views, key);
        assert!(!view.barred_classes.iter().any(|each| each == class));
        view.put_back_for.iter().any(|each| each == class)
    };
    assert!(given("trait_organic", "MAM") && given("trait_infernal", "INF"));
    assert!(given("trait_lithoid", "LITHOID") && given("trait_machine_unit", "MACHINE"));
    assert!(!given("trait_mechanical", "ROBOT") && !given("trait_hive_mind", "MAM"));
    let barred = &get(&views, "trait_robot_power_drills").barred_classes;
    assert!(barred.iter().any(|class| class == "MAM"));
    assert!(get(&views, "trait_redundant_module").hidden);
}
