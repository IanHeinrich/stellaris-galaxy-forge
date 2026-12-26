//! The Vultaum start the precursor examples add and take out, and the session they take it
//! out of; the Baol, Zroni and Jinxon starts, which place something on a planet.
use std::sync::{LazyLock, Mutex};

use sgf_core::ops::{
    Op, PrecursorFlag, PrecursorPlanet, PrecursorScope, PrecursorSite, PrecursorStart,
};
use sgf_core::session::Session;

use super::held;

/// The Vultaum start as the base game's intro, `precursor.1`, leaves it: the S6 spike's
/// in-game diff, written out by hand so no test reads the install.
fn vultaum_start() -> PrecursorStart {
    PrecursorStart {
        country_flags: vec!["vultaum_intro".to_owned()],
        global_flags: Vec::new(),
        event_chains: vec!["vultaum_chain".to_owned()],
        progress_flags: (1..=3).map(|n| format!("vultaum_{n}")).collect(),
        ..PrecursorStart::default()
    }
}

/// [`vultaum_start`] for country 0 of the 4.6 sample, which has no precursor yet.
pub fn add_vultaum() -> Op {
    Op::AddPrecursor {
        country: 0,
        precursor: "precursor_1".to_owned(),
        name: Some("Vultaum".to_owned()),
        body: None,
        start: vultaum_start(),
    }
}

/// [`add_vultaum`] taken out again.
pub fn remove_vultaum() -> Op {
    Op::RemovePrecursor {
        country: 0,
        precursor: "precursor_1".to_owned(),
        name: Some("Vultaum".to_owned()),
        body: None,
        start: vultaum_start(),
    }
}

/// The 4.6 sample with [`add_vultaum`] applied.
pub fn save_4_6_with_added_precursor() -> Session {
    static ADDED: LazyLock<Mutex<Session>> = LazyLock::new(|| {
        let mut session = super::super::open_4_6();
        session.apply(add_vultaum()).expect("add the Vultaum");
        Mutex::new(session)
    });
    held(&ADDED).clone()
}

/// A plain or scope-named flag the start sets on `holder`.
fn placed(holder: PrecursorScope, name: &str, suffix: Option<PrecursorScope>) -> PrecursorFlag {
    PrecursorFlag {
        holder,
        name: name.to_owned(),
        suffix,
    }
}

/// The start of one of the four precursors kept to one empire of a galaxy: `<name>_intro`,
/// the global `<name>_started`, and what `planet` places.
fn once_per_galaxy(name: &str, chosen: &str, planet: PrecursorPlanet) -> PrecursorStart {
    PrecursorStart {
        country_flags: vec![format!("{name}_intro")],
        global_flags: vec![format!("{name}_started")],
        chosen_flags: vec![format!("lost_makers_precursor_{chosen}_selected")],
        planet,
        ..PrecursorStart::default()
    }
}

/// The Baol start as the base game's intro, `ancrel.2000`, leaves it: the S6 spike's
/// in-game diff, written out by hand.
pub fn baol_start() -> PrecursorStart {
    PrecursorStart {
        progress_chains: vec!["baol_chain".to_owned()],
        ..once_per_galaxy(
            "baol",
            "baol_1",
            PrecursorPlanet {
                dig_site: Some(PrecursorSite {
                    site_type: "grunur_digsite_1".to_owned(),
                    difficulty: 2,
                    days: None,
                }),
                flags: vec![placed(
                    PrecursorScope::System,
                    "first_grunur_site",
                    Some(PrecursorScope::Country),
                )],
                ..PrecursorPlanet::default()
            },
        )
    }
}

/// The Zroni start as `ancrel.1` leaves it.
pub fn zroni_start() -> PrecursorStart {
    once_per_galaxy(
        "zroni",
        "zroni_1",
        PrecursorPlanet {
            dig_site: Some(PrecursorSite {
                site_type: "zroni_digsite_1".to_owned(),
                difficulty: 1,
                days: None,
            }),
            deposit: Some("d_zro_deposit_2".to_owned()),
            prevent_anomaly: true,
            flags: vec![
                placed(
                    PrecursorScope::System,
                    "first_zroni_site",
                    Some(PrecursorScope::Country),
                ),
                placed(
                    PrecursorScope::Country,
                    "zroni_arc_chain_",
                    Some(PrecursorScope::Planet),
                ),
            ],
            ..PrecursorPlanet::default()
        },
    )
}

/// The Jinxon start as `cstorms.100` leaves it.
pub fn jinxon_start() -> PrecursorStart {
    PrecursorStart {
        progress_chains: vec!["cs_inetian_chain".to_owned()],
        ..once_per_galaxy(
            "inetian",
            "inetian",
            PrecursorPlanet {
                anomaly: Some("STORMS_PREC_WM_ONE".to_owned()),
                ..PrecursorPlanet::default()
            },
        )
    }
}

/// The adAkkaria start as `cstorms.200` leaves it.
pub fn adakkaria_start() -> PrecursorStart {
    PrecursorStart {
        progress_chains: vec!["cs_adAkkaria_chain".to_owned()],
        ..once_per_galaxy(
            "adakkaria",
            "adakkaria",
            PrecursorPlanet {
                anomaly: Some("STORMS_PREC_ONE".to_owned()),
                ..PrecursorPlanet::default()
            },
        )
    }
}

/// A start as a mod's intro can leave one: a dig site, and flags named for the planet and for
/// its system on each of them and on the country, which no base-game start has.
pub fn scoped_start() -> PrecursorStart {
    let holders = [
        PrecursorScope::Country,
        PrecursorScope::Planet,
        PrecursorScope::System,
    ];
    let named = |holder| {
        [
            placed(holder, "sgf_start_planet_", Some(PrecursorScope::Planet)),
            placed(holder, "sgf_start_system_", Some(PrecursorScope::System)),
        ]
    };
    PrecursorStart {
        country_flags: vec!["sgf_start_intro".to_owned()],
        planet: PrecursorPlanet {
            dig_site: Some(PrecursorSite {
                site_type: "sgf_start_digsite".to_owned(),
                difficulty: 1,
                days: None,
            }),
            flags: holders.into_iter().flat_map(named).collect(),
            ..PrecursorPlanet::default()
        },
        ..PrecursorStart::default()
    }
}

/// The add of `start` for precursor `precursor`, named `name`, to `country`, on `body`.
pub fn add_on(
    country: u32,
    precursor: &str,
    name: &str,
    start: PrecursorStart,
    body: Option<u32>,
) -> Op {
    Op::AddPrecursor {
        country,
        precursor: precursor.to_owned(),
        name: Some(name.to_owned()),
        body,
        start,
    }
}

/// The removal of `start` from `country`, on `body` or the planet the save shows.
pub fn remove_on(
    country: u32,
    precursor: &str,
    name: &str,
    start: PrecursorStart,
    body: Option<u32>,
) -> Op {
    Op::RemovePrecursor {
        country,
        precursor: precursor.to_owned(),
        name: Some(name.to_owned()),
        body,
        start,
    }
}
