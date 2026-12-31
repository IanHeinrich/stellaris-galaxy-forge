//! Textures through the public API: the fixture install's own sprites
//! first, then the real install when this machine has one (skipped with a
//! message otherwise).

use crate::common;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use image::{DynamicImage, GenericImageView, Rgba};
use sgf_gamedata::GameData;
use sgf_gamedata::textures::{TextureError, TextureKey, Textures};

fn decode(gd: &GameData, textures: &Textures, key: &str) -> DynamicImage {
    let png = gd
        .texture_png(textures, key)
        .unwrap_or_else(|e| panic!("{key}: {e}"));
    image::load_from_memory(&png).expect("valid PNG")
}

/// A landscape is its sky with the ground layers over it, the last in front. One with no
/// layers is its sky, and one with no sky has no picture.
#[test]
fn a_landscape_lays_its_ground_over_its_sky() {
    const DIR: &str = "gfx/portraits/environments";
    const SIDE: u32 = 256;
    let solid = |colour: [u8; 4]| vec![colour; (SIDE * SIDE) as usize];
    let below = |from: u32, colour: [u8; 4]| -> Vec<[u8; 4]> {
        (0..SIDE * SIDE)
            .map(|i| if i / SIDE >= from { colour } else { [0; 4] })
            .collect()
    };
    let (blue, green, red) = ([0, 0, 255, 255], [0, 255, 0, 255], [255, 0, 0, 255]);
    let (_dir, gd) = common::hand_written_bytes(&[
        ("common/planet_classes/00.txt", Vec::new()),
        (
            &format!("{DIR}/pc_hills_sky.dds"),
            common::dds(SIDE, &[solid(blue)]),
        ),
        (
            &format!("{DIR}/pc_hills_l01.dds"),
            common::dds(SIDE, &[below(SIDE / 4, green)]),
        ),
        (
            &format!("{DIR}/pc_hills_l03.dds"),
            common::dds(SIDE, &[below(SIDE * 3 / 4, red)]),
        ),
        (
            &format!("{DIR}/pc_plain_sky.dds"),
            common::dds(SIDE, &[solid(blue)]),
        ),
        (
            &format!("{DIR}/pc_bare_l01.dds"),
            common::dds(SIDE, &[solid(green)]),
        ),
    ]);
    let (_cache, textures) = common::temp_textures();
    let hills = decode(&gd, &textures, "landscape:pc_hills");
    let (width, height) = hills.dimensions();
    let at = |image: &DynamicImage, down: f64| {
        image.get_pixel(width / 2, (f64::from(height) * down) as u32)
    };
    assert_eq!(at(&hills, 0.1), Rgba(blue));
    assert_eq!(at(&hills, 0.5), Rgba(green));
    assert_eq!(at(&hills, 0.9), Rgba(red));
    let plain = decode(&gd, &textures, "landscape:pc_plain");
    assert_eq!(at(&plain, 0.9), Rgba(blue));
    for key in ["landscape:pc_bare", "landscape:pc_nowhere"] {
        let view = gd.texture(&textures, key);
        assert!(view.png_base64.is_none(), "{key}");
        assert!(view.error.is_some(), "{key}");
    }
}

#[test]
fn keys_round_trip_and_bad_ones_are_rejected() {
    for key in [
        "star_class:g_star",
        "deposit:d_bubbling_swamp",
        "deposit:unused/d_strategic_resources",
        "icon:planet_modifiers/pm_drilling_for_gas.dds",
        "icon:traditions/tree_icons/x.dds",
        "flag:zoological/flag_zoological_5.dds",
        "symbol:zoological/flag_zoological_5.dds",
        "sprite:GFX_planet_type",
        "sprite:GFX_planet_type#4",
        "empire_flag:00_solid.dds:human/flag_human_9.dds:blue,black,null,null",
        "empire_flag:00_solid.dds::blue,black,null,null",
        "empire_flag:00_solid.dds:human/flag_human_9.dds:blue,black,null,null:px420",
        "empire_flag:00_solid.dds::blue,black,null,null:px420",
        "planet_disc:pc_continental",
        "planet_disc_shattered:pc_shattered:42",
        "planet_model:ocean_paradise_planet_01_entity",
        "planet_disc:pc_continental:model2",
        "planet_disc:pc_continental:px512",
        "planet_disc:pc_continental:model3:ring:haze:pc_continental:px512",
        "planet_model:ocean_paradise_planet_01_entity:ring:haze:pc_ocean:px512",
        "landscape:pc_junkheap",
        "landscape:pc_junkheap:px600",
        "star_disc:pc_g_star",
        "model:none:box_entity",
        "model:mammalian_01:box_entity:yaw90",
        "model:mammalian_01:box_entity:px256",
        "model:mammalian_01:box_entity:yaw90:px256",
        "model:mammalian_01:box_entity:tilt30",
        "model:mammalian_01:box_entity:tilt1:px256",
        "model:mammalian_01:box_entity:yaw90:tilt80:px256",
        "leader_trait:leader_trait_wrecker_2",
        "portrait:human",
        "portrait:human_female_05:attach1",
        "portrait:human_female_05:tex2:clothes3:attach1:px512",
        "planet_ring",
    ] {
        let parsed: TextureKey = key.parse().unwrap_or_else(|e| panic!("{key}: {e}"));
        assert_eq!(parsed.to_string(), key);
    }
    for bad in [
        "",
        "g_star",
        "star_class:",
        "star_class:../secret",
        "star_class:a/b",
        "deposit:",
        "deposit:a/b/c",
        "deposit:../secret",
        "deposit:unused/..",
        "deposit:./x",
        "deposit:/abs",
        "deposit:C:/x",
        "deposit:a\\b",
        "icon:../x.dds",
        "icon:planet_modifiers/pm_x",
        "icon:a//b.dds",
        "deposit:.. /x",
        "deposit:.. ./x",
        "deposit:.../x",
        "deposit:unused./x",
        "deposit:unused /x",
        "deposit:x.",
        "icon:.. /x.dds",
        "icon: /x.dds",
        "flag:nocategory",
        "sprite:GFX_x#0",
        "sprite:GFX_x#four",
        "empire_flag:bg.dds:human/x.dds:blue,black",
        "empire_flag:bg.dds:human/x.dds:blue,black,null,null:px0",
        "empire_flag:bg.dds:human/x.dds:blue,black,null,null:420",
        "empire_flag:bg.dds:human/x.dds:blue,black,null,null:px420:px420",
        "empire_flag:bg.dds:human/x.dds:px420",
        "planet:pc_desert",
        "planet_disc:",
        "planet_disc:pc/x",
        "planet_disc:..",
        "planet_disc_shattered:pc_shattered",
        "planet_disc_shattered:pc_shattered:",
        "planet_disc_shattered:pc_shattered:x",
        "planet_disc_shattered:pc_shattered:+4",
        "planet_disc_shattered:pc_shattered:4294967296",
        "planet_disc_shattered::4",
        "planet_disc_shattered:a/b:4",
        "planet_model:",
        "planet_model:a/b",
        "planet_model:a:model2",
        "planet_disc:pc_x:model0",
        "planet_disc:pc_x:px0",
        "planet_disc:pc_x:px512:ring",
        "planet_disc:pc_x:haze",
        "planet_disc:pc_x:ring:ring",
        "landscape:pc_x:512",
        "landscape:pc_x:px512:px512",
        "landscape:",
        "landscape:a/b",
        "leader_trait:",
        "leader_trait:../secret",
        "leader_tier:renowned",
        "portrait:",
        "portrait:a/b",
        "portrait:human:tex0",
        "portrait:human:tex01",
        "portrait:human:tex",
        "portrait:human:tex70000",
        "portrait:human:clothes1:tex1",
        "portrait:human:tex1:tex2",
        "portrait:human:px0",
        "portrait:human:px64:attach1",
        "portrait:human:hair1",
        "planet_ring:",
        "planet_ring:x",
        "model:mammalian_01",
        "model:mammalian_01:box_entity:px",
        "model:mammalian_01:box_entity:px0",
        "model:mammalian_01:box_entity:px-4",
        "model:mammalian_01:box_entity:px256:yaw90",
        "model:mammalian_01:box_entity:px256:px128",
        "model:mammalian_01:box_entity:yaw90:x",
        "model:mammalian_01:box_entity:tilt",
        "model:mammalian_01:box_entity:tilt0",
        "model:mammalian_01:box_entity:tilt81",
        "model:mammalian_01:box_entity:tilt300",
        "model:mammalian_01:box_entity:tilt030",
        "model:mammalian_01:box_entity:tilt-30",
        "model:mammalian_01:box_entity:tilt+30",
        "model:mammalian_01:box_entity:tilt30.5",
        "model:mammalian_01:box_entity:tilt30:yaw90",
        "model:mammalian_01:box_entity:px256:tilt30",
        "model:mammalian_01:box_entity:tilt30:tilt20",
    ] {
        assert!(
            matches!(bad.parse::<TextureKey>(), Err(TextureError::BadKey(_))),
            "{bad:?} should be a bad key"
        );
    }
}

#[test]
fn uncompressed_bgra_decodes_with_channels_in_rgba_order() {
    let gd = common::cached_fixture();
    let (_dir, textures) = common::temp_textures();
    let image = decode(gd, &textures, "sprite:GFX_fixture_bgra");
    assert_eq!(image.dimensions(), (4, 4));
    for y in 0..4u8 {
        for x in 0..4u8 {
            let expected = Rgba([10 + 50 * x, 10 + 50 * y, 123, 255 - 10 * x]);
            assert_eq!(image.get_pixel(x.into(), y.into()), expected, "({x},{y})");
        }
    }
}

#[test]
fn dxt1_solid_block_decodes_to_its_colour() {
    let gd = common::cached_fixture();
    let (_dir, textures) = common::temp_textures();
    let image = decode(gd, &textures, "sprite:GFX_fixture_dxt1");
    assert_eq!(image.dimensions(), (4, 4));
    assert!(image.pixels().all(|(_, _, p)| p == Rgba([255, 0, 0, 255])));
}

#[test]
fn a_frame_crops_its_slice_of_the_strip() {
    let gd = common::cached_fixture();
    let (_dir, textures) = common::temp_textures();
    let whole = decode(gd, &textures, "sprite:GFX_fixture_strip");
    assert_eq!(whole.dimensions(), (8, 4));
    let first = decode(gd, &textures, "sprite:GFX_fixture_strip#1");
    assert_eq!(first.dimensions(), (4, 4));
    assert!(
        first
            .pixels()
            .all(|(_, _, p)| p == Rgba([20, 40, 200, 255]))
    );
    let second = decode(gd, &textures, "sprite:GFX_fixture_strip#2");
    assert_eq!(second.dimensions(), (4, 4));
    assert!(
        second
            .pixels()
            .all(|(_, _, p)| p == Rgba([200, 40, 20, 255]))
    );
    let third = gd.texture_png(&textures, "sprite:GFX_fixture_strip#3");
    assert!(
        matches!(
            third,
            Err(TextureError::BadFrame {
                frame: 3,
                count: 2,
                ..
            })
        ),
        "{third:?}"
    );
}

/// A sheet has tiles its game never drew. One counts as missing, so the app shows its next key.
#[test]
fn a_tile_with_nothing_drawn_on_it_counts_as_missing() {
    let half: [[u8; 4]; 16] = std::array::from_fn(|i| match i % 4 {
        0 | 1 => [200, 40, 20, 1],
        _ => [200, 40, 20, 0],
    });
    let (_dir, gd) = common::hand_written_bytes(&[
        ("common/defines/00_fx.txt", Vec::new()),
        (
            "interface/fx.gfx",
            b"spriteTypes = { spriteType = { name = \"GFX_half\" \
              textureFile = \"gfx/interface/icons/half.dds\" noOfFrames = 2 } }"
                .to_vec(),
        ),
        (
            "gfx/interface/icons/half.dds",
            common::dds(4, &[half.to_vec()]),
        ),
    ]);
    let (_cache, textures) = common::temp_textures();
    let faint = decode(&gd, &textures, "sprite:GFX_half#1");
    assert_eq!(faint.dimensions(), (2, 4));
    let blank = gd.texture_png(&textures, "sprite:GFX_half#2");
    assert!(
        matches!(&blank, Err(TextureError::BlankTile { frame: 2, .. })),
        "{blank:?}"
    );
    assert_eq!(fs::read_dir(textures.cache_dir()).unwrap().count(), 1);
}

/// The sheet the game shows a station's size with has no art for the orbital rings (7 to 9) and
/// the deep space citadels (10 to 12), and its outliner's sheet has.
#[test]
fn install_rings_and_citadels_have_art_on_the_outliner_sheet_alone() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let (_dir, textures) = common::temp_textures();
    let ship_sizes = &gd.structures.ship_sizes;
    for size in ["orbital_ring_tier_1", "starbase_deep_space_citadel_1"] {
        let frame = ship_sizes.get(size).and_then(|size| size.icon_frame);
        let frame = frame.unwrap_or_else(|| panic!("{size} has a frame"));
        let small = gd.texture(
            &textures,
            &format!("sprite:GFX_starbase_ship_size_small#{frame}"),
        );
        assert!(small.png_base64.is_none(), "{size}");
        decode(
            gd,
            &textures,
            &format!("sprite:GFX_starbase_outliner#{frame}"),
        );
    }
    decode(gd, &textures, "sprite:GFX_starbase_ship_size_small#5");
}

#[test]
fn failures_are_errors_in_the_view_never_panics() {
    let gd = common::cached_fixture();
    let (_dir, textures) = common::temp_textures();
    let cut = gd.texture(&textures, "sprite:GFX_fixture_cut");
    assert!(cut.png_base64.is_none());
    assert_eq!((cut.width, cut.height), (0, 0));
    assert!(
        cut.error
            .as_deref()
            .is_some_and(|e| e.contains("truncated")),
        "{cut:?}"
    );

    let bad = gd.texture(&textures, "nonsense");
    assert_eq!(bad.error.as_deref(), Some("bad texture key `nonsense`"));

    let missing = gd.texture(&textures, "star_class:nowhere");
    assert!(
        missing
            .error
            .as_deref()
            .is_some_and(|e| e.contains("not in any layer")),
        "{missing:?}"
    );

    let unknown = gd.texture(&textures, "sprite:GFX_unregistered");
    assert!(
        unknown
            .error
            .as_deref()
            .is_some_and(|e| e.contains("sprite registry")),
        "{unknown:?}"
    );

    // Vanilla ships an icon that is empty and one that is only a byte-order mark.
    for key in ["sprite:GFX_fixture_empty", "sprite:GFX_fixture_bom"] {
        let view = gd.texture(&textures, key);
        assert_eq!(
            view.error.as_deref().map(|e| e.ends_with("not a DDS file")),
            Some(true),
            "{view:?}"
        );
    }
}

#[test]
fn a_flag_colour_of_six_bytes_but_not_six_hex_digits_is_unknown() {
    let grey = || common::dds(4, &[vec![[128, 128, 128, 255]; 16]]);
    let (_dir, gd) = common::hand_written_bytes(&[
        ("common/defines/00_fx.txt", Vec::new()),
        ("flags/backgrounds/bg.dds", grey()),
        ("gfx/interface/flags/empire_flag_64_mask.dds", grey()),
        ("gfx/interface/flags/empire_flag_64_frame.dds", grey()),
    ]);
    let (_cache, textures) = common::temp_textures();
    let view = gd.texture(&textures, "empire_flag:bg.dds::#aééb,null,null,null");
    assert_eq!(
        view.error.as_deref(),
        Some("unknown flag colour `#aééb`"),
        "{view:?}"
    );
}

/// The background's red channel takes the first colour and its green the second, so a background
/// of a red pixel among green ones shows where it lies.
#[test]
fn a_flag_with_a_size_is_the_large_one_scaled_to_it() {
    let solid = |colour: [u8; 4]| common::dds(4, &[vec![colour; 16]]);
    let split = |side: usize| {
        let row = |x: usize| {
            if x < side / 2 {
                [255, 0, 0, 255]
            } else {
                [0, 255, 0, 255]
            }
        };
        let texels = (0..side * side).map(|i| row(i % side)).collect();
        common::dds(side as u32, &[texels])
    };
    let (_dir, gd) = common::hand_written_bytes(&[
        ("common/defines/00_fx.txt", Vec::new()),
        ("flags/backgrounds/bg.dds", split(256)),
        ("flags/human/x.dds", solid([255, 255, 255, 255])),
        (
            "gfx/interface/flags/empire_flag_64_mask.dds",
            solid([0, 0, 0, 255]),
        ),
        (
            "gfx/interface/flags/empire_flag_64_frame.dds",
            solid([0, 0, 0, 0]),
        ),
        (
            "gfx/interface/flags/empire_flag_200_mask.dds",
            solid([0, 0, 0, 255]),
        ),
        (
            "gfx/interface/flags/empire_flag_200_frame.dds",
            solid([0, 0, 0, 0]),
        ),
    ]);
    let (_cache, textures) = common::temp_textures();
    let key = "empire_flag:bg.dds:human/x.dds:#0000ff,#ff0000,null,null";
    let (white, blue, red) = ([255; 4], [0, 0, 255, 255], [255, 0, 0, 255]);

    let sized = decode(&gd, &textures, &format!("{key}:px424"));
    assert_eq!(sized.dimensions(), (424, 424));
    // The emblem is at (41, 41), 130 wide, in a flag 212 wide.
    for (at, colour) in [
        ((81, 212), blue),
        ((82, 212), white),
        ((341, 212), white),
        ((342, 212), red),
        ((230, 81), red),
        ((230, 82), white),
        ((230, 341), white),
        ((230, 342), red),
        ((200, 40), blue),
        ((224, 40), red),
    ] {
        assert_eq!(sized.get_pixel(at.0, at.1).0, colour, "{at:?}");
    }

    let plain = decode(&gd, &textures, key);
    assert_eq!(
        plain.dimensions(),
        (4, 4),
        "as large as the small flag's frame"
    );
    let cached = fs::read_dir(textures.cache_dir()).unwrap().count();
    assert_eq!(cached, 2, "each size keeps a picture of its own");
}

#[test]
fn second_call_is_served_from_the_cache_file() {
    let gd = common::cached_fixture();
    let (_dir, textures) = common::temp_textures();
    let first = gd
        .texture_png(&textures, "sprite:GFX_fixture_bgra")
        .unwrap();
    let cached: Vec<PathBuf> = fs::read_dir(textures.cache_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(cached.len(), 1, "{cached:?}");
    assert_eq!(cached[0].extension().unwrap(), "png");
    assert_eq!(fs::read(&cached[0]).unwrap(), first);

    let mutated = b"not a png at all".to_vec();
    fs::write(&cached[0], &mutated).unwrap();
    let second = gd
        .texture_png(&textures, "sprite:GFX_fixture_bgra")
        .unwrap();
    assert_eq!(second, mutated);
    let view = gd.texture(&textures, "sprite:GFX_fixture_bgra");
    assert!(view.error.is_none());
    assert_eq!((view.width, view.height), (0, 0));

    let other = gd
        .texture_png(&textures, "sprite:GFX_fixture_strip#2")
        .unwrap();
    assert_ne!(other, mutated);
    assert_eq!(fs::read_dir(textures.cache_dir()).unwrap().count(), 2);
}

#[test]
fn install_star_classes_flags_and_sprites_decode() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let (_dir, textures) = common::temp_textures();
    for (key, width, height) in [
        ("star_class:g_star", 128, 128),
        ("star_class:black_hole", 128, 128),
        ("flag:zoological/flag_zoological_5.dds", 128, 128),
        ("symbol:zoological/flag_zoological_5.dds", 128, 128),
        ("sprite:GFX_resource_energy", 18, 18),
        ("sprite:GFX_planet_type#4", 38, 38),
        ("sprite:GFX_planet_type#46", 38, 38),
        ("sprite:GFX_galaxy_point_of_interest_levels", 180, 34),
        ("sprite:GFX_apocalypse_small", 76, 38),
        ("sprite:GFX_additional_content_thumbnail_fallback", 105, 105),
        ("sprite:GFX_council_room_democratic", 1264, 631),
        ("sprite:GFX_vertical_arrow", 72, 20),
        ("planet_ring", 32, 1024),
    ] {
        let started = Instant::now();
        let image = decode(gd, &textures, key);
        if key.starts_with("symbol:") {
            let rgba = image.to_rgba8();
            assert!(rgba.pixels().all(|p| p.0[..3] == [255, 255, 255]));
            assert!(rgba.pixels().any(|p| p.0[3] == 0) && rgba.pixels().any(|p| p.0[3] > 0));
        }
        eprintln!(
            "{key}: {}x{} in {:.2?}",
            image.width(),
            image.height(),
            started.elapsed()
        );
        assert_eq!(image.dimensions(), (width, height), "{key}");
        assert!(
            image.pixels().any(|(_, _, p)| p.0[3] > 0),
            "{key} is fully transparent"
        );
    }
    let g_star = decode(gd, &textures, "star_class:g_star");
    let centre = g_star.get_pixel(64, 64);
    assert!(centre.0[3] > 200 && centre.0[0] > 150, "{centre:?}");

    let arrow = gd.drawing.sprites.resolve("GFX_vertical_arrow", None);
    let (arrow_file, _) = arrow.expect("GFX_vertical_arrow is a vanilla sprite");
    assert!(
        !arrow_file.starts_with("gfx/interface/"),
        "{arrow_file} no longer covers a texture outside gfx/interface"
    );
}

#[test]
fn install_second_call_hits_the_cache() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let (_dir, textures) = common::temp_textures();
    let key = "star_class:black_hole";
    let started = Instant::now();
    let first = gd.texture_png(&textures, key).unwrap();
    let cold = started.elapsed();
    assert_eq!(fs::read_dir(textures.cache_dir()).unwrap().count(), 1);
    let started = Instant::now();
    let second = gd.texture_png(&textures, key).unwrap();
    let warm = started.elapsed();
    eprintln!("{key}: decode {cold:.2?}, cache hit {warm:.2?}");
    assert_eq!(first, second);
    assert_eq!(fs::read_dir(textures.cache_dir()).unwrap().count(), 1);
}

#[test]
fn install_empire_flag_composes() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let (_dir, textures) = common::temp_textures();
    let key = "empire_flag:00_solid.dds:human/flag_human_9.dds:blue,black,null,null";
    let png = gd
        .texture_png(&textures, key)
        .unwrap_or_else(|e| panic!("{key}: {e}"));
    let image = image::load_from_memory(&png).unwrap();
    assert_eq!(image.dimensions(), (70, 70));
    assert_eq!(image.get_pixel(0, 0).0[3], 0, "corner is outside the mask");
    let bg = image.get_pixel(10, 35);
    assert!(
        bg.0[2] > bg.0[0] + 40 && bg.0[2] > bg.0[1] + 40 && bg.0[3] == 255,
        "background not blue: {bg:?}"
    );
    let distinct: std::collections::HashSet<[u8; 4]> =
        image.pixels().map(|(_, _, p)| p.0).collect();
    assert!(
        distinct.len() > 50,
        "only {} distinct pixels",
        distinct.len()
    );

    let unknown = gd.texture(
        &textures,
        "empire_flag:00_solid.dds:human/flag_human_9.dds:mauve,black,null,null",
    );
    assert!(unknown.error.is_none(), "{unknown:?}");
    assert!(
        unknown.width > 0,
        "an unknown colour still composes the flag"
    );
    let hex = gd.texture(
        &textures,
        "empire_flag:diagonal.dds:human/flag_human_9.dds:#ff0000,#00ff00,null,null",
    );
    assert!(hex.error.is_none(), "{hex:?}");

    let png = gd
        .texture_png(&textures, &format!("{key}:px420"))
        .unwrap_or_else(|e| panic!("{key}: {e}"));
    let large = image::load_from_memory(&png).unwrap();
    assert_eq!(large.dimensions(), (420, 420));
    assert_eq!(large.get_pixel(0, 0).0[3], 0, "corner is outside the mask");
    // The mask of the game's large flag runs from (22, 9) to (190, 202) of 212.
    for (x, y) in [(60, 210), (210, 24), (360, 210), (210, 394)] {
        assert_eq!(large.get_pixel(x, y).0[3], 255, "({x}, {y})");
    }

    let key = "empire_flag:00_solid.dds::blue,black,null,null";
    let png = gd
        .texture_png(&textures, key)
        .unwrap_or_else(|e| panic!("{key}: {e}"));
    let plain = image::load_from_memory(&png).unwrap();
    let centre = plain.get_pixel(35, 35);
    assert!(
        centre.0[2] > centre.0[0] + 40 && centre.0[2] > centre.0[1] + 40,
        "the centre shows the background, not an emblem: {centre:?}"
    );
}

fn age(path: &std::path::Path, days: u64) {
    let long_ago = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
    fs::File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(long_ago))
        .expect("an aged file");
}

#[test]
fn starting_up_removes_cached_pngs_nobody_has_used_for_a_month() {
    let dir = tempfile::tempdir().expect("temp dir");
    let cache = dir.path().join("textures");
    fs::create_dir_all(cache.join("nested")).unwrap();
    let files = [
        "00000000000000aa.png",
        "00000000000000bb.png",
        "notes.txt",
        "nested/00000000000000cc.png",
        ".00000000000000dd.png.1.0.tmp",
        ".00000000000000ee.png.1.1.tmp",
    ];
    for name in files {
        fs::write(cache.join(name), b"x").unwrap();
    }
    for name in [
        "00000000000000aa.png",
        "notes.txt",
        "nested/00000000000000cc.png",
        ".00000000000000dd.png.1.0.tmp",
    ] {
        age(&cache.join(name), 90);
    }

    let _textures = Textures::new(Some(cache.clone()));

    assert!(!cache.join("00000000000000aa.png").exists(), "old png");
    assert!(cache.join("00000000000000bb.png").exists(), "recent png");
    let half = |name: &str| cache.join(name).exists();
    assert!(
        !half(".00000000000000dd.png.1.0.tmp"),
        "an old cut-off write"
    );
    assert!(half(".00000000000000ee.png.1.1.tmp"), "one under way");
    assert!(cache.join("notes.txt").exists(), "not a cached texture");
    assert!(
        cache.join("nested/00000000000000cc.png").exists(),
        "not directly inside"
    );
}

#[test]
fn a_cache_hit_renews_the_file_so_a_texture_in_use_is_not_pruned() {
    let gd = common::cached_fixture();
    let (_dir, textures) = common::temp_textures();
    let key = "sprite:GFX_fixture_bgra";
    gd.texture_png(&textures, key).expect("a baked texture");
    let baked = fs::read_dir(textures.cache_dir())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    age(&baked, 20);

    gd.texture_png(&textures, key).expect("a cache hit");

    let modified = fs::metadata(&baked).unwrap().modified().unwrap();
    assert!(modified > SystemTime::now() - Duration::from_secs(24 * 60 * 60));
}
