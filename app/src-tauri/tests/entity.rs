//! Reading one system, entity or planet of the open document, and searching it, end to end
//! through the mock runtime on the real sample saves.
use serde_json::json;
use sgf_core::entity::PlanetPage;
use sgf_core::ops::{NewLeader, Op};
use sgf_core::views::details::{ResourceAmount, SystemDetails};
use sgf_core::views::leader_roster::LeaderCandidates;
use sgf_core::views::leaders::{LeaderFace, LeaderView};
use sgf_core::views::species::{EmpireSpecies, SpeciesView};
use sgf_core::views::{ErrorKind, MapKnowledge, SearchHit, SearchKind, SearchResult};
use sgf_gamedata::empires::paragons::{ParagonChoice, ParagonOffer, ParagonRefusal, ParagonState};
use sgf_gamedata::views::{CivicFit, GovernmentView, ResearchView};

use crate::common;
use common::{SAMPLE, SAMPLE_45, SCENARIO, invoke, kind, open, opened, webview, with_game_data};

/// Any entity of the save reads one level at a time; an op names the entities it touched.
#[test]
fn an_entity_reads_by_address_and_an_op_names_what_it_touched() {
    let w = opened(SAMPLE);
    let planet: serde_json::Value = invoke(
        &w,
        "get_entity",
        json!({ "addr": { "kind": "planet", "id": 0 }, "path": [] }),
    )
    .expect("read planet 0");
    assert_eq!(planet["addr"]["id"], 0);
    assert!(!planet["nodes"].as_array().expect("nodes").is_empty());
    let source: serde_json::Value = invoke(
        &w,
        "get_entity_source",
        json!({ "addr": { "kind": "planet", "id": 0 } }),
    )
    .expect("read its source");
    assert!(source["text"].as_str().expect("text").starts_with("0="));
    let schema: serde_json::Value =
        invoke(&w, "get_entity_schema", json!({ "kind": "planet" })).expect("schema");
    assert!(!schema["fields"].as_array().expect("fields").is_empty());

    let moved: serde_json::Value = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "MoveSystem", "system": 0, "x": -150.0, "y": 60.0 } }),
    )
    .expect("move");
    assert_eq!(
        moved["touched_entities"][0],
        json!({ "kind": "system", "id": 0 })
    );
}

/// A save body's page reads the planet with its colony; a scenario has no planet entities.
#[test]
fn a_planet_page_reads_a_save_body_and_is_not_found_elsewhere() {
    let w = webview();
    assert_eq!(
        kind(invoke::<PlanetPage>(
            &w,
            "get_planet_page",
            json!({ "id": 731 })
        )),
        ErrorKind::NoSession
    );

    open(&w, SAMPLE);
    let nekkar_i: PlanetPage =
        invoke(&w, "get_planet_page", json!({ "id": 731 })).expect("Nekkar I");
    assert_eq!(nekkar_i.class, "pc_tropical");
    assert_eq!(nekkar_i.parent, Some(730));
    assert_eq!(nekkar_i.deposits.len(), 11);
    let colony = nekkar_i.colony.expect("a colony");
    assert_eq!(colony.id, 29);
    assert_eq!(colony.pops, 1600);

    let nekkar_viii: PlanetPage =
        invoke(&w, "get_planet_page", json!({ "id": 744 })).expect("Nekkar VIII");
    assert_eq!(nekkar_viii.station, Some(498));
    assert_eq!(nekkar_viii.moons.len(), 2);

    assert_eq!(
        kind(invoke::<PlanetPage>(
            &w,
            "get_planet_page",
            json!({ "id": 999_999 })
        )),
        ErrorKind::NotFound
    );
    open(&w, SCENARIO);
    assert_eq!(
        kind(invoke::<PlanetPage>(
            &w,
            "get_planet_page",
            json!({ "id": 0 })
        )),
        ErrorKind::NotFound
    );
}

/// With game data loaded, a built world's page says what its colony loses in another shape:
/// planet 177 is a shattered ring with nine levels of districts a segment has no place for.
#[test]
fn a_planet_page_says_what_a_class_change_takes() {
    let losses = |w| {
        let page: PlanetPage = invoke(w, "get_planet_page", json!({ "id": 177 })).expect("a page");
        page.class_losses
    };
    let w = opened(SAMPLE);
    assert!(losses(&w).is_empty(), "no game data");
    let Some((w, _)) = with_game_data(SAMPLE) else {
        return;
    };
    let lost = losses(&w);
    assert_eq!(lost.len(), 1);
    assert_eq!(lost[0].class, "pc_ringworld_habitable");
    assert_eq!(lost[0].lost.districts, 9);
}

/// An empire's stored resources follow an edit; a pre-FTL civilisation keeps none, and a
/// scenario holds no empires.
#[test]
fn stored_resources_read_as_an_edit_left_them() {
    let w = opened(SAMPLE_45);
    let read = |id: u32| {
        invoke::<Option<Vec<ResourceAmount>>>(&w, "get_stored_resources", json!({ "id": id }))
    };
    let energy = |held: Option<Vec<ResourceAmount>>| held.expect("a store")[0].amount;
    assert_eq!(energy(read(0).expect("the player")), 1073.44898);
    let op =
        json!({ "type": "SetStoredResource", "country": 0, "resource": "energy", "amount": 5 });
    let edit: serde_json::Value = invoke(&w, "apply_op", json!({ "op": op })).expect("set");
    assert_eq!(
        edit["touched_entities"],
        json!([{ "kind": "country", "id": 0 }])
    );
    assert_eq!(energy(read(0).expect("the player")), 5.0);
    assert!(read(34).expect("a pre-FTL civilisation").is_none());
    assert_eq!(kind(read(999_999)), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(read(0)), ErrorKind::NotFound);
}

/// What an empire has researched follows an edit, and without game data nothing is said of how the
/// other technologies stand; a scenario holds no empires.
#[test]
fn research_reads_as_an_edit_left_it() {
    let w = opened(SAMPLE_45);
    let read = |id: u32| invoke::<Option<ResearchView>>(&w, "get_research", json!({ "id": id }));
    let held = |key: &str| {
        let view = read(0).expect("the player").expect("one that researches");
        assert!(view.standings.is_empty());
        (view.held.technologies.iter()).any(|each| each.technology == key)
    };
    assert!(!held("tech_battleships"));
    let op = json!({
        "type": "SetTechnologies", "country": 0,
        "technologies": [{ "technology": "tech_battleships", "level": 1 }],
    });
    let _: serde_json::Value = invoke(&w, "apply_op", json!({ "op": op })).expect("set");
    assert!(held("tech_battleships"));
    assert_eq!(kind(read(999_999)), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(read(0)), ErrorKind::NotFound);
}

/// An empire's leaders follow an edit, which reports the leader and its empire; a scenario holds
/// no empires.
#[test]
fn leaders_read_as_an_edit_left_them() {
    let w = opened(SAMPLE_45);
    let read = |id: u32| invoke::<Vec<LeaderView>>(&w, "get_leaders", json!({ "id": id }));
    let ruler = read(0).expect("the player").remove(0);
    assert!(ruler.ruler);
    assert_eq!((ruler.level, ruler.age), (1, 34));
    assert_eq!(ruler.face, None, "no game data to draw one from");
    // The ruler has an offer of the game's own, so this one needs no game data to bring picks.
    assert_eq!(ruler.trait_picks, 1);
    let asked = json!({ "country": 0, "leader": ruler.id, "level": 5 });
    let op: serde_json::Value = invoke(&w, "leader_level_op", asked).expect("the op");
    assert_eq!(
        op,
        json!({ "type": "SetLeaderLevel", "leader": ruler.id, "level": 5 })
    );
    let edit: serde_json::Value = invoke(&w, "apply_op", json!({ "op": op })).expect("raise");
    assert_eq!(
        edit["touched_entities"],
        json!([{ "kind": "country", "id": 0 }, { "kind": "leader", "id": ruler.id }])
    );
    let raised = read(0).expect("the player").remove(0);
    assert_eq!((raised.level, raised.trait_picks), (5, 5));
    assert_eq!(kind(read(999_999)), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(read(0)), ErrorKind::NotFound);
}

/// A species reads as its last edit left it, by itself and among an empire's, and a scenario
/// holds none.
#[test]
fn a_species_reads_as_an_edit_left_it() {
    let w = opened(SAMPLE_45);
    let read = |id: u32| invoke::<SpeciesView>(&w, "get_species", json!({ "id": id }));
    let of_empire =
        |id: u32| invoke::<Vec<EmpireSpecies>>(&w, "get_empire_species", json!({ "id": id }));
    let founder = of_empire(0).expect("the player").remove(0);
    assert!(founder.founder);
    let species = read(founder.id).expect("the species");
    assert_eq!((species.name, species.pops), (founder.name, 5266));
    assert_eq!(species.empires.len(), 1);
    let drawn = json!({
        "id": species.id,
        "portrait": species.portrait,
        "class": species.class,
        "gender": species.gender,
    });
    let face = invoke::<Option<LeaderFace>>(&w, "get_species_face", drawn);
    assert_eq!(face, Ok(None), "no game data is loaded");
    let op = json!({
        "type": "RemoveSpeciesTrait",
        "species": founder.id,
        "trait": "trait_communal",
    });
    let edit: serde_json::Value = invoke(&w, "apply_op", json!({ "op": op })).expect("remove");
    assert_eq!(
        edit["touched_entities"],
        json!([{ "kind": "species", "id": founder.id }])
    );
    let left = read(founder.id).expect("the species").traits;
    assert_eq!(left.len(), species.traits.len() - 1);
    assert!(!left.contains(&"trait_communal".to_owned()));
    assert_eq!(kind(read(999_999)), ErrorKind::NotFound);
    assert_eq!(kind(of_empire(999_999)), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(read(founder.id)), ErrorKind::NotFound);
    assert_eq!(kind(of_empire(0)), ErrorKind::NotFound);
}

/// What an empire knows of the map follows the edit that surveys whole systems, whose op the
/// session builds; a scenario holds no empires.
#[test]
fn map_knowledge_reads_as_a_survey_left_it() {
    let w = opened(SAMPLE_45);
    let read = |id: u32| invoke::<MapKnowledge>(&w, "get_map_knowledge", json!({ "id": id }));
    let of_two = || {
        let asked = json!({ "id": 0, "systems": [1, 12] });
        invoke::<MapKnowledge>(&w, "get_map_knowledge", asked).expect("the player")
    };
    let before = read(0).expect("the player");
    let two = of_two();
    assert_eq!(two.systems, 2);
    assert!(two.bodies_surveyed < two.bodies);
    let asked = json!({ "country": 0, "systems": [1, 12], "surveyed": true });
    let op: serde_json::Value = invoke(&w, "survey_op", asked.clone()).expect("the op");
    assert_eq!(op["type"], "SetSurveyedBodies");
    let edit: serde_json::Value = invoke(&w, "apply_op", json!({ "op": op })).expect("survey");
    let touched = edit["touched_entities"].as_array().expect("entities");
    assert!(touched.contains(&json!({ "kind": "country", "id": 0 })));
    let after = read(0).expect("the player");
    let new = two.bodies - two.bodies_surveyed;
    assert_eq!(after.bodies_surveyed, before.bodies_surveyed + new);
    assert_eq!(of_two().bodies_surveyed, two.bodies);
    assert_eq!(after.systems_visited, before.systems_visited);
    assert_eq!(kind(read(999_999)), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(read(0)), ErrorKind::NotFound);
    assert_eq!(kind(invoke::<Op>(&w, "survey_op", asked)), ErrorKind::Op);
}

/// An empire's government follows an edit, with no word on whether a civic fits without game
/// data; a space creature has none, and a scenario holds no empires.
#[test]
fn a_government_reads_as_an_edit_left_it() {
    let w = opened(SAMPLE_45);
    let read =
        |id: u32| invoke::<Option<GovernmentView>>(&w, "get_government", json!({ "id": id }));
    let player = read(0).expect("the player").expect("a government");
    assert_eq!(player.held.authority.as_deref(), Some("auth_democratic"));
    assert_eq!(player.ethic_points, 3);
    assert_eq!(player.civics.len(), player.held.civics.len());
    assert!(player.civics.iter().all(|c| c.fit == CivicFit::Unknown));
    let op = json!({ "type": "AddCivic", "country": 0, "civic": "civic_technocracy" });
    let edit: serde_json::Value = invoke(&w, "apply_op", json!({ "op": op })).expect("add");
    assert_eq!(
        edit["touched_entities"],
        json!([{ "kind": "country", "id": 0 }])
    );
    let edited = read(0).expect("the player").expect("a government");
    assert_eq!(edited.held.civics.len(), 3);
    assert!(read(12).expect("the voidworms").is_none());
    assert_eq!(kind(read(999_999)), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(read(0)), ErrorKind::NotFound);
}

/// With game data loaded, an empire's leaders read with the portrait each is drawn with.
#[test]
fn leaders_read_with_their_portraits_once_game_data_is_loaded() {
    let Some(w) = common::game_data_webview() else {
        return;
    };
    open(&w, SAMPLE_45);
    let leaders: Vec<LeaderView> =
        invoke(&w, "get_leaders", json!({ "id": 0 })).expect("the player");
    for leader in &leaders {
        let face = leader.face.as_ref().expect(&leader.portrait);
        assert!(face.key.starts_with("portrait:"), "{}", face.key);
    }
    let ruler = leaders[0].face.as_ref().expect("the ruler's face");
    assert!(ruler.exact, "made in the empire creator");

    let pool: LeaderCandidates =
        invoke(&w, "get_leader_candidates", json!({ "id": 0 })).expect("the player");
    assert!(!pool.leaders.is_empty());
    for leader in &pool.leaders {
        let face = leader.face.as_ref().expect(&leader.portrait);
        assert!(face.key.starts_with("portrait:"), "{}", face.key);
    }
}

/// A leader rolled for an empire is the same for the same seed, and `AddLeader` takes it as it is.
/// Rolling one needs game data and an empire.
#[test]
fn a_rolled_leader_joins_the_empire() {
    let roll = |w: &tauri::WebviewWindow<tauri::test::MockRuntime>, id: u32, class: &str| {
        let asked = json!({ "id": id, "class": class, "seed": 7 });
        invoke::<Option<NewLeader>>(w, "roll_new_leader", asked)
    };
    let w = opened(SAMPLE_45);
    let refused = roll(&w, 0, "scientist").expect_err("no game data");
    assert!(refused.message.to_string().contains("game data"));

    let Some((w, _)) = common::with_game_data(SAMPLE_45) else {
        return;
    };
    let rolled = roll(&w, 0, "scientist").expect("the player");
    assert_eq!(rolled, roll(&w, 0, "scientist").expect("the player"));
    let leader = rolled.expect("a scientist");
    let op = json!({ "type": "AddLeader", "country": 0, "leader": leader });
    let edit: serde_json::Value = invoke(&w, "apply_op", json!({ "op": op })).expect("add");
    let leaders: Vec<LeaderView> =
        invoke(&w, "get_leaders", json!({ "id": 0 })).expect("the player");
    let added = leaders
        .iter()
        .find(|each| json!(each.id) == edit["touched_entities"][1]["id"])
        .expect("the new leader");
    assert_eq!((added.class.as_str(), added.level), ("scientist", 1));
    assert_eq!((added.age, &added.traits), (leader.age, &leader.traits));

    assert_eq!(roll(&w, 0, "no_such_class").expect("the player"), None);
    assert_eq!(kind(roll(&w, 999_999, "scientist")), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(roll(&w, 0, "scientist")), ErrorKind::NotFound);
}

/// An empire's candidates and leaders follow an edit, which reports a leader it adds by id; a
/// scenario holds no empires.
#[test]
fn candidates_and_a_new_leader_read_as_an_edit_left_them() {
    let w = opened(SAMPLE_45);
    let apply = |op: serde_json::Value| -> serde_json::Value {
        invoke(&w, "apply_op", json!({ "op": op })).expect("applies")
    };
    let pool =
        |id: u32| invoke::<LeaderCandidates>(&w, "get_leader_candidates", json!({ "id": id }));
    let candidates = pool(0).expect("the player").leaders;
    let hired = candidates[0].id;
    apply(json!({ "type": "RecruitLeader", "leader": hired }));
    let left = pool(0).expect("the player").leaders;
    assert_eq!(left.len(), candidates.len() - 1);
    assert!(left.iter().all(|leader| leader.id != hired));

    let from = &candidates[0];
    let edit = apply(json!({ "type": "AddLeader", "country": 0, "leader": {
        "class": "official",
        "species": from.species,
        "portrait": from.portrait,
        "name": { "key": "Ada", "literal": true, "variables": [] },
        "age": 30,
        "level": 1,
    } }));
    let added = edit["touched_entities"][1].clone();
    assert_eq!(added["kind"], "leader");
    let leaders: Vec<LeaderView> =
        invoke(&w, "get_leaders", json!({ "id": 0 })).expect("the player");
    let ada = leaders.iter().find(|leader| leader.name.key == "Ada");
    assert_eq!(json!(ada.expect("the new leader").id), added["id"]);

    // The app follows a moved leader's page by the empires an edit and its undo name.
    let op = json!({ "type": "SetLeaderEmpire", "leader": added["id"], "country": 1 });
    let edit = apply(op);
    let undone: serde_json::Value = invoke(&w, "undo", json!({})).expect("undo");
    for result in [edit, undone] {
        let touched = result["touched_entities"].as_array().expect("entities");
        for addr in [
            json!({ "kind": "country", "id": 0 }),
            json!({ "kind": "country", "id": 1 }),
            added.clone(),
        ] {
            assert!(touched.contains(&addr), "{addr} in {touched:?}");
        }
    }

    assert_eq!(kind(pool(999_999)), ErrorKind::NotFound);
    open(&w, SCENARIO);
    assert_eq!(kind(pool(0)), ErrorKind::NotFound);
}

/// Ada, whom an empire can hire as one of two classes, and Bo, who comes with a ship.
const PARAGONS: &str = "
fx_make = {
	create_species = {
		class = NOR portrait = face
		effect = { save_event_target_as = its_species }
	}
	create_leader = {
		class = $CLASS$ tier = tier_known name = $NAME$ species = event_target:its_species
		custom_description = $NAME$_desc randomize_traits = no set_age = 40 skill = 3
	}
	last_created_leader = {
		save_global_event_target_as = $NAME$_target
		set_leader_flag = $NAME$
	}
}
";
const PARAGON_EVENTS: &str = "
country_event = {
	id = fx.1
	immediate = { fx_make = { NAME = ada CLASS = official } }
	option = { tag = hire_leader event_target:ada_target = { set_owner = root } }
}
country_event = {
	id = fx.2
	immediate = { fx_make = { NAME = ada CLASS = commander } }
	option = { tag = hire_leader event_target:ada_target = { set_owner = root } }
}
country_event = {
	id = fx.3
	immediate = { fx_make = { NAME = bo CLASS = scientist } }
	option = {
		tag = hire_leader
		event_target:bo_target = { set_owner = root }
		create_ship = { name = Reach }
	}
}
";

#[test]
fn paragons_read_as_an_edit_left_them() {
    let w = opened(SAMPLE_45);
    let read = || -> Vec<ParagonChoice> {
        invoke(&w, "get_paragons", json!({ "country": 0 })).expect("reads")
    };
    assert!(read().is_empty(), "without game data");

    let dir = tempfile::tempdir().expect("tempdir");
    let install = common::hand_written(
        dir.path(),
        &[
            (
                "localisation/english/fx_l_english.yml",
                "l_english:\n ada:0 \"Ada\"\n bo:0 \"Bo\"\n",
            ),
            (
                "common/leader_classes/00.txt",
                "official = { }\ncommander = { }\nscientist = { }\n",
            ),
            ("common/leader_tiers/00.txt", "tier_known = { tier = 2 }\n"),
            (
                "common/species_classes/00.txt",
                "NOR = { archetype = BIOLOGICAL }\n",
            ),
            ("common/scripted_effects/00.txt", PARAGONS),
            ("events/fx.txt", PARAGON_EVENTS),
        ],
    );
    invoke::<serde_json::Value>(
        &w,
        "load_game_data",
        json!({ "installPath": install, "mods": false }),
    )
    .expect("game data");
    // Each row's name and class, and where they are.
    let rows = || -> Vec<(String, String, String)> {
        (read().into_iter())
            .map(|choice| {
                let state = match choice.state {
                    ParagonState::Alive {
                        country, leader, ..
                    } => {
                        format!("{} of {country}", leader.class)
                    }
                    ParagonState::Joined { country } => format!("joined {country:?}"),
                    ParagonState::OnTheWay { country } => format!("on the way to {country}"),
                    ParagonState::Gone => "gone".to_owned(),
                    ParagonState::Absent => "absent".to_owned(),
                };
                (choice.name, choice.version.class, state)
            })
            .collect()
    };
    let row = |name: &str, class: &str, state: &str| {
        (name.to_owned(), class.to_owned(), state.to_owned())
    };
    let bo = row("Bo", "scientist", "absent");
    let ada = |state: &str| {
        vec![
            row("Ada", "official", state),
            row("Ada", "commander", state),
            bo.clone(),
        ]
    };
    assert_eq!(rows(), ada("absent"));

    let choices = read();
    let ParagonOffer::Refused { reason } = &choices[2].version.offer else {
        panic!("Bo comes with a ship");
    };
    assert_eq!(*reason, ParagonRefusal::Ship);
    let ParagonOffer::Add { paragon, .. } = &choices[1].version.offer else {
        panic!("{:?}", choices[1].version.offer);
    };
    let add = json!({ "op": { "type": "AddParagon", "country": 0, "paragon": paragon } });
    let edit: serde_json::Value = invoke(&w, "apply_op", add.clone()).expect("adds");
    let added = edit["touched_entities"]
        .as_array()
        .and_then(|touched| touched.iter().find(|addr| addr["kind"] == "leader"))
        .expect("names the new leader")["id"]
        .clone();
    // Whichever class they came as, nobody is offered twice.
    let alive = |state| vec![row("Ada", "commander", state), bo.clone()];
    assert_eq!(rows(), alive("commander of 0"));
    let twice = invoke::<serde_json::Value>(&w, "apply_op", add);
    assert_eq!(kind(twice), ErrorKind::Op);

    let op = json!({ "type": "SetLeaderEmpire", "leader": added, "country": 1 });
    invoke::<serde_json::Value>(&w, "apply_op", json!({ "op": op })).expect("moves");
    assert_eq!(rows(), alive("commander of 1"));
    for left in [alive("commander of 0"), ada("absent")] {
        invoke::<serde_json::Value>(&w, "undo", json!({})).expect("undoes");
        assert_eq!(rows(), left);
    }

    open(&w, SCENARIO);
    assert_eq!(rows(), ada("absent"));
}

/// A save body its system's details don't list reads alone, with its moons, in the system it
/// names; a scenario has none.
#[test]
fn an_unlisted_body_reads_with_its_moons() {
    let w = opened(SAMPLE);
    let alone: Option<SystemDetails> =
        invoke(&w, "get_unlisted_body", json!({ "id": 744, "system": 0 })).expect("Nekkar VIII");
    let alone = alone.expect("the save holds it");
    let ids: Vec<u32> = alone.planets.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 3);
    assert_eq!(ids[0], 744);
    assert!(
        alone.planets[1..]
            .iter()
            .all(|p| p.moon && p.parent == Some(744))
    );
    open(&w, SCENARIO);
    let none: Option<SystemDetails> =
        invoke(&w, "get_unlisted_body", json!({ "id": 0, "system": 0 })).expect("a scenario");
    assert!(none.is_none());
}

fn search(
    w: &tauri::WebviewWindow<tauri::test::MockRuntime>,
    query: &str,
    limit: usize,
) -> SearchResult {
    invoke(w, "search", json!({ "query": query, "limit": limit })).expect("search")
}

/// A hit carries the localised name and matches on the special kinds only once game data is
/// loaded; the system's own key and its initializer match either way.
#[test]
fn a_search_reads_the_loaded_game_data() {
    let w = webview();
    assert_eq!(
        kind(invoke::<SearchResult>(
            &w,
            "search",
            json!({ "query": "sol", "limit": 5 })
        )),
        ErrorKind::NoSession
    );

    open(&w, SAMPLE);
    let hits = search(&w, "sol", 5).hits;
    assert_eq!(hits[0].id, 217, "{hits:?}");
    assert_eq!(hits[0].name_key, "NAME_Sol");
    let lairs = search(&w, "leviathan", 50).hits;
    assert!(
        lairs
            .iter()
            .all(|h| h.matched_on.as_deref() != Some("Leviathan")),
        "{lairs:?}"
    );
    let star_types = |w: &tauri::WebviewWindow<tauri::test::MockRuntime>, query: &str| {
        search(w, query, 50)
            .hits
            .into_iter()
            .filter(|h| h.kind == SearchKind::StarType)
            .collect::<Vec<SearchHit>>()
    };
    assert!(star_types(&w, "binary").len() > 1, "a type per class key");

    let Some((w, _)) = common::with_game_data(SAMPLE) else {
        return;
    };
    let hits = search(&w, "sol", 5).hits;
    assert_eq!(hits[0].id, 217, "{hits:?}");
    let lairs = search(&w, "leviathan", 50).hits;
    assert!(
        lairs
            .iter()
            .any(|h| h.matched_on.as_deref() == Some("Leviathan")),
        "{lairs:?}"
    );
    // The Custodian Nexus is named in the localisation by words its key does not share.
    let hits = search(&w, "central processing", 5).hits;
    let systems: Vec<&SearchHit> = hits
        .iter()
        .filter(|h| h.kind == SearchKind::System)
        .collect();
    assert_eq!(systems.len(), 1, "{hits:?}");
    assert_eq!(systems[0].name_key, "NAME_Custodian_Nexus");
    // Every binary class is named "Binary Stars", so they are one type.
    let binaries = star_types(&w, "binary stars");
    assert_eq!(binaries.len(), 1, "{binaries:?}");
}

/// The 4.5 sample's pairs were all written by the game, so none is renumbered; a scenario
/// has no wormhole pairs to renumber.
#[test]
fn a_wormhole_pair_the_game_numbered_is_not_renumbered() {
    let w = opened(SAMPLE_45);
    let refused = invoke::<Op>(&w, "renumber_wormhole_op", json!({ "a": 489, "b": 152 }))
        .expect_err("ids of its own");
    assert_eq!(
        refused.message,
        "The wormhole between Ferragon #489 and Aulderaan #152 already has ids the game doesn't share."
    );
    let w = opened(SCENARIO);
    let refused = invoke::<Op>(&w, "renumber_wormhole_op", json!({ "a": 0, "b": 1 }))
        .expect_err("a scenario");
    assert!(
        refused
            .message
            .to_string()
            .contains("renumbering a wormhole"),
        "{}",
        refused.message
    );
}
