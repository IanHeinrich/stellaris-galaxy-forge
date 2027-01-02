//! A planet's ring and atmosphere about its baked disc, drawn as the system view draws them:
//! the ring's far half, the disc, the atmosphere's light added over the limb, then the ring's
//! near half. Both read their numbers from [`sgf_core::planet_art`].

use std::f64::consts::TAU;

use image::imageops::sample_bilinear;
use image::{Rgba, RgbaImage};
use sgf_core::planet_art::{
    HAZE_ALPHA, HAZE_INSET, HAZE_STEPS, HAZE_WIDTH, RING_FLATTENING, RING_INNER, RING_MAJOR,
    RING_TILT,
};

use super::StarAtmosphere;

/// How many points a side of a pixel is averaged over.
const SAMPLES: u32 = 2;

/// How many pixels wide the planet is that a ring with none in it is wrapped about.
const RING_DISC: u32 = 512;

/// A colour times its own alpha, then the alpha.
type Light = [f64; 4];

/// `disc` in the middle of a picture as wide as a ring is, whether it has one or not, so that
/// every planet's disc takes the same share of its picture. `ring` is the game's ring texture,
/// a strip from the ring's outer edge to its inner one.
pub(super) fn surround(
    disc: &RgbaImage,
    ring: Option<&RgbaImage>,
    haze: Option<StarAtmosphere>,
) -> RgbaImage {
    let across = f64::from(disc.width());
    let margin = (across * (RING_MAJOR - 1.0) / 2.0).ceil() as u32;
    let side = disc.width() + 2 * margin;
    let (centre, radius) = (f64::from(side) / 2.0, across / 2.0);
    RgbaImage::from_fn(side, side, |px, py| {
        let on_disc = px
            .checked_sub(margin)
            .zip(py.checked_sub(margin))
            .and_then(|(x, y)| disc.get_pixel_checked(x, y))
            .map_or([0.0; 4], light);
        let mut sum = [0.0; 4];
        for (i, j) in (0..SAMPLES).flat_map(|i| (0..SAMPLES).map(move |j| (i, j))) {
            let at = |pixel: u32, part: u32| {
                let inside = (f64::from(part) + 0.5) / f64::from(SAMPLES);
                (f64::from(pixel) + inside - centre) / radius
            };
            let (x, y) = (at(px, i), at(py, j));
            let ring = ring.and_then(|strip| ring_at(strip, x, y));
            let mut out = match ring {
                Some((true, far)) => over(on_disc, far),
                _ => on_disc,
            };
            if let Some(haze) = haze {
                let alpha = haze_at(haze, x.hypot(y));
                for (channel, colour) in out.iter_mut().zip(haze.colour) {
                    *channel += alpha * f64::from(colour) / 255.0;
                }
                out[3] += alpha;
                out = out.map(|channel| channel.min(1.0));
            }
            if let Some((false, near)) = ring {
                out = over(near, out);
            }
            for (sum, channel) in sum.iter_mut().zip(out) {
                *sum += channel / f64::from(SAMPLES * SAMPLES);
            }
        }
        pixel(sum)
    })
}

/// The ring [`surround`] draws from `strip` about a planet, alone.
pub(super) fn ring(strip: &RgbaImage) -> RgbaImage {
    surround(&RgbaImage::new(RING_DISC, RING_DISC), Some(strip), None)
}

/// The ring's own light at (`x`, `y`), in radii of the disc with `y` down, and whether that is
/// on its far half; `None` off the ring.
fn ring_at(strip: &RgbaImage, x: f64, y: f64) -> Option<(bool, Light)> {
    let (sin, cos) = RING_TILT.sin_cos();
    let along = (x * cos + y * sin) / RING_MAJOR;
    let across = (y * cos - x * sin) / (RING_MAJOR * RING_FLATTENING);
    let out = along.hypot(across);
    if !(RING_INNER..=1.0).contains(&out) {
        return None;
    }
    let u = (across.atan2(along) / TAU).rem_euclid(1.0);
    let v = (1.0 - out) / (1.0 - RING_INNER);
    let texel: Rgba<u8> = sample_bilinear(strip, u as f32, v as f32)?;
    Some((across < 0.0, light(&texel)))
}

/// How much of its colour the atmosphere adds `out` radii from the disc's centre: circles a
/// step wide, brightest on the limb and fading both ways.
fn haze_at(haze: StarAtmosphere, out: f64) -> f64 {
    let steps = f64::from(HAZE_STEPS);
    let inset = (steps * HAZE_INSET).round();
    let step = ((out - 1.0) / (HAZE_WIDTH * haze.width / steps)).floor();
    if !(-inset..steps).contains(&step) {
        return 0.0;
    }
    let faded = match step < 0.0 {
        true => -step / (inset + 1.0),
        false => (step + 0.5) / steps,
    };
    (HAZE_ALPHA * haze.intensity).min(1.0) * (1.0 - faded).powi(2)
}

fn over(top: Light, under: Light) -> Light {
    std::array::from_fn(|i| top[i] + under[i] * (1.0 - top[3]))
}

fn light(px: &Rgba<u8>) -> Light {
    let [red, green, blue, alpha] = px.0.map(|c| f64::from(c) / 255.0);
    [red * alpha, green * alpha, blue * alpha, alpha]
}

fn pixel([red, green, blue, alpha]: Light) -> Rgba<u8> {
    if alpha <= 0.0 {
        return Rgba([0; 4]);
    }
    let byte = |unit: f64| (unit * 255.0).round().clamp(0.0, 255.0) as u8;
    let [red, green, blue] = [red, green, blue].map(|channel| byte(channel / alpha));
    Rgba([red, green, blue, byte(alpha)])
}
