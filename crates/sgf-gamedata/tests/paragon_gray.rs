//! Gray, the one paragon who changes form and can be added: which installs offer them, and what
//! the open save says of them.

use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::empires::paragons::{ParagonOffer, ParagonRefusal, ParagonState};

use crate::common;
use crate::paragons::{install_with, only};

/// Gray put back into the shape of a leader, as `sgf_turn_back` does for the turncoat.
const TURN_BACK: &str = "
sgf_gray_back = {
	delete_fleet = { target = event_target:gray_fleet }
	create_species = { class = ROB portrait = goo }
	create_leader = {
		class = official
		tier = tier_known
		species = last_created_species
		name = NAME_Gray
		custom_description = gray_desc
		randomize_traits = no
	}
}
";
const MAKING: &str = "
country_event = {
	id = graygoo.499
	hide_window = yes
	is_triggered_only = yes
	immediate = { create_country = { name = NAME_Gray type = gray } }
}
";
const PLAYER: u32 = 0;
const OTHER: u32 = 1;

fn gray(events: &str) -> (tempfile::TempDir, GameData) {
    install_with(events, TURN_BACK)
}

fn state(gd: &GameData, session: &Session) -> ParagonState {
    let choices = gd.paragon_choices(gd.paragon_views(), session, PLAYER);
    let mut rows = choices.expect("the paragons").into_iter();
    let row = rows.find(|row| row.key == "NAME_Gray").expect("Gray's row");
    assert!(rows.all(|row| row.key != "NAME_Gray"), "Gray has one row");
    row.state
}

#[test]
fn gray_is_offered_where_the_event_that_makes_them_is() {
    let refused = ParagonOffer::Refused {
        reason: ParagonRefusal::ChangesForm,
    };
    for (events, offer) in [(MAKING, ParagonOffer::Gray), ("", refused.clone())] {
        let (_dir, gd) = gray(events);
        let views = gd.paragon_views();
        assert_eq!(only(&views, "NAME_Gray").offer, offer);
        assert_eq!(only(&views, "turncoat").offer, refused);
    }
}

#[test]
fn a_save_has_gray_on_the_way_or_with_an_empire() {
    let (_dir, gd) = gray(MAKING);
    let mut session = common::open_4_6();
    assert_eq!(state(&gd, &session), ParagonState::Absent);
    session
        .apply(Op::AddGray { country: PLAYER })
        .expect("added");
    let waiting = ParagonState::OnTheWay { country: PLAYER };
    assert_eq!(state(&gd, &session), waiting);
    session.undo().expect("undo").expect("a step");
    assert_eq!(state(&gd, &session), ParagonState::Absent);

    // Gray's own country holds the leader until the player picks a form.
    let session = common::open_4_5_edited(|gamestate| {
        for (head, id, entry) in [
            (
                "\nleaders=\n{\n",
                900,
                "\t\tcountry=9000\n\t\tcustom_description=\"gray_desc\"\n".to_owned(),
            ),
            (
                "\ncountry=\n{\n",
                9000,
                "\t\ttype=\"gray\"\n\t\towned_leaders=\n\t\t{\n\t\t\t900 \n\t\t}\n".to_owned(),
            ),
        ] {
            let at = gamestate.find(head).expect(head) + head.len();
            gamestate.insert_str(at, &format!("\t{id}=\n\t{{\n{entry}\t}}\n"));
        }
        let at = gamestate.find("\nsaved_event_target=\n").expect("a target") + 1;
        let owner = format!(
            "saved_event_target=\n{{\n\ttype=country\n\tid={OTHER}\n\topener_id=4294967295\n\tname=\"gray_owner\"\n}}\n"
        );
        gamestate.insert_str(at, &owner);
    });
    let joined = ParagonState::Joined {
        country: Some(OTHER),
    };
    assert_eq!(state(&gd, &session), joined);
}
