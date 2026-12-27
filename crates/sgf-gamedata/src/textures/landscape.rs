//! A planet's landscape as a thumbnail: its sky with the ground layers over it, as the planet
//! view shows them.

use image::RgbaImage;
use image::imageops::{self, FilterType};

/// The folder the game reads the landscapes from.
pub(crate) const LANDSCAPES_DIR: &str = "gfx/portraits/environments";

/// The width a landscape is drawn at when none is asked for.
pub(super) const WIDTH: u32 = 192;

/// The sky a landscape cannot do without.
pub(super) fn sky(key: &str) -> String {
    format!("{LANDSCAPES_DIR}/{key}_sky.dds")
}

/// The ground layers it may have, the furthest back first.
pub(super) fn layers(key: &str) -> impl Iterator<Item = String> + '_ {
    (1..=4).map(move |n| format!("{LANDSCAPES_DIR}/{key}_l0{n}.dds"))
}

/// The brightest a flat black row's pixels are, as the art's compression leaves them.
const BLACK: u8 = 12;

/// `sky` with `layers` over it, each over the one before, less its flat rows, `px` pixels wide and
/// no wider than the sky, or [`WIDTH`].
pub(super) fn compose(sky: RgbaImage, layers: &[RgbaImage], px: Option<u32>) -> RgbaImage {
    let mut landscape = sky;
    let (width, height) = landscape.dimensions();
    for layer in layers {
        if layer.dimensions() == (width, height) {
            imageops::overlay(&mut landscape, layer, 0, 0);
        } else {
            let layer = imageops::resize(layer, width, height, FilterType::Triangle);
            imageops::overlay(&mut landscape, &layer, 0, 0);
        }
    }
    let landscape = without_bands(landscape);
    let height = landscape.height();
    let across = px.map_or(WIDTH, |px| px.min(width));
    let scaled = (height * across / width.max(1)).max(1);
    imageops::resize(&landscape, across, scaled, FilterType::Triangle)
}

/// `landscape` without the rows at its top and bottom that are all black or clear, or whole where
/// every row is.
fn without_bands(landscape: RgbaImage) -> RgbaImage {
    let flat = |row: &u32| {
        (0..landscape.width()).all(|x| {
            let [colour @ .., alpha] = landscape.get_pixel(x, *row).0;
            alpha <= BLACK || colour.iter().all(|&channel| channel <= BLACK)
        })
    };
    let (width, height) = landscape.dimensions();
    let top = (0..height).take_while(flat).count() as u32;
    if top == height {
        return landscape;
    }
    let bottom = (0..height).rev().take_while(flat).count() as u32;
    imageops::crop_imm(&landscape, 0, top, width, height - top - bottom).to_image()
}
