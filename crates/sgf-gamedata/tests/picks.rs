//! The class menus an added body or system offers, named from the real install.

use crate::common;

use common::INSTALL;

/// `pc_gray_goo` and `pc_nanotech` are both "Nanite World" in the install, and `pc_barren` and
/// `pc_barren_cold` both "Barren World": each row of the class menu has a name of its own.
#[test]
fn no_two_body_classes_in_the_menu_share_a_name() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    for moon in [false, true] {
        let picks = gd.body_class_picks(moon);
        assert!(!picks.is_empty(), "moon {moon}");
        let mut names: Vec<&str> = picks.iter().map(|c| c.name.as_str()).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(before, names.len(), "moon {moon}: {names:?}");

        let name = |key: &str| picks.iter().find(|c| c.key == key).map(|c| c.name.as_str());
        assert_eq!(name("pc_gray_goo"), Some("Nanite World (pc_gray_goo)"));
        assert_eq!(name("pc_nanotech"), Some("Nanite World (pc_nanotech)"));
        assert_eq!(
            name("pc_desert"),
            Some("Desert World"),
            "a name nobody shares stays plain, from the localisation"
        );
        assert!(name("pc_ark").is_none());
        assert!(
            picks.iter().all(|c| c.min_size <= c.max_size),
            "moon {moon}"
        );
    }
}

/// The Shrouded, Shattered and Broken Worlds spawn at no distance from a star, and the menu
/// still offers them beside the classes a random draw gives, such as the astral scar.
#[test]
fn the_body_class_menu_offers_every_class_a_planet_can_change_to() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    for moon in [false, true] {
        let picks = gd.body_class_picks(moon);
        let offered = |key: &str| picks.iter().any(|c| c.key == key);
        for key in ["pc_shrouded", "pc_shattered", "pc_broken", "pc_barren"] {
            assert!(offered(key), "{key}, moon {moon}");
        }
        for kept_out in ["pc_g_star", "pc_habitat", "pc_egg_cracked"] {
            assert!(!offered(kept_out), "{kept_out}, moon {moon}");
        }
        for asteroid in ["pc_asteroid", "pc_ice_asteroid"] {
            assert_eq!(offered(asteroid), !moon, "{asteroid}, moon {moon}");
        }
    }
    assert!(
        gd.body_class_picks(false)
            .iter()
            .any(|c| c.key == "pc_astral_scar")
    );
}

/// The special worlds are the ones a colony can settle that no species starts on.
#[test]
fn a_special_world_is_told_from_the_habitable_ones_a_species_starts_on() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let picks = gd.body_class_picks(false);
    let special = |key: &str| {
        let pick = picks.iter().find(|c| c.key == key);
        pick.expect(key).special
    };
    for key in ["pc_gaia", "pc_nuked", "pc_relic", "pc_city", "pc_hive"] {
        assert_eq!(special(key), Some(true), "{key}");
    }
    for key in ["pc_desert", "pc_volcanic", "pc_barren", "pc_asteroid"] {
        assert_eq!(special(key), None, "{key}");
    }
}
