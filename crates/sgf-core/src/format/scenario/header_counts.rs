//! The empire counts a Paint a Galaxy header carries, sized by the seats the map holds
//! the way the app's `generate_galaxy_txt.ts` sizes them: `S` seats of which `R` are
//! held for one empire (a 1st Player seat, a reserved seat or Sol) leave `S - R - 1`
//! seats any empire may take, the `1` the player's own seat. It is already among the
//! `R` when the map has a 1st Player seat, which the host takes, or when the player's
//! marker is on a reserved or Sol seat. The defaults are shares of `S - 1`. The fallen empire counts
//! follow the zones the same way: one fallen empire per zone, up to the six kinds the
//! mod knows. The marauder counts follow the clan homes: each home spawns its clan
//! whatever the setting, and the game rolls up to [`CLANS`] more into systems left
//! without an initializer.

use crate::keys::scenario as keys;
use crate::projections::galaxy::marauder::CLANS;
use crate::projections::galaxy::{Galaxy, GameSetup, PaintSpawnKind, SpawnScript, SystemNode};

/// The nine keys [`empire_counts`] writes, in the order it lists them.
pub(crate) const KEYS: [&str; 9] = [
    keys::NUM_EMPIRES,
    keys::NUM_EMPIRE_DEFAULT,
    keys::ADVANCED_EMPIRE_DEFAULT,
    keys::NOMAD_EMPIRE_DEFAULT,
    keys::NOMAD_EMPIRE_MAX,
    keys::FALLEN_EMPIRE_MAX,
    keys::FALLEN_EMPIRE_DEFAULT,
    keys::MARAUDER_EMPIRE_DEFAULT,
    keys::MARAUDER_EMPIRE_MAX,
];

/// The most fallen empires the mod can seat: it knows six kinds.
pub(crate) const MOST_FALLEN_EMPIRES: u32 = 6;

/// A map's seats, how many are held for one empire, and whether the player's seat is
/// one of those.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeatCounts {
    pub seats: u32,
    pub reserved: u32,
    /// The map has a 1st Player seat, or the player's marker is on a Sol or reserved
    /// seat, so `reserved` already counts the player's seat.
    pub player_on_reserved: bool,
}

impl SeatCounts {
    /// `seats` seats with `scripts`: how many are held for one empire, and whether the
    /// player's is one.
    pub fn from_scripts<'a>(
        seats: u32,
        scripts: impl IntoIterator<Item = &'a SpawnScript>,
    ) -> Self {
        let mut reserved = 0;
        let mut player_on_reserved = false;
        for script in scripts {
            if is_reserved_script(script) {
                reserved += 1;
                player_on_reserved |= holds_player(script) || is_first_player(script);
            }
        }
        Self {
            seats,
            reserved,
            player_on_reserved,
        }
    }

    /// The seats among `systems`, each given as its script and its plain weight.
    pub(crate) fn among<'a>(
        systems: impl IntoIterator<Item = (Option<&'a SpawnScript>, Option<f64>)>,
    ) -> Self {
        let scripts: Vec<Option<&SpawnScript>> = systems
            .into_iter()
            .filter(|&(script, weight)| is_seated(script, weight))
            .map(|(script, _)| script)
            .collect();
        Self::from_scripts(crate::as_u32(scripts.len()), scripts.into_iter().flatten())
    }

    /// The most empires the seats hold: all but the player's.
    pub fn most(self) -> u32 {
        self.seats.saturating_sub(1)
    }

    /// The seats any empire may take: less the reserved ones and the player's, counted once.
    pub fn safe(self) -> u32 {
        let player = if self.player_on_reserved { 0 } else { 1 };
        self.seats
            .saturating_sub(self.reserved)
            .saturating_sub(player)
    }
}

/// The header values for `seats`, `zones` fallen empire zones and `clans` marauder clan
/// homes, each as the raw text right of `=`.
pub fn empire_counts(seats: SeatCounts, zones: u32, clans: u32) -> Vec<(&'static str, String)> {
    let fallen = fallen_count(zones).to_string();
    let marauders = clans.to_string();
    let mut entries = seat_entries(seats);
    entries.push((keys::FALLEN_EMPIRE_MAX, fallen.clone()));
    entries.push((keys::FALLEN_EMPIRE_DEFAULT, fallen));
    entries.push((keys::MARAUDER_EMPIRE_DEFAULT, marauders.clone()));
    entries.push((keys::MARAUDER_EMPIRE_MAX, marauders));
    entries
}

/// The first five of [`KEYS`], the ones sized by the seats.
pub(crate) fn seat_entries(seats: SeatCounts) -> Vec<(&'static str, String)> {
    let most = seats.most();
    let safe = seats.safe();
    vec![
        (keys::NUM_EMPIRES, format!("{{ min = 0 max = {most} }}")),
        (
            keys::NUM_EMPIRE_DEFAULT,
            safe.min(share(most, 2)).to_string(),
        ),
        (keys::ADVANCED_EMPIRE_DEFAULT, share(most, 8).to_string()),
        (keys::NOMAD_EMPIRE_DEFAULT, share(most, 10).to_string()),
        (keys::NOMAD_EMPIRE_MAX, most.to_string()),
    ]
}

/// `num_empire_default`, `advanced_empire_default` and `nomad_empire_default` as `setup`
/// asked for them, capped to what `seats` hold.
pub(crate) fn setup_defaults(seats: SeatCounts, setup: &GameSetup) -> [u32; 3] {
    let most = seats.most();
    [
        setup.num_empires.min(seats.safe()),
        setup.num_advanced_empires.min(most),
        setup.num_nomad_empires.min(most),
    ]
}

/// How many fallen empires `zones` zones seat: one each, up to the kinds the mod knows.
pub(crate) fn fallen_count(zones: u32) -> u32 {
    zones.min(MOST_FALLEN_EMPIRES)
}

/// The seats `galaxy` holds, the reserved ones and the player's among them.
pub fn seat_counts(galaxy: &Galaxy) -> SeatCounts {
    let systems = galaxy.systems.values();
    SeatCounts::among(systems.map(|s| (s.spawn_script.as_ref(), s.spawn_weight)))
}

/// How many fallen empire zones `galaxy` holds, placed by hand or by the rule.
pub fn zone_count(galaxy: &Galaxy) -> u32 {
    let zones = galaxy
        .systems
        .values()
        .filter(|s| s.fe_zone.is_some())
        .count();
    crate::as_u32(zones)
}

/// A header count the map cannot honour, naming the value the file states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeaderMismatch {
    /// `num_empires.max` is not the seats less one, or `num_empire_default` is more
    /// than the seats any empire may take.
    Empires { allowed: u32 },
    /// `fallen_empire_max` is not the zones the mod can fill (it skips a fallen empire
    /// it finds no zone for, and seats at most six), or `fallen_empire_default` is more
    /// than the zones.
    FallenEmpires { allowed: u32 },
    /// `marauder_empire_max` is below the clan homes the map places (each spawns its
    /// clan whatever the setting) or above the clans the game knows, or
    /// `marauder_empire_default` is above those clans.
    Marauders { allowed: u32 },
}

/// The header's own counts as the file states them, checked against `seats`, `zones`
/// and `clans`; the seats are checked first, then the fallen empires, then the
/// marauders.
pub(crate) fn header_mismatch(
    galaxy: &Galaxy,
    seats: SeatCounts,
    zones: u32,
    clans: u32,
) -> Option<HeaderMismatch> {
    let most = seats.most();
    let safe = seats.safe();
    let count = |key| galaxy.header_count(key);
    let empires = match (
        galaxy.header_block_count(keys::NUM_EMPIRES, keys::MAX),
        count(keys::NUM_EMPIRE_DEFAULT),
    ) {
        (Some(max), _) if max != most => Some(max),
        (_, Some(default)) if default > safe => Some(default),
        _ => None,
    };
    if let Some(allowed) = empires {
        return Some(HeaderMismatch::Empires { allowed });
    }
    let fallen = match (
        count(keys::FALLEN_EMPIRE_MAX),
        count(keys::FALLEN_EMPIRE_DEFAULT),
    ) {
        (Some(max), _) if max != fallen_count(zones) => Some(max),
        (_, Some(default)) if default > zones => Some(default),
        _ => None,
    };
    if let Some(allowed) = fallen {
        return Some(HeaderMismatch::FallenEmpires { allowed });
    }
    let marauders = match (
        count(keys::MARAUDER_EMPIRE_MAX),
        count(keys::MARAUDER_EMPIRE_DEFAULT),
    ) {
        (Some(max), _) if !(clans..=u32::from(CLANS)).contains(&max) => Some(max),
        (_, Some(default)) if default > u32::from(CLANS) => Some(default),
        _ => None,
    };
    marauders.map(|allowed| HeaderMismatch::Marauders { allowed })
}

/// A seat: a system with a scripted Paint a Galaxy seat or a positive plain weight.
pub fn is_seat(system: &SystemNode) -> bool {
    is_seated(system.spawn_script.as_ref(), system.spawn_weight)
}

fn is_seated(script: Option<&SpawnScript>, weight: Option<f64>) -> bool {
    script.is_some() || weight.is_some_and(|w| w > 0.0)
}

/// A script seating one empire: a 1st Player seat, a reserved seat or Sol.
pub(crate) fn is_reserved_script(script: &SpawnScript) -> bool {
    matches!(
        script,
        SpawnScript::PaintAGalaxy {
            kind: PaintSpawnKind::Preferred | PaintSpawnKind::Reserved(_) | PaintSpawnKind::Sol,
            ..
        }
    )
}

fn is_first_player(script: &SpawnScript) -> bool {
    matches!(
        script,
        SpawnScript::PaintAGalaxy {
            kind: PaintSpawnKind::Preferred,
            ..
        }
    )
}

/// A script carrying the player's marker.
pub(crate) fn holds_player(script: &SpawnScript) -> bool {
    let SpawnScript::PaintAGalaxy { player, .. } = script;
    *player
}

/// `round(most / part)`, as the app sizes the advanced and nomad empires.
fn share(most: u32, part: u32) -> u32 {
    (f64::from(most) / f64::from(part)).round() as u32
}

/// The seats, fallen empire zones and marauder clan homes `galaxy` holds, as
/// [`empire_counts`] and [`header_mismatch`] take them.
pub fn for_graph(galaxy: &Galaxy) -> (SeatCounts, u32, u32) {
    (
        seat_counts(galaxy),
        zone_count(galaxy),
        crate::format::scenario::marauder::clan_count(galaxy),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(seats: u32, reserved: u32, player_on_reserved: bool) -> SeatCounts {
        SeatCounts {
            seats,
            reserved,
            player_on_reserved,
        }
    }

    #[test]
    fn the_counts_follow_the_apps_formulas_and_never_go_below_zero() {
        let text = |seats, reserved, zones, clans| -> Vec<String> {
            empire_counts(counts(seats, reserved, false), zones, clans)
                .into_iter()
                .map(|(k, v)| format!("{k} = {v}"))
                .collect()
        };
        assert_eq!(
            text(17, 0, 3, 2),
            [
                "num_empires = { min = 0 max = 16 }",
                "num_empire_default = 8",
                "advanced_empire_default = 2",
                "nomad_empire_default = 2",
                "nomad_empire_max = 16",
                "fallen_empire_max = 3",
                "fallen_empire_default = 3",
                "marauder_empire_default = 2",
                "marauder_empire_max = 2",
            ]
        );
        assert_eq!(
            text(4, 2, 9, 3),
            [
                "num_empires = { min = 0 max = 3 }",
                "num_empire_default = 1",
                "advanced_empire_default = 0",
                "nomad_empire_default = 0",
                "nomad_empire_max = 3",
                "fallen_empire_max = 6",
                "fallen_empire_default = 6",
                "marauder_empire_default = 3",
                "marauder_empire_max = 3",
            ]
        );
        assert_eq!(
            text(0, 0, 0, 0),
            [
                "num_empires = { min = 0 max = 0 }",
                "num_empire_default = 0",
                "advanced_empire_default = 0",
                "nomad_empire_default = 0",
                "nomad_empire_max = 0",
                "fallen_empire_max = 0",
                "fallen_empire_default = 0",
                "marauder_empire_default = 0",
                "marauder_empire_max = 0",
            ]
        );
        assert_eq!(text(1, 5, 0, 0)[1], "num_empire_default = 0");
    }
}
