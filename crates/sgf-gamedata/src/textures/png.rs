//! Writing a picture as a PNG, and reading a PNG's size.

use std::io::Cursor;

use image::{ImageFormat, RgbaImage};

use super::TextureError;

pub(super) fn encode_png(image: &RgbaImage) -> Result<Vec<u8>, TextureError> {
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|e| TextureError::Encode(e.to_string()))?;
    Ok(png.into_inner())
}

/// Width and height from the IHDR chunk; zeros for anything that is not a PNG.
pub(super) fn png_size(png: &[u8]) -> (u32, u32) {
    let field = |at: usize| {
        png.get(at..at + 4)
            .and_then(|b| b.try_into().ok())
            .map_or(0, u32::from_be_bytes)
    };
    (field(16), field(20))
}
