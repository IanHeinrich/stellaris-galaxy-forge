//! Bakes every portrait the Stellaris install defines, mods left out, into PNGs and a contact
//! sheet for review, and prints how many baked, why the rest failed and how long each took.
//! The install is `SGF_STELLARIS_DIR` when set, else the one Steam has.
//!
//! cargo run -p sgf-gamedata --release --example bake_portraits -- <out_dir>

use std::collections::BTreeMap;
use std::fs;
use std::num::NonZero;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};
use sgf_gamedata::LoadOptions;
use sgf_gamedata::textures::{TextureError, Textures};

const THUMB: u32 = 128;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: bake_portraits <out_dir>")?,
    );
    let portraits = out.join("portraits");
    fs::create_dir_all(&portraits)?;
    let opts = LoadOptions {
        install: std::env::var_os("SGF_STELLARIS_DIR").map(PathBuf::from),
        mods: false,
        ..LoadOptions::default()
    };
    let gd = sgf_gamedata::load(&opts, sgf_gamedata::Meter::silent())?;
    let cache = tempfile::tempdir()?;
    let textures = Textures::new(Some(cache.path().to_path_buf()));
    let names: Vec<String> = gd.empires.portraits.names().map(str::to_owned).collect();
    let started = Instant::now();
    let cores = std::thread::available_parallelism().map_or(1, NonZero::get);
    let share = names.len().div_ceil(cores).max(1);
    let results: Vec<(String, Duration, Result<RgbaImage, TextureError>)> =
        std::thread::scope(|scope| {
            let workers: Vec<_> = names
                .chunks(share)
                .map(|part| {
                    let (gd, textures, portraits) = (&gd, &textures, &portraits);
                    scope.spawn(move || {
                        part.iter()
                            .map(|name| {
                                let key = format!("portrait:{name}");
                                let at = Instant::now();
                                let png = gd.texture_png(textures, &key);
                                let took = at.elapsed();
                                let image = png.and_then(|png| {
                                    fs::write(portraits.join(format!("{name}.png")), &png)
                                        .map_err(|e| TextureError::Encode(e.to_string()))?;
                                    image::load_from_memory(&png)
                                        .map(|i| i.to_rgba8())
                                        .map_err(|e| TextureError::Encode(e.to_string()))
                                });
                                (name.clone(), took, image)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|w| w.join().expect("a worker panicked"))
                .collect()
        });
    let wall = started.elapsed();

    let mut times: Vec<Duration> = results.iter().map(|(_, took, _)| *took).collect();
    times.sort();
    let mut reasons: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (name, _, result) in &results {
        if let Err(e) = result {
            reasons.entry(reason(e)).or_default().push(name);
        }
    }
    let baked: Vec<(&str, &RgbaImage)> = results
        .iter()
        .filter_map(|(name, _, r)| Some((name.as_str(), r.as_ref().ok()?)))
        .collect();
    println!(
        "{} portraits, {} baked, {} failed, in {wall:.2?} on {cores} threads",
        results.len(),
        baked.len(),
        results.len() - baked.len()
    );
    if let (Some(min), Some(max)) = (times.first(), times.last()) {
        println!(
            "per portrait: min {min:.2?}, median {:.2?}, max {max:.2?}",
            times[times.len() / 2]
        );
    }
    for (reason, names) in &reasons {
        let shown: Vec<&str> = names.iter().take(6).copied().collect();
        println!("  {} x {reason}: {}", names.len(), shown.join(", "));
    }

    let columns = (baked.len() as f64).sqrt().ceil().max(1.0) as u32;
    let rows = (baked.len() as u32).div_ceil(columns).max(1);
    let mut sheet = RgbaImage::from_pixel(columns * THUMB, rows * THUMB, Rgba([40, 44, 52, 255]));
    for (i, (_, image)) in baked.iter().enumerate() {
        let scale = f64::from(THUMB) / f64::from(image.width().max(image.height()));
        let w = ((f64::from(image.width()) * scale).round() as u32).max(1);
        let h = ((f64::from(image.height()) * scale).round() as u32).max(1);
        let thumb = imageops::resize(*image, w, h, FilterType::Triangle);
        let (x, y) = ((i as u32 % columns) * THUMB, (i as u32 / columns) * THUMB);
        imageops::overlay(
            &mut sheet,
            &thumb,
            i64::from(x + (THUMB - w) / 2),
            i64::from(y + THUMB - h),
        );
    }
    let sheet_file = out.join("contact_sheet.png");
    sheet.save(&sheet_file)?;
    println!(
        "{} written, {columns} portraits a row in name order",
        sheet_file.display()
    );
    Ok(())
}

/// What went wrong, without the portrait's own names.
fn reason(e: &TextureError) -> String {
    match e {
        TextureError::NotFound(_) => "a file is in no layer".to_owned(),
        TextureError::NoModel(_) => "no `.asset` file defines its entity".to_owned(),
        TextureError::EmptyModel(_) => "its entity has nothing to draw".to_owned(),
        TextureError::NoPortrait(_) => "no entity".to_owned(),
        TextureError::Decode { reason, .. } => format!("decode: {reason}"),
        other => other.to_string(),
    }
}
