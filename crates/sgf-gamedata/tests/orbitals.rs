//! An orbital added on its own, with no habitat, on the real install.

use sgf_core::entity::get_planet_page;
use sgf_core::ops::{MegastructurePlace, Op};
use sgf_core::projections::name::{NameTemplate, NameVariable};
use sgf_core::session::Session;
use sgf_gamedata::generate::{
    AddSpot, HostMoons, MegastructureFit, megastructure_fits, megastructure_op,
};

use crate::common;

const ORBITALS: [&str; 2] = ["habitat_major_orbital", "habitat_minor_orbital"];

/// Each orbital goes on a planet or star of the 4.5 sample's Alari (169) on its own, as the game's
/// `spawn_orbital_effect` leaves one: owned by the system's owner, named after its body, and the
/// body flagged `has_orbital`. The body then takes no second one.
#[test]
fn an_orbital_goes_on_a_body_without_a_habitat() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    for body in [4, 6] {
        let mut session = common::open_4_5();
        let spot = AddSpot::Body { body };
        let place = MegastructurePlace::Body { body };
        let fits = |session: &Session| -> Vec<MegastructureFit> {
            megastructure_fits(gd, session, 169, spot)
                .expect("the fits")
                .into_iter()
                .filter(|fit| ORBITALS.contains(&fit.kind.as_str()))
                .collect()
        };
        let before = fits(&session);
        assert_eq!(before.len(), ORBITALS.len());
        for fit in &before {
            assert_eq!((fit.place, &fit.refusal), (place, &None), "{}", fit.kind);
        }
        for kind in ORBITALS {
            let planned = megastructure_op(gd, &session, 169, kind, place, false, HostMoons::Keep)
                .unwrap_or_else(|e| panic!("{kind}: {e}"));
            assert!(planned.unsure.is_empty(), "{:?}", planned.unsure);
            assert!(planned.unwritten.is_empty(), "{:?}", planned.unwritten);
            let Op::AddMegastructure { spec, .. } = &planned.op else {
                panic!("{:?}", planned.op);
            };
            assert_eq!(spec.owner, Some(0));
            let planet = get_planet_page(session.doc(), body).expect("the body");
            assert_eq!(
                spec.name,
                Some(NameTemplate {
                    key: "TARGET_ORBITAL_NAME".to_owned(),
                    literal: false,
                    variables: vec![NameVariable {
                        name: "prevprev.GetName".to_owned(),
                        value: planet.name,
                    }],
                })
            );
            session.apply(planned.op).expect("the add");
            let added = common::written(&session);
            assert!(added.contains("has_orbital="), "{added}");
            for fit in fits(&session) {
                assert!(fit.refusal.is_some(), "a second {}", fit.kind);
            }
            session.undo().expect("undo").expect("the add to undo");
            assert_eq!(common::prepare::current(&session), session.doc().original());
        }
    }
}
