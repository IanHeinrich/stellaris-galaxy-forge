//! The table of links against the samples, and the search for ids that an edit left behind.

use std::collections::BTreeSet;

use sgf_core::archive::read_sav;
use sgf_core::scan;
use sgf_core::validate::links::{Save, places};

use crate::common;
use crate::common::gone;
use crate::common::references::{current, entity, patch};
use crate::common::{SAMPLE, SAMPLE_3_4, SAMPLE_4_5, SAMPLE_4_5_LATE, SAMPLE_4_6, SAMPLE_4_6_LATE};

#[test]
fn no_path_stands_in_the_table_twice() {
    let mut met = BTreeSet::new();
    let twice: Vec<_> = (places().map(|place| place.path))
        .filter(|path| !met.insert(*path))
        .collect();
    assert!(twice.is_empty(), "{twice:?}");
}

/// A path of a newer version that holds ids turns up here once a sample has it.
#[test]
fn every_path_of_the_samples_that_holds_live_ids_is_in_the_table() {
    let samples = [
        SAMPLE_3_4,
        SAMPLE,
        SAMPLE_4_5,
        SAMPLE_4_5_LATE,
        SAMPLE_4_6,
        SAMPLE_4_6_LATE,
    ];
    for sample in samples {
        let gamestate = read_sav(std::path::Path::new(sample))
            .expect(sample)
            .gamestate;
        let index = scan::scan(&gamestate).expect(sample);
        let unlisted = Save::read(&gamestate, &index)
            .expect(sample)
            .unlisted()
            .expect(sample);
        assert!(unlisted.is_empty(), "{sample}: {unlisted:#?}");
    }
}

/// Army 164 is made to serve on a colony that never was.
#[test]
fn an_edit_that_leaves_an_id_at_a_taken_place_is_found() {
    let mut doc = common::load_4_6();
    let before = (doc.original().to_vec(), doc.index().clone());
    let army = entity(&doc, "army", None, 164);
    patch(&mut doc, army, "\n\t\tcolony=6\n", "\n\t\tcolony=4000\n");
    let edited = current(&doc);
    let index = scan::scan(&edited).expect("scan");
    let left = gone::left((&before.0, &before.1), (&edited, &index));
    assert_eq!(
        left,
        ["army/# 164 names colony 4000, which is gone, at army/#/colony"]
    );
}
