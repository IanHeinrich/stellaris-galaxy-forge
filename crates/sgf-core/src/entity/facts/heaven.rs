//! How far a save's War in Heaven is, and which fallen empires could fight it.

use crate::archive;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::added::each_row;
use crate::format::save::read::diplomacy::{AWAKENED_FALLEN_EMPIRE, FALLEN_EMPIRE};
use crate::format::save::read::government::block;
use crate::format::save::{event_targets, pending_events};
use crate::keys;
use crate::ops::EventTargetOf;
use crate::projections::galaxy::{GalaxyGraph, Skipped};
use crate::projections::read;
use crate::validate::links::Table;
use crate::views::heaven::{FallenKind, FallenPower, FallenUnfit, HeavenStage, WarInHeaven};

/// What the base game's scripts call the war and what goes with it.
pub struct HeavenScript {
    /// The DLC every event of the war asks for.
    pub dlc: &'static str,
    /// The global flag that a fallen empire has woken.
    pub woken: &'static str,
    /// The global flag that makes the war follow within days, where the game would wait years.
    pub soon: &'static str,
    /// The global flags that the rival has woken and that the war has begun.
    pub rival_woken: &'static str,
    pub begun: &'static str,
    /// The flag of the empire that wakes first and the one of its rival.
    pub first: &'static str,
    pub rival: &'static str,
    /// The event that wakes an empire of each kind first.
    pub wakes_ordinary: &'static str,
    pub wakes_machine: &'static str,
    pub wakes_hive: &'static str,
    /// The event that wakes the rival and the one in which it declares the war.
    pub wakes_rival: &'static str,
    pub declares: &'static str,
    /// The global event target that names the hive that takes the others in.
    pub strongest_hive: &'static str,
    /// The fleet power either needs more than.
    pub least_power: f64,
}

pub const HEAVEN: HeavenScript = HeavenScript {
    dlc: "Leviathans Story Pack",
    woken: "sleepers_awake_happened",
    soon: "war_in_heaven_debug",
    rival_woken: "sleepers_awake_rival_waking",
    begun: "war_in_heaven_started",
    first: "sleepers_awake_first_sleeper",
    rival: "sleepers_awake_ancient_rival",
    wakes_ordinary: "fallen_empires_awakening.3",
    wakes_machine: "fallen_machine_empire.1",
    wakes_hive: "fallen_empires_awakening.10",
    wakes_rival: "war_in_heaven.1",
    declares: "war_in_heaven.3",
    strongest_hive: "strongest_fragment",
    least_power: 60_000.0,
};

const MACHINE: &str = "auth_machine_intelligence";
const HIVE: &str = "auth_hive_mind";

pub(crate) fn of_save(doc: &Document, graph: &GalaxyGraph) -> WarInHeaven {
    let strongest = match event_targets::find(doc, HEAVEN.strongest_hive) {
        Some((_, target)) => match target.target {
            Some(EventTargetOf::Country { country }) => Some(country),
            _ => None,
        },
        None => None,
    };
    let mut fallen = Vec::new();
    let mut waits = false;
    each_row(doc, Table::Country, &mut Skipped::default(), |row, _| {
        if let Some(power) = power(row.id, &row.node, row.src, strongest) {
            fallen.push(power);
            waits |= [HEAVEN.wakes_rival, HEAVEN.declares].iter().any(|event| {
                pending_events::waiting(&row.node, row.src, event)
                    .next()
                    .is_some()
            });
        }
    });
    fallen.sort_by_key(|power: &FallenPower| power.country);
    let on = |name: &str| graph.global_flags.iter().any(|flag| flag.name == name);
    WarInHeaven {
        stage: if on(HEAVEN.begun) {
            HeavenStage::Begun
        } else if waits || on(HEAVEN.rival_woken) {
            HeavenStage::Coming
        } else {
            HeavenStage::None
        },
        dlc: archive::parse_meta(doc.meta())
            .is_ok_and(|meta| meta.required_dlcs.iter().any(|dlc| dlc == HEAVEN.dlc)),
        fallen,
    }
}

/// The fallen empire `row` is, or `None` for any other country.
fn power(country: u32, row: &Node, src: &[u8], strongest: Option<u32>) -> Option<FallenPower> {
    let awake = match read::scalar(row, keys::TYPE, src)? {
        FALLEN_EMPIRE => false,
        AWAKENED_FALLEN_EMPIRE => true,
        _ => return None,
    };
    let authority = block(row, keys::GOVERNMENT, src)
        .and_then(|government| read::scalar(government, keys::AUTHORITY, src));
    let kind = match authority {
        Some(MACHINE) => FallenKind::Machine,
        Some(HIVE) => FallenKind::Hive,
        _ => FallenKind::Ordinary,
    };
    let at_war = block(row, keys::RELATIONS_MANAGER, src)
        .and_then(|manager| block(manager, keys::WARS, src))
        .is_some_and(|wars| !wars.children().is_empty());
    let strength = read::scalar_f64(row, keys::MILITARY_POWER, src).unwrap_or_default();
    let unfit = if kind == FallenKind::Hive && !awake && strongest != Some(country) {
        Some(FallenUnfit::AbsorbedHive)
    } else if at_war {
        Some(FallenUnfit::AtWar)
    } else if strength <= HEAVEN.least_power {
        Some(FallenUnfit::TooWeak)
    } else {
        None
    };
    Some(FallenPower {
        country,
        kind,
        awake,
        unfit,
    })
}
