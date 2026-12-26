//! A pre-FTL country moved to another age and taken out of the galaxy: the diff each writes is
//! snapshotted, it leaves every link in the save standing, and undo writes the original
//! bytes back.

use sgf_core::entity::views::EntityKind;
use sgf_core::entity::{get_government, get_planet_page};
use sgf_core::ops::{
    ClassChange, EmpireFlag, FlagHolder, Op, PlanetClassRule, PreFtlAgeStart, PreFtlGovernment,
    PreFtlRemains, TombWorld,
};
use sgf_core::projections::galaxy::CountryNode;
use sgf_core::session::{OpResult, Session};
use sgf_core::views::{GalaxyDelta, GalaxyView};

use crate::common;
use crate::ops_add_megastructure::{add, at_point};
use common::diff::{consistent_step, round_trip_step, snapshot_step};
use common::examples::one_of_each;
use common::references::{assert_consistent, introduced};
use common::{
    SAMPLE_4_5, entity_text, holds, names, open, open_3_4, open_4_5, open_4_6, open_edited_sample,
};

/// Of the 4.4 sample: an industrial country and one still in the Stone Age.
const INDUSTRIAL_4_4: u32 = 41;
const STONE_4_4: (u32, u32) = (43, 2061);
/// Of the 4.5 sample: two hive minds, one in the Stone Age, and their homeworlds.
const HIVE_4_5: (u32, u32) = (36, 1383);
const ATOMIC_4_5: (u32, u32) = (37, 1417);
/// Of the 4.6 sample.
const STEAM_4_6: (u32, u32) = (234_881_050, 1170);
/// Of the 4.5 sample, in the early space age: the country, its homeworld and their system; and
/// the fleet and ship of the station [`with_station`] gives it.
const SPACE_4_5: (u32, u32, u32) = (44, 5386, 504);
const STATION: (u32, u32) = (83_886_600, 2309);
/// The player empire in every sample.
const PLAYER: u32 = 0;

const AGES: [&str; 10] = [
    "stone_age",
    "bronze_age",
    "iron_age",
    "late_medieval_age",
    "renaissance_age",
    "steam_age",
    "industrial_age",
    "machine_age",
    "atomic_age",
    "early_space_age",
];

/// The start of an age whose government is `kind` with `civics`, its emblem `icon` in
/// `colors`.
fn start(kind: Option<&str>, civics: &[&str], icon: &str, colors: [&str; 2]) -> PreFtlAgeStart {
    PreFtlAgeStart {
        cleared_flags: names(&AGES),
        flags: names(&["recently_advanced"]),
        government: Some(PreFtlGovernment {
            kind: kind.map(str::to_owned),
            authority: None,
            civics: names(civics),
        }),
        flag: Some(EmpireFlag {
            icon_category: "pre_ftl".to_owned(),
            icon_file: icon.to_owned(),
            background: "new_dawn.dds".to_owned(),
            primary: colors[0].to_owned(),
            secondary: colors[1].to_owned(),
        }),
        deposits: Vec::new(),
    }
}

fn stone() -> PreFtlAgeStart {
    start(
        Some("gov_tribal_society"),
        &["civic_secret_of_fire", "civic_the_wheel"],
        "preftl_stone_age.dds",
        ["turquoise", "green"],
    )
}

fn set(country: u32, age: &str, name: Option<&str>, start: PreFtlAgeStart) -> Op {
    Op::SetPreFtlAge {
        country,
        age: age.to_owned(),
        name: name.map(str::to_owned),
        start,
    }
}

fn remove(country: u32) -> Op {
    Op::DeletePreFtl {
        country,
        leave: PreFtlRemains::Planet,
    }
}

fn nuke(country: u32) -> Op {
    Op::DeletePreFtl {
        country,
        leave: PreFtlRemains::TombWorld(TombWorld {
            class: Some(PlanetClassRule {
                class: "pc_nuked".to_owned(),
                change: ClassChange::Any,
                models: 5,
            }),
            deposits: names(&["d_metal_boneyard"]),
            flags: names(&["nuked_planet_anomalies_disabled"]),
        }),
    }
}

fn country(session: &Session, id: u32) -> Option<CountryNode> {
    let countries = &session.graph().countries;
    countries.iter().find(|c| c.id == id).cloned()
}

fn ages_held(node: &CountryNode) -> Vec<&str> {
    let flags = node.flags.iter().map(|flag| flag.name.as_str());
    flags.filter(|flag| AGES.contains(flag)).collect()
}

/// Apply, undo and redo `op` on `session` with its details built, snapshot what it writes, and
/// check that every link in the save stands, that the galaxy and the
/// details are the ones a fresh open of the bytes gives, and that undo writes the
/// original bytes. Returns the session as edited.
#[track_caller]
fn change(session: Session, name: &str, op: Op, description: &str) -> Session {
    let mut session = common::warm(session);
    let result = snapshot_step(&mut session, name, op);
    settled(session, name, result, description)
}

/// Check what [`change`] does of `session`, just edited with `result`, whose details are built.
#[track_caller]
fn settled(session: Session, name: &str, result: OpResult, description: &str) -> Session {
    assert_eq!(result.entry.description.to_string(), description);
    let mut fresh = common::reopened(&mut session.clone());
    assert_eq!(
        GalaxyView::from(session.graph()),
        GalaxyView::from(fresh.graph()),
        "{name}: the galaxy"
    );
    fresh.warm_details().expect("details");
    for id in session.graph().systems.keys() {
        assert_eq!(
            session.details().expect("details").raw(*id),
            fresh.details().expect("details").raw(*id),
            "{name}: system {id}"
        );
    }
    let mut undone = session.clone();
    undone.undo().expect("undo").expect("an edit");
    assert!(holds(&undone, undone.doc().original()), "{name}: undo");
    assert_eq!(undone.doc().meta(), undone.doc().original_meta(), "{name}");
    session
}

#[test]
fn an_earlier_age_brings_its_flag_government_and_emblem() {
    let session = change(
        open(),
        "earlier",
        set(INDUSTRIAL_4_4, "stone_age", Some("Stone Age"), stone()),
        "Set empire #41 to the Stone Age",
    );
    let node = country(&session, INDUSTRIAL_4_4).expect("the country");
    assert_eq!(node.preftl_age.as_deref(), Some("stone_age"));
    assert_eq!(ages_held(&node), ["stone_age"]);
    assert_eq!(node.colors[..2], ["turquoise", "green"]);
    let government = get_government(session.doc(), INDUSTRIAL_4_4);
    let government = government.expect("the country").expect("a government");
    assert_eq!(
        government.civics,
        ["civic_secret_of_fire", "civic_the_wheel"]
    );
}

#[test]
fn a_later_age_in_4_6_reads_back() {
    let start = start(
        Some("gov_fragmented_nation_states"),
        &[
            "civic_increasing_urbanization",
            "civic_atmospheric_pollution",
        ],
        "preftl_industrial_age.dds",
        ["orange", "red_orange"],
    );
    let op = set(STEAM_4_6.0, "industrial_age", Some("Industrial Age"), start);
    let session = change(
        open_4_6(),
        "later",
        op,
        "Set empire #234881050 to the Industrial Age",
    );
    let node = country(&session, STEAM_4_6.0).expect("the country");
    assert_eq!(ages_held(&node), ["industrial_age"]);
}

/// A hive mind's civics leave its government's type, and the age puts two blockers on its
/// homeworld.
#[test]
fn a_hive_minds_age_can_bring_deposits() {
    let mut start = start(
        None,
        &[
            "civic_hive_centralized_consciousness",
            "civic_hive_atmospheric_pollution",
        ],
        "preftl_machine_age.dds",
        ["dark_teal", "indigo"],
    );
    start.deposits = names(&["d_collapsed_burrows", "d_failing_infrastructure"]);
    let kinds = |session: &Session| -> Vec<String> {
        let page = get_planet_page(session.doc(), HIVE_4_5.1).expect("the homeworld");
        page.deposits.into_iter().map(|d| d.kind).collect()
    };
    let before = kinds(&open_4_5());
    let op = set(HIVE_4_5.0, "machine_age", Some("Machine Age"), start);
    let session = change(
        open_4_5(),
        "hive_mind",
        op,
        "Set empire #36 to the Machine Age",
    );
    let added = kinds(&session);
    assert_eq!(added[..before.len()], before);
    assert_eq!(
        added[before.len()..],
        ["d_collapsed_burrows", "d_failing_infrastructure"]
    );
}

/// An age the install does not know has no start: the field, the flag and the situation are
/// written, and the age it leaves loses its flag though nothing listed it.
#[test]
fn an_unknown_age_is_written_alone() {
    let op = set(STONE_4_4.0, "a_mods_own_age", None, Default::default());
    let session = change(
        open(),
        "unknown",
        op,
        "Set empire #43 to the pre-FTL age a_mods_own_age",
    );
    let node = country(&session, STONE_4_4.0).expect("the country");
    assert_eq!(node.preftl_age.as_deref(), Some("a_mods_own_age"));
    let flags: Vec<&str> = node.flags.iter().map(|flag| flag.name.as_str()).collect();
    assert!(flags.contains(&"a_mods_own_age") && !flags.contains(&"stone_age"));
}

/// A country whose field and flag disagree has another age's flag taken off when set to the age
/// its field names, and a country whose only flag is its age keeps a `flags` block.
#[test]
fn a_flag_that_disagrees_with_the_field_is_put_right() {
    let mut session = open();
    let holder = FlagHolder::Country {
        country: STONE_4_4.0,
    };
    let flag = Op::AddFlag {
        holder,
        name: "iron_age".to_owned(),
    };
    session.apply(flag).expect("the flag");
    let op = set(STONE_4_4.0, "stone_age", None, stone());
    consistent_step(&mut session, "disagreeing", op);
    let node = country(&session, STONE_4_4.0).expect("the country");
    assert_eq!(ages_held(&node), ["stone_age"]);

    let mut session = open();
    let others: Vec<String> = country(&session, STONE_4_4.0)
        .expect("the country")
        .flags
        .into_iter()
        .map(|flag| flag.name)
        .filter(|flag| flag != "stone_age")
        .collect();
    for name in others {
        session
            .apply(Op::RemoveFlag { holder, name })
            .expect("the flag");
    }
    let op = set(STONE_4_4.0, "bronze_age", None, Default::default());
    consistent_step(&mut session, "only flag", op);
    let node = country(&session, STONE_4_4.0).expect("the country");
    let flags: Vec<&str> = node.flags.iter().map(|flag| flag.name.as_str()).collect();
    assert_eq!(flags, ["bronze_age"]);
}

/// The player's flag stands in the save's `meta` too, and undo puts both back.
#[test]
fn a_country_that_is_no_pre_ftl_is_written_what_it_can_take() {
    let mut session = open();
    let op = set(PLAYER, "stone_age", None, stone());
    consistent_step(&mut session, "the player", op);
    let node = country(&session, PLAYER).expect("the country");
    assert_eq!(node.preftl_age.as_deref(), Some("stone_age"));
    session.undo().expect("undo").expect("an edit");
    assert!(holds(&session, session.doc().original()));
    assert_eq!(session.doc().meta(), session.doc().original_meta());
}

#[test]
fn a_removed_civilisation_leaves_its_planet() {
    let session = change(open(), "removed", remove(STONE_4_4.0), "Removed empire #43");
    assert_eq!(country(&session, STONE_4_4.0), None);
    let page = get_planet_page(session.doc(), STONE_4_4.1).expect("the planet");
    assert_eq!((page.colony, page.owner), (None, None));
}

/// The app hears the country go, come back and go again, whichever op takes it.
#[test]
fn a_removed_civilisation_leaves_the_apps_countries_and_undo_returns_it() {
    const HOME_SYSTEM: u32 = 86;
    for op in [
        remove(STEAM_4_6.0),
        Op::DeleteSystem {
            system: HOME_SYSTEM,
        },
    ] {
        let mut session = open_4_6();
        let gone = |delta: &GalaxyDelta| {
            assert_eq!(delta.removed_countries, [STEAM_4_6.0]);
            assert!(delta.countries.iter().all(|c| c.id != STEAM_4_6.0));
        };
        let removed = session.apply(op).expect("the removal");
        gone(&session.edit_result(removed).delta);

        let undone = session.undo().expect("undo").expect("the removal");
        let delta = session.edit_result(undone).delta;
        assert_eq!(delta.removed_countries, Vec::<u32>::new());
        assert!(delta.countries.iter().any(|c| c.id == STEAM_4_6.0));

        let redone = session.redo().expect("redo").expect("the removal");
        gone(&session.edit_result(redone).delta);
    }
}

#[test]
fn a_nuked_civilisation_leaves_a_tomb_world() {
    let kinds = |session: &Session| -> Vec<String> {
        let page = get_planet_page(session.doc(), ATOMIC_4_5.1).expect("the planet");
        page.deposits.into_iter().map(|d| d.kind).collect()
    };
    let mut wanted = kinds(&open_4_5());
    wanted.push("d_metal_boneyard".to_owned());
    let session = change(
        open_4_5(),
        "nuked",
        nuke(ATOMIC_4_5.0),
        "Removed empire #37 and left a tomb world",
    );
    assert_eq!(country(&session, ATOMIC_4_5.0), None);
    let page = get_planet_page(session.doc(), ATOMIC_4_5.1).expect("the planet");
    assert_eq!(page.class, "pc_nuked");
    assert!(page.colony.is_none());
    assert_eq!(kinds(&session), wanted);
}

/// `gamestate` with the early space age country of the 4.5 sample given the station in orbit
/// the game gives such a country.
fn with_station(gamestate: &mut String) {
    let (country, planet, system) = SPACE_4_5;
    let (fleet, ship) = STATION;
    let mut put = |after: &str, find: &str, insert: &str| {
        let from = gamestate.find(after).expect(after);
        let at = from + gamestate[from..].find(find).expect(find);
        gamestate.insert_str(at, insert);
    };
    let at = |indent: &str| {
        format!(
            "{indent}coordinate=\n{indent}{{\n{indent}\tx=20\n{indent}\ty=30\n{indent}\torigin={system}\n{indent}}}\n"
        )
    };
    put(
        "\nfleet=\n{",
        "\n}",
        &format!(
            "\n\t{fleet}=\n\t{{\n\t\tname=\n\t\t{{\n\t\t\tkey=\"NAME_ISS\"\n\t\t}}\n\t\tships=\n\t\t{{\n\t\t\t{ship} \n\t\t}}\n\t\tship_class=shipclass_military_station\n\t\tmovement_manager=\n\t\t{{\n{}\t\t\torbit=\n\t\t\t{{\n\t\t\t\torbitable=\n\t\t\t\t{{\n\t\t\t\t\tplanet={planet}\n\t\t\t\t}}\n\t\t\t\tindex=0\n\t\t\t}}\n\t\t}}\n\t\tproperties=\n\t\t{{\n\t\t\tstation=yes\n\t\t}}\n\t}}",
            at("\t\t\t")
        ),
    );
    put(
        "\nships=\n{",
        "\n}",
        &format!(
            "\n\t{ship}=\n\t{{\n\t\tfleet={fleet}\n\t\tname=\n\t\t{{\n\t\t\tkey=\"NAME_ISS\"\n\t\t}}\n{}\t}}",
            at("\t\t")
        ),
    );
    let system = format!("\n\t{system}=\n\t{{\n\t\tcoordinate=");
    put(
        &system,
        "\t\tcolonies=",
        &format!("\t\tfleet_presence=\n\t\t{{\n\t\t\t{fleet} \n\t\t}}\n"),
    );
    let country = format!("\n\t{country}=\n\t{{\n\t\thas_advisor=");
    let owned = gamestate[gamestate.find(&country).expect("the country")..]
        .find("\t\tfleets_manager=\n\t\t{\n")
        .expect("its manager");
    let at = gamestate.find(&country).expect("the country")
        + owned
        + "\t\tfleets_manager=\n\t\t{\n".len();
    gamestate.insert_str(
        at,
        &format!("\t\t\towned_fleets=\n\t\t\t{{\n\t\t\t\t\n\t\t\t\t{{\n\t\t\t\t\tfleet={fleet}\n\t\t\t\t}}\n \n\t\t\t}}\n"),
    );
}

/// Whether row `id` of the save's `section` is a tombstone.
fn is_dead(session: &Session, section: &str, id: u32) -> bool {
    let text = common::text(session);
    let from = text.find(&format!("\n{section}=\n{{")).expect(section);
    let rows = &text[from..];
    let rows = &rows[..rows.find("\n}").expect("its end")];
    rows.contains(&format!("\n\t{id}=none"))
}

/// The country each live council seat of `session` belongs to.
fn seated(session: &Session) -> Vec<String> {
    let text = common::text(session);
    let from = text.find("\ncouncil_positions=\n{").expect("the seats");
    let rows = &text[from..];
    rows[..rows.find("\n}").expect("their end")]
        .lines()
        .filter_map(|line| line.trim().strip_prefix("country="))
        .map(str::to_owned)
        .collect()
}

/// A hive mind has council seats, with a leader on some, which go with it.
#[test]
fn a_civilisations_council_seats_go_with_it() {
    for country in [HIVE_4_5.0, SPACE_4_5.0] {
        let mut session = open_4_5();
        let id = country.to_string();
        let before = seated(&session);
        let own = before.iter().filter(|seat| **seat == id).count();
        assert!(own > 0, "{country} has seats");
        consistent_step(&mut session, "seats", remove(country));
        let after = seated(&session);
        assert_eq!(after.len(), before.len() - own);
        assert!(!after.contains(&id), "{country} is still seated");
    }
}

/// A civilisation of the early space age can have a station in orbit: it goes, its system's
/// `fleet_presence` with it.
#[test]
fn a_civilisations_own_station_goes_with_it() {
    let session = open_edited_sample(SAMPLE_4_5, |gamestate, _| with_station(gamestate));
    let mut session = common::warm(session);
    let result = consistent_step(&mut session, "station", remove(SPACE_4_5.0));
    let session = settled(session, "station", result, "Removed empire #44");
    assert!(is_dead(&session, "fleet", STATION.0));
    assert!(is_dead(&session, "ships", STATION.1));
    let system = entity_text(&session, EntityKind::System, SPACE_4_5.2);
    assert!(!system.contains("fleet_presence"), "{system}");
    assert!(!system.contains("colonies"), "{system}");
}

/// A civilisation can hold several colonies of a system and a fleet of led ships, a starbase
/// and mining stations. A sample's empire stands in for one.
#[test]
fn a_civilisation_of_several_colonies_leaves_no_empty_list() {
    const EMPIRE: u32 = 53;
    const SYSTEM: u32 = 592;
    const FLEETS: [u32; 13] = [
        361, 476, 477, 478, 479, 480, 482, 496, 506, 16_777_714, 33_554_918, 33_554_952, 50_332_158,
    ];
    let session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        let countries = gamestate.find("\ncountry=\n{").expect("the countries");
        let row = gamestate[countries..].find(&format!("\n\t{EMPIRE}=\n\t{{"));
        let from = countries + row.expect("the empire");
        let kind = "\n\t\ttype=\"default\"";
        let at = from + gamestate[from..].find(kind).expect("its type");
        gamestate.replace_range(at..at + kind.len(), "\n\t\ttype=\"primitive\"");
    });
    let mut session = common::warm(session);
    let result = round_trip_step(&mut session, "several colonies", remove(EMPIRE));
    // An empire stands in the market, a sector and its patrons' rows, which a civilisation doesn't.
    let mut left = introduced(&session);
    left.retain(|(_, what, _)| !what.contains("names country 53, which is gone"));
    assert!(left.is_empty(), "{left:#?}");
    let session = settled(
        session,
        "several colonies",
        result,
        "Removed The Chosen #53",
    );
    let system = entity_text(&session, EntityKind::System, SYSTEM);
    for list in [
        "colonies",
        "fleet_presence",
        "aura_presence",
        "previous_owner",
    ] {
        assert!(!system.contains(list), "{list}: {system}");
    }
    for fleet in FLEETS {
        assert!(is_dead(&session, "fleet", fleet), "{fleet}");
    }
}

/// Every pre-FTL country of the samples goes and changes age without breaking a reference.
#[test]
fn every_civilisation_of_the_samples_takes_both() {
    for (label, open) in [
        ("4.4", open as fn() -> Session),
        ("4.5", open_4_5),
        ("4.6", open_4_6),
    ] {
        let session = open();
        let countries: Vec<(u32, String)> = session
            .graph()
            .countries
            .iter()
            .filter_map(|c| Some((c.id, c.preftl_age.clone()?)))
            .collect();
        assert!(!countries.is_empty(), "{label}");
        let mut removed = session.clone();
        let mut aged = session;
        for (id, age) in countries {
            let next = AGES.iter().find(|next| **next != age).expect("another");
            aged.apply(set(id, next, None, stone()))
                .unwrap_or_else(|e| panic!("{label} {id}: {e}"));
            removed
                .apply(nuke(id))
                .unwrap_or_else(|e| panic!("{label} {id}: {e}"));
            assert_eq!(country(&removed, id), None);
        }
        for (what, session) in [("aged", aged), ("removed", removed)] {
            assert_consistent(&session, &format!("{label} {what}"));
        }
    }
}

#[test]
fn what_would_not_read_back_is_refused() {
    let mut session = open();
    common::assert_refusals(
        &mut session,
        [
            (
                set(999_999, "stone_age", None, stone()),
                "Country #999999 doesn't exist.",
            ),
            (
                set(STONE_4_4.0, "stone_age", Some("Stone Age"), stone()),
                "The age of empire #43 is already Stone Age.",
            ),
            (
                set(STONE_4_4.0, "stone age", None, stone()),
                "Can't use \"stone age\" as a pre-FTL age. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (remove(999_999), "Country #999999 doesn't exist."),
            (
                remove(PLAYER),
                "Can't remove empire #0, because it isn't a pre-FTL civilisation.",
            ),
        ],
    );
    let mut old = open_3_4();
    let refusal = old.apply(remove(PLAYER)).expect_err("a 3.4 save");
    assert!(refusal.to_string().contains("4.0"), "{refusal}");
}

/// `op` with every country it names swapped for `country`, or none when it names none.
fn aimed_at(op: &Op, country: u32) -> Option<Op> {
    fn swap(value: &mut serde_json::Value, country: u32) -> bool {
        match value {
            serde_json::Value::Object(fields) => {
                let mut swapped = false;
                for (key, field) in fields {
                    if matches!(&key[..], "country" | "owner" | "empire") && field.is_u64() {
                        *field = country.into();
                        swapped = true;
                    } else {
                        swapped |= swap(field, country);
                    }
                }
                swapped
            }
            serde_json::Value::Array(items) => {
                let swaps = items.iter_mut().map(|item| swap(item, country));
                swaps.fold(false, |any, swapped| any | swapped)
            }
            _ => false,
        }
    }
    let mut sent = serde_json::to_value(op).expect("an op serialises");
    swap(&mut sent, country).then(|| serde_json::from_value(sent).expect("the same op"))
}

#[test]
fn no_edit_writes_into_a_country_that_went() {
    let gone = STEAM_4_6.0;
    let mut session = open_4_6();
    session.apply(remove(gone)).expect("takes the country out");
    let row = |session: &Session| entity_text(session, EntityKind::Country, gone);
    assert_eq!(row(&session), format!("{gone}=none"));

    let mut gateway = at_point("gateway_final", "gateway", true);
    gateway.owner = Some(gone);
    let flag = Op::AddFlag {
        holder: FlagHolder::Country { country: gone },
        name: "met".to_owned(),
    };
    let refused = format!("Country #{gone} doesn't exist.");
    for op in [add(1, gateway), flag] {
        let refusal = session.apply(op).expect_err("the country went");
        assert_eq!(refusal.to_string(), refused);
    }

    let mut tried = 0;
    for op in one_of_each().into_iter().filter_map(|example| example.save) {
        let Some(op) = aimed_at(&op, gone) else {
            continue;
        };
        tried += 1;
        let name = op.name();
        let before = session.clone();
        if session.apply(op).is_ok() {
            assert_eq!(row(&session), format!("{gone}=none"), "{name}");
        }
        session = before;
    }
    assert_eq!(tried, 21);
}
