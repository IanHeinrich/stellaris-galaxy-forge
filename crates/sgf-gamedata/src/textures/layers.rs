//! An icon stacked from tinted textures, as a leader trait's is.

use image::RgbaImage;
use image::imageops;

/// The side of the smallest icon stacked, so the traits with a council mark and those without
/// come out one size.
const SIDE: u32 = 36;

/// `layers` from the bottom up, each centred on a square that holds them all and multiplied by
/// its tint.
pub(super) fn stack(layers: Vec<(RgbaImage, Option<[u8; 4]>)>) -> RgbaImage {
    let side = layers
        .iter()
        .map(|(image, _)| image.width().max(image.height()))
        .fold(SIDE, u32::max);
    let mut icon = RgbaImage::new(side, side);
    for (mut image, tint) in layers {
        if let Some(tint) = tint {
            for pixel in image.pixels_mut() {
                for (channel, by) in pixel.0.iter_mut().zip(tint) {
                    *channel = (u16::from(*channel) * u16::from(by) / 255) as u8;
                }
            }
        }
        let (x, y) = ((side - image.width()) / 2, (side - image.height()) / 2);
        imageops::overlay(&mut icon, &image, i64::from(x), i64::from(y));
    }
    icon
}

/// Whether every pixel of `image` is transparent.
pub(super) fn is_clear(image: &RgbaImage) -> bool {
    image.pixels().all(|px| px.0[3] == 0)
}
