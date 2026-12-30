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

use crate::emit::rounded;
use crate::format::save::HABITAT;
use crate::format::save::read::planet_entry::is_habitat_class;
use crate::format::save::ring_world::is_segment;
use crate::format::save::spec_checks::{check_contents, check_ring};
use crate::format::save::system_spec::{
    BeltSpec, BodyKind, BodySpec, PrimaryName, SpecAnomaly, SpecBody, SpecOrbitLine, SystemSpec,
    order,
};
use crate::message::Message;
use crate::ops::rules::{Form, check_name, check_text};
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
/// Of one body, and of the system.
pub(crate) const MAX_FLAGS: usize = 100;
pub(crate) const MAX_ORBIT_LINES: usize = 100;
/// Each body's class, the star class and the layout.
const MAX_MODS: usize = MAX_BODIES + 2;
/// In characters.
const MAX_NAME: usize = 256;

pub(crate) const ANOMALY_CATEGORY: &str = "errors.what.anomaly_category";
pub(crate) const DIG_SITE_TYPE: &str = "errors.what.dig_site_type";
pub(crate) const ORBIT_LINE: &str = "errors.what.orbit_line_orbit";
pub(crate) const INNER_RADIUS: &str = "errors.what.system_inner_radius";

/// Whether two of `items` are the same.
fn shared<T: PartialEq>(items: impl IntoIterator<Item = T>) -> bool {
    let mut seen = Vec::new();
    for item in items {
        if seen.contains(&item) {
            return true;
        }
        seen.push(item);
    }
    false
}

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
/// Of the system's star flags and its bodies' planet flags it holds only those its layout's own
/// script sets: the others are the marks of the events and megastructures of the save it is from.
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
    /// The star flags.
    #[serde(default)]
    pub flags: Vec<String>,
    /// One a body at most.
    #[serde(default)]
    pub anomalies: Vec<SpecAnomaly>,
    /// One a body at most, and none on a star.
    #[serde(default)]
    pub dig_sites: Vec<KeptDigSite>,
    #[serde(default)]
    pub orbit_lines: Vec<SpecOrbitLine>,
    #[serde(default)]
    pub inner_radius: Option<f64>,
}

/// A dig site of `site_type` on a body of the system, however far it was dug: an add starts it
/// from its first chapter, with the difficulty and the wait the install gives.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct KeptDigSite {
    pub body: SpecBody,
    pub site_type: String,
}

/// The flags a layout's own script sets, by name: what `keep_system` keeps of a system's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutFlags {
    pub star: Vec<String>,
    /// Of any of its bodies.
    pub planet: Vec<String>,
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
            flags: self.flags,
            lanes: Vec::new(),
        }
    }

    /// Refuse what the add would refuse wherever the system goes, more than a file may hold, and
    /// what `keep_system` never keeps: a segment of a ring world, a habitat and a dig site on a
    /// star.
    pub(crate) fn check(&self) -> Result<(), OpError> {
        let bodies = self.bodies();
        let too_much = |b: &&BodySpec| {
            b.deposits.len() > MAX_DEPOSITS
                || b.modifiers.len() > MAX_MODIFIERS
                || b.flags.len() > MAX_FLAGS
                || shared(&b.flags)
        };
        if bodies.len() > MAX_BODIES
            || self.belts.len() > MAX_BELTS
            || self.flags.len() > MAX_FLAGS
            || shared(&self.flags)
            || self.orbit_lines.len() > MAX_ORBIT_LINES
            || self.anomalies.len() > MAX_BODIES
            || self.dig_sites.len() > MAX_BODIES
            || shared(self.anomalies.iter().map(|anomaly| anomaly.body))
            || shared(self.dig_sites.iter().map(|site| site.body))
            || bodies.iter().any(too_much)
        {
            return Err(OpError::refused(Message::new(
                "errors.saved_system.too_much",
            )));
        }
        let made = |b: &&BodySpec| {
            is_segment(&b.class)
                || is_habitat_class(&b.class)
                || b.flags.iter().any(|flag| flag == HABITAT)
        };
        let on_star = |site: &KeptDigSite| {
            let star = |b: &BodySpec| b.kind == BodyKind::Star;
            site.body == SpecBody::Star || self.body(site.body).is_some_and(star)
        };
        if bodies.iter().any(made) || self.dig_sites.iter().any(on_star) {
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
        self.check_found()?;
        check_contents(&self.clone().into_spec((0.0, 0.0), false))
    }

    /// Refuse an anomaly, a dig site or an orbit line on a body the system lacks, a key that would
    /// break the save's syntax, and a radius no line or system has.
    fn check_found(&self) -> Result<(), OpError> {
        for anomaly in &self.anomalies {
            check_text(ANOMALY_CATEGORY, &anomaly.category, Form::Bare)?;
        }
        for site in &self.dig_sites {
            check_text(DIG_SITE_TYPE, &site.site_type, Form::Bare)?;
        }
        for line in &self.orbit_lines {
            // As the add writes it, so that none is written as 0.
            check_ring(rounded(line.orbit), ORBIT_LINE)?;
        }
        if let Some(radius) = self.inner_radius {
            check_ring(radius, INNER_RADIUS)?;
        }
        let places = (self.anomalies.iter().map(|anomaly| anomaly.body))
            .chain(self.dig_sites.iter().map(|site| site.body))
            .chain(self.orbit_lines.iter().filter_map(|line| line.around));
        let held: Vec<SpecBody> = self.order().into_iter().map(|(at, _)| at).collect();
        for at in places {
            if !held.contains(&at) {
                return Err(OpError::refused(
                    Message::new("errors.saved_system.no_body").arg("body", at.named()),
                ));
            }
        }
        Ok(())
    }

    /// Its bodies with the place of each, in the order an add lists them.
    pub(crate) fn order(&self) -> Vec<(SpecBody, &BodySpec)> {
        order(&self.star, &self.planets)
    }

    pub fn body(&self, at: SpecBody) -> Option<&BodySpec> {
        let mut bodies = self.order().into_iter();
        bodies.find_map(|(place, body)| (place == at).then_some(body))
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
    /// One on a body left behind.
    Anomaly,
    /// One on a body left behind or on a star.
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
