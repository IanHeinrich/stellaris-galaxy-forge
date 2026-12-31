//! The script words that set flags and fire events, in every form the game writes them: read
//! from hand-written scripts, then checked against the real Stellaris install and a 4.6 save.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use sgf_core::cst::{self, Node};
use sgf_core::ops::{Op, PreFtlRemains, PrecursorFlag, PrecursorScope};
use sgf_gamedata::flag_catalogue::{FlagAction, FlagLevel, Lasts};
use sgf_gamedata::install::discovery::find_install;
use sgf_gamedata::scripts::fires_event;
use sgf_gamedata::{Diagnostic, GameData};

use crate::common;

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
pub(crate) const COMMON: (&str, &str) = ("common/planet_classes/fx.txt", "pc_fx = { }\n");

/// The folders whose definitions are words of their own, each read by its body.
const SCRIPTED: [&str; 3] = [
    "common/scripted_effects",
    "common/scripted_triggers",
    "common/on_actions",
];

pub(crate) fn text(names: &[&str]) -> Vec<String> {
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
        .empires
        .governments
        .iter()
        .map(|def| (def.key.as_str(), def.weight.base))
        .collect();
    assert_eq!(types, [("gov_weighed", 10.0), ("gov_plain", 0.0)]);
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
