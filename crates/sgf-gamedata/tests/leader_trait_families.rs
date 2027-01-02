//! Which traits a leader's trait is a level of, where a mod's trait replaces one the game's own
//! next tier replaces too.

use crate::common;

/// The family and the key of each trait of the base game's `traits` with a mod's `more` over them.
/// Each is a trait and the one it replaces.
fn families(traits: &[(&str, &str)], more: &[(&str, &str)]) -> Vec<(String, String)> {
    let written = |traits: &[(&str, &str)]| -> String {
        let each = |(key, lower): &(&str, &str)| {
            format!("{key} = {{\n\tleader_class = all\n\treplace_traits = {{ {lower} }}\n}}\n")
        };
        traits.iter().map(each).collect()
    };
    let (_dir, gd) = common::hand_written_with_mods(
        &[("common/traits/00_traits.txt", &written(traits))],
        &[("more", &[("common/traits/more.txt", &written(more))])],
    );
    let views = gd.leader_trait_views().into_iter();
    views.map(|view| (view.family, view.key)).collect()
}

fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let each = |&(family, key): &(&str, &str)| (family.to_owned(), key.to_owned());
    pairs.iter().map(each).collect()
}

const DOCTOR: [(&str, &str); 3] = [
    ("doctor", ""),
    ("doctor_2", "doctor"),
    ("doctor_3", "doctor_2"),
];

#[test]
fn the_tiers_of_a_trait_are_one_family() {
    assert_eq!(
        families(&DOCTOR, &[("alone", "")]),
        owned(&[
            ("doctor", "doctor"),
            ("doctor", "doctor_2"),
            ("doctor", "doctor_3"),
            ("alone", "alone"),
        ])
    );
}

#[test]
fn a_trait_beside_the_second_tier_starts_a_family() {
    assert_eq!(
        families(&DOCTOR, &[("doctor_enhanced", "doctor")]),
        owned(&[
            ("doctor", "doctor"),
            ("doctor", "doctor_2"),
            ("doctor", "doctor_3"),
            ("doctor_enhanced", "doctor_enhanced"),
        ])
    );
    let own = [
        ("doctor_enhanced", "doctor"),
        ("doctor_2", "doctor"),
        ("doctor_3", "doctor_2"),
    ];
    assert_eq!(
        families(&[("doctor", "")], &own),
        owned(&[
            ("doctor", "doctor"),
            ("doctor_enhanced", "doctor_enhanced"),
            ("doctor", "doctor_2"),
            ("doctor", "doctor_3"),
        ]),
        "the longer way up is the family's, whichever is written first"
    );
}

#[test]
fn a_trait_beside_the_third_tier_starts_a_family_its_own_tiers_join() {
    assert_eq!(
        families(&DOCTOR, &[("surgeon_3", "doctor_2")]),
        owned(&[
            ("doctor", "doctor"),
            ("doctor", "doctor_2"),
            ("doctor", "doctor_3"),
            ("surgeon_3", "surgeon_3"),
        ]),
        "of two as long, the first defined goes on"
    );
    let four = [&DOCTOR[..], &[("doctor_4", "doctor_3")]].concat();
    assert_eq!(
        families(
            &four,
            &[("surgeon_3", "doctor_2"), ("surgeon_4", "surgeon_3")]
        ),
        owned(&[
            ("doctor", "doctor"),
            ("doctor", "doctor_2"),
            ("doctor", "doctor_3"),
            ("doctor", "doctor_4"),
            ("surgeon_3", "surgeon_3"),
            ("surgeon_3", "surgeon_4"),
        ])
    );
}
