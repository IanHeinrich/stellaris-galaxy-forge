//! `.sav` container I/O: a zip with two deflated members, `gamestate` then `meta`.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Cursor, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use ts_rs::TS;
use zip::read::ZipFile;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use crate::backup;
use crate::cst::{self, CstError, Node};
use crate::keys;
use crate::lexer;
use crate::message::Message;
use crate::paths::folder_of;
use crate::projections::galaxy::FlagRef;
use crate::projections::read;
use crate::scan::{self, ScanError, Value};

/// How often write progress is reported, in bytes.
const STEP: usize = 1 << 20;

/// The share of the progress a write reports for writing; reading the file back takes the
/// rest.
const WRITE_SHARE: f64 = 0.75;

/// The progress reported once the file is read back, before the format's check.
const READ_BACK_END: f64 = 0.95;

/// Cap on the buffer a member's declared size preallocates, so a forged zip header can't
/// demand a huge allocation.
const PREALLOC_CAP: usize = 512 << 20;

/// The sink a writer body pours the document's pieces into.
type Sink<'w> = dyn FnMut(&mut dyn Write) -> Result<(), Error> + 'w;

/// The most bytes [`read_galaxy_settings`] collects of the `galaxy` block, whose tree takes
/// many times its size. The largest seen holds 140 KB.
const GALAXY_BLOCK_LIMIT: usize = 16 << 20;

/// The most bytes each member of a `.sav` may inflate to. Deflate packs a thousand bytes into
/// one, so a small crafted file could otherwise inflate to more than the memory holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnpackLimits {
    pub gamestate: u64,
    pub meta: u64,
}

impl Default for UnpackLimits {
    /// Far above any real save: the largest seen holds 272 MB of `gamestate` and 4 KB of `meta`.
    fn default() -> Self {
        Self {
            gamestate: 2 << 30,
            meta: 16 << 20,
        }
    }
}

/// The two members of a `.sav`, inflated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawSave {
    pub gamestate: Vec<u8>,
    pub meta: Vec<u8>,
}

/// The header scalars a save list needs, read from `meta`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaveMeta {
    /// Empire name as written by the game (may be a localisation key).
    pub name: String,
    /// In-game date, `"2206.11.16"`.
    pub date: String,
    /// Game version, `"Pegasus v4.4.6"`.
    pub version: String,
    /// `ironman=yes`, which only an ironman save carries.
    pub ironman: bool,
    /// `meta_planets`.
    pub planets: Option<u32>,
    /// `meta_fleets`.
    pub fleets: Option<u32>,
    /// The first entry of `flag.colors`, the empire's primary colour key.
    pub color: Option<String>,
    /// `version_control_revision`.
    pub version_revision: Option<u32>,
    /// `required_dlcs`, as the game names each.
    pub required_dlcs: Vec<String>,
    /// `player_portrait`, the species portrait key.
    pub portrait: Option<String>,
    pub flag: Option<MetaFlag>,
}

/// The player empire's flag as `meta` states it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MetaFlag {
    pub icon: Option<FlagRef>,
    pub background: Option<FlagRef>,
    /// Every `colors` entry in file order, `"null"` included.
    pub colors: Vec<String>,
    /// `use_map_color=yes`: the entries after the fourth are the map border and fill (4.5).
    pub use_map_color: bool,
}

/// The setup screen a save was started with, from the top-level `galaxy` block; a key an
/// older version does not write is `None`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GalaxySettings {
    pub template: Option<String>,
    pub shape: Option<String>,
    pub num_empires: Option<u32>,
    pub num_advanced_empires: Option<u32>,
    pub num_fallen_empires: Option<u32>,
    pub num_marauder_empires: Option<u32>,
    pub num_nomad_empires: Option<u32>,
    pub habitability: Option<f64>,
    pub primitive: Option<f64>,
    pub resource_abundance: Option<f64>,
    pub num_gateways: Option<u32>,
    pub num_wormhole_pairs: Option<u32>,
    pub num_hyperlanes: Option<f64>,
    pub difficulty: Option<String>,
    /// Whether the AI empires' economic modifiers grow with their difficulty bonus.
    pub difficulty_adjusted_ai_modifiers: Option<bool>,
    pub scaling: Option<String>,
    pub crisis_type: Option<String>,
    /// `crises`, the crisis strength multiplier.
    pub crises: Option<f64>,
    pub mid_game_start: Option<u32>,
    pub end_game_start: Option<u32>,
    /// Years after 2200, as are `mid_game_start` and `end_game_start`.
    pub victory_year: Option<u32>,
    pub cosmic_storm_early_game_spawn_chance_scale: Option<f64>,
    pub cosmic_storm_mid_game_spawn_chance_scale: Option<f64>,
    pub cosmic_storm_late_game_spawn_chance_scale: Option<f64>,
    pub cosmic_storm_early_game_spawn_max_cap: Option<u32>,
    pub cosmic_storm_mid_game_spawn_max_cap: Option<u32>,
    pub cosmic_storm_late_game_spawn_max_cap: Option<u32>,
    pub cosmic_storm_spawn_cooldown_scale: Option<f64>,
    pub cosmic_storm_devastation: Option<f64>,
    pub voidworms_scaling: Option<f64>,
    pub cutholoids_scaling: Option<f64>,
    pub fallen_empire_strength_scale: Option<f64>,
    /// `low`, `normal` or `high`: how aggressive the AI empires are.
    pub aggressiveness: Option<String>,
    pub technology: Option<f64>,
    pub traditions: Option<f64>,
    pub technology_difficulty_scale: Option<String>,
    pub naval_capacity_mult: Option<f64>,
    pub command_limit_galaxy_mult: Option<f64>,
    /// What a 3.x save writes; a 4.x save writes `logistic_ceiling_v2`.
    pub logistic_ceiling: Option<f64>,
    pub logistic_ceiling_v2: Option<f64>,
    pub growth_scale: Option<f64>,
    pub logistics_fleet_upkeep_costs: Option<f64>,
    pub logistics_planet_deficit_costs: Option<f64>,
    pub ideology_reach_scaling: Option<f64>,
    pub ironman: Option<bool>,
    pub core_radius: Option<f64>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    Zip {
        path: PathBuf,
        #[source]
        source: zip::result::ZipError,
    },
    MissingMember {
        path: PathBuf,
        member: &'static str,
    },
    /// `member` inflates past its [`UnpackLimits`], or says it does, or the block read from it
    /// is far larger than the game writes.
    TooLarge {
        path: PathBuf,
        member: &'static str,
    },
    /// The file written beside `path` did not read back as written, or failed the format's
    /// check, so it replaced nothing.
    Unverified {
        path: PathBuf,
        detail: Message,
    },
    Meta(#[from] ScanError),
    MetaField(&'static str),
    Galaxy {
        path: PathBuf,
        #[source]
        source: CstError,
    },
}

impl Error {
    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::Io { path, source } => Message::new("errors.archive.io")
                .arg("path", path.display().to_string())
                .arg("detail", source.to_string()),
            Self::Zip { path, source } => Message::new("errors.archive.zip")
                .arg("path", path.display().to_string())
                .arg("detail", source.to_string()),
            Self::MissingMember { path, member } => Message::new("errors.archive.missing_member")
                .arg("path", path.display().to_string())
                .arg("member", *member),
            Self::TooLarge { path, .. } => {
                Message::new("errors.archive.too_large").arg("path", path.display().to_string())
            }
            Self::Unverified { path, detail } => Message::new("errors.archive.unverified")
                .arg("path", path.display().to_string())
                .arg("detail", detail),
            Self::Meta(e) => Message::new("errors.archive.meta").arg("error", e.message()),
            Self::MetaField(field) => {
                Message::new("errors.archive.meta_field").arg("field", *field)
            }
            Self::Galaxy { path, source } => Message::new("errors.archive.galaxy")
                .arg("path", path.display().to_string())
                .arg("error", source.message()),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

/// Read and inflate both members of a `.sav`.
pub fn read_sav(path: impl AsRef<Path>) -> Result<RawSave, Error> {
    read_sav_within(path, UnpackLimits::default())
}

/// [`read_sav`], refusing a member that inflates past `limits` with [`Error::TooLarge`].
pub fn read_sav_within(path: impl AsRef<Path>, limits: UnpackLimits) -> Result<RawSave, Error> {
    let path = path.as_ref();
    read_members(&mut open(path)?, path, limits)
}

/// [`read_sav`] on the bytes of the file at `path`, already read.
pub(crate) fn read_sav_bytes(bytes: &[u8], path: &Path) -> Result<RawSave, Error> {
    read_members(&mut open_bytes(bytes, path)?, path, UnpackLimits::default())
}

/// Inflate both members of the `.sav` in `bytes`, the file at `path`, keeping neither: what is
/// read to its end has passed its CRC.
pub(crate) fn check_sav_bytes(bytes: &[u8], path: &Path) -> Result<(), Error> {
    let mut archive = open_bytes(bytes, path)?;
    let limits = UnpackLimits::default();
    for (name, limit) in [("gamestate", limits.gamestate), ("meta", limits.meta)] {
        inflate(&mut archive, path, name, limit, |entry, _| {
            io::copy(entry, &mut io::sink())
        })?;
    }
    Ok(())
}

fn read_members(
    archive: &mut ZipArchive<impl Read + Seek>,
    path: &Path,
    limits: UnpackLimits,
) -> Result<RawSave, Error> {
    let gamestate = read_member(archive, path, "gamestate", limits.gamestate)?;
    let meta = read_member(archive, path, "meta", limits.meta)?;
    Ok(RawSave { gamestate, meta })
}

/// Read only `meta` and parse its header scalars (for listing saves without inflating `gamestate`).
pub fn read_meta_only(path: impl AsRef<Path>) -> Result<SaveMeta, Error> {
    let path = path.as_ref();
    let mut archive = open(path)?;
    let meta = read_member(&mut archive, path, "meta", UnpackLimits::default().meta)?;
    parse_meta(&meta)
}

/// Parse the header scalars from the bytes of a `meta` member.
pub fn parse_meta(meta: &[u8]) -> Result<SaveMeta, Error> {
    let index = scan::scan(meta)?;
    let optional = |key: &str| -> Option<String> {
        match index.section(key).map(|s| &s.value) {
            Some(Value::Scalar(span)) => Some(lexer::scalar_text(span.slice(meta)).into_owned()),
            _ => None,
        }
    };
    let scalar = |key: &'static str| optional(key).ok_or(Error::MetaField(key));
    let flag = meta_flag(meta, &index);
    Ok(SaveMeta {
        name: scalar(keys::meta::NAME)?,
        date: scalar(keys::meta::DATE)?,
        version: scalar(keys::meta::VERSION)?,
        ironman: optional(keys::meta::IRONMAN).is_some_and(|v| v == "yes"),
        planets: optional(keys::meta::META_PLANETS).and_then(|v| v.parse().ok()),
        fleets: optional(keys::meta::META_FLEETS).and_then(|v| v.parse().ok()),
        color: flag.as_ref().and_then(|f| f.colors.first().cloned()),
        version_revision: optional(keys::VERSION_CONTROL_REVISION).and_then(|v| v.parse().ok()),
        required_dlcs: block(meta, &index, keys::REQUIRED_DLCS)
            .map(|dlcs| items(&dlcs, meta))
            .unwrap_or_default(),
        portrait: optional(keys::meta::PLAYER_PORTRAIT),
        flag,
    })
}

/// The top-level block `key={ … }` re-read as a tree: its list items are bare, which the
/// span index does not record.
fn block(meta: &[u8], index: &scan::Index, key: &str) -> Option<Node> {
    let Value::Block { open, close } = index.section(key)?.value else {
        return None;
    };
    cst::parse(&meta[open..=close], open)
        .ok()?
        .into_first_child()
}

/// The bare scalar items of a list block, in file order.
fn items(list: &Node, src: &[u8]) -> Vec<String> {
    list.children()
        .iter()
        .filter(|c| c.key.is_none())
        .filter_map(|c| c.scalar_str(src))
        .map(str::to_owned)
        .collect()
}

fn meta_flag(meta: &[u8], index: &scan::Index) -> Option<MetaFlag> {
    let flag = block(meta, index, keys::FLAG)?;
    let layer = |key| {
        let layer = flag.find(key, meta)?;
        Some(FlagRef {
            category: read::scalar(layer, keys::CATEGORY, meta)?.to_owned(),
            file: read::scalar(layer, keys::FILE, meta)?.to_owned(),
        })
    };
    Some(MetaFlag {
        icon: layer(keys::ICON),
        background: layer(keys::BACKGROUND),
        colors: flag
            .find(keys::COLORS, meta)
            .map(|colors| items(colors, meta))
            .unwrap_or_default(),
        use_map_color: read::scalar(&flag, keys::USE_MAP_COLOR, meta) == Some("yes"),
    })
}

/// The setup screen `path` was started with, inflating `gamestate` only as far as the end
/// of its top-level `galaxy` block; all `None` when the save holds none.
pub fn read_galaxy_settings(path: impl AsRef<Path>) -> Result<GalaxySettings, Error> {
    read_galaxy_settings_within(path, UnpackLimits::default())
}

/// [`read_galaxy_settings`], refusing with [`Error::TooLarge`] a `gamestate` that inflates past
/// `limits` by the time the block is found.
pub fn read_galaxy_settings_within(
    path: impl AsRef<Path>,
    limits: UnpackLimits,
) -> Result<GalaxySettings, Error> {
    let path = path.as_ref();
    let block = inflate(
        &mut open(path)?,
        path,
        "gamestate",
        limits.gamestate,
        |entry, _| top_level_block(entry, keys::GALAXY.as_bytes()),
    )?;
    let Some(block) = block else {
        return Ok(GalaxySettings::default());
    };
    let root = cst::parse(&block, 0).map_err(|source| Error::Galaxy {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(root
        .children()
        .first()
        .map(|galaxy| galaxy_settings(galaxy, &block))
        .unwrap_or_default())
}

/// The settings off `galaxy`, a parsed top-level `galaxy` block.
pub(crate) fn galaxy_settings(galaxy: &Node, src: &[u8]) -> GalaxySettings {
    let text = |key| read::scalar(galaxy, key, src).map(str::to_owned);
    let number = |key| read::scalar(galaxy, key, src)?.parse().ok();
    let count = |key| read::scalar_u32(galaxy, key, src);
    let flag = |key| match read::scalar(galaxy, key, src)? {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    };
    GalaxySettings {
        template: text(keys::TEMPLATE),
        shape: text(keys::SHAPE),
        num_empires: count(keys::NUM_EMPIRES),
        num_advanced_empires: count(keys::NUM_ADVANCED_EMPIRES),
        num_fallen_empires: count(keys::NUM_FALLEN_EMPIRES),
        num_marauder_empires: count(keys::NUM_MARAUDER_EMPIRES),
        num_nomad_empires: count(keys::NUM_NOMAD_EMPIRES),
        habitability: number(keys::HABITABILITY),
        primitive: number(keys::PRIMITIVE),
        resource_abundance: number(keys::RESOURCE_ABUNDANCE),
        num_gateways: count(keys::NUM_GATEWAYS),
        num_wormhole_pairs: count(keys::NUM_WORMHOLE_PAIRS),
        num_hyperlanes: number(keys::NUM_HYPERLANES),
        difficulty: text(keys::DIFFICULTY),
        difficulty_adjusted_ai_modifiers: flag(keys::DIFFICULTY_ADJUSTED_AI_MODIFIERS),
        scaling: text(keys::SCALING),
        crisis_type: text(keys::CRISIS_TYPE),
        crises: number(keys::CRISES),
        mid_game_start: count(keys::MID_GAME_START),
        end_game_start: count(keys::END_GAME_START),
        victory_year: count(keys::VICTORY_YEAR),
        cosmic_storm_early_game_spawn_chance_scale: number(
            keys::COSMIC_STORM_EARLY_GAME_SPAWN_CHANCE_SCALE,
        ),
        cosmic_storm_mid_game_spawn_chance_scale: number(
            keys::COSMIC_STORM_MID_GAME_SPAWN_CHANCE_SCALE,
        ),
        cosmic_storm_late_game_spawn_chance_scale: number(
            keys::COSMIC_STORM_LATE_GAME_SPAWN_CHANCE_SCALE,
        ),
        cosmic_storm_early_game_spawn_max_cap: count(keys::COSMIC_STORM_EARLY_GAME_SPAWN_MAX_CAP),
        cosmic_storm_mid_game_spawn_max_cap: count(keys::COSMIC_STORM_MID_GAME_SPAWN_MAX_CAP),
        cosmic_storm_late_game_spawn_max_cap: count(keys::COSMIC_STORM_LATE_GAME_SPAWN_MAX_CAP),
        cosmic_storm_spawn_cooldown_scale: number(keys::COSMIC_STORM_SPAWN_COOLDOWN_SCALE),
        cosmic_storm_devastation: number(keys::COSMIC_STORM_DEVASTATION),
        voidworms_scaling: number(keys::VOIDWORMS_SCALING),
        cutholoids_scaling: number(keys::CUTHOLOIDS_SCALING),
        fallen_empire_strength_scale: number(keys::FALLEN_EMPIRE_STRENGTH_SCALE),
        aggressiveness: text(keys::AGGRESSIVENESS),
        technology: number(keys::TECHNOLOGY),
        traditions: number(keys::TRADITIONS),
        technology_difficulty_scale: text(keys::TECHNOLOGY_DIFFICULTY_SCALE),
        naval_capacity_mult: number(keys::NAVAL_CAPACITY_MULT),
        command_limit_galaxy_mult: number(keys::COMMAND_LIMIT_GALAXY_MULT),
        logistic_ceiling: number(keys::LOGISTIC_CEILING),
        logistic_ceiling_v2: number(keys::LOGISTIC_CEILING_V2),
        growth_scale: number(keys::GROWTH_SCALE),
        logistics_fleet_upkeep_costs: number(keys::LOGISTICS_FLEET_UPKEEP_COSTS),
        logistics_planet_deficit_costs: number(keys::LOGISTICS_PLANET_DEFICIT_COSTS),
        ideology_reach_scaling: number(keys::IDEOLOGY_REACH_SCALING),
        ironman: read::scalar(galaxy, keys::IRONMAN, src).map(|v| v == "yes"),
        core_radius: number(keys::CORE_RADIUS),
    }
}

/// How far a depth-0 statement has got towards `key={`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    Nothing,
    Key,
    KeyEq,
}

/// The first depth-0 `key={ … }` in `reader`'s text, braces included, reading no further
/// than its closing brace; `None` when the text ends without one. Braces inside quotes do
/// not count. A block past [`GALAXY_BLOCK_LIMIT`] fails as [`io::ErrorKind::FileTooLarge`].
fn top_level_block(mut reader: impl Read, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
    let mut buf = vec![0u8; 1 << 16];
    let mut depth = 0usize;
    let mut quoted = false;
    // Whether the last byte read was a backslash that escapes the next one.
    let mut escaping = false;
    let mut word: Vec<u8> = Vec::with_capacity(key.len() + 1);
    let mut seen = Seen::Nothing;
    let mut block: Option<Vec<u8>> = None;
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => return Ok(None),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let chunk = &buf[..n];
        let mut kept_from = 0;
        let mut i = 0;
        while i < n {
            if escaping {
                escaping = false;
                i += 1;
                continue;
            }
            if quoted {
                let Some(at) = memchr::memchr2(b'"', b'\\', &chunk[i..]) else {
                    break;
                };
                i += at;
                escaping = chunk[i] == b'\\';
                quoted = escaping;
                i += 1;
                continue;
            }
            if depth > 0 {
                let Some(at) = memchr::memchr3(b'{', b'}', b'"', &chunk[i..]) else {
                    break;
                };
                i += at;
                match chunk[i] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => quoted = true,
                }
                i += 1;
                if depth == 0
                    && let Some(block) = block.as_mut()
                {
                    block.extend_from_slice(&chunk[kept_from..i]);
                    return Ok(Some(std::mem::take(block)));
                }
                continue;
            }
            let b = chunk[i];
            i += 1;
            if !scan::is_separator(b) {
                if word.len() <= key.len() {
                    word.push(b);
                }
                continue;
            }
            if !word.is_empty() {
                seen = if word == key {
                    Seen::Key
                } else {
                    Seen::Nothing
                };
                word.clear();
            }
            seen = match (b, seen) {
                (b'=', Seen::Key) => Seen::KeyEq,
                (b'{', Seen::KeyEq) => {
                    block = Some(Vec::new());
                    kept_from = i - 1;
                    depth = 1;
                    Seen::Nothing
                }
                (b'{', _) => {
                    depth = 1;
                    Seen::Nothing
                }
                (b'"', _) => {
                    quoted = true;
                    Seen::Nothing
                }
                (b'=' | b'}', _) => Seen::Nothing,
                _ => seen,
            };
        }
        if let Some(block) = block.as_mut() {
            block.extend_from_slice(&chunk[kept_from..]);
            if block.len() > GALAXY_BLOCK_LIMIT {
                return Err(io::ErrorKind::FileTooLarge.into());
            }
        }
    }
}

/// [`write_sav_with`] with no progress, checking only that the file reads back as written.
pub fn write_sav<'a>(
    path: impl AsRef<Path>,
    pieces: impl Iterator<Item = &'a [u8]>,
    meta: &[u8],
) -> Result<Option<PathBuf>, Error> {
    write_sav_with(path, pieces, meta, None, |_, _| Ok(()), |_| {})
}

/// Write a `.sav` from `pieces` (concatenated into `gamestate`) and `meta`.
///
/// The archive is built in a temp file beside `path` and read back from disk: both members
/// must inflate to exactly the bytes meant, and `check` must pass the `gamestate` and `meta`
/// read back. Only then is a file already at `path` copied to
/// `<file name>.bak-YYYYmmdd-HHMMSS` and replaced by the temp file in one step. Making room for
/// that backup leaves the one at `spare`. Returns the new backup's path.
///
/// `progress` gets the fraction done about once per megabyte, writing taking the first three
/// quarters and reading back most of the rest, then `1.0` once the file is in place.
pub fn write_sav_with<'a>(
    path: impl AsRef<Path>,
    pieces: impl Iterator<Item = &'a [u8]>,
    meta: &[u8],
    spare: Option<&Path>,
    check: impl FnOnce(&[u8], &[u8]) -> Result<(), Message>,
    progress: impl FnMut(f64),
) -> Result<Option<PathBuf>, Error> {
    let path = path.as_ref();
    let body = |file: &File, gamestate: &mut Sink<'_>| {
        let mut zip = ZipWriter::new(BufWriter::new(file));
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .last_modified_time(DateTime::default());
        zip.start_file("gamestate", options)
            .map_err(|source| zip_err(path, source))?;
        gamestate(&mut zip)?;
        zip.start_file("meta", options)
            .map_err(|source| zip_err(path, source))?;
        zip.write_all(meta).map_err(|source| io_err(path, source))?;
        let mut out = zip.finish().map_err(|source| zip_err(path, source))?;
        out.flush().map_err(|source| io_err(path, source))
    };
    let verify = |file: File, pieces: &[&[u8]], progress: &mut dyn FnMut(f64)| {
        let said = |source: zip::result::ZipError| Message::text(source.to_string());
        let mut zip = ZipArchive::new(BufReader::new(file)).map_err(said)?;
        let gamestate = read_back(zip.by_name("gamestate").map_err(said)?, pieces, progress)?;
        let written_meta = read_back(zip.by_name("meta").map_err(said)?, &[meta], &mut |_| {})?;
        check(&gamestate, &written_meta)
    };
    streamed(path, pieces, spare.as_slice(), progress, body, verify)
}

/// Write a scenario script from `pieces` as plain text.
///
/// The text is built in a temp file beside `path`, read back, and put in place under the
/// same rule as [`write_sav_with`], `spare` with it, `check` taking the text read back.
/// Returns the backup path.
pub fn write_text_with<'a>(
    path: impl AsRef<Path>,
    pieces: impl Iterator<Item = &'a [u8]>,
    spare: Option<&Path>,
    check: impl FnOnce(&[u8]) -> Result<(), Message>,
    progress: impl FnMut(f64),
) -> Result<Option<PathBuf>, Error> {
    let path = path.as_ref();
    let body = |file: &File, text: &mut Sink<'_>| {
        let mut out = BufWriter::new(file);
        text(&mut out)?;
        out.flush().map_err(|source| io_err(path, source))
    };
    let verify = |file: File, pieces: &[&[u8]], progress: &mut dyn FnMut(f64)| {
        check(&read_back(file, pieces, progress)?)
    };
    streamed(path, pieces, spare.as_slice(), progress, body, verify)
}

/// Write `bytes` to `path` as they are, under the same rule as [`write_sav_with`]: what is read
/// back must be `bytes`, and making room for the new backup leaves those in `spare`.
pub(crate) fn write_bytes_with(
    path: &Path,
    bytes: &[u8],
    spare: &[&Path],
    progress: impl FnMut(f64),
) -> Result<Option<PathBuf>, Error> {
    let body = |mut file: &File, contents: &mut Sink<'_>| contents(&mut file);
    let verify = |file: File, pieces: &[&[u8]], progress: &mut dyn FnMut(f64)| {
        read_back(file, pieces, progress).map(drop)
    };
    let pieces = std::iter::once(bytes);
    streamed(path, pieces, spare, progress, body, verify)
}

/// Build the file in a temp file beside `path`, read it back with `verify`, and only then
/// put it in place under the backup rule, `spare` as [`persist`] takes it. `body` wraps the
/// temp file in whatever the format needs and calls the sink it is handed to pour `pieces`
/// in; `verify` reads the temp file reopened from disk and says what is wrong with it. A file
/// that fails replaces nothing and is deleted.
fn streamed<'a>(
    path: &Path,
    pieces: impl Iterator<Item = &'a [u8]>,
    spare: &[&Path],
    mut progress: impl FnMut(f64),
    body: impl FnOnce(&File, &mut Sink<'_>) -> Result<(), Error>,
    verify: impl FnOnce(File, &[&[u8]], &mut dyn FnMut(f64)) -> Result<(), Message>,
) -> Result<Option<PathBuf>, Error> {
    let pieces: Vec<&[u8]> = pieces.collect();
    let total: usize = pieces.iter().map(|p| p.len()).sum();
    let tmp = temp_beside(path)?;
    let mut written = 0usize;
    let mut reported = 0usize;
    let mut pour = |out: &mut dyn Write| -> Result<(), Error> {
        for chunk in pieces.iter().flat_map(|piece| piece.chunks(STEP)) {
            out.write_all(chunk)
                .map_err(|source| io_err(path, source))?;
            written += chunk.len();
            if written - reported >= STEP {
                reported = written;
                progress(written as f64 / total as f64 * WRITE_SHARE);
            }
        }
        Ok(())
    };
    body(tmp.as_file(), &mut pour)?;
    // Durable before the replace, so a crash can't leave a truncated file at the save's name.
    tmp.as_file()
        .sync_all()
        .map_err(|source| io_err(path, source))?;
    progress(WRITE_SHARE);
    let written = tmp.reopen().map_err(|source| io_err(path, source))?;
    let mut reading = |f: f64| {
        progress(WRITE_SHARE + f.min(1.0) * (READ_BACK_END - WRITE_SHARE));
    };
    verify(written, &pieces, &mut reading).map_err(|detail| Error::Unverified {
        path: path.to_path_buf(),
        detail,
    })?;
    let backup = persist(path, tmp, spare)?;
    progress(1.0);
    Ok(backup)
}

/// `from` read to its end, refused as soon as it strays from `pieces` one after another.
/// Reading a zip member to its end checks its CRC. `progress` gets the fraction read.
fn read_back(
    mut from: impl Read,
    pieces: &[&[u8]],
    progress: &mut dyn FnMut(f64),
) -> Result<Vec<u8>, Message> {
    let total: usize = pieces.iter().map(|p| p.len()).sum();
    let mut expected = Expected { pieces, at: 0 };
    let mut bytes = Vec::with_capacity(total);
    loop {
        let start = bytes.len();
        let n = (&mut from)
            .take(STEP as u64)
            .read_to_end(&mut bytes)
            .map_err(|source| Message::text(source.to_string()))?;
        if n == 0 {
            break;
        }
        if !expected.next_is(&bytes[start..]) {
            return Err(Message::new("errors.archive.read_back"));
        }
        progress(bytes.len() as f64 / total.max(1) as f64);
    }
    if !expected.is_done() {
        return Err(Message::new("errors.archive.read_back"));
    }
    Ok(bytes)
}

/// The bytes a file should hold, as the pieces still to be matched and how far into the
/// first of them the match has got.
struct Expected<'p> {
    pieces: &'p [&'p [u8]],
    at: usize,
}

impl Expected<'_> {
    /// Match `chunk` against the bytes that come next.
    fn next_is(&mut self, mut chunk: &[u8]) -> bool {
        while !chunk.is_empty() {
            self.skip_matched();
            let Some(piece) = self.pieces.first() else {
                return false;
            };
            let n = (piece.len() - self.at).min(chunk.len());
            if piece[self.at..self.at + n] != chunk[..n] {
                return false;
            }
            self.at += n;
            chunk = &chunk[n..];
        }
        true
    }

    fn is_done(&mut self) -> bool {
        self.skip_matched();
        self.pieces.is_empty()
    }

    fn skip_matched(&mut self) {
        while let Some(piece) = self.pieces.first()
            && self.at == piece.len()
        {
            self.pieces = &self.pieces[1..];
            self.at = 0;
        }
    }
}

fn temp_beside(path: &Path) -> Result<NamedTempFile, Error> {
    NamedTempFile::new_in(folder_of(path)).map_err(|source| io_err(path, source))
}

/// Copy any file at `path` to a backup, then move `tmp` over it in one step, so `path`
/// holds the old file or the new one whatever fails. A `tmp` that already matches the file
/// byte for byte is dropped instead, leaving the file untouched. The backups are then pruned,
/// all but the new one and those in `spare`.
fn persist(path: &Path, tmp: NamedTempFile, spare: &[&Path]) -> Result<Option<PathBuf>, Error> {
    // Not `exists()`, which also says no to a file the system will not give the details of.
    let exists = path.try_exists().map_err(|source| io_err(path, source))?;
    if exists && same_bytes(path, &tmp).unwrap_or(false) {
        return Ok(None);
    }
    let backup = if exists {
        Some(back_up(path).map_err(|source| io_err(path, source))?)
    } else {
        None
    };
    if let Err(e) = tmp.persist(path) {
        if let Some(backup) = &backup {
            let _ = fs::remove_file(backup);
        }
        return Err(io_err(path, e.error));
    }
    sync_folder(path);
    if let Some(made) = &backup {
        let spared = [spare, &[made.as_path()]].concat();
        backup::prune(path, &spared);
    }
    Ok(backup)
}

/// Copy `from` to a new backup beside it, with `from`'s modified time. A copy rather than a
/// hard link, because a synced folder may upload a link as the same file.
fn back_up(from: &Path) -> io::Result<PathBuf> {
    let mut source = File::open(from)?;
    let modified = source.metadata().and_then(|m| m.modified()).ok();
    back_up_from(from, &mut source, modified)
}

/// [`back_up`], reading the bytes of `from` from `source`. The copy is whole and on disk before
/// it takes a backup's name, because a crash part way would leave a cut-off file that is kept
/// as the original for good.
fn back_up_from(
    from: &Path,
    source: &mut impl Read,
    modified: Option<SystemTime>,
) -> io::Result<PathBuf> {
    let mut copy = NamedTempFile::new_in(folder_of(from))?;
    copy_into(source, modified, copy.as_file())?;
    loop {
        let to = backup::path_for(from);
        // Another writer may take the name between the check and the rename.
        match copy.persist_noclobber(&to) {
            Ok(_) => return Ok(to),
            Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => copy = e.file,
            Err(e) => return Err(e.error),
        }
    }
}

fn copy_into(source: &mut impl Read, modified: Option<SystemTime>, copy: &File) -> io::Result<()> {
    let mut out = BufWriter::with_capacity(STEP, copy);
    io::copy(source, &mut out)?;
    out.flush()?;
    if let Some(modified) = modified {
        let _ = copy.set_modified(modified);
    }
    copy.sync_all()
}

/// Flush the folder entry the replace changed, as unix needs for the rename to survive a
/// crash; best effort.
#[cfg(unix)]
fn sync_folder(path: &Path) {
    if let Ok(folder) = File::open(folder_of(path)) {
        let _ = folder.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_folder(_path: &Path) {}

fn same_bytes(path: &Path, tmp: &NamedTempFile) -> io::Result<bool> {
    let mut existing = File::open(path)?;
    let mut fresh = tmp.reopen()?;
    if existing.metadata()?.len() != fresh.metadata()?.len() {
        return Ok(false);
    }
    let mut left = vec![0u8; STEP];
    let mut right = vec![0u8; STEP];
    loop {
        let n = existing.read(&mut left)?;
        if n == 0 {
            return Ok(true);
        }
        fresh.read_exact(&mut right[..n])?;
        if left[..n] != right[..n] {
            return Ok(false);
        }
    }
}

fn open(path: &Path) -> Result<ZipArchive<BufReader<File>>, Error> {
    let file = File::open(path).map_err(|source| io_err(path, source))?;
    ZipArchive::new(BufReader::new(file)).map_err(|source| zip_err(path, source))
}

fn open_bytes<'b>(bytes: &'b [u8], path: &Path) -> Result<ZipArchive<Cursor<&'b [u8]>>, Error> {
    ZipArchive::new(Cursor::new(bytes)).map_err(|source| zip_err(path, source))
}

fn member<'a, R: Read + Seek>(
    archive: &'a mut ZipArchive<R>,
    path: &Path,
    member: &'static str,
) -> Result<ZipFile<'a, R>, Error> {
    match archive.by_name(member) {
        Ok(entry) => Ok(entry),
        Err(zip::result::ZipError::FileNotFound) => Err(Error::MissingMember {
            path: path.to_path_buf(),
            member,
        }),
        Err(source) => Err(zip_err(path, source)),
    }
}

fn read_member(
    archive: &mut ZipArchive<impl Read + Seek>,
    path: &Path,
    name: &'static str,
    limit: u64,
) -> Result<Vec<u8>, Error> {
    inflate(archive, path, name, limit, |entry, size| {
        let cap = usize::try_from(size).unwrap_or(0).min(PREALLOC_CAP);
        let mut buf = Vec::with_capacity(cap);
        entry.read_to_end(&mut buf)?;
        Ok(buf)
    })
}

/// What `read` makes of the inflated member `name`, given its declared size, refused once it
/// has read past `limit` or fails as [`io::ErrorKind::FileTooLarge`]. The declared size can
/// lie, so it only refuses early.
fn inflate<T>(
    archive: &mut ZipArchive<impl Read + Seek>,
    path: &Path,
    name: &'static str,
    limit: u64,
    read: impl FnOnce(&mut dyn Read, u64) -> io::Result<T>,
) -> Result<T, Error> {
    let too_large = || Error::TooLarge {
        path: path.to_path_buf(),
        member: name,
    };
    let entry = member(archive, path, name)?;
    let declared = entry.size();
    if declared > limit {
        return Err(too_large());
    }
    let mut entry = entry.take(limit + 1);
    let made = read(&mut entry, declared);
    if entry.limit() == 0 {
        return Err(too_large());
    }
    made.map_err(|source| match source.kind() {
        io::ErrorKind::FileTooLarge => too_large(),
        _ => io_err(path, source),
    })
}

fn io_err(path: &Path, source: io::Error) -> Error {
    Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn zip_err(path: &Path, source: zip::result::ZipError) -> Error {
    Error::Zip {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{self, Read};
    use std::path::Path;

    use super::{back_up, back_up_from, top_level_block};

    /// Hands out one byte per read, so every state crosses a chunk boundary.
    struct Trickle<'a>(&'a [u8]);

    impl Read for Trickle<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let Some((&first, rest)) = self.0.split_first() else {
                return Ok(0);
            };
            buf[0] = first;
            self.0 = rest;
            Ok(1)
        }
    }

    fn galaxy(text: &str) -> Option<String> {
        let whole = top_level_block(text.as_bytes(), b"galaxy").unwrap();
        let trickled = top_level_block(Trickle(text.as_bytes()), b"galaxy").unwrap();
        assert_eq!(whole, trickled, "{text}");
        whole.map(|block| String::from_utf8(block).unwrap())
    }

    #[test]
    fn the_block_is_found_past_quoted_braces_stray_braces_and_nested_keys() {
        let found = Some("{ x=1 }".to_owned());
        assert_eq!(galaxy("name=\"{galaxy={\" galaxy={ x=1 }"), found);
        assert_eq!(galaxy("} galaxy={ x=1 } galaxy={ y=2 }"), found);
        assert_eq!(galaxy("other={ galaxy={ y=2 } } galaxy={ x=1 }"), found);
        assert_eq!(galaxy("galaxy_size=1 galaxy={ x=1 }"), found);
        assert_eq!(
            galaxy("galaxy=\n{\n\tname=\"}\" x={ 1 }\n}\nrest={ }"),
            Some("{\n\tname=\"}\" x={ 1 }\n}".to_owned())
        );
        assert_eq!(galaxy(r#"name="12\" {" galaxy={ x=1 }"#), found);
        assert_eq!(
            galaxy(r#"galaxy={ name="12\" }\\" x=1 }"#),
            Some(r#"{ name="12\" }\\" x=1 }"#.to_owned())
        );
        assert_eq!(galaxy("other={ galaxy={ y=2 } }"), None);
        assert_eq!(galaxy("galaxy={ x=1"), None);
    }

    fn names(dir: &Path) -> Vec<String> {
        let entries = fs::read_dir(dir).unwrap();
        entries
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    /// Gives a little, then fails, noting at every read what stands in `dir`.
    struct CutOff<'a> {
        dir: &'a Path,
        left: usize,
        seen: Vec<Vec<String>>,
    }

    impl Read for CutOff<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.seen.push(names(self.dir));
            if self.left == 0 {
                return Err(io::Error::other("cut off"));
            }
            self.left -= 1;
            buf.fill(b'x');
            Ok(buf.len())
        }
    }

    #[test]
    fn a_backup_takes_its_name_only_once_its_copy_is_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        fs::write(&path, b"old").unwrap();
        let mut source = CutOff {
            dir: dir.path(),
            left: 2,
            seen: Vec::new(),
        };

        back_up_from(&path, &mut source, None).expect_err("the copy is cut off");

        assert_eq!(source.seen.len(), 3);
        for seen in &source.seen {
            let copy: Vec<_> = seen.iter().filter(|name| *name != "game.sav").collect();
            assert_eq!(copy.len(), 1, "{seen:?}");
            assert!(
                !copy[0].contains(".bak-") && !copy[0].ends_with(".sav"),
                "a crash here leaves {copy:?}"
            );
        }
        assert_eq!(names(dir.path()), ["game.sav"]);

        let made = back_up(&path).expect("back up");
        assert_eq!(fs::read(made).unwrap(), b"old");
        assert_eq!(names(dir.path()).len(), 2);
    }
}
