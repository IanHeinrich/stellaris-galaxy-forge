//! What adding or replacing with a special layout refuses: a layout added both capped and
//! uncapped, the fixed names, modifiers, entity names and rings the spec may not carry,
//! and a save without a counter, which takes a capped layout uncounted.

use std::collections::BTreeMap;

use sgf_core::ops::{GivenName, NewModifier, Op, OpError, SystemSpec, initializer_counts};

use crate::common;
use crate::ops_add_special_system::{add, black_hole, free_spots, larionessi, opened, trappist};
use common::Refused;
use common::diff::{round_trip, round_trip_step};
use common::spec::{SAMPLES, dorellion};
use common::{current, open, text};

#[test]
fn a_layout_added_capped_and_uncapped_in_one_session_is_refused() {
    for sample in &SAMPLES {
        let (mut session, at, id) = opened(sample);
        let spots = free_spots(&session, &at, 2);
        let at_spot = |spec: SystemSpec, (x, y): (f64, f64), name: &str| SystemSpec {
            name: name.to_owned(),
            x,
            y,
            ..spec
        };
        session
            .apply(add(trappist(&at)))
            .expect("add a capped Trappist");
        let written = current(&session);
        let uncapped = SystemSpec {
            capped: false,
            ..at_spot(trappist(&at), spots[1], "Sgf_Uncapped")
        };
        let refused = format!(
            "A system with the layout trappist_initializer has to be capped, because Trappist #{id} is."
        );
        let error = session.apply(add(uncapped.clone())).expect_err("refused");
        assert_eq!(error.message(), refused.as_str());
        assert_eq!(current(&session), written, "a refusal writes nothing");

        session
            .apply(add(at_spot(black_hole(&at), spots[1], "Sgf_Plain")))
            .expect("add another layout");
        let written = current(&session);
        let error = session
            .apply(Op::ReplaceSystemFromSpec {
                system: id + 1,
                spec: SystemSpec {
                    name: "Sgf_Plain".to_owned(),
                    ..uncapped
                },
            })
            .expect_err("refused");
        assert_eq!(error.message(), refused.as_str());
        assert_eq!(current(&session), written, "a refusal writes nothing");

        session
            .apply(Op::ReplaceSystemFromSpec {
                system: id,
                spec: SystemSpec {
                    capped: false,
                    ..black_hole(&at)
                },
            })
            .expect("the only Trappist may become another layout");
    }
}

/// A change to the spec, and whether an error is the refusal it should meet.
type Case = Refused<fn(&mut SystemSpec)>;

#[test]
fn what_the_op_refuses_of_the_new_fields() {
    let cases: Vec<Case> = vec![
        (
            |s| s.star.name = Some(GivenName::fixed("NAME_Star")),
            |e| {
                e.message()
                    == "The star's body takes the star's name, so it can't have a fixed name."
            },
        ),
        (
            |s| s.planets[1].name = Some(GivenName::fixed("NAME_Rock")),
            |e| e.message() == "Can't give an asteroid named from the pool a fixed name.",
        ),
        (
            |s| s.planets[0].name = Some(GivenName::fixed("")),
            |e| {
                matches!(
                    e,
                    OpError::EmptyText {
                        what: "errors.what.name"
                    }
                )
            },
        ),
        (
            |s| s.planets[0].modifiers = vec![NewModifier::permanent("")],
            |e| {
                matches!(
                    e,
                    OpError::EmptyText {
                        what: "errors.what.modifier"
                    }
                )
            },
        ),
        (
            |s| s.planets[0].modifiers = vec![NewModifier::permanent("a\"b")],
            |e| matches!(e, OpError::InvalidText { .. }),
        ),
        (
            |s| s.planets[3].moons[0].entity_name = Some(String::new()),
            |e| {
                matches!(
                    e,
                    OpError::EmptyText {
                        what: "errors.what.entity_name"
                    }
                )
            },
        ),
        (
            |s| s.planets[3].moons[1].ring = true,
            |e| matches!(e, OpError::RingNotAllowed("errors.what.moon")),
        ),
    ];
    for (edit, expected) in cases {
        let mut spec = larionessi(&dorellion());
        edit(&mut spec);
        let mut session = open();
        let error = session.apply(add(spec.clone())).expect_err("refused");
        assert!(!session.doc().is_dirty(), "{error}");
        assert!(expected(&error), "{spec:?}: {error:?}");
    }
}

fn without_counter(text: &mut String) {
    let start = text
        .find("\nsystem_initializer_counter=")
        .expect("the counter")
        + 1;
    let end = start + text[start..].find("\n}\n").expect("its end") + 3;
    text.replace_range(start..end, "");
}

/// A save without `system_initializer_counter` takes a capped layout twice, writing what a save
/// with one takes less the counter, and gives it all back.
#[test]
fn a_save_without_a_counter_takes_a_capped_layout_uncounted() {
    let at = dorellion();
    let second = SystemSpec {
        name: "Sgf_Second".to_owned(),
        x: at.x + 20.0,
        ..trappist(&at)
    };
    let mut session = common::open_edited(without_counter);
    let mut counted = open();
    round_trip(common::open_edited(without_counter), add(black_hole(&at)));
    for (label, spec) in [("the first", trappist(&at)), ("the second", second)] {
        round_trip_step(&mut session, label, add(spec.clone()));
        counted.apply(add(spec)).expect("add");
    }
    assert_eq!(BTreeMap::new(), initializer_counts(session.doc()));
    let mut expected = text(&counted);
    without_counter(&mut expected);
    assert_eq!(text(&session), expected);

    for _ in 0..2 {
        session
            .apply(Op::RemoveSystem { system: 791 })
            .expect("remove");
    }
    assert_eq!(current(&session), session.doc().original());
}
