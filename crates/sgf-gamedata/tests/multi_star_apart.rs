//! The stars of a built system on the real install, which never stand one over the other.

use crate::common;

use sgf_core::ops::{BodyKind, SystemSpec};
use sgf_gamedata::GameData;
use sgf_gamedata::generate::{BuiltSystem, Pick, PickAt, for_save, for_save_many};

use common::{INSTALL, SPOT, open_4_5};

/// Where each star about the centre of `spec` stands, the system's own first, and how far from
/// there the system view draws its disc.
fn star_discs(gd: &GameData, spec: &SystemSpec) -> Vec<((f64, f64), f64)> {
    let views = gd.planet_class_views();
    let about_centre = spec.planets.iter().filter(|b| b.kind == BodyKind::Star);
    std::iter::once(&spec.star)
        .chain(about_centre)
        .map(|star| {
            let view = views.iter().find(|view| view.key == star.class);
            let scale = view.and_then(|view| view.disc_scale).expect("a disc scale");
            let angle = star.angle.to_radians();
            let at = (star.orbit * angle.cos(), star.orbit * angle.sin());
            (at, scale * f64::from(star.size))
        })
        .collect()
}

/// The game's close pair leaves its second star's angle to chance, which can put it over the
/// first. A built pair keeps its two apart at every seed, each copy of a repeated add too.
#[test]
fn a_built_close_pair_never_has_one_star_over_the_other() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = open_4_5();
    let gap = |spec: &SystemSpec| {
        let [(a, near), (b, far)] = star_discs(gd, spec)[..] else {
            panic!("two stars");
        };
        (a.0 - b.0).hypot(a.1 - b.1) - near - far
    };
    let pick = Pick::Built(BuiltSystem {
        layout: "binary_init_01".to_owned(),
        stars: ["pc_m_giant_star", "pc_g_star"].map(str::to_owned).to_vec(),
        star_class: None,
        planets: true,
    });
    for seed in 0..60 {
        let spec = for_save(gd, &session, seed, SPOT, &pick).expect("built");
        assert!(gap(&spec) >= 0.0, "seed {seed}: {} over", -gap(&spec));
    }
    let asks: Vec<PickAt> = (0..12)
        .map(|_| PickAt {
            at: SPOT,
            pick: pick.clone(),
        })
        .collect();
    for add in for_save_many(gd, &session, 3, &asks).expect("built") {
        assert!(gap(&add.spec) >= 0.0, "a copy: {} over", -gap(&add.spec));
    }
}
