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
const SITE: Moved = Moved {
    section: "archaeological_sites",
    ours: "\t\t\tlocation=\n\t\t\t{\n\t\t\t\ttype=2\n",
    theirs: "\t\t\tlocation=\n\t\t\t{\n\t\t\t\ttype=4\n",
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

fn dig_site() -> Op {
    Op::AddDigSite {
        body: 749,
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
        (SITE, "a dig site", dig_site()),
        (SITE, "a dig site taken out", Op::RemoveDigSite { site: 0 }),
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

/// With no site left to read it from, a dig site is written with the number the samples hold.
#[test]
fn an_empty_table_leaves_the_number_known_to_the_editor() {
    let mut session = open_edited(|text| {
        let head = "\narchaeological_sites=\n{\n\tsites=\n\t{\n";
        let start = text.find(head).expect("the sites") + head.len();
        let end = start + text[start..].find("\n\t}\n").expect("their end") + 1;
        text.replace_range(start..end, "");
    });
    round_trip_step(&mut session, "a dig site", dig_site());
    let text = text(&session);
    let sites = &text[text.find("\narchaeological_sites=").expect("the sites")..];
    assert!(
        sites.starts_with(
            "\narchaeological_sites=\n{\n\tsites=\n\t{\n\t\t0=\n\t\t{\n\t\t\tlocation=\n\t\t\t{\n\t\t\t\ttype=2\n\t\t\t\tid=749\n\t\t\t}\n"
        ),
        "{}",
        &sites[..200]
    );
}
