//! What a leader's page shows: the classes, traits, tiers and council seats with their names
//! and art, read from a throwaway install with a mod over it, then from the real Stellaris
//! install when this machine has one.

use image::{Rgba, RgbaImage};
use sgf_gamedata::GameData;
use sgf_gamedata::registries::leader_traits::LeaderTraitKind;
use sgf_gamedata::views::{
    CouncilPositionView, LeaderClassView, LeaderFlagBackground, LeaderTierView, LeaderTraitView,
};

use crate::common;

const LOC: &str = "\u{feff}l_english:
 official:0 \"Official\"
 leader_trait_wrecker:0 \"Wrecker\"
 leader_trait_wrecker_desc:0 \"This leader is not concerned.\"
 subclass_admiral:0 \"Admiral\"
 councilor_defense:0 \"Minister of Defense\"
 councilor_empty:0 \"\"
 civic_plain:0 \"Plain Civic\"
 CLASS_TIER_RENOWNED:0 \"§rRenowned Paragon§!\"
 CLASS_PREFIX_RENOWNED:1 \"§rRenowned \"
";

const SPRITES: &str = r#"spriteTypes = {
	spriteType = { name = "GFX_leader_icons_medium" texturefile = "gfx/sheet.dds" noOfFrames = 4 }
	spriteType = { name = "GFX_leader_bg_admiral" texturefile = "gfx/admiral.dds" }
	spriteType = { name = "GFX_leader_bg_ruler" texturefile = "gfx/ruler.dds" }
	spriteType = { name = "GFX_leader_legendary_bg_skrand" texturefile = "gfx/skrand.dds" }
	spriteType = { name = "GFX_leader_default_background" texturefile = "gfx/default.dds" }
	spriteType = { name = "GFX_icon_councilor_defense" texturefile = "gfx/defense.dds" }
	spriteType = { name = "GFX_trait_bg" texturefile = "gfx/ground.dds" }
	spriteType = { name = "GFX_trait_disabled" texturefile = "gfx/icon.dds" }
	spriteType = { name = "GFX_trait_frame" texturefile = "gfx/icon.dds" }
	spriteType = { name = "GFX_trait_tier" texturefile = "gfx/icon.dds" noOfFrames = 2 }
	spriteType = { name = "GFX_trait_tier_2" sprite_sheet_sprite_type = "GFX_trait_tier" default_frame = 2 }
	spriteType = { name = "GFX_leader_rarity_horizontal" texturefile = "gfx/sheet.dds" noOfFrames = 3 }
	spriteType = { name = "GFX_wrecker" texturefile = "gfx/icon.dds" }
	spriteType = { name = "GFX_admiral_small" texturefile = "gfx/ground.dds" }
	spriteType = { name = "GFX_admiral_medium" texturefile = "gfx/medium.dds" }
	spriteType = { name = "GFX_admiral_large" texturefile = "gfx/ground.dds" }
}
bitmapfonts = {
	textcolors = {
		R = { 252 86 70 }
		r = { 163 130 255 }
	}
}
"#;

const CLASSES: &str = "official = {
	icon = 4
	paragon_background_selector = \"backgrounds\"
}
commander = {
	icon = 1
	paragon_background_selector = \"backgrounds\"
}
envoy = {
	icon = 5
}
";

const SELECTORS: &str = "backgrounds = {
	default = \"default_background\"
	leader = {
		legendary_bg_skrand = { has_leader_flag = skrand }
		legendary_bg_missing = { has_leader_flag = missing }
		bg_admiral = { leader_class = commander }
		default_background = { always = yes }
	}
	ruler = {
		legendary_bg_skrand = { has_leader_flag = skrand }
		bg_ruler = { always = yes }
	}
}
";

const TRAITS: &str = "trait_species = {
	icon = \"gfx/icon.dds\"
}
leader_trait_wrecker = {
	leader_trait_type = veteran
	leader_class = { commander }
	inline_script = { script = trait/icon ICON = \"GFX_wrecker\" COLOUR = ground TIER = none }
}
leader_trait_wrecker_2 = {
	leader_trait_type = veteran
	leader_class = { commander }
	inline_script = { script = trait/icon ICON = GFX_wrecker COLOUR = ground TIER = 2 }
	replace_traits = { leader_trait_wrecker }
	opposites = { leader_trait_no_art trait_species leader_trait_gone }
	leader_potential_add = {
		has_paragon = yes
		OR = { host_has_dlc = \"Nemesis\" is_ruler = yes }
		NOT = { host_has_dlc = \"Overlord\" }
	}
	on_gained_effect = { add_age = 10 }
}
leader_trait_wrecker_3 = {
	leader_trait_type = veteran
	leader_class = { commander }
	inline_script = { script = trait/icon ICON = GFX_wrecker COLOUR = ground TIER = none }
	replace_traits = { leader_trait_wrecker_2 }
	leader_potential_add = { host_has_dlc = \"Nemesis\" }
	on_gained_effect = { }
}
inline_script = { script = trait/ideologue ETHIC = pacifist }
subclass_admiral = {
	leader_trait_type = subclass
	leader_class = commander
	icon = {
		layer = { icon = GFX_admiral_small visible = { NOT = { is_variable_set = size } } }
		layer = { icon = GFX_admiral_medium visible = { check_variable = { which = size value = 1 } } }
		layer = { icon = GFX_admiral_large visible = { check_variable = { which = size value = 2 } } }
	}
}
leader_trait_plain = {
	leader_class = { official commander }
	icon = \"gfx/icon.dds\"
}
leader_trait_no_art = {
	leader_trait_type = negative
	leader_class = { official }
	inline_script = { script = trait/icon ICON = GFX_gone COLOUR = ground TIER = none }
}
";

const ICON_SCRIPT: &str = "\u{feff}icon = {
	layer = { icon = \"GFX_trait_bg\" color = \"$COLOUR$\" }
	layer = { icon = \"GFX_trait_frame\" visible = { has_paragon = yes } }
	layer = { icon = $ICON$ color = \"ink\" }
	layer = { icon = \"GFX_trait_disabled\" visible = { is_ruler = yes } }
	inline_script = trait/tier_$TIER$
}
";

const IDEOLOGUE_SCRIPT: &str = "leader_trait_$ETHIC$_ideologue = {
	leader_trait_type = destiny
	leader_class = all
	inline_script = { script = trait/icon ICON = GFX_wrecker COLOUR = ground TIER = none }
}
";

const COLOURS: &str = "ground = {
	color = { 48 223 185 255 }
}
ink = {
	color = { 0 0 0 191 }
}
unread {
	color = { 1 2 3 4 }
}
";

fn definitions() -> Vec<(&'static str, &'static str)> {
    vec![
        ("localisation/english/leaders_l_english.yml", LOC),
        ("interface/leaders.gfx", SPRITES),
        ("common/leader_classes/00_classes.txt", CLASSES),
        (
            "common/leader_tiers/00_tiers.txt",
            "leader_tier_default = {\n\ttier = 1\n}\nleader_tier_renowned = {\n\ttier = 2\n}\nleader_tier_mod = {\n\ttier = 4\n}\n",
        ),
        ("common/traits/00_traits.txt", TRAITS),
        ("common/named_colors/00_colours.txt", COLOURS),
        (
            "common/scripted_triggers/00_dlc.txt",
            "has_paragon = {\n\thost_has_dlc = \"Galactic Paragons\"\n}\n",
        ),
        ("common/inline_scripts/trait/icon.txt", ICON_SCRIPT),
        (
            "common/inline_scripts/trait/ideologue.txt",
            IDEOLOGUE_SCRIPT,
        ),
        ("common/inline_scripts/trait/tier_none.txt", "\u{feff}"),
        (
            "common/inline_scripts/trait/tier_2.txt",
            "\u{feff}icon = \"GFX_trait_tier_2\"\n",
        ),
        (
            "gfx/portraits/asset_selectors/00_backgrounds.txt",
            SELECTORS,
        ),
        (
            "common/governments/councilors/00_councilors.txt",
            "councilor_defense = {\n\ticon = \"GFX_icon_councilor_defense\"\n}\ncouncilor_empty = {\n\tcivic = civic_plain\n}\ncouncilor_odd = {\n\tcivic = civic_odd\n}\n",
        ),
        (
            "common/governments/civics/00_civics.txt",
            "civic_plain = {\n}\ncivic_odd = {\n\ticon = \"gfx/interface/icons/governments/civics/civic_plain.dds\"\n}\n",
        ),
        ("gfx/interface/icons/governments/civics/civic_plain.dds", ""),
        ("gfx/icon.dds", ""),
    ]
}

fn sprite(name: &str) -> Option<String> {
    Some(format!("sprite:{name}"))
}

#[test]
fn classes_take_their_backgrounds_from_the_selector_and_no_icon_past_the_sheet() {
    let (_dir, gd) = common::hand_written_with_mods(
        &definitions(),
        &[(
            "more",
            &[(
                "common/leader_classes/more.txt",
                "envoy = {\n\ticon = 2\n}\npirate = {\n}\n",
            )],
        )],
    );
    let flagged = vec![LeaderFlagBackground {
        flag: "skrand".to_owned(),
        background: "sprite:GFX_leader_legendary_bg_skrand".to_owned(),
    }];
    let class = |key: &str, name: &str, frame: u32, background: Option<&str>| LeaderClassView {
        key: key.to_owned(),
        name: name.to_owned(),
        icon: sprite(&format!("GFX_leader_icons_medium#{frame}")),
        background: background.and_then(sprite),
        ruler_background: background.and_then(|_| sprite("GFX_leader_bg_ruler")),
        flag_backgrounds: background.map_or(Vec::new(), |_| flagged.clone()),
        source: None,
    };
    let modded = |view: LeaderClassView| LeaderClassView {
        source: Some("more".to_owned()),
        ..view
    };
    assert_eq!(
        gd.leader_class_views(),
        [
            class(
                "official",
                "Official",
                4,
                Some("GFX_leader_default_background")
            ),
            class("commander", "Commander", 1, Some("GFX_leader_bg_admiral")),
            modded(class("envoy", "Envoy", 2, None)),
            modded(class("pirate", "Pirate", 1, None)),
        ]
    );

    let (_dir, vanilla) = common::hand_written(&definitions());
    assert_eq!(vanilla.leader_class_views()[2].icon, None, "frame 5 of 4");
}

#[test]
fn traits_are_read_through_their_scripts_with_names_and_descriptions_from_the_lower_tier() {
    let (_dir, gd) = common::hand_written_with_mods(
        &definitions(),
        &[(
            "more",
            &[(
                "common/traits/more.txt",
                "leader_trait_plain = {\n\tleader_class = { envoy }\n\ticon = \"gfx/icon.dds\"\n}\n",
            )],
        )],
    );
    let base = LeaderTraitView {
        key: "leader_trait_wrecker".to_owned(),
        name: "Wrecker".to_owned(),
        description: Some("This leader is not concerned.".to_owned()),
        classes: vec!["commander".to_owned()],
        kind: LeaderTraitKind::Veteran,
        tier: None,
        replaces: Vec::new(),
        family: "leader_trait_wrecker".to_owned(),
        opposites: Vec::new(),
        dlcs: Vec::new(),
        effects: Vec::new(),
        unlisted: Vec::new(),
        per_empire: Vec::new(),
        gain_effect: false,
        icon: Some("leader_trait:leader_trait_wrecker".to_owned()),
        source: None,
    };
    let bare = |key: &str, name: &str, kind, classes: &[&str], icon: bool| LeaderTraitView {
        key: key.to_owned(),
        name: name.to_owned(),
        family: key.to_owned(),
        description: None,
        classes: classes.iter().map(|&class| class.to_owned()).collect(),
        kind,
        icon: icon.then(|| format!("leader_trait:{key}")),
        ..base.clone()
    };
    assert_eq!(
        gd.leader_trait_views(),
        [
            base.clone(),
            LeaderTraitView {
                key: "leader_trait_wrecker_2".to_owned(),
                name: "Wrecker II".to_owned(),
                tier: Some(2),
                replaces: vec!["leader_trait_wrecker".to_owned()],
                opposites: vec!["leader_trait_no_art".to_owned()],
                dlcs: vec!["Galactic Paragons".to_owned()],
                gain_effect: true,
                icon: Some("leader_trait:leader_trait_wrecker_2".to_owned()),
                ..base.clone()
            },
            LeaderTraitView {
                key: "leader_trait_wrecker_3".to_owned(),
                name: "Wrecker III".to_owned(),
                tier: Some(3),
                replaces: vec![
                    "leader_trait_wrecker_2".to_owned(),
                    "leader_trait_wrecker".to_owned(),
                ],
                dlcs: vec!["Nemesis".to_owned()],
                icon: Some("leader_trait:leader_trait_wrecker_3".to_owned()),
                ..base.clone()
            },
            bare(
                "leader_trait_pacifist_ideologue",
                "Pacifist Ideologue",
                LeaderTraitKind::Destiny,
                &["official", "commander", "envoy"],
                true
            ),
            bare(
                "subclass_admiral",
                "Admiral",
                LeaderTraitKind::Subclass,
                &["commander"],
                true
            ),
            LeaderTraitView {
                source: Some("more".to_owned()),
                ..bare(
                    "leader_trait_plain",
                    "Plain",
                    LeaderTraitKind::Basic,
                    &["envoy"],
                    true
                )
            },
            bare(
                "leader_trait_no_art",
                "No Art",
                LeaderTraitKind::Negative,
                &["official"],
                false
            ),
        ]
    );
}

#[test]
fn a_session_names_a_trait_as_its_page_does() {
    let (_dir, gd) = common::hand_written(&definitions());
    let names = gd.session_names();
    let name = |key: &str| names.get(key);
    assert_eq!(name("official").as_deref(), Some("Official"));
    assert_eq!(
        name("leader_trait_wrecker_2").as_deref(),
        Some("Wrecker II")
    );
    assert_eq!(name("trait_species"), None);
}

#[test]
fn traits_that_replace_each_other_end() {
    let (_dir, gd) = common::hand_written(&[(
        "common/traits/00_loop.txt",
        "a = {\n\tleader_class = all\n\treplace_traits = { b }\n}\nb = {\n\tleader_class = all\n\treplace_traits = { a }\n}\n",
    )]);
    let views = gd.leader_trait_views();
    assert_eq!(views[0].name, "A");
    assert_eq!(views[0].tier, Some(2));
    assert_eq!(views[0].icon, None);
    assert_eq!(views[0].replaces, ["b"], "not itself");
}

/// The shapes the game's Russian and French files give the word before a class.
#[test]
fn a_rank_that_agrees_with_its_leader_reads_in_its_plain_form() {
    let (_dir, gd) = common::hand_written(&[
        (
            "common/leader_tiers/00_tiers.txt",
            "leader_tier_renowned = {\n\ttier = 2\n}\nleader_tier_legendary = {\n\ttier = 3\n}\nleader_tier_after = {\n\ttier = 4\n}\nleader_tier_slot = {\n\ttier = 5\n}\n",
        ),
        (
            "localisation/english/fx_l_english.yml",
            "l_english:
 CLASS_TIER_RENOWNED: \"§rЗнаменитый лидер§!\"
 CLASS_PREFIX_RENOWNED: \"§r[Root.GetAXX::Знаменитый|||fem:Знаменитая] \"
 CLASS_PREFIX_LEGENDARY: \"§l[Root.GetAXX::Легендарный|||fem:Легендарная] \"
 CLASS_PREFIX_AFTER: \" réputé[Root.GetXELead]\"
 CLASS_PREFIX_SLOT: \"[Root.GetName::der <1>|||fem:die <1>] Held\"
",
        ),
    ]);
    let tiers = gd.leader_tier_views();
    let ranks: Vec<&str> = tiers.iter().map(|tier| tier.rank.as_str()).collect();
    assert_eq!(ranks, ["Знаменитый", "Легендарный", "réputé", "Held"]);
    let outside: Vec<bool> = tiers.iter().map(|tier| tier.outside_limit).collect();
    assert_eq!(outside, [false, true, false, false]);
}

#[test]
fn tiers_and_council_seats_carry_the_art_the_install_has() {
    let (_dir, gd) = common::hand_written(&definitions());
    let tier = |key: &str, name: &str, tier| LeaderTierView {
        key: key.to_owned(),
        name: name.to_owned(),
        rank: name.to_owned(),
        color: None,
        tier,
        mark: Some(format!("sprite:GFX_leader_rarity_horizontal#{tier}")),
        outside_limit: false,
    };
    assert_eq!(
        gd.leader_tier_views(),
        [
            tier("leader_tier_default", "Default", 1),
            LeaderTierView {
                rank: "Renowned".to_owned(),
                color: Some("#a382ff".to_owned()),
                ..tier("leader_tier_renowned", "Renowned Paragon", 2)
            },
            LeaderTierView {
                mark: None,
                ..tier("leader_tier_mod", "Mod", 4)
            },
        ]
    );
    let seat = |key: &str, name: &str, icon: &str| CouncilPositionView {
        key: key.to_owned(),
        name: name.to_owned(),
        icon: Some(icon.to_owned()),
        source: None,
    };
    let civic = "icon:governments/civics/civic_plain.dds";
    assert_eq!(
        gd.council_position_views(),
        [
            seat(
                "councilor_defense",
                "Minister of Defense",
                "sprite:GFX_icon_councilor_defense"
            ),
            seat("councilor_empty", "Plain Civic", civic),
            seat("councilor_odd", "Councilor Odd", civic),
        ]
    );
}

fn bake(gd: &GameData, key: &str) -> RgbaImage {
    let (_cache, textures) = common::temp_textures();
    let png = gd
        .texture_png(&textures, key)
        .unwrap_or_else(|e| panic!("{key}: {e}"));
    image::load_from_memory(&png).expect("a PNG").to_rgba8()
}

#[test]
fn a_trait_icon_stacks_its_layers_centred_and_tinted() {
    let mut files: Vec<(&str, Vec<u8>)> = definitions()
        .into_iter()
        .map(|(rel, text)| (rel, text.as_bytes().to_vec()))
        .collect();
    let solid = |side: u32, rgba: [u8; 4]| common::dds(side, &[vec![rgba; (side * side) as usize]]);
    files.push(("gfx/ground.dds", solid(32, [255; 4])));
    files.push(("gfx/medium.dds", solid(64, [9, 8, 7, 255])));
    files.push(("gfx/icon.dds", solid(8, [200, 100, 50, 255])));
    let (_dir, gd) = common::hand_written_bytes(&files);

    let icon = bake(&gd, "leader_trait:leader_trait_wrecker");
    assert_eq!(icon.dimensions(), (36, 36));
    assert_eq!(*icon.get_pixel(1, 18), Rgba([0; 4]), "past the ground");
    assert_eq!(*icon.get_pixel(2, 18), Rgba([48, 223, 185, 255]));
    let [r, g, b, a] = icon.get_pixel(18, 18).0;
    let near = |got: u8, want: u8| got.abs_diff(want) <= 1;
    assert!(
        near(r, 50) && near(g, 25) && near(b, 12) && a == 255,
        "the frame under a black icon at 191 of 255: {r} {g} {b} {a}"
    );

    let admiral = bake(&gd, "leader_trait:subclass_admiral");
    assert_eq!(admiral.dimensions(), (64, 64), "a larger texture fits");
    assert_eq!(*admiral.get_pixel(32, 32), Rgba([9, 8, 7, 255]));

    let (_cache, textures) = common::temp_textures();
    for (key, why) in [
        ("leader_trait_no_art", "sprite `GFX_gone`"),
        ("leader_trait_nobody_has", "has no icon"),
    ] {
        let view = gd.texture(&textures, &format!("leader_trait:{key}"));
        let error = view.error.expect("no picture");
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn the_real_install_names_every_class_tier_and_seat_and_draws_its_art() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let classes = gd.leader_class_views();
    let summary: Vec<_> = classes
        .iter()
        .map(|c| (c.name.as_str(), c.icon.as_deref(), c.background.as_deref()))
        .collect();
    assert_eq!(
        summary,
        [
            (
                "Official",
                Some("sprite:GFX_leader_icons_medium#4"),
                Some("sprite:GFX_leader_bg_official")
            ),
            (
                "Commander",
                Some("sprite:GFX_leader_icons_medium#1"),
                Some("sprite:GFX_leader_bg_admiral")
            ),
            (
                "Scientist",
                Some("sprite:GFX_leader_icons_medium#3"),
                Some("sprite:GFX_leader_bg_scientist")
            ),
            ("Envoy", None, Some("sprite:GFX_leader_default_background")),
        ]
    );
    assert_eq!(classes[0].flag_backgrounds.len(), 4);

    let tiers = gd.leader_tier_views();
    let ranks = tiers.iter().map(|t| (t.rank.as_str(), t.color.as_deref()));
    assert_eq!(
        ranks.collect::<Vec<_>>(),
        [
            ("Default", None),
            ("Renowned", Some("#a382ff")),
            ("Legendary", Some("#b2ec68")),
        ]
    );
    let (_cache, textures) = common::temp_textures();
    let marks = tiers.iter().map(|tier| {
        let view = gd.texture(&textures, tier.mark.as_deref().expect("a mark"));
        (view.width, view.height)
    });
    assert_eq!(marks.collect::<Vec<_>>(), [(15, 95); 3]);
    let seats = gd.council_position_views();
    assert!(seats.len() > 150, "{}", seats.len());
    for seat in &seats {
        assert!(seat.icon.is_some(), "{}", seat.key);
        assert!(!seat.name.starts_with("Councilor "), "{}", seat.key);
    }

    let (_cache, textures) = common::temp_textures();
    let art = |class: &LeaderClassView| {
        let flagged = class.flag_backgrounds.iter().map(|f| f.background.clone());
        [&class.icon, &class.background, &class.ruler_background]
            .into_iter()
            .flatten()
            .cloned()
            .chain(flagged)
            .collect::<Vec<_>>()
    };
    let keys: Vec<String> = classes
        .iter()
        .flat_map(art)
        .chain(tiers.iter().filter_map(|tier| tier.mark.clone()))
        .chain(seats.iter().filter_map(|seat| seat.icon.clone()))
        .collect();
    for view in gd.textures(&textures, &keys) {
        assert_eq!(view.error, None, "{}", view.key);
    }
}

#[test]
fn the_real_install_names_every_trait_and_bakes_its_icon() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views = gd.leader_trait_views();
    assert!(views.len() > 700, "{}", views.len());
    for view in &views {
        assert!(!view.name.contains(['$', '§', '[']), "{}", view.name);
        assert!(!view.classes.is_empty(), "{}", view.key);
        assert!(view.icon.is_some(), "{}", view.key);
    }
    let icons: Vec<String> = views.iter().filter_map(|view| view.icon.clone()).collect();
    let (_cache, textures) = common::temp_textures();
    for icon in gd.textures(&textures, &icons) {
        assert_eq!(icon.error, None, "{}", icon.key);
        assert_eq!(icon.width, icon.height, "{}", icon.key);
    }

    let of = |key: &str| {
        let def = gd.leaders.leader_traits.get(key);
        let def = def.unwrap_or_else(|| panic!("{key} is a trait"));
        let layers: Vec<(&str, Option<[u8; 4]>)> = def
            .icon
            .iter()
            .map(|layer| (layer.texture.as_str(), layer.tint))
            .collect();
        let view = views.iter().find(|view| view.key == key);
        (layers, view.expect("a view"))
    };
    let white = Some([255; 4]);
    let ink = Some([0, 0, 0, 191]);
    let (layers, wrecker) = of("leader_trait_wrecker_2");
    assert_eq!(
        layers,
        [
            ("GFX_trait_bg", Some([48, 223, 185, 255])),
            ("GFX_trait_glow_veteran", white),
            ("GFX_trait_frame_veteran", white),
            ("GFX_leader_trait_wrecker", ink),
            ("GFX_trait_tier_2", None),
        ]
    );
    assert_eq!(wrecker.name, "Wrecker II");
    assert_eq!(wrecker.tier, Some(2));
    assert_eq!(wrecker.kind, LeaderTraitKind::Veteran);
    assert_eq!(wrecker.replaces, ["leader_trait_wrecker"]);
    assert_eq!(
        wrecker.opposites,
        ["leader_trait_juryrigger", "leader_trait_juryrigger_2"]
    );
    assert!(wrecker.description.is_some());
    let gained = views.iter().filter(|view| view.gain_effect).count();
    assert!((40..100).contains(&gained), "{gained}");
    let (layers, curse) = of("leader_trait_obelisk_curse");
    assert_eq!(
        layers,
        [
            ("GFX_trait_bg", Some([216, 45, 57, 255])),
            ("GFX_leader_trait_obelisk_curse", ink),
            ("GFX_trait_councilor", None),
        ]
    );
    assert_eq!(curse.kind, LeaderTraitKind::Negative);
    let (layers, _) = of("subclass_commander_admiral");
    assert_eq!(
        layers,
        [("GFX_leader_subclass_commander_admiral_medium", None)]
    );
}
