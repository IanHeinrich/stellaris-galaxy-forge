//! Whether the Kaleidoscope is to come follows the global flag the game rolls for it, through an
//! edit of the flag and its undo.

use sgf_core::ops::{FlagHolder, Op};
use sgf_core::session::Session;

use crate::common;
use common::{open, open_4_5};

const FLAG: &str = "kaleidoscope_will_spawn";

#[track_caller]
fn follows(mut session: Session, op: Op, from: bool, to: bool) {
    assert_eq!(session.graph().kaleidoscope, from, "as opened");
    let applied = session.apply(op).expect("the flag");
    assert_eq!(session.graph().kaleidoscope, to, "applied");
    assert_eq!(session.edit_result(applied).delta.kaleidoscope, Some(to));
    let undone = session.undo().expect("undo").expect("an op to undo");
    assert_eq!(session.graph().kaleidoscope, from, "undone");
    assert_eq!(session.edit_result(undone).delta.kaleidoscope, Some(from));
    session.redo().expect("redo").expect("an op to redo");
    assert_eq!(session.graph().kaleidoscope, to, "redone");
}

#[test]
fn the_kaleidoscope_goes_with_its_flag_and_comes_with_it() {
    let name = FLAG.to_owned();
    let holder = FlagHolder::Galaxy;
    follows(open(), Op::RemoveFlag { holder, name }, true, false);
    let add = Op::AddFlag {
        holder,
        name: FLAG.to_owned(),
        value: None,
    };
    follows(open_4_5(), add, false, true);
}
