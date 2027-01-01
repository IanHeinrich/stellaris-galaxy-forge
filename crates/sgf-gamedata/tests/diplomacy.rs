//! An empire's diplomacy as its page shows it, from a late save, without the game's words and then
//! with those of the real Stellaris install when this machine has one.

use std::path::Path;

use sgf_core::date::GameDate;
use sgf_core::session::Session;
use sgf_core::views::diplomacy::{EmpireStandingKind, Pact};
use sgf_gamedata::views::{DiplomacyView, OtherEmpire, RelationsBand, Tie, TruceView};

use crate::common;

const SUBJECT: u32 = 16_777_217;
const OVERLORD: u32 = 16_777_219;

fn open(path: &str) -> Session {
    Session::open(Path::new(path)).expect("open the sample")
}

fn of(session: &Session, country: u32) -> DiplomacyView {
    (DiplomacyView::without_game_data(session, country).expect("the country")).expect("an empire")
}

fn with(view: &DiplomacyView, country: u32) -> &OtherEmpire {
    let found = view.empires.iter().find(|each| each.country == country);
    found.unwrap_or_else(|| panic!("{country} has not been met"))
}

fn day(text: &str) -> Option<GameDate> {
    Some(text.parse().expect("a date"))
}

#[test]
fn those_bound_to_an_empire_come_first_then_truces_and_the_rest() {
    let view = of(&open(common::SAMPLE_4_6_LATE), SUBJECT);
    assert_eq!(view.kind, EmpireStandingKind::Empire);
    let overlord = view.overlord.as_ref().expect("an overlord");
    assert_eq!(
        (overlord.country, overlord.since),
        (OVERLORD, day("2261.03.06"))
    );
    assert!(view.subjects.is_empty() && view.wars.is_empty() && view.federation.is_none());
    assert_eq!(view.empires.len(), 16);

    let ties: Vec<Option<Tie>> = view.empires.iter().map(|each| each.tie).collect();
    assert_eq!(
        ties[..4],
        [
            Some(Tie::Overlord),
            Some(Tie::FellowSubject),
            Some(Tie::FellowSubject),
            None
        ]
    );
    let truces: Vec<bool> = (view.empires[3..].iter())
        .map(|each| each.truce.is_some())
        .collect();
    assert_eq!(truces.iter().filter(|&&has| has).count(), 6);
    assert!(truces[..6].iter().all(|&has| has), "{truces:?}");
    for same in [&view.empires[1..3], &view.empires[3..9], &view.empires[9..]] {
        let levels: Vec<f64> = same.iter().filter_map(|each| each.level).collect();
        assert!(levels.is_sorted_by(|a, b| a >= b), "{levels:?}");
    }
}

#[test]
fn relations_have_a_level_and_a_truce_says_when_it_ends() {
    let view = of(&open(common::SAMPLE_4_6_LATE), SUBJECT);
    let neighbour = with(&view, 6);
    let truce = TruceView {
        since: day("2298.05.04"),
        ends: day("2308.05.04"),
        after_war: true,
    };
    assert_eq!(neighbour.truce, Some(truce));
    assert_eq!(
        (neighbour.level, neighbour.relations),
        (Some(351.0), Some(RelationsBand::Positive))
    );
    let overlord = with(&view, OVERLORD);
    assert_eq!(
        overlord.pacts,
        [Pact::Commercial, Pact::Research, Pact::Embassy]
    );
    assert!(!overlord.subject && with(&view, 14).subject);
}

#[test]
fn a_war_is_told_from_either_side() {
    let session = open(common::SAMPLE_4_5_LATE);
    let (attacker, defender) = (16_777_219, 16_777_221);
    for (own, other, sides) in [(attacker, defender, (7, 2)), (defender, attacker, (2, 7))] {
        let view = of(&session, own);
        let [war] = &view.wars[..] else {
            panic!("{} wars", view.wars.len());
        };
        assert_eq!(war.against, Some(other));
        assert_eq!((war.side.len(), war.enemies.len()), sides);
        assert!(war.side.contains(&own));
        assert!(with(&view, other).at_war);
        assert!(view.federation.expect("a federation").president);
    }
}

#[test]
fn a_country_that_is_no_empire_has_none_and_one_the_save_lacks_is_an_error() {
    let session = open(common::SAMPLE_4_6_LATE);
    let enclave = (session.graph().countries.iter())
        .find(|country| country.country_type == "enclave")
        .expect("an enclave");
    let found = DiplomacyView::without_game_data(&session, enclave.id).expect("the enclave");
    assert_eq!(found, None);
    assert!(DiplomacyView::without_game_data(&session, 999_999).is_err());
}

#[test]
fn the_real_install_names_the_reasons_and_the_kind_of_subject() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let session = open(common::SAMPLE_4_6_LATE);
    for empire in &session.graph().countries {
        let Some(view) = gd.diplomacy_view(&session, empire.id).expect("a country") else {
            continue;
        };
        for reason in view
            .empires
            .iter()
            .flat_map(|each| each.ours.reasons.iter().chain(&each.theirs.reasons))
        {
            let odd = ['$', '[', '§', '_'];
            assert!(!reason.name.contains(odd), "{reason:?}");
            assert!(!reason.name.trim().is_empty(), "{reason:?}");
        }
    }
    let view = gd.diplomacy_view(&session, SUBJECT).expect("the country");
    let view = view.expect("an empire");
    assert_eq!(view.overlord.expect("an overlord").kind, "Vassal");
    let names: Vec<&str> = (view.empires[0].ours.reasons.iter())
        .map(|reason| reason.name.as_str())
        .collect();
    assert!(names.contains(&"Completed Minor Contract"), "{names:?}");
    assert!(names.contains(&"Fellow Galcom Member"), "{names:?}");
}
