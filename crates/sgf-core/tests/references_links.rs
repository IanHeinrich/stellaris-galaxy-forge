//! The reference check on what a removed system leaves behind, and on each key a rule reads.

use sgf_core::validate::IssueCode;

use crate::common;
use crate::common::references::{BROKEN, MISMATCH, added, coded, entity, patch, tombstone};

/// System 169 is an empire's home: its starbase, its colony and its fleets. It is given a
/// gateway the empire owns and an end of a wormhole. The colony's planet went with the system,
/// which the game was seen to crash on.
#[test]
fn only_the_colony_of_a_system_that_is_gone_is_broken() {
    let mut doc = common::load_4_5();
    let gateway = entity(&doc, "megastructures", None, 6);
    patch(&mut doc, gateway, "origin=116", "origin=169");
    let wormhole = entity(&doc, "natural_wormholes", None, 1);
    patch(&mut doc, wormhole, "origin=489", "origin=169");
    let country = entity(&doc, "country", None, 0);
    patch(
        &mut doc,
        country,
        "\n\t\towned_planets=",
        "\n\t\towned_megastructures={ 6 }\n\t\towned_planets=",
    );
    tombstone(&mut doc, 169);
    assert_eq!(
        coded(&doc, BROKEN),
        ["colony 0: carrier.reference names planets.planet 2, which the save does not hold."]
    );
    let gone = |holder: &str| {
        format!("{holder}.origin names galactic_object 169, which the save does not hold.")
    };
    let mismatches = coded(&doc, MISMATCH);
    let fleets = [0, 2, 3, 362, 363, 364, 365, 366]
        .map(|id| gone(&format!("fleet {id}: movement_manager.coordinate")));
    let rows = [
        gone("megastructures 6: coordinate"),
        gone("natural_wormholes 1: coordinate"),
    ];
    for expected in fleets.iter().chain(&rows) {
        assert!(
            mismatches.contains(expected),
            "{expected} in {mismatches:#?}"
        );
    }
}

/// System 24 holds an enclave's fleet and a shroud tunnel. It is given a ruin
/// nobody owns.
#[test]
fn what_no_empire_holds_in_a_system_that_is_gone_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let ruin = entity(&doc, "megastructures", None, 1);
    patch(&mut doc, ruin, "origin=7", "origin=24");
    tombstone(&mut doc, 24);
    assert_eq!(coded(&doc, BROKEN), Vec::<String>::new());
    assert_eq!(
        coded(&doc, MISMATCH),
        [
            "fleet 170: movement_manager.coordinate.origin names galactic_object 24, which the save does not hold.",
            "megastructures 1: coordinate.origin names galactic_object 24, which the save does not hold.",
            "No galactic_object entry lists bypasses 1 in bypasses.",
            "natural_wormholes 0: coordinate.origin names galactic_object 24, which the save does not hold.",
        ]
    );
}

#[test]
fn a_bypass_left_behind_without_its_owner_is_broken() {
    let mut doc = common::load_4_5();
    let row = entity(&doc, "natural_wormholes", None, 0);
    doc.replace(row, b"0=none".to_vec()).expect("replace");
    let system = entity(&doc, "galactic_object", None, 24);
    patch(
        &mut doc,
        system,
        "natural_wormholes=\n\t\t{\n\t\t\t0 \n\t\t}\n\t\tbypasses=\n\t\t{\n\t\t\t1 \n\t\t}\n",
        "",
    );
    assert_eq!(
        coded(&doc, BROKEN),
        ["No galactic_object entry lists bypasses 1 in bypasses."]
    );
}

/// One edit to one entity: its table, the table inside it, its id, and the text replaced.
type Edit = (
    &'static str,
    Option<&'static str>,
    u64,
    &'static str,
    &'static str,
);

/// A rule that reads the wrong key finds nothing and says nothing, so every key has an edit
/// here or in a test above.
#[test]
fn each_link_broken_at_one_end_gives_its_own_findings() {
    const SYSTEM: &str = "galactic_object";
    let cases: &[(IssueCode, Edit, &[&str])] = &[
        (
            BROKEN,
            (
                SYSTEM,
                None,
                24,
                "bypasses=\n\t\t{\n\t\t\t1 ",
                "bypasses=\n\t\t{\n\t\t\t1 99 ",
            ),
            &["galactic_object 24: bypasses names bypasses 99, which the save does not hold."],
        ),
        (
            BROKEN,
            (
                SYSTEM,
                None,
                24,
                "natural_wormholes=\n\t\t{\n\t\t\t0 ",
                "natural_wormholes=\n\t\t{\n\t\t\t",
            ),
            &[
                "natural_wormholes 0: coordinate.origin names galactic_object 24, which does not list it in natural_wormholes.",
            ],
        ),
        (
            BROKEN,
            ("colony", None, 0, "reference=2\n", "reference=99999\n"),
            &[
                "colony 0: carrier.reference names planets.planet 99999, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (
                SYSTEM,
                None,
                24,
                "natural_wormholes=\n\t\t{\n\t\t\t0 ",
                "natural_wormholes=\n\t\t{\n\t\t\t0 99 ",
            ),
            &[
                "galactic_object 24: natural_wormholes names natural_wormholes 99, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (SYSTEM, None, 24, "\t\t\t65 ", "\t\t\t65 99999 "),
            &[
                "galactic_object 24: ambient_object names ambient_object 99999, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (SYSTEM, None, 24, "\t\t\t65 ", "\t\t\t65 37 "),
            &[
                "galactic_object 24: ambient_object names ambient_object 37, whose coordinate.origin names galactic_object 8.",
            ],
        ),
        (
            MISMATCH,
            (SYSTEM, None, 40, "\t\t\t0 1 ", "\t\t\t0 1 999 "),
            &[
                "galactic_object 40: orbital_line names orbital_line 999, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (SYSTEM, None, 40, "\t\t\t30 4 ", "\t\t\t30 4 999 "),
            &["galactic_object 40: colonies names colony 999, which the save does not hold."],
        ),
        (
            MISMATCH,
            (SYSTEM, None, 40, "\t\t\t30 4 ", "\t\t\t30 4 0 "),
            &[
                "galactic_object 40: colonies names colony 0, whose carrier.reference.coordinate.origin names galactic_object 169.",
            ],
        ),
        (
            MISMATCH,
            (SYSTEM, None, 169, "\t\tsector=0\n", "\t\tsector=1\n"),
            &[
                "galactic_object 169: sector names sectors 1, which does not list it in systems.",
                "sectors 0: systems names galactic_object 169, whose sector names sectors 1.",
            ],
        ),
        (
            MISMATCH,
            (
                SYSTEM,
                None,
                0,
                "\t\tsector=4294967295\n",
                "\t\tsector=999\n",
            ),
            &["galactic_object 0: sector names sectors 999, which the save does not hold."],
        ),
        (
            MISMATCH,
            (
                SYSTEM,
                None,
                4,
                "\t\tplanet=617\n",
                "\t\tplanet=617\n\t\tplanet=99999\n",
            ),
            &[
                "galactic_object 4: planet names planets.planet 99999, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (
                SYSTEM,
                None,
                169,
                "\t\t\t0 2 3 362",
                "\t\t\t0 2 3 99999 362",
            ),
            &[
                "galactic_object 169: fleet_presence names fleet 99999, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            ("sectors", None, 0, "\t\t\t169 ", "\t\t\t169 999 "),
            &["sectors 0: systems names galactic_object 999, which the save does not hold."],
        ),
        (
            MISMATCH,
            ("bypasses", None, 9, "linked_to=10\n", "linked_to=99\n"),
            &[
                "bypasses 10: linked_to names bypasses 9, whose linked_to names bypasses 99.",
                "bypasses 9: linked_to names bypasses 99, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            ("bypasses", None, 9, "linked_to=10\n", "linked_to=11\n"),
            &[
                "bypasses 10: linked_to names bypasses 9, whose linked_to names bypasses 11.",
                "bypasses 9: linked_to names bypasses 11, whose linked_to names bypasses 12.",
            ],
        ),
        (
            MISMATCH,
            ("bypasses", None, 9, "id=1\n", "id=99\n"),
            &["bypasses 9: owner.id names natural_wormholes 99, which the save does not hold."],
        ),
        (
            MISMATCH,
            ("natural_wormholes", None, 1, "bypass=9\n", "bypass=99\n"),
            &[
                "bypasses 9: owner.id names natural_wormholes 1, whose bypass names bypasses 99.",
                "natural_wormholes 1: bypass names bypasses 99, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (
                "country",
                None,
                0,
                "owned_planets=\n\t\t{\n\t\t\t0 ",
                "owned_planets=\n\t\t{\n\t\t\t",
            ),
            &["planets.planet 2: owner names country 0, which does not list it in owned_planets."],
        ),
        (
            MISMATCH,
            (
                "country",
                None,
                0,
                "\t\t\t\t\tfleet=1\n",
                "\t\t\t\t\tfleet=99999\n",
            ),
            &[
                "country 0: fleets_manager.owned_fleets names fleet 99999, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (
                "country",
                None,
                16,
                "owned_megastructures=\n\t\t{\n\t\t\t2 ",
                "owned_megastructures=\n\t\t{\n\t\t\t2 99 ",
            ),
            &[
                "country 16: owned_megastructures names megastructures 99, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (
                "planets",
                Some("planet"),
                2,
                "\towner=0\n",
                "\towner=99999\n",
            ),
            &["planets.planet 2: owner names country 99999, which the save does not hold."],
        ),
        (
            MISMATCH,
            (
                "planets",
                Some("planet"),
                0,
                "shipclass_orbital_station=362\n",
                "shipclass_orbital_station=99999\n",
            ),
            &[
                "planets.planet 0: shipclass_orbital_station names fleet 99999, which the save does not hold.",
            ],
        ),
        (
            MISMATCH,
            (
                "planets",
                Some("planet"),
                2,
                "\t\t\t\t440 441",
                "\t\t\t\t440 9999999 441",
            ),
            &["planets.planet 2: deposits names deposit 9999999, which the save does not hold."],
        ),
        (
            MISMATCH,
            ("planets", Some("planet"), 3, "origin=169\n", "origin=0\n"),
            &[
                "planets.planet 3: moon_of names planets.planet 2, whose coordinate.origin names galactic_object 169.",
                "galactic_object 169: planet names planets.planet 3, whose coordinate.origin names galactic_object 0.",
            ],
        ),
        (
            MISMATCH,
            ("deposit", None, 440, "id=2\n", "id=1\n"),
            &[
                "planets.planet 2: deposits names deposit 440, whose deposit_holder names planets.planet 1.",
                "deposit 440: deposit_holder names planets.planet 1, which does not list it in deposits.",
            ],
        ),
        (
            MISMATCH,
            (
                "fleet",
                None,
                3,
                "ships=\n\t\t{\n\t\t\t3 4 5 ",
                "ships=\n\t\t{\n\t\t\t3 4 5 99999 ",
            ),
            &["fleet 3: ships names ships 99999, which the save does not hold."],
        ),
        (
            MISMATCH,
            ("ships", None, 5, "\n\t\tfleet=3\n", "\n\t\tfleet=2\n"),
            &[
                "fleet 3: ships names ships 5, whose fleet names fleet 2.",
                "ships 5: fleet names fleet 2, which does not list it in ships.",
            ],
        ),
    ];
    for (code, (table, inner, id, from, to), expected) in cases {
        let mut doc = common::load_4_5();
        let span = entity(&doc, table, *inner, *id);
        patch(&mut doc, span, from, to);
        let found = added(&doc);
        let messages: Vec<&str> = found
            .iter()
            .map(|(_, message, _)| message.as_str())
            .collect();
        assert_eq!(messages, *expected, "{table} {id}: {to:?}");
        assert!(
            found.iter().all(|(found, _, _)| found == code),
            "{table} {id}: {to:?}"
        );
    }
}
