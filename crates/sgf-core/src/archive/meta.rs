//! The `meta` member: the header scalars a save list shows.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::read::{open, read_member};
use super::{Error, UnpackLimits};
use crate::cst::{self, Node};
use crate::keys;
use crate::lexer;
use crate::projections::galaxy::FlagRef;
use crate::projections::read;
use crate::scan::{self, Value};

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
