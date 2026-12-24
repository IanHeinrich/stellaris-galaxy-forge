//! Telling of a colony or a district that a save names and has no row for, which the game never
//! writes and a page would show as nothing there.

use sgf_core::session::Session;

use crate::common;
use common::{SAMPLE_4_5, SAMPLE_4_6, open_edited_sample};

/// The sample at `path` with its one `from` written `to`.
fn written(path: &str, from: &str, to: &str) -> Session {
    open_edited_sample(path, |gamestate, _| {
        assert_eq!(gamestate.matches(from).count(), 1, "{from}");
        *gamestate = gamestate.replace(from, to);
    })
}

#[test]
fn a_district_or_a_colony_with_no_row_is_told_of() {
    // The districts of colony 0, on planet 2, and of colony 2 in the 4.6 sample.
    let four = written(SAMPLE_4_5, "\t\t\t0 1 2 3 \n", "\t\t\t0 1 2 900 \n");
    assert_eq!(
        four.unfamiliar(),
        ["1 id has no row, the first: colony 0 names district 900"]
    );
    let two = written(SAMPLE_4_6, "\t\t\t45 46 47 48 \n", "\t\t\t45 900 47 901 \n");
    assert_eq!(
        two.unfamiliar(),
        ["2 ids have no row, the first: colony 2 names district 900"]
    );
    let planet = written(SAMPLE_4_6, "\n\t\t\tcolony=2\n", "\n\t\t\tcolony=900\n");
    assert_eq!(
        planet.unfamiliar(),
        ["1 id has no row, the first: planet 71 names colony 900"]
    );
}

/// The game leaves a destroyed colony's id on its planet, and a later colony takes the slot one
/// generation on.
#[test]
fn a_destroyed_colonys_id_on_its_planet_is_as_the_game_leaves_it() {
    let earlier = written(
        SAMPLE_4_6,
        "\n\t\t\tcolony=553648128\n",
        "\n\t\t\tcolony=536870912\n",
    );
    assert_eq!(earlier.unfamiliar(), [""; 0]);
}
