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

/// `sky` with `layers` over it, each over the one before, `px` pixels wide and no wider than the
/// sky, or [`WIDTH`].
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
    let across = px.map_or(WIDTH, |px| px.min(width));
    let scaled = (height * across / width.max(1)).max(1);
    imageops::resize(&landscape, across, scaled, FilterType::Triangle)
}
