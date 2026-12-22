//! The resources `common/strategic_resources` defines, read from a throwaway install with a
//! mod over it, then from the real Stellaris install when this machine has one.

use sgf_gamedata::views::StrategicResourceView;

use crate::common;

#[test]
fn resources_keep_their_place_when_a_mod_redefines_one_and_name_the_mod() {
    let (_dir, gd) = common::hand_written_with_mods(
        &[
            (
                "localisation/english/resources_l_english.yml",
                "\u{feff}l_english:\n energy:0 \"$concept_energy$\"\n concept_energy:0 \"Energy Credits\"\n",
            ),
            (
                "interface/resources.gfx",
                "spriteTypes = {\n\tspriteType = {\n\t\tname = \"GFX_resource_physics\"\n\t\ttexturefile = \"gfx/interface/icons/physics.dds\"\n\t}\n}\n",
            ),
            (
                "common/strategic_resources/00_strategic_resources.txt",
                "@cap = 15000\nenergy = {\n\tmax = 25000\n}\nminerals = {\n\tmax = @cap\n}\nphysics_research = {\n}\n",
            ),
        ],
        &[(
            "more",
            &[(
                "common/strategic_resources/01_more.txt",
                "dilithium = {\n\tmax = 10\n}\nenergy = {\n\tmax = 50000\n}\n",
            )],
        )],
    );
    let view = |key: &str, name: &str, icon: Option<&str>, max: Option<f64>, source| {
        let source: Option<&str> = source;
        StrategicResourceView {
            key: key.to_owned(),
            name: name.to_owned(),
            icon: icon.map(str::to_owned),
            max,
            source: source.map(str::to_owned),
        }
    };
    let physics = Some("sprite:GFX_resource_physics");
    assert_eq!(
        gd.strategic_resource_views(),
        [
            view(
                "energy",
                "Energy Credits",
                None,
                Some(50_000.0),
                Some("more")
            ),
            view("minerals", "Minerals", None, Some(15_000.0), None),
            view("physics_research", "Physics Research", physics, None, None),
            view("dilithium", "Dilithium", None, Some(10.0), Some("more")),
        ]
    );
}

#[test]
fn the_real_install_lists_its_resources_by_name_with_icons_and_limits() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views = gd.strategic_resource_views();
    let keys: Vec<&str> = views.iter().map(|view| view.key.as_str()).collect();
    assert_eq!(
        keys[..11],
        [
            "energy",
            "minerals",
            "food",
            "physics_research",
            "society_research",
            "engineering_research",
            "influence",
            "unity",
            "trade",
            "consumer_goods",
            "alloys"
        ]
    );
    assert!(views[..11].iter().all(|view| view.icon.is_some()));
    assert!(views.iter().all(|view| !view.name.contains('$')));
    assert_eq!(views[0].name, "Energy Credits");
    assert_eq!(views[0].max, Some(25_000.0));
    assert_eq!(views[7].max, None, "unity");
}
