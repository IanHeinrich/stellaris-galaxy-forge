//! `common/bypass`: the frame of the map's `GFX_ship_class_small` sheet each
//! kind of bypass draws with (gateway 25, wormhole 12, L-Gate 30 in vanilla), whether a
//! new bypass of the kind is open and whether the kind is a gateway.

use serde::{Deserialize, Serialize};
use sgf_core::format::save::ring_world::GatewayLinks;
use ts_rs::TS;

use crate::install::script::Def;
use crate::registries::megastructures::ADDED_BYPASSES;
use crate::registries::registry::{FromDef, Registry};

pub type Bypasses = Registry<BypassDef>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "BypassView")]
pub struct BypassDef {
    pub key: String,
    /// The frame of the map icon sheet; a negative `icon_frame` means none.
    pub icon_frame: Option<u32>,
    /// `always_active = yes`: a bypass of this kind is open from the moment it is made.
    pub always_active: bool,
    /// `connection_type = scripted_connection`: where a bypass of this kind leads is the
    /// script's to decide, as an L-Gate's is.
    pub scripted_connection: bool,
    /// Where it leads when it is a gateway, a bypass of `connection_type` `any_other` or
    /// `one_to_one` that has to be opened. A wormhole leads to one other as well, but is always
    /// open.
    #[serde(skip)]
    #[ts(skip)]
    pub gateway: Option<GatewayLinks>,
}

impl Registry<BypassDef> {
    /// Whether the editor adds a megastructure that stands for a bypass of `kind`: one of
    /// [`ADDED_BYPASSES`], or a gateway of any other type.
    pub(crate) fn adds(&self, kind: &str) -> bool {
        ADDED_BYPASSES.contains(&kind) || self.get(kind).is_some_and(|def| def.gateway.is_some())
    }
}

impl FromDef for BypassDef {
    const DIR: &'static str = "common/bypass";

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            icon_frame: def
                .scalar("icon_frame")
                .and_then(|s| s.parse::<i64>().ok())
                .filter(|&n| n >= 0)
                .and_then(|n| u32::try_from(n).ok()),
            always_active: def.flag("always_active"),
            scripted_connection: def.scalar("connection_type") == Some("scripted_connection"),
            gateway: match def.scalar("connection_type") {
                Some("any_other") => Some(GatewayLinks::EveryOther),
                Some("one_to_one") if !def.flag("always_active") => Some(GatewayLinks::OneOther),
                _ => None,
            },
        }
    }
}
