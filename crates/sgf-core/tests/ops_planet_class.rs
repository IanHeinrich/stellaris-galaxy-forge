//! The planet class op on the 4.5 sample: the diff each change produces is snapshotted,
//! undo puts the original bytes back, and the refusals name what they refuse.
//! The install's rules for each class are written out here, as the app sends them.

use sgf_core::document::Document;
use sgf_core::entity::{ColonyLoss, EntityKind, get_planet_page};
use sgf_core::ops::{
    ClassChange, ConvertedDistrict, DistrictChange, Op, PlanetClassRule, colony_loss,
};
use sgf_core::session::Session;

use crate::common;
use crate::ops_remove_planet::rows;
use common::diff::round_trip_step;
use common::edit::planet_text;
use common::examples::bodies::{
    LATHE_MODEL, built_world, cleared_ring, mended_ring, modelled_lathe,
};
use common::examples::{ADDED_BODY, meissa_v};
use common::{SAMPLE_4_5, SAMPLE_4_5_LATE, current, open, open_4_5, open_4_6, open_edited_sample};

/// What the install says of `class`, as far as these tests need it.
fn rule(class: &str) -> PlanetClassRule {
    if let Some(built) = built_world(class) {
        return built;
    }
    let (change, models) = match class {
        "pc_continental" => (ClassChange::Any, 4),
        "pc_ocean" | "pc_arid" => (ClassChange::Any, 3),
        "pc_nuked" => (ClassChange::Any, 1),
        "pc_barren" => (ClassChange::Uncolonised, 3),
        "pc_gas_giant" => (ClassChange::Uncolonised, 5),
        "pc_city" => (ClassChange::Uncolonised, 1),
        _ => (ClassChange::Never, 1),
    };
    PlanetClassRule {
        class: class.to_owned(),
        change,
        models,
    }
}

fn set(planet: u32, from: &str, to: &str) -> Op {
    Op::SetBodyClass {
        body: planet,
        from: rule(from),
        to: rule(to),
        districts: Vec::new(),
        model: None,
    }
}

/// Planet `id`'s class, model index and model, as its page reads them from the bytes.
fn look(session: &Session, id: u32) -> (String, Option<String>) {
    let page = get_planet_page(session.doc(), id).unwrap_or_else(|e| panic!("planet {id}: {e}"));
    (page.class, page.entity_name)
}

/// Snapshot `planet` made `to`, check the page reads it, that undo puts the original bytes back,
/// and that the details refresh in place. Returns the session as edited.
fn change(planet: u32, from: &str, to: &str, snapshot: &str) -> Session {
    let mut session = common::warm(open_4_5());
    let step = common::field_step(&mut session, snapshot, set(planet, from, to), |s| {
        look(s, planet)
    });
    assert_eq!(step.result.details_stale.len(), 1, "{snapshot}: stale");
    assert!(!step.result.reclassifies);
    assert!(session.built_details().is_some(), "{snapshot}: kept");
    assert_eq!(step.after, (to.to_owned(), None));
    session
}

/// [`change`], then `planet` made `from` again, which writes the original bytes.
fn change_and_back(planet: u32, from: &str, to: &str, snapshot: &str) {
    let mut session = change(planet, from, to, snapshot);
    session
        .apply(set(planet, to, from))
        .expect("change it back");
    assert_eq!(
        current(&session),
        session.doc().original(),
        "{snapshot}: back"
    );
}

/// Barren 585, uncolonised, becomes an ocean world: `entity=2` fits its three models.
#[test]
fn an_uncolonised_planet_changes_class() {
    change_and_back(585, "pc_barren", "pc_ocean", "class_uncolonised_4_5");
}

/// Planet 3318 has Previously Terraformed as its model: it goes, and bit 2 stays.
#[test]
fn a_model_of_its_own_goes_with_the_old_class() {
    change(3318, "pc_continental", "pc_arid", "class_model_4_5");
}

/// Gas giant 39 has `entity=3`, past barren's three models, so it goes back to 0.
#[test]
fn a_model_index_the_new_class_lacks_goes_back_to_0() {
    change(39, "pc_gas_giant", "pc_barren", "class_entity_reset_4_5");
}

/// Planet 2 is the player's capital, continental: an ocean world keeps its colony as it is.
#[test]
fn a_colony_changes_to_another_standard_class() {
    change_and_back(2, "pc_continental", "pc_ocean", "class_colony_4_5");
}

/// Deneb II (1415), a gas giant with `entity=3` and a model of its own, loses both, and a
/// change back to a gas giant brings neither with it.
#[test]
fn a_model_and_its_index_go_with_the_old_class() {
    let mut session = change(
        1415,
        "pc_gas_giant",
        "pc_barren",
        "class_model_and_index_4_5",
    );
    session
        .apply(set(1415, "pc_barren", "pc_gas_giant"))
        .expect("change it back");
    assert_eq!(look(&session, 1415), ("pc_gas_giant".to_owned(), None));
    assert!(planet_text(&session, 1415).contains("\n\t\t\tentity=0\n"));
}

/// Ruinous Core (4913) shows the junk heap: `picture` goes with the old class, as the
/// game's `change_pc` takes it.
#[test]
fn a_landscape_of_its_own_goes_with_the_old_class() {
    change(4913, "pc_nuked", "pc_arid", "class_landscape_4_5");
}

/// Meissa V, added this session as a barren world, becomes an ocean world, and undo and a change
/// back each put back the planet as it was added.
#[test]
fn a_planet_added_this_session_changes_class() {
    let mut session = open_4_5();
    session.apply(meissa_v()).expect("add Meissa V");
    let added = current(&session);
    round_trip_step(
        &mut session,
        "class of an added planet",
        set(ADDED_BODY, "pc_barren", "pc_ocean"),
    );
    assert_eq!(look(&session, ADDED_BODY), ("pc_ocean".to_owned(), None));
    session
        .apply(set(ADDED_BODY, "pc_ocean", "pc_barren"))
        .expect("change it back");
    assert_eq!(current(&session), added);
}

#[test]
fn a_class_change_is_refused_for_stars_fixed_classes_and_colonies() {
    let mut session = open_4_5();
    let refusals = [
        (
            set(99_999, "pc_barren", "pc_ocean"),
            "Planet #99999 doesn't exist.",
        ),
        (
            set(584, "pc_g_star", "pc_barren"),
            "Can't change the planet class of Xu Nur #584, because it's a star. Change its star type on the star's page.",
        ),
        (
            set(585, "pc_barren", "pc_g_star"),
            "No planet can be changed to or from pc_g_star.",
        ),
        (
            set(585, "pc_barren", "pc_ringworld_tech"),
            "No planet can be changed to or from pc_ringworld_tech.",
        ),
        (
            set(585, "pc_barren", "pc_habitat"),
            "Can't turn pc_barren into pc_habitat. A built world changes only to another of its shape.",
        ),
        (
            set(6268, "pc_habitat", "pc_barren"),
            "Can't turn pc_habitat into pc_barren. A built world changes only to another of its shape.",
        ),
        (
            set(2447, "pc_shattered_ring_habitable", "pc_habitat"),
            "Can't turn pc_shattered_ring_habitable into pc_habitat. A built world changes only to another of its shape.",
        ),
        (
            set(2, "pc_continental", "pc_barren"),
            "Can't change Alari planet #2 to or from pc_barren while it has a colony.",
        ),
        (
            set(2, "pc_continental", "pc_city"),
            "Can't change Alari planet #2 to or from pc_city while it has a colony.",
        ),
        (
            set(585, "pc_desert", "pc_ocean"),
            "Can't change Xu Nur I #585 from pc_desert, because its class is pc_barren.",
        ),
        (
            set(585, "pc_barren", "pc_barren"),
            "The class of Xu Nur I #585 is already pc_barren.",
        ),
        (
            set(585, "pc_barren", ""),
            "Nothing was entered for a planet class.",
        ),
    ];
    common::assert_refusals(&mut session, refusals);
}

/// A colony may still go to a class open to colonies whose one model it lacks the index of.
#[test]
fn a_colony_made_nuked_takes_its_one_model() {
    let mut session = open_4_5();
    session
        .apply(set(2, "pc_continental", "pc_nuked"))
        .expect("a colony made a tomb world");
    let entity = common::entity_text(&session, EntityKind::Planet, 2);
    assert!(entity.contains("\n\t\t\tplanet_class=\"pc_nuked\"\n"));
    assert!(entity.contains("\n\t\t\tentity=0\n"), "{entity}");
}

/// Planet 936 has a megastructure, which the class change leaves out of what it can move.
#[test]
fn a_planet_with_a_megastructure_keeps_its_class() {
    let mut session = open_4_5();
    let class = look(&session, 936).0;
    let held = PlanetClassRule {
        class,
        change: ClassChange::Uncolonised,
        models: 3,
    };
    let error = session
        .apply(Op::SetBodyClass {
            body: 936,
            from: held,
            to: rule("pc_barren"),
            districts: Vec::new(),
            model: None,
        })
        .expect_err("a megastructure");
    assert_eq!(
        error.to_string(),
        "Can't change the class of Sargas II #936 while it has a megastructure."
    );
    assert!(!session.doc().is_dirty());
}

/// `colony=4294967295` is the null id: the planet has no colony, as its page reads it.
#[test]
fn a_null_colony_is_no_colony() {
    let mut session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        let start = gamestate.find("\n\t\t585=\n").expect("planet 585");
        let class = start
            + gamestate[start..]
                .find("\n\t\t\tplanet_class=")
                .expect("its class");
        gamestate.insert_str(class, "\n\t\t\tcolony=4294967295");
    });
    session
        .apply(set(585, "pc_barren", "pc_ocean"))
        .expect("a planet with a null colony changes as an uncolonised one does");
}

/// A colony as its planet's page reads it: its planet's class, its districts with their levels,
/// its zones and its buildings.
#[derive(Debug, PartialEq)]
struct Held {
    class: String,
    districts: Vec<(String, u32)>,
    zones: Vec<String>,
    buildings: Vec<String>,
}

fn held(session: &Session, planet: u32) -> Held {
    let page = get_planet_page(session.doc(), planet).expect("the planet's page");
    let colony = page.colony.expect("a colony");
    Held {
        class: page.class,
        districts: (colony.districts.into_iter())
            .map(|district| (district.kind, district.level))
            .collect(),
        zones: colony.zones,
        buildings: colony.buildings,
    }
}

/// Snapshot `op`, which makes shattered ring `planet` a ring segment, and check what the colony
/// holds after, what the planet's page says it loses, and undo.
fn mend(mut session: Session, planet: u32, op: Op, snapshot: &str, after: Held, lost: ColonyLoss) {
    let Op::SetBodyClass { districts, .. } = &op else {
        panic!("{op:?}");
    };
    let read = colony_loss(session.doc(), planet, districts).expect("what goes");
    assert_eq!(read, lost, "{snapshot}: lost");
    let step = common::field_step(&mut session, snapshot, op, |s| held(s, planet));
    assert_eq!(step.after, after, "{snapshot}");
}

fn segment(districts: &[(&str, u32)], zones: &[&str], buildings: &[&str]) -> Held {
    let owned = |list: &[&str]| list.iter().map(|&key| key.to_owned()).collect();
    Held {
        class: "pc_ringworld_habitable".to_owned(),
        districts: (districts.iter())
            .map(|&(kind, level)| (kind.to_owned(), level))
            .collect(),
        zones: owned(zones),
        buildings: owned(buildings),
    }
}

/// Lachium I (2447) is a shattered ring with a colony: a district that has a counterpart takes
/// its type and keeps its level, zones and buildings.
#[test]
fn a_district_takes_the_type_it_becomes() {
    mend(
        open_4_5(),
        2447,
        mended_ring(2447),
        "class_districts_converted_4_5",
        segment(
            &[("district_rw_city", 1)],
            &["zone_default"],
            &[
                "building_stone_palace",
                "building_primitive_dwellings",
                "building_primitive_dwellings",
            ],
        ),
        ColonyLoss::default(),
    );
}

/// A district with no counterpart goes with its zone and buildings.
#[test]
fn a_district_with_no_counterpart_goes_with_what_stands_on_it() {
    mend(
        open_4_5(),
        2447,
        cleared_ring(2447),
        "class_districts_removed_4_5",
        segment(&[], &[], &[]),
        ColonyLoss {
            districts: 1,
            every_district: true,
            buildings: 3,
        },
    );
}

/// 4.6 names a district's zones through `zone_slots`, and those go too.
#[test]
fn a_district_that_goes_takes_its_zone_slots() {
    mend(
        open_4_6(),
        4881,
        cleared_ring(4881),
        "class_districts_removed_4_6",
        segment(&[], &[], &[]),
        ColonyLoss {
            districts: 1,
            every_district: true,
            buildings: 2,
        },
    );
}

/// Planet 177's shattered ring has city, generator, mining and farming districts: the city stays
/// as the segment's, the others go, and they are counted by level.
#[test]
fn a_colony_keeps_the_districts_that_fit() {
    mend(
        open(),
        177,
        mended_ring(177),
        "class_districts_mixed_4_4",
        segment(
            &[("district_rw_city", 4)],
            &["zone_default", "zone_research_unity", "zone_industrial"],
            &[
                "building_capital",
                "building_stronghold",
                "building_holo_theatres",
                "building_temple",
                "building_factory_1",
            ],
        ),
        ColonyLoss {
            districts: 9,
            every_district: false,
            buildings: 0,
        },
    );
}

/// Habitat 6268 has no colony, so its class is all a change writes.
#[test]
fn a_built_world_without_a_colony_changes_class_alone() {
    let mut op = set(6268, "pc_habitat", "pc_cosmogenesis_world");
    let Op::SetBodyClass { districts, .. } = &mut op else {
        unreachable!()
    };
    let Op::SetBodyClass {
        districts: cleared, ..
    } = cleared_ring(6268)
    else {
        unreachable!()
    };
    *districts = cleared;
    let mut session = open_4_5();
    let lost = colony_loss(session.doc(), 6268, districts).expect("nothing goes");
    assert_eq!(lost, ColonyLoss::default());
    let result = round_trip_step(&mut session, "a habitat with no colony", op);
    assert_eq!(result.details_stale.len(), 1);
    assert_eq!(
        look(&session, 6268),
        ("pc_cosmogenesis_world".to_owned(), None)
    );
}

/// Habitat 6268 names its owner's habitat as its model. Made a Synaptic Lathe that is given one,
/// the planet names that in its place and nothing else moves, and one made a habitat again with
/// the first model is the original. Given none, it names none.
#[test]
fn a_built_world_takes_the_model_it_is_given() {
    const HABITAT: &str = "mammalian_01_habitat_phase_03_entity";
    let mut session = open_4_5();
    let before = planet_text(&session, 6268);
    let expected = |model: &str| {
        let lathe = before.replace("\"pc_habitat\"", "\"pc_cosmogenesis_world\"");
        lathe.replace(&format!("\n\t\t\tentity_name=\"{HABITAT}\""), model)
    };
    let named = expected(&format!("\n\t\t\tentity_name=\"{LATHE_MODEL}\""));
    assert_ne!(named, expected(""));
    round_trip_step(
        &mut session,
        "a habitat made a Lathe with its model",
        modelled_lathe(6268, Some(LATHE_MODEL)),
    );
    assert_eq!(planet_text(&session, 6268), named);

    let mut back = set(6268, "pc_cosmogenesis_world", "pc_habitat");
    let Op::SetBodyClass { model, .. } = &mut back else {
        unreachable!()
    };
    *model = Some(HABITAT.to_owned());
    session.apply(back.clone()).expect("a habitat again");
    assert_eq!(current(&session), session.doc().original());

    let mut bare = open_4_5();
    bare.apply(modelled_lathe(6268, None)).expect("a Lathe");
    assert_eq!(planet_text(&bare, 6268), expected(""));
    round_trip_step(&mut bare, "a habitat again, with its model", back);
    assert_eq!(planet_text(&bare, 6268), before);
}

/// A model is an identifier, whatever class it goes on.
#[test]
fn a_model_that_is_no_identifier_is_refused() {
    let refusals = [
        ("", "Nothing was entered for a planet model."),
        (
            "a\"b",
            "Can't use \"a\\\"b\" as a planet model. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
        ),
    ];
    common::assert_refusals(
        &mut open_4_5(),
        refusals.map(|(model, says)| (modelled_lathe(6268, Some(model)), says)),
    );
}

/// A district that converts keeps the levels the old district's `conversion_ratio` makes of the
/// ones it had, to the nearest whole one with a half up and never less than one. The levels that
/// takes are counted as lost with those of the districts that go. Planet 177's city has 4.
#[test]
fn a_converted_district_keeps_its_ratio_of_the_levels() {
    for (ratio, level, lost) in [
        (1.0, 4, 0),
        (0.75, 3, 1),
        (0.625, 3, 1),
        (0.5, 2, 2),
        (0.375, 2, 2),
        (0.3, 1, 3),
        (0.1, 1, 3),
        (2.0, 8, 0),
    ] {
        let mut op = mended_ring(177);
        let Op::SetBodyClass { districts, .. } = &mut op else {
            unreachable!()
        };
        let city = districts[0].to.as_mut().expect("the segment's city");
        city.ratio = ratio;
        let mut session = open();
        let read = colony_loss(session.doc(), 177, districts).expect("what goes");
        assert_eq!(read.districts, 9 + lost, "{ratio}: lost");
        round_trip_step(&mut session, "a district of fewer levels", op);
        let after = held(&session, 177).districts;
        assert_eq!(after, [("district_rw_city".to_owned(), level)], "{ratio}");
    }

    let mut op = mended_ring(177);
    let Op::SetBodyClass { districts, .. } = &mut op else {
        unreachable!()
    };
    districts[0].to.as_mut().expect("the segment's city").ratio = f64::NAN;
    let mut session = open();
    session.apply(op).expect_err("no number of levels");
    assert!(!session.doc().is_dirty());
}

/// The late 4.5 sample's habitat 16783470 has a housing district queued, which goes from its
/// queue when the class has no place for one and stays when it has. A queued building stays with
/// the game, which drops it and pays it back: habitat 16783487 upgrades one.
#[test]
fn a_queued_district_goes_with_its_type() {
    let doc = Document::load(SAMPLE_4_5_LATE).expect("load");
    let late = Session::from_document(None, doc).expect("open");
    let change = |body, kinds: &[&str], to: Option<&str>| {
        let mut op = set(body, "pc_habitat", "pc_cosmogenesis_world");
        let Op::SetBodyClass { districts, .. } = &mut op else {
            unreachable!()
        };
        districts.extend(kinds.iter().map(|&kind| DistrictChange {
            from: kind.to_owned(),
            to: to.map(|kind| ConvertedDistrict {
                kind: kind.to_owned(),
                ratio: 1.0,
            }),
        }));
        op
    };
    let housing = ["district_hab_housing"];
    let row = |session: &Session, manager, list, id| {
        let text = current(session);
        let row = rows(&text, &["construction", manager, list])[&id];
        String::from_utf8_lossy(row).into_owned()
    };
    let queue = |session: &Session| row(session, "queue_mgr", "queues", 7201);
    let item = |session: &Session, id| row(session, "item_mgr", "items", id);

    let mut session = late.clone();
    round_trip_step(
        &mut session,
        "a queued district of a type that goes",
        change(16783470, &housing, None),
    );
    assert_eq!(item(&session, 2030043190), "2030043190=none");
    let emptied = queue(&late).replace(
        "\n\t\t\t\titems=\n\t\t\t\t{\n\t\t\t\t\t2030043190 \n\t\t\t\t}",
        "",
    );
    assert_ne!(emptied, queue(&late));
    assert_eq!(queue(&session), emptied);

    for kept in [
        change(16783470, &["district_hab_energy"], None),
        change(16783470, &housing, Some("district_sgf_other")),
    ] {
        let mut session = late.clone();
        session.apply(kept).expect("a queued district that stays");
        assert_eq!(item(&session, 2030043190), item(&late, 2030043190));
        assert_eq!(queue(&session), queue(&late));
    }

    let mut session = late.clone();
    let all = [
        "district_hab_housing",
        "district_hab_science",
        "district_hab_energy",
        "district_hab_mining",
    ];
    session
        .apply(change(16783487, &all, None))
        .expect("a habitat with an upgrade queued");
    assert_eq!(item(&session, 3992977419), item(&late, 3992977419));
}
