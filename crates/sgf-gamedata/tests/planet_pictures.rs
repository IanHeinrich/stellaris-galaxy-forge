//! The planet pictures at a size of their own: as large as their source fills, of the model
//! that is asked for, and with the ring and atmosphere the system view draws about a planet.

use crate::common;

use image::RgbaImage;
use sgf_core::planet_art::RING_MAJOR;
use sgf_gamedata::GameData;
use sgf_gamedata::textures::TextureKey;
use tempfile::TempDir;

const CLASSES: &str = "pc_painted = {
\tentity = \"painted_planet\"
\tatmosphere_color = rgb { 0 0 255 }
\tatmosphere_intensity = 1.0
\tatmosphere_width = 1.0
}
pc_airless = {
\tentity = \"small_planet\"
}
";
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const WHITE: [u8; 4] = [255; 4];

fn painted() -> (TempDir, GameData) {
    let entity = |name: &str, map: &str| {
        format!(
            "entity = {{ name = \"{name}_entity\" meshsettings = {{ name = \"planet_geosphereShape\" texture_diffuse = \"{map}.dds\" }} }}\n"
        )
    };
    let entities = [
        entity("painted_planet_01", "red"),
        entity("painted_planet_02", "green"),
        entity("small_planet", "small"),
    ];
    let solid = |side: u32, colour| common::dds(side, &[vec![colour; (side * side) as usize]]);
    let planets = "gfx/models/planets";
    common::hand_written_bytes(&[
        ("common/planet_classes/00.txt", CLASSES.into()),
        (
            &format!("{planets}/_entities.asset"),
            entities.concat().into(),
        ),
        (&format!("{planets}/red.dds"), solid(1024, RED)),
        (&format!("{planets}/green.dds"), solid(1024, GREEN)),
        (&format!("{planets}/small.dds"), solid(64, RED)),
        (
            &format!("{planets}/ring_tiling_diffuse.dds"),
            solid(64, WHITE),
        ),
        (
            "gfx/portraits/environments/pc_hills_sky.dds",
            solid(256, GREEN),
        ),
    ])
}

/// The pixel (`x`, `y`) radii right of and below the middle of `picture`, whose disc is `disc`
/// pixels wide.
fn at(picture: &RgbaImage, disc: u32, x: f64, y: f64) -> [u8; 4] {
    let place = |size: u32, off: f64| (f64::from(size) / 2.0 + off * f64::from(disc) / 2.0) as u32;
    let (px, py) = (place(picture.width(), x), place(picture.height(), y));
    picture.get_pixel(px, py).0
}

#[test]
fn a_picture_is_as_large_as_asked_and_as_its_source_can_fill() {
    let (_dir, gd) = painted();
    for (key, size) in [
        ("planet_disc:pc_painted", (128, 128)),
        ("planet_disc:pc_painted:px300", (300, 300)),
        ("planet_disc:pc_painted:px512", (512, 512)),
        ("planet_disc:pc_painted:px4096", (512, 512)),
        ("planet_disc:pc_airless", (128, 128)),
        ("planet_disc:pc_airless:px512", (32, 32)),
        ("planet_model:painted_planet_02_entity:px400", (400, 400)),
        ("landscape:pc_hills", (192, 192)),
        ("landscape:pc_hills:px100", (100, 100)),
        ("landscape:pc_hills:px600", (256, 256)),
    ] {
        assert_eq!(common::bake_disc(&gd, key).dimensions(), size, "{key}");
    }
}

/// The black and clear rows some landscapes have over and under their picture are left out, but
/// never the whole of one.
#[test]
fn a_landscape_has_no_flat_band_at_its_top_or_bottom() {
    const BLACK: [u8; 4] = [3, 0, 5, 255];
    const CLEAR: [u8; 4] = [255, 255, 255, 0];
    let sky = |row: fn(usize) -> [u8; 4], star: Option<usize>| {
        let mut pixels: Vec<[u8; 4]> = (0..64 * 64).map(|i| row(i / 64)).collect();
        if let Some(star) = star {
            pixels[star * 64 + 7] = WHITE;
        }
        common::dds(64, &[pixels])
    };
    let banded = |row| match row {
        0..10 | 60.. => BLACK,
        10..20 => CLEAR,
        _ => GREEN,
    };
    let environments = "gfx/portraits/environments";
    let (_dir, gd) = common::hand_written_bytes(&[
        ("common/planet_classes/00.txt", CLASSES.into()),
        (&format!("{environments}/banded_sky.dds"), sky(banded, None)),
        (
            &format!("{environments}/starry_sky.dds"),
            sky(banded, Some(5)),
        ),
        (
            &format!("{environments}/dark_sky.dds"),
            sky(|_| BLACK, None),
        ),
    ]);
    for (key, size) in [
        ("landscape:banded:px64", (64, 40)),
        ("landscape:banded:px32", (32, 20)),
        ("landscape:starry:px64", (64, 55)),
        ("landscape:dark:px64", (64, 64)),
    ] {
        assert_eq!(common::bake_disc(&gd, key).dimensions(), size, "{key}");
    }
}

#[test]
fn a_class_shows_the_model_that_is_asked_for() {
    let (_dir, gd) = painted();
    let lit = |key: &str| {
        let [red, green, ..] = at(&common::bake_disc(&gd, key), 128, -0.5, 0.0);
        (red > 200, green > 200)
    };
    assert_eq!(lit("planet_disc:pc_painted"), (true, false));
    assert_eq!(lit("planet_disc:pc_painted:model1"), (true, false));
    assert_eq!(lit("planet_disc:pc_painted:model2"), (false, true));
    assert_eq!(lit("planet_disc:pc_airless:model1"), (true, false));
    let (_cache, textures) = common::temp_textures();
    for key in [
        "planet_disc:pc_painted:model3",
        "planet_disc:pc_airless:model2",
    ] {
        assert!(gd.texture_png(&textures, key).is_err(), "{key}");
    }
}

#[test]
fn a_planet_has_its_ring_and_atmosphere_about_the_same_disc() {
    let (_dir, gd) = painted();
    let bake = |dress: &str| common::bake_disc(&gd, &format!("planet_disc:pc_painted{dress}"));
    let plain = bake(":px512");
    let ringed = bake(":ring:px512");
    let hazy = bake(":haze:pc_painted:px512");
    let both = bake(":ring:haze:pc_painted:px512");
    let bare = bake(":haze:pc_airless:px512");
    for picture in [&ringed, &hazy, &both, &bare] {
        let wide = f64::from(picture.width()) / 512.0;
        assert!((wide - RING_MAJOR).abs() < 0.01, "{wide}");
        for (x, y) in [(0.0, 0.0), (-0.6, 0.3), (0.5, -0.5)] {
            let (held, own) = (at(picture, 512, x, y), at(&plain, 512, x, y));
            assert_eq!(held, own, "the disc at ({x}, {y})");
        }
    }

    // The ring spans 1.39 to 2.12 radii across and three quarters of that up and down.
    for (x, y) in [(1.75, 0.0), (-1.75, 0.0), (0.0, 1.3), (0.0, -1.3)] {
        assert_eq!(at(&ringed, 512, x, y), WHITE, "the ring at ({x}, {y})");
        assert_eq!(at(&hazy, 512, x, y)[3], 0, "no ring at ({x}, {y})");
    }
    assert_eq!(at(&ringed, 512, 1.25, 0.0), [0; 4], "inside the ring");
    assert_eq!(at(&ringed, 512, 0.0, 1.7), [0; 4], "above the ring");

    // The first of the twelve circles past the limb, then one halfway out of the 0.3 radii.
    let glow = |share: f64| [0, 0, 255, (0.45 * share * share * 255.0_f64).round() as u8];
    assert_eq!(at(&hazy, 512, 1.012, 0.0), glow(1.0 - 0.5 / 12.0));
    assert_eq!(at(&hazy, 512, 1.162, 0.0), glow(1.0 - 6.5 / 12.0));
    assert_eq!(at(&hazy, 512, 1.32, 0.0), [0; 4], "past its reach");
    let limb = at(&plain, 512, -0.98, 0.0);
    let lit = at(&hazy, 512, -0.98, 0.0);
    assert_eq!((lit[0], lit[3]), (limb[0], 255));
    assert_eq!(lit[2], (0.45_f64 * 0.5625 * 255.0).round() as u8);
    assert_eq!(at(&both, 512, 1.162, 0.0), at(&hazy, 512, 1.162, 0.0));
    assert_eq!(at(&both, 512, 1.75, 0.0), WHITE);

    let empty = |picture: &RgbaImage| {
        let shown = picture.pixels().filter(|px| px.0[3] > 0).count();
        shown == plain.pixels().filter(|px| px.0[3] > 0).count()
    };
    assert!(empty(&bare), "a class without an atmosphere adds nothing");
}

/// The ring round a body whose picture is no disc, which the app draws in two halves about it.
#[test]
fn the_ring_alone_is_the_one_about_a_planet() {
    let (_dir, gd) = painted();
    let ring = common::bake_disc(&gd, "planet_ring_wrapped");
    let ringed = common::bake_disc(&gd, "planet_disc:pc_painted:ring:px512");
    assert_eq!(ring.dimensions(), ringed.dimensions());
    for (x, y) in [(1.75, 0.0), (-1.75, 0.0), (0.0, 1.3), (0.0, -1.3)] {
        assert_eq!(at(&ring, 512, x, y), WHITE, "the ring at ({x}, {y})");
    }
    for (x, y) in [(0.0, 0.0), (1.25, 0.0), (0.0, 1.7)] {
        assert_eq!(at(&ring, 512, x, y), [0; 4], "clear at ({x}, {y})");
    }
    let key: TextureKey = "planet_ring_wrapped".parse().unwrap();
    assert_eq!(key.to_string(), "planet_ring_wrapped");
}

#[test]
fn the_installs_worlds_bake_large() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    for (key, size) in [
        ("planet_disc:pc_continental:px512", 512),
        ("planet_disc:pc_continental:model2:px512", 512),
        (
            "planet_disc:pc_gas_giant:ring:haze:pc_gas_giant:px512",
            1086,
        ),
        ("landscape:pc_continental:px512", 512),
    ] {
        assert_eq!(common::bake_disc(gd, key).width(), size, "{key}");
    }
    let first = common::bake_disc(gd, "planet_disc:pc_continental");
    let second = common::bake_disc(gd, "planet_disc:pc_continental:model2");
    assert_ne!(first, second, "each numbered model has a map of its own");
}
