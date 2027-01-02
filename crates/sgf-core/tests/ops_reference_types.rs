//! The `type` of a `{ type=N id=M }` reference is a place in one of the game's own lists, which
//! an update can move. An edit writes the number the save's own entries hold, and its own only
//! when no entry says.

use sgf_core::ops::{MegastructurePlace, NewBypass, NewMegastructure, Op};

use crate::common;
use crate::ops_add_system::add;
use common::diff::round_trip_step;
use common::spec::{dorellion, with_deposits};
use common::{open, open_edited, text};

/// A section of the save, how its reference to the edited kind of thing opens with the number
/// the samples hold, and with another.
struct Moved {
    section: &'static str,
    ours: &'static str,
    theirs: &'static str,
}

const DEPOSIT: Moved = Moved {
    section: "deposit",
    ours: "\t\tdeposit_holder=\n\t\t{\n\t\t\ttype=0\n",
    theirs: "\t\tdeposit_holder=\n\t\t{\n\t\t\ttype=3\n",
};
const MEGASTRUCTURE: Moved = Moved {
    section: "bypasses",
    ours: "\t\towner=\n\t\t{\n\t\t\ttype=6\n",
    theirs: "\t\towner=\n\t\t{\n\t\t\ttype=8\n",
};
const WORMHOLE: Moved = Moved {
    section: "bypasses",
    ours: "\t\towner=\n\t\t{\n\t\t\ttype=7\n",
    theirs: "\t\towner=\n\t\t{\n\t\t\ttype=9\n",
};

const SITE_ON_PLANET: &str = "\t\t\tlocation=\n\t\t\t{\n\t\t\t\ttype=2\n";

impl Moved {
    /// `text` with every reference of the section holding the other number.
    fn apply(&self, text: &mut String) {
        let head = format!("\n{}=\n{{\n", self.section);
        let start = text.find(&head).expect("the section") + 1;
        let end = start + text[start..].find("\n}\n").expect("its end");
        let moved = text[start..end].replace(self.ours, self.theirs);
        assert_ne!(moved, text[start..end], "{}", self.section);
        text.replace_range(start..end, &moved);
    }
}

fn gateway() -> Op {
    Op::AddMegastructure {
        system: 1,
        spec: NewMegastructure {
            kind: "gateway_final".to_owned(),
            at: MegastructurePlace::Free { x: 0.0, y: -260.0 }.into(),
            bypass: Some(NewBypass {
                kind: "gateway".to_owned(),
                active: true,
            }),
            ..NewMegastructure::default()
        },
    }
}

fn dig_site(body: u32) -> Op {
    Op::AddDigSite {
        body,
        site_type: "site_lost_moments".to_owned(),
        difficulty: 1,
        days: None,
    }
}

/// Each edit in a save whose number has moved writes what it writes in the sample, but for the
/// number.
#[test]
fn an_edit_writes_the_number_the_saves_entries_hold() {
    let mut system = dorellion();
    system.star = with_deposits(system.star, &["d_energy_4"]);
    let edits = [
        (
            DEPOSIT,
            "a deposit",
            Op::AddDeposit {
                body: 2,
                kind: "d_minerals_3".to_owned(),
            },
        ),
        (
            DEPOSIT,
            "a deposit taken out",
            Op::RemoveDeposit { deposit: 26 },
        ),
        (DEPOSIT, "a system with a deposit", add(system)),
        (MEGASTRUCTURE, "a gateway", gateway()),
        (
            WORMHOLE,
            "a wormhole pair",
            Op::AddWormholePair {
                a: 1,
                b: 140,
                at: None,
            },
        ),
    ];
    for (moved, label, op) in edits {
        let mut sample = open();
        sample.apply(op.clone()).expect(label);
        let mut expected = text(&sample);
        moved.apply(&mut expected);

        let mut session = open_edited(|text| moved.apply(text));
        round_trip_step(&mut session, label, op);
        assert!(text(&session) == expected, "{label} writes other bytes");
    }
}

/// With no bypass left to read it from, a gateway's is written with the number the samples hold.
#[test]
fn a_table_that_does_not_say_leaves_the_number_known_to_the_editor() {
    let unowned = Moved {
        section: "bypasses",
        ours: "\t\towner=\n",
        theirs: "\t\twas=\n",
    };
    let mut session = open_edited(|text| unowned.apply(text));
    round_trip_step(&mut session, "a gateway", gateway());
    let text = text(&session);
    let rows = &text[text.find("\nbypasses=\n{\n").expect("the bypasses")..];
    let rows = &rows[..rows.find("\n}\n").expect("their end")];
    let owners: Vec<&str> = rows.split("\t\towner=\n").skip(1).collect();
    assert_eq!(owners.len(), 1);
    assert!(
        owners[0].starts_with("\t\t{\n\t\t\ttype=6\n"),
        "{}",
        owners[0]
    );
}

/// The first site of the save stands on something other than a planet, with the id of one.
#[test]
fn a_site_on_another_kind_of_thing_does_not_say_what_one_on_a_planet_is() {
    let elsewhere = |text: &mut String| {
        let sites = text.find("\narchaeological_sites=").expect("the sites");
        let at = sites + text[sites..].find(SITE_ON_PLANET).expect("one on a planet");
        let stands = SITE_ON_PLANET.replace("type=2", "type=3");
        text.replace_range(at..at + SITE_ON_PLANET.len(), &stands);
    };
    let mut sample = open();
    sample.apply(dig_site(749)).expect("a dig site");
    let mut expected = text(&sample);
    elsewhere(&mut expected);

    let mut session = open_edited(elsewhere);
    let refused = session
        .apply(dig_site(1335))
        .expect_err("the planet has a site");
    let on_sample = open()
        .apply(dig_site(1335))
        .expect_err("the planet has a site");
    assert_eq!(refused.to_string(), on_sample.to_string());
    round_trip_step(&mut session, "a dig site", dig_site(749));
    assert!(text(&session) == expected, "it writes other bytes");
}
