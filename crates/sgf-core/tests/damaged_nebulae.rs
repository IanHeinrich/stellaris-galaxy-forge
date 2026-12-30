//! Edits around a nebula that can't be read, or whose member lines can't be. In the 4.6 sample
//! nebula 0, Yothmore Shroud, has the members 166, 182 and 337, and nebula 2, Demons Eye Nebula,
//! has only 82.

use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use common::damage::{row, section, spoil};
use common::spec::small;
use common::{SAMPLE_4_6, current, free_spots, holds, open_4_6, open_edited_sample};

const MEMBERS: [u32; 3] = [166, 182, 337];

/// The sample with `from` in its first nebula written `to`.
fn clouded(from: &str, to: &str) -> Session {
    open_edited_sample(SAMPLE_4_6, |gamestate, _| spoil_first(gamestate, from, to))
}

/// Write `from` in the first nebula of `gamestate` as `to`.
fn spoil_first(gamestate: &mut String, from: &str, to: &str) {
    let nebula = section(gamestate, "nebula");
    let at = nebula.start + gamestate[nebula].find(from).expect("the text to rewrite");
    gamestate.replace_range(at..at + from.len(), to);
}

/// The sample with the radius of its first nebula cut away, which leaves an `=` without a value.
fn cut() -> Session {
    clouded("radius=30\n", "radius=\n")
}

/// Whether each of `systems` has `nebula_cloaking`, and the clouds it lists.
fn dressed(session: &Session, systems: &[u32]) -> Vec<(bool, String)> {
    let gamestate = String::from_utf8(current(session)).expect("utf-8");
    let of = |&id: &u32| {
        let text = &gamestate[row(&gamestate, "galactic_object", id)];
        let clouds = text.split("ambient_object=").nth(1).map(|rest| {
            let list = rest.split(['{', '}']).nth(1).expect("a list");
            list.split_whitespace().collect::<Vec<_>>().join(" ")
        });
        let cloaked = text.contains("modifier=\"nebula_cloaking\"");
        (cloaked, clouds.unwrap_or_default())
    };
    systems.iter().map(of).collect()
}

fn clouds(ids: [&str; 3]) -> Vec<(bool, String)> {
    ids.map(|id| (true, id.to_owned())).to_vec()
}

fn applied(session: &mut Session, op: Op) -> String {
    let result = session.apply(op).expect("the edit");
    result.entry.description.to_string()
}

fn refused(session: &mut Session, op: Op) -> String {
    session.apply(op).expect_err("refused").to_string()
}

/// The refusal of an edit that `entry` holds back.
fn damaged(entry: &str) -> String {
    format!("{entry} is damaged, so this can't be done. See Issues.")
}

fn issues(session: &Session) -> Vec<String> {
    let issues = session.validate();
    let unread = issues
        .iter()
        .filter(|issue| issue.code.as_str() == "entry_skipped");
    unread
        .map(|issue| format!("{} {:?}", issue.message, issue.systems))
        .collect()
}

fn cloud_over_members() -> Op {
    Op::AddNebula {
        x: -323.08,
        y: -4.46,
        radius: 30.0,
        name: None,
    }
}

const fn away(index: usize) -> Op {
    Op::MoveNebula {
        index,
        x: 0.0,
        y: 200.0,
    }
}

#[test]
fn a_cloud_moved_over_the_members_of_a_damaged_nebula_leaves_them_as_they_were() {
    for open in [open_4_6, cut] {
        let mut session = open();
        assert_eq!(
            applied(&mut session, cloud_over_members()),
            "Added nebula at (-323.08, -4.46) radius 30; covers no systems"
        );
        assert_eq!(
            applied(&mut session, away(7)),
            "Moved nebula 7 to (0, 200); its radius now covers 6 systems (was 3)"
        );
        assert_eq!(dressed(&session, &MEMBERS), clouds(["258", "257", "251"]));
    }
}

#[test]
fn a_member_of_a_damaged_nebula_moved_through_another_keeps_its_cloud() {
    let mut session = cut();
    let place = |x, y| Op::MoveSystem { system: 166, x, y };
    assert_eq!(
        applied(&mut session, place(237.13, -167.97)),
        "Moved Iresta #166 from (-334.72, -27.41) to (237.13, -167.97); updated 6 lane lengths"
    );
    assert_eq!(
        applied(&mut session, place(261.59, 31.45)),
        "Moved Iresta #166 from (237.13, -167.97) to (261.59, 31.45); updated 6 lane lengths"
    );
    assert_eq!(dressed(&session, &[166]), [(true, "258".to_owned())]);
}

/// At these angles another nebula turns over system 337 and then past it.
#[test]
fn a_galaxy_turned_with_its_nebulae_keeps_the_clouds_of_a_damaged_one() {
    let mut systems: Vec<u32> = open_4_6().graph().systems.keys().copied().collect();
    systems.sort_unstable();
    for degrees in 29..=34 {
        let mut session = cut();
        let turn = Op::RotateSystems {
            systems: systems.clone(),
            pivot: (0.0, 0.0),
            degrees: f64::from(degrees),
            nebulae: true,
        };
        applied(&mut session, turn);
        assert_eq!(
            dressed(&session, &MEMBERS),
            clouds(["258", "257", "251"]),
            "{degrees}"
        );
    }
}

fn turn(systems: &[u32], degrees: u32) -> Op {
    Op::RotateSystems {
        systems: systems.to_vec(),
        pivot: (0.0, 0.0),
        degrees: f64::from(degrees),
        nebulae: true,
    }
}

/// Nebulae pass over systems on their way. The last of the selections takes one system out of a
/// nebula that stays.
#[test]
fn a_turn_is_refused_only_for_the_clouds_missing_at_its_end() {
    let healthy = open_4_6();
    let damaged_one = clouded("galactic_object=166\n", "galactic_object=1x6\n");
    let mut all: Vec<u32> = healthy.graph().systems.keys().copied().collect();
    all.sort_unstable();
    let of = |index: usize| healthy.graph().nebulae[index].systems.clone();
    let mut listed: Vec<u32> = (0..healthy.graph().nebulae.len()).flat_map(of).collect();
    listed.sort_unstable();
    let mut leaving = of(1);
    leaving.push(of(3)[0]);
    let mut held = 0;
    for systems in [all, of(1), of(3), leaving] {
        for degrees in (1..360).step_by(17) {
            let op = turn(&systems, degrees);
            let mut turned = healthy.clone();
            applied(&mut turned, op.clone());
            let lost = dressed(&turned, &listed)
                .iter()
                .any(|(cloaked, _)| !cloaked);
            let mut session = damaged_one.clone();
            let checked = session.check_op(&op).map(|refused| refused.to_string());
            let expected = lost.then(|| damaged("Yothmore Shroud"));
            assert_eq!(checked, expected, "{} at {degrees}", systems.len());
            held += usize::from(lost);
            let refused = session.apply(op).err().map(|refused| refused.to_string());
            assert_eq!(refused, expected, "{} at {degrees}", systems.len());
        }
    }
    assert!(held > 0);
}

/// The nebula says it has another member, and not which, so only an edit that would take a cloud
/// from some system is held back. It stands nearest to 166, which joins it again with any edit.
#[test]
fn a_member_line_that_cant_be_read_holds_back_the_edits_that_would_take_a_cloud() {
    let mut session = clouded("galactic_object=166\n", "galactic_object=1x6\n");
    assert_eq!(
        issues(&session),
        ["Yothmore Shroud is partly damaged [182, 337]"]
    );
    assert_eq!(
        applied(&mut session, cloud_over_members()),
        "Added nebula at (-323.08, -4.46) radius 30; covers no systems"
    );
    let held = Some(damaged("Yothmore Shroud"));
    let refusal = |op: Op| session.check_op(&op).map(|refused| refused.to_string());
    assert_eq!(refusal(away(7)), None);
    assert_eq!(refusal(away(1)), held);
    assert_eq!(refusal(Op::RemoveNebula { index: 1 }), held);
    // These take no cloud, or take it from a member the nebula names.
    let place = |system, x, y| Op::MoveSystem { system, x, y };
    assert_eq!(refusal(place(162, 200.0, 0.0)), None);
    assert_eq!(refusal(place(182, 0.0, 200.0)), None);
    let near = Op::MoveNebula {
        index: 1,
        x: 236.0,
        y: -167.97,
    };
    assert_eq!(refusal(near), None);
    assert_eq!(dressed(&session, &[166]), [(true, "258".to_owned())]);
}

/// The members it could still have are known, and the removal touches none of them.
#[test]
fn another_nebula_is_removed_beside_a_damaged_one() {
    let gone = Op::RemoveNebula { index: 1 };
    for (from, to) in [
        ("radius=30\n", "radius=\n"),
        ("radius=30\n", "radius=wide\n"),
        ("{\n", "{\nspoilt==yes\n"),
        ("galactic_object=166\n", "=166\n"),
    ] {
        let mut session = clouded(from, to);
        let before = issues(&session);
        assert_eq!(session.check_op(&gone), None, "{to:?}");
        assert_eq!(
            applied(&mut session, gone.clone()),
            applied(&mut open_4_6(), gone.clone())
        );
        assert_eq!(issues(&session), before, "{to:?}");
        session.undo().expect("undo").expect("an edit");
        assert_eq!(issues(&session), before, "{to:?}");
    }
}

/// The delete leaves the member lines for the game to clear, so it reads none of them. System 5 is
/// in no nebula, and the damaged one lists the others or did.
#[test]
fn a_damaged_nebula_holds_back_no_deletion() {
    let damage = [
        ("galactic_object=166\n", "galactic_object=1x6\n"),
        ("galactic_object=166\n", "galactic_object==166\n"),
        ("galactic_object=166\n", "=166\n"),
        ("radius=30\n", "radius=\n"),
        ("{\n", "{\nspoilt==yes\n"),
    ];
    for system in [5, 166, 182] {
        let delete = Op::DeleteSystem { system };
        let mut whole = open_4_6();
        let description = applied(&mut whole, delete.clone());
        let whole = String::from_utf8(current(&whole)).expect("utf-8");
        for (from, to) in damage {
            let mut session = clouded(from, to);
            let before = current(&session);
            assert_eq!(session.check_op(&delete), None, "{to:?} {system}");
            assert_eq!(applied(&mut session, delete.clone()), description);
            let mut expected = whole.clone();
            spoil_first(&mut expected, from, to);
            assert!(holds(&session, expected.as_bytes()), "{to:?} {system}");
            session.undo().expect("undo").expect("an edit");
            assert!(holds(&session, &before), "{to:?} {system} undone");
        }
    }
}

/// It goes as if it had never been added, so every line that may name it is looked at.
#[test]
fn an_added_system_waits_for_a_member_line_that_may_name_it() {
    let mut session = clouded("galactic_object=166\n", "galactic_object=1x6\n");
    let place = free_spots(&session, 1, 15.0)[0];
    let spec = small("Added", place, vec![5]);
    applied(&mut session, Op::AddSystemFromSpec { spec });
    let system = session.graph().systems.keys().copied().max().expect("one");
    let delete = Op::DeleteSystem { system };
    assert_eq!(refused(&mut session, delete), damaged("Yothmore Shroud"));
}

/// The number is still there, so only that system may be the member.
#[test]
fn a_member_line_without_its_key_holds_back_the_edits_of_that_system() {
    let mut session = clouded("galactic_object=166\n", "=166\n");
    assert_eq!(issues(&session), ["Yothmore Shroud is damaged [182, 337]"]);
    applied(&mut session, cloud_over_members());
    let refusal = |op: Op| session.check_op(&op).map(|refused| refused.to_string());
    assert_eq!(refusal(away(7)), Some(damaged("Yothmore Shroud")));
    assert_eq!(refusal(away(1)), None);
}

#[test]
fn an_edit_of_a_nebula_that_cant_be_read_is_refused_by_its_name() {
    let name = "Hi".to_owned();
    let (index, turbulent) = (0, true);
    let (x, y, radius) = (-320.0, 0.0, 30.0);
    for op in [
        Op::MoveNebula { index, x, y },
        Op::SetNebulaRadius { index, radius },
        Op::RenameNebula { index, name },
        Op::SetNebulaTurbulent {
            nebula: index,
            turbulent,
        },
        Op::RemoveNebula { index },
    ] {
        let refused = refused(&mut cut(), op.clone());
        assert_eq!(refused, damaged("Yothmore Shroud"), "{op:?}");
    }
    // Only a value that is there can be written over.
    let mut lost = clouded("coordinate=", "coordinates=");
    let refused = refused(&mut lost, Op::MoveNebula { index, x, y });
    assert_eq!(refused, damaged("Yothmore Shroud"));
    let mut wide = clouded("radius=30", "radius=wide");
    assert_eq!(
        applied(&mut wide, Op::SetNebulaRadius { index, radius }),
        "Set Yothmore Shroud radius to 30"
    );
}

#[test]
fn making_a_nebula_turbulent_says_which_member_cant_be_read() {
    let turbulent = |nebula| Op::SetNebulaTurbulent {
        nebula,
        turbulent: true,
    };
    let without = |system| {
        open_edited_sample(SAMPLE_4_6, |gamestate, _| {
            spoil(gamestate, "galactic_object", system);
        })
    };
    let mut alone = without(82);
    assert_eq!(refused(&mut alone, turbulent(2)), damaged("Damia #82"));
    let mut some = without(182);
    assert_eq!(
        applied(&mut some, turbulent(0)),
        "Made Yothmore Shroud turbulent: 2 systems changed"
    );
    assert_eq!(refused(&mut some, turbulent(0)), damaged("Oreb #182"));
}
