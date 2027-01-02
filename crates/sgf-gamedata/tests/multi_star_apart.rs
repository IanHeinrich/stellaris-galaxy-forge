//! The stars of an added pair or trio on the real install, which keep a gap between them.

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

/// The least a gap between two stars of `spec` is wider than the radius of the larger; under zero
/// where one is narrower.
fn spare(gd: &GameData, spec: &SystemSpec) -> f64 {
    let discs = star_discs(gd, spec);
    let pairs = (0..discs.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    pairs
        .map(|(i, j)| {
            let ((a, near), (b, far)) = (discs[i], discs[j]);
            (a.0 - b.0).hypot(a.1 - b.1) - near - far - near.max(far)
        })
        .fold(f64::INFINITY, f64::min)
}

fn built(stars: [&str; 2]) -> Pick {
    Pick::Built(BuiltSystem {
        layout: "binary_init_01".to_owned(),
        stars: stars.map(str::to_owned).to_vec(),
        star_class: None,
        planets: true,
    })
}

/// The game's close pair leaves its second star's angle to chance, which can put it over the
/// first or against it. A pair or a trio keeps a gap as wide as its larger star's radius at every
/// seed, two red giants too, which the layout has no room for, and each copy of a repeated add.
#[test]
fn stars_of_an_added_system_stand_clear_of_each_other() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = open_4_5();
    let picks = [
        built(["pc_g_star", "pc_k_star"]),
        built(["pc_m_giant_star", "pc_g_star"]),
        built(["pc_m_giant_star", "pc_m_giant_star"]),
        Pick::Stars(2),
        Pick::Stars(3),
        Pick::Random(Some("sc_binary_1".to_owned())),
        Pick::Random(Some("sc_trinary_1".to_owned())),
        Pick::Random(None),
    ];
    for pick in &picks {
        for seed in 0..60 {
            let spec = for_save(gd, &session, seed, SPOT, pick).expect("built");
            let spare = spare(gd, &spec);
            assert!(spare >= 0.0, "{pick:?}, seed {seed}: {spare}");
        }
        let asks: Vec<PickAt> = (0..12)
            .map(|_| PickAt {
                at: SPOT,
                pick: pick.clone(),
            })
            .collect();
        for add in for_save_many(gd, &session, 3, &asks).expect("built") {
            let spare = spare(gd, &add.spec);
            assert!(spare >= 0.0, "{pick:?}, a copy: {spare}");
        }
    }
}
