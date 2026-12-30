//! A star system kept from a save, to be added to that save or another: what [`keep_system`]
//! reads out of one, and the file it is kept in.
//!
//! [`keep_system`]: crate::session::SaveQueries::keep_system

pub mod library;
mod naming;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};
use time::{Date, Month, OffsetDateTime};
use ts_rs::TS;

use crate::format::save::read::planet_entry::is_habitat_class;
use crate::format::save::ring_world::is_segment;
use crate::format::save::spec_checks::check_contents;
use crate::format::save::system_spec::{BeltSpec, BodySpec, PrimaryName, SystemSpec};
use crate::message::Message;
use crate::ops::rules::check_name;
use crate::ops::{BodyName, GivenName, OpError};

/// The [`SavedSystem::format`] this version writes. A file with a field its reader does not know
/// is refused, so any new field, in [`KeptSystem`] or a type it holds, raises this. Every older
/// format keeps loading.
pub const FORMAT: u32 = 1;

/// The most bytes a saved system's file may have.
pub const MAX_BYTES: usize = 1024 * 1024;

/// What the key of an asteroid's planet class starts with, to tell one the install lacks.
pub const ASTEROID_CLASS_PREFIX: &str = "pc_asteroid";

/// The most a [`KeptSystem`] holds, so that a small file can't make a huge save. Modded systems
/// hold a few dozen of each.
pub(crate) const MAX_BODIES: usize = 1_000;
pub(crate) const MAX_BELTS: usize = 100;
/// Of one body.
pub(crate) const MAX_DEPOSITS: usize = 100;
/// Of one body.
pub(crate) const MAX_MODIFIERS: usize = 100;
/// Each body's class, the star class and the layout.
const MAX_MODS: usize = MAX_BODIES + 2;
/// In characters.
const MAX_NAME: usize = 256;

/// Whether `text` is no longer than a name, on one line.
fn is_plain(text: &str) -> bool {
    text.chars().count() <= MAX_NAME && !text.contains(char::is_control)
}

/// Whether `text` is a day as [`today`] writes it.
fn is_day(text: &str) -> bool {
    let mut parts = text.splitn(3, '-');
    let mut number = || parts.next()?.parse::<u16>().ok();
    let mut day = || {
        let (year, month, day) = (number()?, number()?, number()?);
        let month = Month::try_from(u8::try_from(month).ok()?).ok()?;
        Date::from_calendar_date(year.into(), month, u8::try_from(day).ok()?).ok()
    };
    day().is_some_and(|day| day.to_string() == text)
}

/// Refuse a name no saved system holds.
pub(crate) fn check_kept_name(name: &str) -> Result<(), OpError> {
    match name.chars().count() <= MAX_NAME {
        true => check_name(name),
        false => Err(OpError::refused(
            Message::new("errors.saved_system.name_length").arg("max", MAX_NAME.to_string()),
        )),
    }
}

/// Everything of a system an add can write again, but not where it stands.
///
/// The system's star flags and its bodies' planet flags are left out: they are the marks of the
/// events, megastructures and layouts of the save it is from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct KeptSystem {
    pub name: BodyName,
    pub star_class: String,
    pub initializer: String,
    #[serde(default)]
    pub star_name: PrimaryName,
    pub star: BodySpec,
    #[serde(default)]
    pub planets: Vec<BodySpec>,
    #[serde(default)]
    pub belts: Vec<BeltSpec>,
}

impl KeptSystem {
    /// Name the system `name` as typed, and its star too when the star has the system's name as
    /// its own.
    pub fn rename(&mut self, name: String) {
        let name = BodyName::Typed(name);
        if let PrimaryName::Named(GivenName { name: star, .. }) = &mut self.star_name
            && star.text() == self.name.text()
        {
            *star = name.clone();
        }
        self.name = name;
    }

    /// The spec that adds the system at `at`. `capped` says whether the layout has
    /// `max_instances` in the install, as [`SystemSpec::capped`] does.
    pub fn into_spec(self, (x, y): (f64, f64), capped: bool) -> SystemSpec {
        let literal = matches!(self.name, BodyName::Typed(_));
        let (BodyName::Typed(name) | BodyName::Fixed(name)) = self.name;
        SystemSpec {
            name,
            literal,
            x,
            y,
            star_class: self.star_class,
            initializer: self.initializer,
            capped,
            star_name: self.star_name,
            star: self.star,
            planets: self.planets,
            belts: self.belts,
            flags: Vec::new(),
            lanes: Vec::new(),
        }
    }

    /// Refuse what the add would refuse wherever the system goes, more than a file may hold, and
    /// what `keep_system` never keeps: a planet flag, a segment of a ring world and a habitat.
    pub(crate) fn check(&self) -> Result<(), OpError> {
        let bodies = self.bodies();
        let too_much =
            |b: &&BodySpec| b.deposits.len() > MAX_DEPOSITS || b.modifiers.len() > MAX_MODIFIERS;
        if bodies.len() > MAX_BODIES || self.belts.len() > MAX_BELTS || bodies.iter().any(too_much)
        {
            return Err(OpError::refused(Message::new(
                "errors.saved_system.too_much",
            )));
        }
        let made = |b: &&BodySpec| {
            !b.flags.is_empty() || is_segment(&b.class) || is_habitat_class(&b.class)
        };
        if bodies.iter().any(made) {
            return Err(OpError::refused(Message::new(
                "errors.saved_system.not_carried",
            )));
        }
        let star_name = match &self.star_name {
            PrimaryName::Named(given) => Some(given),
            PrimaryName::Lettered | PrimaryName::System => None,
        };
        let given = bodies.iter().filter_map(|b| b.name.as_ref());
        check_kept_name(self.name.text())?;
        for given in given.chain(star_name) {
            check_kept_name(given.name.text())?;
        }
        check_contents(&self.clone().into_spec((0.0, 0.0), false))
    }

    /// Every body, the star first.
    fn bodies(&self) -> Vec<&BodySpec> {
        fn walk<'b>(body: &'b BodySpec, out: &mut Vec<&'b BodySpec>) {
            out.push(body);
            body.moons.iter().for_each(|moon| walk(moon, out));
        }
        let mut out = Vec::new();
        walk(&self.star, &mut out);
        self.planets.iter().for_each(|body| walk(body, &mut out));
        out
    }

    /// Whether its file could be past [`MAX_BYTES`], with room left for what the file says of
    /// where the system is from.
    pub(crate) fn overfills(&self) -> bool {
        let file = SavedSystem {
            format: FORMAT,
            app: String::new(),
            game: String::new(),
            saved: String::new(),
            mods: BTreeMap::new(),
            system: self.clone(),
        };
        file.to_json().len() > MAX_BYTES - MAX_BYTES / 8
    }
}

/// What reading a system out of a save gives.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Kept {
    pub system: KeptSystem,
    /// What the save has there that [`Self::system`] does not, one entry a kind, in the order of
    /// [`LeftKind`].
    pub left: Vec<LeftBehind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LeftBehind {
    pub kind: LeftKind,
    /// Never 0.
    pub count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LeftKind {
    Colony,
    /// Orbital rings too.
    Starbase,
    /// The fleets and stations standing there, without the starbases' own.
    Fleet,
    Megastructure,
    Habitat,
    /// A segment of a ring world.
    RingSection,
    Anomaly,
    DigSite,
    Wormhole,
    /// A timed modifier of the system itself.
    SystemModifier,
    /// A body the add has no place for, such as a moon of a moon, or one under a body left out.
    Body,
}

/// A saved system's file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct SavedSystem {
    /// [`FORMAT`] when it was written.
    pub format: u32,
    /// The version of Galaxy Forge that wrote it.
    pub app: String,
    /// The game version of the save the system is from.
    pub game: String,
    /// The day the player saved it, `YYYY-MM-DD`.
    pub saved: String,
    /// The name of the mod that defines it, by the key of each class and layout the system uses
    /// that the base game lacks.
    pub mods: BTreeMap<String, String>,
    pub system: KeptSystem,
}

/// Why a file can't be opened as a saved system.
#[derive(Debug, Clone, PartialEq)]
pub enum SavedSystemError {
    /// The system could not read it, for this reason.
    Unreadable(String),
    TooLarge,
    NotASystem,
    /// Its format is above [`FORMAT`].
    Newer,
    /// The add would refuse the system, for this reason.
    Contents(Message),
}

impl SavedSystemError {
    /// The refusal of the file `file`, a name or a path, as the player reads it.
    pub fn message(&self, file: &str) -> Message {
        let message = match self {
            Self::Unreadable(detail) => {
                Message::new("errors.saved_system.unreadable").arg("detail", detail)
            }
            Self::TooLarge => Message::new("errors.saved_system.too_large"),
            Self::NotASystem => Message::new("errors.saved_system.not_a_system"),
            Self::Newer => Message::new("errors.saved_system.newer"),
            Self::Contents(reason) => {
                Message::new("errors.saved_system.contents").arg("reason", reason)
            }
        };
        message.arg("file", file)
    }
}

/// Today where the player is, as [`SavedSystem::saved`] holds it.
pub fn today() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    now.date().to_string()
}

impl SavedSystem {
    /// `system`, of a save the game version `game` wrote, saved on the day `saved`. What of
    /// `game` and `mods` a file may not hold is left out.
    pub fn new(
        system: KeptSystem,
        game: &str,
        saved: String,
        mods: BTreeMap<String, String>,
    ) -> Self {
        let plain = |text: &str| -> String {
            let shown = text.chars().filter(|c| !c.is_control());
            shown.take(MAX_NAME).collect()
        };
        let mods = mods.into_iter().filter(|(key, _)| is_plain(key));
        Self {
            format: FORMAT,
            app: crate::VERSION.to_owned(),
            game: plain(game),
            saved,
            mods: mods.map(|(key, name)| (key, plain(&name))).collect(),
            system,
        }
    }

    /// Whether what the file says beside the system is what the app writes there.
    fn is_labelled(&self) -> bool {
        let mut mods = self.mods.iter();
        is_day(&self.saved)
            && is_plain(&self.app)
            && is_plain(&self.game)
            && mods.len() <= MAX_MODS
            && mods.all(|(key, name)| is_plain(key) && is_plain(name))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("every key is text")
    }

    /// The system in the file at `path`, of which no more is read than shows it to be too large.
    pub fn read(path: &Path) -> Result<Self, SavedSystemError> {
        let unreadable = |e: io::Error| SavedSystemError::Unreadable(e.to_string());
        let file = File::open(path).map_err(unreadable)?;
        if file.metadata().map_err(unreadable)?.len() > MAX_BYTES as u64 {
            return Err(SavedSystemError::TooLarge);
        }
        let mut bytes = Vec::new();
        file.take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(unreadable)?;
        Self::from_json(&bytes)
    }

    /// The system in the file `bytes`, refused when the add would refuse it anywhere.
    pub fn from_json(bytes: &[u8]) -> Result<Self, SavedSystemError> {
        /// The one field every format has.
        #[derive(Deserialize)]
        struct Versioned {
            format: u64,
        }

        if bytes.len() > MAX_BYTES {
            return Err(SavedSystemError::TooLarge);
        }
        let not_a_system = |_| SavedSystemError::NotASystem;
        let Versioned { format } = serde_json::from_slice(bytes).map_err(not_a_system)?;
        if format == 0 {
            return Err(SavedSystemError::NotASystem);
        }
        if format > u64::from(FORMAT) {
            return Err(SavedSystemError::Newer);
        }
        let saved: Self = serde_json::from_slice(bytes).map_err(not_a_system)?;
        if !saved.is_labelled() {
            return Err(SavedSystemError::NotASystem);
        }
        (saved.system.check()).map_err(|e| SavedSystemError::Contents(e.message()))?;
        Ok(saved)
    }
}
