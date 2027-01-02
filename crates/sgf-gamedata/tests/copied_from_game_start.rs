//! What the editor copies of how a game starts, and what a scenario names of the game's own
//! systems: the clouds of `game_start.50`, the outcomes `distar.8000` rolls, the initializers
//! and the galaxy shapes.

use std::collections::{BTreeMap, BTreeSet};

use sgf_core::cst::{Node, parse_script};
use sgf_core::export::FE_KINDS;
use sgf_core::export::policy::{
    Category, ENCLAVE_FLAG, FALLEN_EMPIRE_PREFIX, GENERIC_INITIALIZER_PREFIXES, GUARDIAN_FLAG,
    HOME_FLAG, LANDMARK_FLAG, LCLUSTER_PREFIX, MARAUDER_FLAG, builds_gateway, builds_lgate,
    classify,
};
use sgf_core::format::save::{
    CALM_KINDS, CLASS_A, FIRST_CONTACT, KALEIDOSCOPE_FLAG, NEBULA_MODIFIERS, OCEAN_PARADISE,
    OPENED_FLAG, TURBULENT_KINDS, flags_of, turbulent_of,
};
use sgf_core::format::scenario::fe_zone::FeKind;
use sgf_core::format::scenario::marauder::{self, CLANS};
use sgf_core::format::scenario::paint::{EMPIRE_CLUSTER, SOL_INITIALIZER, random_empire_start};
use sgf_core::format::scenario::{HOME_SYSTEM_EFFECT, SEAT_INITIALIZERS, VANILLA_SHAPES};
use sgf_core::prepare::PRE_FTL_SOL;
use sgf_core::projections::galaxy::LGateOutcome;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::DEPOSIT_EFFECTS;
use sgf_gamedata::generate::layouts::EMPIRE_START_FLAGS;
use sgf_gamedata::initializers::Initializer;
use sgf_gamedata::install::script::{Def, find_deep};
use sgf_gamedata::scripts::lgate::{FLAGS, GATE_OPENING, ROLL};

use crate::common;
use crate::copied_from_game::{Differences, named, scripts, set, values, written};

/// The ordinary system the game also gives an empire's neighbour, which a plain seat isn't.
const LEFT_OUT_SEATS: [&str; 1] = ["basic_init_04"];
/// Starts of initializer names that 4.6 has none of and an older save can hold.
const OLD_PREFIXES: [&str; 2] = ["prescripted_", "empire_init"];

/// Event `id` handed to `read` with the bytes its nodes stand in.
fn event<T>(gd: &GameData, id: &str, read: impl FnOnce(&Node, &[u8]) -> T) -> T {
    let at = gd
        .scripts
        .event(id)
        .unwrap_or_else(|| panic!("no event {id}"));
    let parsed = gd.scripts.parsed(&at.file).expect("the event's file");
    read(parsed.at(at.offset).expect("the event"), &parsed.src)
}

/// The options of the one `random_list` in `node`.
fn options<'n>(node: &'n Node, src: &[u8]) -> &'n [Node] {
    let mut lists = Vec::new();
    find_deep(node, "random_list", src, &mut lists);
    assert_eq!(lists.len(), 1, "one random_list");
    lists[0].children()
}

/// The clouds `node` creates with `create_<kind> = yes`, in order.
fn created(node: &Node, src: &[u8], out: &mut Vec<String>) {
    for child in node.children() {
        let key = child.key_str(src).unwrap_or_default();
        if let Some(kind) = key.strip_prefix("create_") {
            out.push(kind.to_owned());
        }
        created(child, src, out);
    }
}

/// What a star class rolls: its calm clouds in order, and its turbulent ones.
type Clouds = (Vec<String>, BTreeSet<String>);

#[test]
fn the_clouds_a_star_class_rolls_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut found = Differences::of("game_start.50");
    let mut game: BTreeMap<String, Clouds> = BTreeMap::new();
    let mut paradise = BTreeSet::new();
    let mut calmed = Vec::new();
    event(gd, "game_start.50", |event, src| {
        let mut systems = Vec::new();
        find_deep(event, "every_system", src, &mut systems);
        assert_eq!(systems.len(), 1, "one every_system");
        for branch in systems[0].children() {
            let key = branch.key_str(src).unwrap_or_default();
            if !matches!(key, "if" | "else_if" | "else") {
                continue;
            }
            let limit = branch.find("limit", src).expect("a branch by star class");
            let classes = values(limit, "is_star_class", src);
            assert!(!classes.is_empty(), "a branch by star class");
            let (mut calm, mut turbulent) = (Vec::new(), BTreeSet::new());
            for option in options(branch, src) {
                let mut kinds = Vec::new();
                created(option, src, &mut kinds);
                assert_eq!(kinds.len(), 1, "one cloud an option: {classes:?}");
                let kind = kinds.remove(0);
                if TURBULENT_KINDS.contains(&kind.as_str()) {
                    let modifier = option.find("modifier", src);
                    let never = modifier.filter(|m| {
                        m.find("factor", src).and_then(|f| f.scalar_str(src)) == Some("0")
                    });
                    calmed.push(never.map(|m| values(m, "has_star_flag", src)));
                    turbulent.insert(kind);
                } else {
                    calm.push(kind);
                }
            }
            if let Some(flagged) = branch.find("if", src) {
                let mut kinds = Vec::new();
                created(flagged, src, &mut kinds);
                let flags = values(flagged, "has_star_flag", src);
                found.same(
                    "the clouds of a star with a flag",
                    &(
                        vec![OCEAN_PARADISE.to_owned()],
                        vec!["rare_nebula_1".to_owned()],
                    ),
                    &(flags, kinds),
                );
                paradise.extend(classes.iter().cloned());
            }
            for class in classes {
                let clouds = (calm.clone(), turbulent.clone());
                assert!(
                    game.insert(class.clone(), clouds).is_none(),
                    "{class} twice"
                );
            }
        }
    });
    let mut ours: BTreeMap<String, Clouds> = BTreeMap::new();
    for (classes, kinds) in CALM_KINDS {
        let turbulent = set(kinds.iter().map(|kind| turbulent_of(kind)));
        let calm: Vec<String> = kinds.iter().map(|&kind| kind.to_owned()).collect();
        for class in *classes {
            ours.insert((*class).to_owned(), (calm.clone(), turbulent.clone()));
        }
    }
    found.maps("CALM_KINDS", &ours, &game);
    found.sets("CLASS_A", &set(CLASS_A), &paradise);
    for flags in calmed {
        let ours = Some(vec![HOME_FLAG.to_owned()]);
        found.same("the flag that keeps a system calm", &ours, &flags);
    }
    found.none();
}

#[test]
fn a_cloud_stands_where_the_games_effect_puts_it() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let [cloaking, turbulence] = NEBULA_MODIFIERS;
    let mut found = Differences::of("the clouds' effects");
    let calm = CALM_KINDS
        .iter()
        .flat_map(|(_, kinds)| kinds.iter().copied());
    for kind in calm.chain(TURBULENT_KINDS).collect::<BTreeSet<&str>>() {
        let name = format!("create_{kind}");
        let Some(effect) = gd.scripts.effect(&name) else {
            found.add(format!("no effect {name}"));
            continue;
        };
        let read = |key| values(&effect.node, key, &effect.src);
        found.same(
            &format!("{name}'s type"),
            &vec![kind.to_owned()],
            &read("type"),
        );
        let place = (read("distance"), read("angle"));
        let beside = (vec!["0".to_owned()], vec!["random".to_owned()]);
        found.same(&format!("{name}'s place"), &beside, &place);
        let turbulent = TURBULENT_KINDS
            .contains(&kind)
            .then(|| turbulence.to_owned());
        let turbulent: Vec<String> = turbulent.into_iter().collect();
        found.same(&format!("{name}'s modifier"), &turbulent, &read("modifier"));
    }
    let effect = gd
        .scripts
        .effect("nebula_cloaking_effect")
        .expect("the cloaking effect");
    found.same(
        "nebula_cloaking_effect's modifier",
        &vec![cloaking.to_owned()],
        &values(&effect.node, "modifier", &effect.src),
    );
    let triggers = scripts("common/scripted_triggers");
    let limits = values(&effect.node, "has_first_contact_dlc", &effect.src);
    assert_eq!(limits, ["yes"], "cloaking waits for the DLC");
    let (script, dlc) = named(&triggers, "has_first_contact_dlc").expect("the DLC's trigger");
    found.same(
        "has_first_contact_dlc",
        &vec![FIRST_CONTACT.to_owned()],
        &values(dlc, "host_has_dlc", &script.src),
    );
    found.none();
}

#[test]
fn the_l_cluster_and_kaleidoscope_flags_are_the_ones_the_game_rolls() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let rolled = |id: &str| -> BTreeSet<Vec<String>> {
        event(gd, id, |event, src| {
            let options = options(event, src).iter();
            options
                .map(|option| values(option, "set_global_flag", src))
                .collect()
        })
    };
    let mut found = Differences::of("the flags the game rolls");
    let outcomes = [
        LGateOutcome::GrayTempest,
        LGateOutcome::LDrakes,
        LGateOutcome::DessanuConsonance,
        LGateOutcome::Empty,
    ];
    let owned = |flags: &[&str]| -> Vec<String> { flags.iter().map(|&f| f.to_owned()).collect() };
    let ours: BTreeSet<Vec<String>> = outcomes.iter().map(|&o| owned(flags_of(o))).collect();
    found.same(ROLL, &ours, &rolled(ROLL));
    let ours = BTreeSet::from([Vec::new(), owned(&[KALEIDOSCOPE_FLAG])]);
    found.same("situation.1999", &ours, &rolled("situation.1999"));

    let (sets, reads) = event(gd, GATE_OPENING, |event, src| {
        (
            set(values(event, "set_global_flag", src)),
            set(values(event, "has_global_flag", src)),
        )
    });
    if !sets.contains(OPENED_FLAG) {
        found.add(format!(
            "{GATE_OPENING} sets {sets:?} and not {OPENED_FLAG}"
        ));
    }
    let known = outcomes
        .iter()
        .flat_map(|&o| flags_of(o))
        .chain([&OPENED_FLAG]);
    assert_eq!(
        set(FLAGS),
        set(known),
        "sgf-gamedata's flags and sgf-core's"
    );
    let read_first = outcomes.iter().filter_map(|&o| flags_of(o).first());
    found.sets("the outcomes a gate opens on", &set(read_first), &reads);
    found.none();
}

/// The initializers that spawn a megastructure `builds` says yes to.
fn builders(gd: &GameData, builds: impl Fn(&str) -> bool) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for script in scripts("common/solar_system_initializers") {
        for node in script.root.children() {
            let mut spawns = Vec::new();
            find_deep(node, "spawn_megastructure", &script.src, &mut spawns);
            let kinds = spawns
                .iter()
                .flat_map(|spawn| values(spawn, "type", &script.src));
            if kinds.into_iter().any(|kind| builds(&kind)) {
                let key = node.key_str(&script.src).expect("an initializer's name");
                assert!(gd.initializers.get(key).is_some(), "{key}");
                out.insert(key.to_owned());
            }
        }
    }
    out
}

fn of_which(gd: &GameData, is: impl Fn(&Initializer) -> bool) -> BTreeSet<String> {
    let all = gd.initializers.iter().filter(|init| is(init));
    set(all.map(|init| &init.name))
}

#[test]
fn the_initializers_a_scenario_names_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut found = Differences::of("the game's initializers");
    let seats = gd.initializers.iter().filter(|init| {
        init.name.starts_with("basic_init_") && init.usage.as_deref() == Some("misc_system_init")
    });
    let seats: BTreeMap<String, Option<f64>> = seats
        .filter(|init| !LEFT_OUT_SEATS.contains(&init.name.as_str()))
        .map(|init| (init.name.clone(), init.usage_odds))
        .collect();
    let ours = SEAT_INITIALIZERS.map(|(name, odds)| (name.to_owned(), Some(f64::from(odds))));
    found.maps("SEAT_INITIALIZERS", &ours.into(), &seats);

    let starts = of_which(gd, |init| init.usage.as_deref() == Some("empire_init"));
    found.sets(
        "RANDOM_EMPIRE_STARTS",
        &set((0..5000).map(random_empire_start)),
        &starts,
    );

    let clans = (1..=CLANS).flat_map(|n| (1..=3).map(move |site| format!("marauder_{n}_{site}")));
    let clans: BTreeSet<String> = clans.collect();
    assert!(clans.iter().all(|name| marauder::role(name).is_some()));
    let game = of_which(gd, |init| {
        let site = init
            .name
            .strip_prefix("marauder_")
            .and_then(|rest| rest.split_once('_'));
        site.is_some_and(|(n, site)| n.parse::<u8>().is_ok() && site.parse::<u8>().is_ok())
    });
    found.sets("the marauder clans", &clans, &game);

    for name in [SOL_INITIALIZER, PRE_FTL_SOL] {
        if gd.initializers.get(name).is_none() {
            found.add(format!("no initializer {name}"));
        }
    }
    let prefixes = GENERIC_INITIALIZER_PREFIXES
        .iter()
        .chain([&FALLEN_EMPIRE_PREFIX]);
    for prefix in prefixes {
        let any = gd
            .initializers
            .iter()
            .any(|init| init.name.starts_with(prefix));
        if any == OLD_PREFIXES.contains(prefix) {
            found.add(format!("an initializer starts with {prefix}: {any}"));
        }
    }

    let lgates = builders(gd, |kind| kind == "lgate_base");
    found.sets(
        "builds_lgate",
        &of_which(gd, |init| builds_lgate(&init.name)),
        &lgates,
    );
    let gateways = builders(gd, |kind| {
        let def = gd.structures.megastructures.get(kind);
        kind == "gateway_ruined"
            || def.is_some_and(|def| def.bypass_type.as_deref() == Some("gateway"))
    });
    let ours = of_which(gd, |init| builds_gateway(&init.name));
    found.sets("builds_gateway", &ours, &gateways);

    let first_or_second =
        |flag: &String| flag == "neighbor_t1_first_colony" || flag == "neighbor_t2_second_colony";
    let colonies = of_which(gd, |init| init.flags.iter().any(first_or_second));
    let ours = of_which(gd, |init| {
        classify(&init.name, &init.flags, false) == Category::GuaranteedColony
    });
    found.sets("the guaranteed colonies", &ours, &colonies);
    found.none();
}

#[test]
fn the_star_flags_and_shapes_a_scenario_names_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut found = Differences::of("what a scenario names");
    let flags = gd.initializers.iter().flat_map(|init| init.flags.iter());
    let flags = set(flags);
    for flag in [
        HOME_FLAG,
        MARAUDER_FLAG,
        GUARDIAN_FLAG,
        ENCLAVE_FLAG,
        LANDMARK_FLAG,
        EMPIRE_CLUSTER,
    ] {
        if !flags.contains(flag) {
            found.add(format!("no initializer has the star flag {flag}"));
        }
    }
    let clusters = flags
        .iter()
        .filter(|flag| flag.starts_with(LCLUSTER_PREFIX));
    assert!(
        clusters.count() > 0,
        "a star flag starts with {LCLUSTER_PREFIX}"
    );

    let trigger = scripts("common/scripted_triggers")
        .into_iter()
        .find(|script| {
            script
                .root
                .find("has_special_star_flag_trigger", &script.src)
                .is_some()
        })
        .expect("has_special_star_flag_trigger");
    let text = String::from_utf8_lossy(&trigger.src);
    let (_, group) = text
        .split_once("# Start System Flags")
        .expect("the flags of a start");
    let group = group.lines().skip(1).map(str::trim);
    let group = group.take_while(|line| !line.starts_with('#'));
    let group = set(group.filter_map(|line| line.strip_prefix("has_star_flag = ")));
    found.sets("EMPIRE_START_FLAGS", &set(EMPIRE_START_FLAGS), &group);

    let shapes: Vec<String> = gd
        .galaxy_shape_views()
        .into_iter()
        .map(|s| s.name)
        .collect();
    found.same(
        "VANILLA_SHAPES",
        &VANILLA_SHAPES.map(str::to_owned).to_vec(),
        &shapes,
    );
    found.none();
}

#[test]
fn the_home_system_effect_a_scenario_writes_names_what_the_game_has() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let text = HOME_SYSTEM_EFFECT.join("\n");
    let src = text.as_bytes();
    let ours = parse_script(src, 0).expect("the effect parses");
    let mut found = Differences::of("HOME_SYSTEM_EFFECT");
    found.same(
        "its star flag",
        &vec![HOME_FLAG.to_owned()],
        &values(&ours, "set_star_flag", src),
    );
    let origins = values(&ours, "has_origin", src);
    assert_eq!(origins.len(), 3);
    for origin in origins {
        if gd.empires.civics.get(&origin).is_none() {
            found.add(format!("no origin {origin}"));
        }
    }
    for class in values(&ours, "is_planet_class", src) {
        if gd.bodies.planet_classes.get(&class).is_none() {
            found.add(format!("no planet class {class}"));
        }
    }
    let resources = "generate_home_system_resources";
    assert_eq!(values(&ours, resources, src), ["yes"]);
    let sets = gd
        .scripts
        .effect(resources)
        .map(|effect| set(values(&effect.node, "set_planet_flag", &effect.src)));
    for flag in values(&ours, "has_planet_flag", src) {
        if !sets.as_ref().is_some_and(|sets| sets.contains(&flag)) {
            found.add(format!("{resources} doesn't set {flag}"));
        }
    }
    if !written(&[resources], "yes") {
        found.add(format!("the game never runs {resources}"));
    }
    found.none();
}

/// The kind of the one fallen empire `node` creates, by its authority or its ethic.
fn created_kind(node: &Node, src: &[u8]) -> Option<FeKind> {
    let is = [
        ("auth_machine_intelligence", FeKind::Machine),
        ("auth_hive_mind", FeKind::Hive),
        ("ethic_fanatic_materialist", FeKind::Materialist),
        ("ethic_fanatic_spiritualist", FeKind::Spiritualist),
        ("ethic_fanatic_xenophile", FeKind::Xenophile),
        ("ethic_fanatic_xenophobe", FeKind::Xenophobe),
    ];
    let mut countries = Vec::new();
    find_deep(node, "create_country", src, &mut countries);
    countries
        .retain(|c| c.find("type", src).and_then(|t| t.scalar_str(src)) == Some("fallen_empire"));
    let [country] = countries[..] else {
        return None;
    };
    let mut says = values(country, "authority", src);
    says.extend(values(country, "ethic", src));
    let kinds = is.iter().filter(|(word, _)| says.iter().any(|s| s == word));
    kinds.map(|(_, kind)| *kind).next()
}

/// A fallen empire of 4.6 starts at an initializer its template names, or at one that hands its
/// capital to the empire a scripted effect made.
#[test]
fn the_kinds_of_fallen_empire_capitals_are_the_games() {
    if common::INSTALL.is_none() {
        return;
    }
    let mut at: BTreeMap<String, Option<FeKind>> = BTreeMap::new();
    for script in scripts("common/fallen_empires") {
        for template in script.root.children() {
            let start = template.find("initializer", &script.src);
            let start = start.and_then(|start| start.scalar_str(&script.src));
            if let Some(start) = start {
                at.insert(start.to_owned(), created_kind(template, &script.src));
            }
        }
    }
    let mut made: BTreeMap<String, Option<FeKind>> = BTreeMap::new();
    for script in scripts("common/scripted_effects") {
        for effect in script.root.children() {
            if let Some(kind) = created_kind(effect, &script.src) {
                for target in values(effect, "save_global_event_target_as", &script.src) {
                    made.insert(format!("event_target:{target}"), Some(kind));
                }
            }
        }
    }
    let mut game: BTreeMap<String, Option<FeKind>> = BTreeMap::new();
    for script in scripts("common/solar_system_initializers") {
        for start in script.root.children() {
            let mut effects = Vec::new();
            find_deep(start, "init_effect", &script.src, &mut effects);
            effects.retain(|effect| {
                values(effect, "set_planet_flag", &script.src)
                    .iter()
                    .any(|flag| flag == "fallen_empire_capital")
                    && effect.find("set_capital", &script.src).is_some()
            });
            let key = start.key_str(&script.src).unwrap_or_default();
            for effect in effects {
                let owner = effect.find("set_owner", &script.src);
                let owner = owner.and_then(|owner| owner.scalar_str(&script.src));
                let kind = owner.and_then(|owner| made.get(owner)).or(at.get(key));
                game.insert(key.to_owned(), kind.copied().flatten());
            }
        }
    }
    let mut found = Differences::of("FE_KINDS");
    let row = |key: &str| FE_KINDS.iter().find(|(prefix, _)| key.starts_with(prefix));
    let ours = game
        .keys()
        .map(|key| (key.clone(), row(key).map(|(_, kind)| *kind)));
    found.maps("the kind of", &ours.collect(), &game);
    let used = game
        .keys()
        .filter_map(|key| row(key))
        .map(|(prefix, _)| prefix);
    let ours = set(FE_KINDS.map(|(prefix, _)| prefix));
    found.sets("the capitals", &ours, &set(used));
    found.none();
}

/// The effects an initializer sets the deposits of a class the game never spawns with.
#[test]
fn the_classes_an_effect_gives_its_deposits_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut game = BTreeSet::new();
    for script in scripts("common/solar_system_initializers") {
        let mut bodies = Vec::new();
        for key in ["planet", "moon"] {
            find_deep(&script.root, key, &script.src, &mut bodies);
        }
        for body in bodies {
            let class = body.find("class", &script.src);
            let class = class.and_then(|class| class.scalar_str(&script.src));
            let class = class.and_then(|class| gd.bodies.planet_classes.get(class));
            let Some(class) = class.filter(|class| class.spawn_odds == 0.0) else {
                continue;
            };
            for effect in body.find_all("init_effect", &script.src) {
                for call in effect.children() {
                    let key = call.key_str(&script.src).unwrap_or_default();
                    let adds = |def: &Def| !values(&def.node, "add_deposit", &def.src).is_empty();
                    if gd.scripts.effect(key).is_some_and(adds) {
                        game.insert(format!("{} by {key}", class.key));
                    }
                }
            }
        }
    }
    let ours = set(DEPOSIT_EFFECTS.map(|(class, effect)| format!("{class} by {effect}")));
    let mut found = Differences::of("DEPOSIT_EFFECTS");
    found.sets("deposits", &ours, &game);
    found.none();
}
