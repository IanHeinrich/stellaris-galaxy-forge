//! What a planet's picture is baked with, as its texture key writes it.

use std::fmt;

use super::key::{component, pixels};

/// What a planet's disc is baked with (`[:ring][:haze:<class>][:px<pixels>]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dress {
    /// The game's ring about it.
    pub ring: bool,
    /// The atmosphere of this planet class about it; a class without one adds nothing.
    pub haze: Option<String>,
    /// The disc's side in pixels, and no more than its map can fill. With a ring or a haze the
    /// picture is as wide as a ring is, `RING_ART.major` times the disc.
    pub px: Option<u32>,
}

impl Dress {
    /// What the parts left of a key ask for; `None` for any other part.
    pub(super) fn parse<'a>(mut parts: impl Iterator<Item = &'a str>) -> Option<Self> {
        let mut dress = Self::default();
        let mut next = parts.next();
        if next == Some("ring") {
            dress.ring = true;
            next = parts.next();
        }
        if next == Some("haze") {
            dress.haze = Some(component(parts.next()?)?);
            next = parts.next();
        }
        if let Some(px) = next {
            dress.px = Some(pixels(px)?);
        }
        parts.next().is_none().then_some(dress)
    }
}

impl fmt::Display for Dress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ring {
            f.write_str(":ring")?;
        }
        if let Some(class) = &self.haze {
            write!(f, ":haze:{class}")?;
        }
        size(f, self.px)
    }
}

/// `:px<pixels>` for a key with a size of its own.
pub(super) fn size(f: &mut fmt::Formatter<'_>, px: Option<u32>) -> fmt::Result {
    match px {
        Some(px) => write!(f, ":px{px}"),
        None => Ok(()),
    }
}
