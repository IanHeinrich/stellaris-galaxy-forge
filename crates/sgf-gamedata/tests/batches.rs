//! Which edits go in one batch: each is filled in from the save as it stands before the batch, so
//! one that is comes first, or after edits of its own kind to other things.

use crate::common;

use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_gamedata::GameData;
use sgf_gamedata::complete::CompleteError;

use serde_json::{Value, json};

const CLASSES: &str = "
pc_ring = { ringworld = yes colonizable = yes district_set = ring entity = ring_entity is_artificial_planet = yes }
pc_square = { ringworld = yes colonizable = yes district_set = ring entity = square_entity is_artificial_planet = yes }
pc_plain = { colonizable = yes district_set = standard entity = plain_entity }
";

fn ops(ops: Vec<Value>) -> Vec<Op> {
    ops.into_iter()
        .map(|op| serde_json::from_value(op).expect("an op"))
        .collect()
}

fn batch(ops: &[Op]) -> Op {
    Op::Batch {
        description: Message::text("a batch"),
        ops: ops.to_vec(),
    }
}

fn level(leader: u32, level: u32) -> Value {
    json!({ "type": "SetLeaderLevel", "leader": leader, "level": level })
}

fn age(country: u32, age: &str) -> Value {
    json!({ "type": "SetPreFtlAge", "country": country, "age": age })
}

fn class(body: u32, from: &str, to: &str) -> Value {
    let rule = |class| json!({ "class": class, "change": "never", "models": 0 });
    json!({ "type": "SetBodyClass", "body": body, "from": rule(from), "to": rule(to) })
}

fn tomb(country: u32) -> Value {
    json!({ "type": "DeletePreFtl", "country": country, "leave": { "kind": "tomb_world" } })
}

/// In the 4.5 sample, leaders 142 and 143 are country 0's, and countries 36 and 37 are pre-FTL
/// civilisations.
#[test]
fn an_edit_filled_in_from_the_save_comes_first_in_its_batch() {
    let (_dir, gd) = common::hand_written(&[("common/planet_classes/00_classes.txt", CLASSES)]);
    let session = common::open_4_5();
    let moved = json!({ "type": "MoveSystem", "system": 12, "x": 1, "y": 2 });
    let owner = json!({ "type": "SetSystemOwner", "system": 169, "country": 1 });
    let built = class(6, "pc_plain", "pc_ring");
    let offered = json!({ "type": "SetLeaderLevel", "leader": 142, "level": 3, "offer": ["leader_trait_fx"] });
    let mut modelled = built.clone();
    modelled["model"] = json!("ring_entity");
    let refused = [
        vec![moved.clone(), level(142, 2)],
        vec![owner.clone(), built.clone()],
        vec![age(36, "bronze_age"), tomb(37)],
        vec![level(142, 2), level(143, 2), level(142, 3)],
        vec![age(36, "bronze_age"), age(36, "iron_age")],
        vec![tomb(36), tomb(36)],
        vec![built.clone(), class(6, "pc_ring", "pc_square")],
    ];
    for case in refused {
        let refusal = GameData::complete(Some(&gd), &session, batch(&ops(case.clone())));
        assert_eq!(refusal, Err(CompleteError::OneAtATime), "{case:?}");
    }
    let accepted = [
        vec![level(142, 2), moved.clone(), owner.clone()],
        // Neither a class change to an ordinary world nor what the file gives reads the save.
        vec![owner.clone(), class(6, "pc_ring", "pc_plain")],
        vec![owner, modelled],
        vec![moved, offered],
    ];
    for case in accepted {
        let filled = GameData::complete(Some(&gd), &session, batch(&ops(case.clone())));
        assert!(filled.is_ok(), "{case:?}: {filled:?}");
    }
    assert_eq!(
        CompleteError::OneAtATime.to_string(),
        "Make these edits one at a time. An edit that takes values from the game data has to come first in its batch."
    );
}

/// On the real install, edits of one kind to different things write in one batch what they write
/// one at a time: two megastructures deleted, a ring and a habitat made other built worlds, two
/// civilisations given an age or left as tomb worlds, and two leaders raised.
#[test]
fn install_fills_a_batch_of_one_kind_as_it_fills_its_edits_alone() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let delete = |id: u32| json!({ "type": "DeleteMegastructure", "megastructure": id });
    let cases = [
        vec![delete(4), delete(2)],
        vec![
            class(
                2447,
                "pc_shattered_ring_habitable",
                "pc_ringworld_habitable",
            ),
            class(6268, "pc_habitat", "pc_cosmogenesis_world"),
        ],
        vec![age(36, "bronze_age"), age(37, "bronze_age")],
        vec![tomb(36), tomb(45)],
        vec![level(142, 3), level(285212672, 5)],
    ];
    for case in cases {
        common::assert_batch_as_alone(gd, common::open_4_5, &ops(case));
    }
}
