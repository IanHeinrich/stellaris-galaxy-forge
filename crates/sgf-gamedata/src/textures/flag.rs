//! The composed empire flag: a background tinted by up to three colours, a symbol, a mask and
//! the frame.

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use super::TextureError;
use super::lookups::ColourLookup;

/// A flag sprite of `interface/game_setup/customization.gfx`: its art, and where the background
/// and the symbol go in it.
pub(super) struct Sprite {
    pub(super) mask: &'static str,
    pub(super) frame: &'static str,
    /// How wide the frame is, which the places are given in.
    side: u32,
    background: Square,
    symbol: Square,
}

/// A square as far from the left as from the top.
struct Square {
    origin: u32,
    size: u32,
}

impl Square {
    /// This square in a sprite drawn `px` wide instead of `side`.
    fn scaled(&self, px: u32, side: u32) -> Self {
        let scale = |n: u32| (f64::from(n) * f64::from(px) / f64::from(side)).round() as u32;
        Self {
            origin: scale(self.origin),
            size: scale(self.size).max(1),
        }
    }
}

/// The game's `GFX_empire_flag_64`.
const SMALL: Sprite = Sprite {
    mask: "gfx/interface/flags/empire_flag_64_mask.dds",
    frame: "gfx/interface/flags/empire_flag_64_frame.dds",
    side: 70,
    background: Square {
        origin: 5,
        size: 60,
    },
    symbol: Square {
        origin: 12,
        size: 46,
    },
};

/// The game's `GFX_empire_flag_200`.
const LARGE: Sprite = Sprite {
    mask: "gfx/interface/flags/empire_flag_200_mask.dds",
    frame: "gfx/interface/flags/empire_flag_200_frame.dds",
    side: 212,
    background: Square {
        origin: 13,
        size: 186,
    },
    symbol: Square {
        origin: 41,
        size: 130,
    },
};

/// The sprite a flag is composed from: the large one for a flag with a size of its own.
pub(super) fn sprite(px: Option<u32>) -> &'static Sprite {
    if px.is_some() { &LARGE } else { &SMALL }
}

/// `null` contributes nothing; `#rrggbb` is literal; anything else is looked up. A name the
/// lookup lacks (a mod's `customcolor1951`, which the game decodes rather than defines) tints
/// nothing, so the flag still composes from its symbol, background and frame.
pub(super) fn resolve_colours(
    names: &[String; 4],
    lookup: ColourLookup<'_>,
) -> Result<[Option<[u8; 3]>; 4], TextureError> {
    let mut colours = [None; 4];
    for (slot, name) in colours.iter_mut().zip(names) {
        *slot = match name.as_str() {
            "null" => None,
            hex if hex.starts_with('#') => {
                Some(parse_hex(hex).ok_or_else(|| TextureError::UnknownColour(name.clone()))?)
            }
            other => lookup(other),
        };
    }
    Ok(colours)
}

fn parse_hex(hex: &str) -> Option<[u8; 3]> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

/// `gfx/FX/flag_sprite.shader`: the background's R, G and B channels each
/// weight one colour; the symbol is lerped in by its alpha, untinted; the
/// mask's alpha cuts the shape; the frame is lerped on top by its alpha. The flag is as wide as
/// `px`, or as `frame`.
pub(super) fn compose_empire_flag(
    background: &RgbaImage,
    icon: Option<&RgbaImage>,
    mask: &RgbaImage,
    frame: &RgbaImage,
    colours: &[Option<[u8; 3]>; 4],
    px: Option<u32>,
) -> RgbaImage {
    let sprite = sprite(px);
    let (width, height) = px.map_or(frame.dimensions(), |px| (px, px));
    let side = px.unwrap_or(sprite.side);
    let bg_at = sprite.background.scaled(side, sprite.side);
    let symbol_at = sprite.symbol.scaled(side, sprite.side);
    let fit = |image: &RgbaImage, width, height| {
        imageops::resize(image, width, height, FilterType::Triangle)
    };
    let background = fit(background, bg_at.size, bg_at.size);
    let icon = icon.map(|icon| fit(icon, symbol_at.size, symbol_at.size));
    let mask = fit(mask, width, height);
    let frame = fit(frame, width, height);
    let tint: Vec<[f32; 3]> = colours
        .iter()
        .take(3)
        .map(|c| c.map_or([0.0; 3], |[r, g, b]| [unit(r), unit(g), unit(b)]))
        .collect();
    RgbaImage::from_fn(width, height, |x, y| {
        let bg = clamped(
            &background,
            i64::from(x) - i64::from(bg_at.origin),
            i64::from(y) - i64::from(bg_at.origin),
        );
        let mut rgb = [0.0f32; 3];
        for (weight, colour) in bg.0.iter().zip(&tint) {
            for (out, c) in rgb.iter_mut().zip(colour) {
                *out = (*out + c * unit(*weight)).min(1.0);
            }
        }
        if let (Some(icon), Some(sx), Some(sy)) = (
            &icon,
            x.checked_sub(symbol_at.origin)
                .filter(|s| *s < symbol_at.size),
            y.checked_sub(symbol_at.origin)
                .filter(|s| *s < symbol_at.size),
        ) {
            let symbol = icon.get_pixel(sx, sy).0;
            let a = unit(symbol[3]);
            for (out, s) in rgb.iter_mut().zip(&symbol[..3]) {
                *out = lerp(*out, unit(*s), a);
            }
        }
        let alpha = unit(mask.get_pixel(x, y).0[3]);
        let f = frame.get_pixel(x, y).0;
        let fa = unit(f[3]);
        for (out, fc) in rgb.iter_mut().zip(&f[..3]) {
            *out = lerp(*out * alpha, unit(*fc), fa);
        }
        let alpha = alpha.max(fa);
        let straight = |c: f32| (if alpha > 0.0 { c / alpha } else { 0.0 } * 255.0).round() as u8;
        Rgba([
            straight(rgb[0]),
            straight(rgb[1]),
            straight(rgb[2]),
            (alpha * 255.0).round() as u8,
        ])
    })
}

fn clamped(image: &RgbaImage, x: i64, y: i64) -> Rgba<u8> {
    let x = x.clamp(0, image.width() as i64 - 1) as u32;
    let y = y.clamp(0, image.height() as i64 - 1) as u32;
    *image.get_pixel(x, y)
}

fn unit(v: u8) -> f32 {
    f32::from(v) / 255.0
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
