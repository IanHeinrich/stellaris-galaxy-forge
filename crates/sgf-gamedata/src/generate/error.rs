//! Why no system could be rolled.

use sgf_core::message::Message;

use crate::generate::layouts::{USAGE, Unsupported};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum GenerateError {
    NoInitializer,
    NoLayoutFor(String),
    UnknownLayout(String),
    Unsupported(String, Unsupported),
    NotPlain(String),
    UnknownStar(String),
    NoStar(String),
    NoStarBody(String),
    UnknownPlanetClass(String),
    NoPlanetClass(f64),
    NoSize(String),
    NoStars,
    NotAStar(String),
    NoClassFor(usize),
    NotFileable(String),
    StarCount {
        layout: String,
        blocks: usize,
        stars: usize,
    },
    NoArrangement(usize),
}

impl GenerateError {
    /// Why no system could be rolled, as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoInitializer => {
                Message::new("errors.generate.no_initializer").arg("usage", USAGE)
            }
            Self::NoLayoutFor(class) => Message::new("errors.generate.no_layout_for")
                .arg("usage", USAGE)
                .arg("class", class),
            Self::UnknownLayout(layout) => {
                Message::new("errors.generate.unknown_layout").arg("layout", layout)
            }
            Self::Unsupported(layout, why) => Message::new("errors.generate.unsupported")
                .arg("layout", layout)
                .arg("why", why.message()),
            Self::NotPlain(layout) => {
                Message::new("errors.generate.not_plain").arg("layout", layout)
            }
            Self::UnknownStar(star) => {
                Message::new("errors.generate.unknown_star").arg("star", star)
            }
            Self::NoStar(list) => Message::new("errors.generate.no_star").arg("list", list),
            Self::NoStarBody(class) => {
                Message::new("errors.generate.no_star_body").arg("class", class)
            }
            Self::UnknownPlanetClass(class) => {
                Message::new("errors.generate.unknown_planet_class").arg("class", class)
            }
            Self::NoPlanetClass(orbit) => {
                Message::new("errors.generate.no_planet_class").arg("orbit", orbit.to_string())
            }
            Self::NoSize(class) => Message::new("errors.generate.no_size").arg("class", class),
            Self::NoStars => Message::new("errors.generate.no_stars"),
            Self::NotAStar(class) => Message::new("errors.generate.not_a_star").arg("class", class),
            Self::NoClassFor(n) => Message::new("errors.generate.no_class_for").count(*n),
            Self::NotFileable(class) => {
                Message::new("errors.generate.not_fileable").arg("class", class)
            }
            Self::StarCount {
                layout,
                blocks,
                stars,
            } => Message::new("errors.generate.star_count")
                .arg("layout", layout)
                .count(*blocks)
                .arg("stars", *stars),
            Self::NoArrangement(n) => Message::new("errors.generate.no_arrangement")
                .arg("usage", USAGE)
                .count(*n),
        }
    }
}

impl std::fmt::Display for GenerateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}
