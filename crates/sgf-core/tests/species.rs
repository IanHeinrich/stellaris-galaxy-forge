//! A species' page and an empire's species on the sample saves. The numbers were counted from the
//! files by a script of its own.

use std::collections::BTreeMap;

use sgf_core::entity::{EntityError, get_empire_species, get_planet_page, get_species};
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::species::{EmpireSpecies, SpeciesView};

use crate::common;
use common::edit::replace_once;
use common::fixture::GRAMMAR;
use common::{open, open_3_4, open_4_5, open_4_6};

fn species(session: &Session, id: u32) -> SpeciesView {
    get_species(session.doc(), id).expect("the species")
}

/// Its empires as `(country, pops)`.
fn empires(view: &SpeciesView) -> Vec<(u32, u32)> {
    view.empires.iter().map(|e| (e.country, e.pops)).collect()
}

/// The rest of its family as `(id, pops)`.
fn relatives(view: &SpeciesView) -> Vec<(u32, u32)> {
    view.relatives.iter().map(|r| (r.id, r.pops)).collect()
}

/// The species of country `id` as `(id, pops, founder)`.
fn held(session: &Session, id: u32) -> Vec<(u32, u32, bool)> {
    let species = get_empire_species(session.doc(), id).expect("the country");
    let row = |each: &EmpireSpecies| (each.id, each.pops, each.founder);
    species.iter().map(row).collect()
}

#[test]
fn a_species_reads_with_its_pops_by_empire() {
    let humans = species(&open(), 2_868_903_937);
    assert_eq!(humans.name.key, "PRESCRIPTED_species_name_humans1");
    assert_eq!(humans.class.as_deref(), Some("HUM"));
    assert_eq!(humans.portrait, "human");
    assert_eq!(humans.gender.as_deref(), Some("not_set"));
    assert_eq!(
        humans.traits,
        [
            "trait_organic",
            "trait_adaptive",
            "trait_nomadic",
            "trait_wasteful",
            "trait_pc_continental_preference"
        ]
    );
    assert_eq!(humans.pops, 10_663);
    assert_eq!(empires(&humans), [(0, 5445), (17, 5218)]);
    assert!(humans.base.is_none() && humans.relatives.is_empty());

    // A 3.4 save has a row for each pop.
    let humans = species(&open_3_4(), 1);
    assert_eq!(humans.pops, 60);
    assert_eq!(empires(&humans), [(0, 32), (18, 28)]);

    let of_4_5 = open_4_5();
    let view = species(&of_4_5, 63);
    assert_eq!(empires(&view), [(53, 12_671), (54, 900)]);
    // These live on arkships, whose colonies stand on no planet with an owner.
    let aboard = species(&of_4_5, 16_777_219);
    assert_eq!(aboard.pops, 9217);
    assert_eq!(empires(&aboard), [(16_777_218, 9217)]);

    // The row every save opens its table with has no name, class or pops.
    let nobody = species(&open_4_6(), 0);
    assert!(nobody.name.key.is_empty() && nobody.class.is_none());
    assert_eq!((nobody.pops, nobody.traits.len()), (0, 0));
}

/// Every pop the save holds is counted once, and a colony's own tally agrees.
#[test]
fn the_pops_add_up_to_those_the_save_holds() {
    for (session, total, count) in [
        (open_3_4(), 1098, 29),
        (open(), 175_298, 24),
        (open_4_5(), 133_554, 20),
        (open_4_6(), 76_200, 13),
    ] {
        let mut by_species: BTreeMap<u32, u32> = BTreeMap::new();
        for country in &session.graph().countries {
            for (id, pops, _) in held(&session, country.id) {
                *by_species.entry(id).or_default() += pops;
            }
        }
        by_species.retain(|_, pops| *pops > 0);
        assert_eq!(by_species.values().sum::<u32>(), total);
        assert_eq!(by_species.len(), count);
        for (id, pops) in by_species {
            assert_eq!(species(&session, id).pops, pops, "species {id}");
        }
    }
    let session = open();
    let earth = get_planet_page(session.doc(), 3).expect("Earth");
    let colony = earth.colony.expect("a colony");
    assert_eq!(colony.species.len(), 1);
    assert_eq!(
        held(&session, 0),
        [(colony.species[0].id, colony.pops, true)]
    );
}

#[test]
fn an_empires_founder_species_comes_first() {
    let session = open_4_6();
    assert_eq!(
        held(&session, 251_658_242),
        [(805_306_371, 12_700, true), (234_881_030, 12_700, false)]
    );
    // This fallen empire's founders are all of the version made from them.
    let session = open_3_4();
    assert_eq!(held(&session, 10), [(14, 0, true), (60, 263, false)]);
    let species = get_empire_species(session.doc(), 10).expect("the country");
    assert!(!species[0].name.key.is_empty() && !species[1].name.key.is_empty());
    // A second species with more pops than the founders.
    let fewer = open_4_5_edited(|gamestate| {
        let group = gamestate.find("\n\t\t\tspecies=16\n").expect("a group");
        let size = group + gamestate[group..].find("\n\t\tsize=").expect("its size") + 8;
        gamestate.insert(size, '9');
    });
    let order = held(&fewer, 11);
    assert_eq!((order[0].0, order[0].2), (13, true));
    assert!(order[1].1 > order[0].1, "{order:?}");
}

fn open_4_5_edited(edit: impl FnOnce(&mut String)) -> Session {
    common::open_edited_sample(common::SAMPLE_4_5, |gamestate, _| edit(gamestate))
}

/// The founders of the 4.5 sample's player: human, communal and nomadic, made from no other.
const FOUNDERS: u32 = 1_627_389_953;

/// The player's founders once `base` is what they were made from.
fn founders_made_from(base: Option<u32>) -> EmpireSpecies {
    let session = open_4_5_edited(|gamestate| {
        let start = format!("\n\t{FOUNDERS}=\n\t{{\n");
        let made = base.map(|base| format!("\t\tbase_ref={base}\n"));
        let edited = format!("{start}{}", made.unwrap_or_default());
        replace_once(gamestate, &start, &edited);
    });
    let founders = get_empire_species(session.doc(), 0).expect("the player");
    let founders = founders.into_iter().find(|s| s.id == FOUNDERS);
    let founders = founders.expect("the founders");
    assert_eq!(founders.face, None);
    founders
}

fn traits(list: &[&str]) -> Vec<String> {
    list.iter().map(|&key| key.to_owned()).collect()
}

/// The traits the player's founders gained and lost once `base` is what they were made from.
fn changed_since(base: Option<u32>) -> (Vec<String>, Vec<String>) {
    let founders = founders_made_from(base);
    let own = [
        "trait_organic",
        "trait_communal",
        "trait_nomadic",
        "trait_pc_continental_preference",
    ];
    assert_eq!(founders.traits, own);
    (founders.gained, founders.lost)
}

/// The base is named by the first species of the family, which the empire has no pops of.
#[test]
fn an_empires_species_name_the_one_their_family_comes_from() {
    let base = |of: Option<u32>| founders_made_from(of).base.map(|b| (b.id, b.name.key));
    let robots = Some((14, "NAME_Robot".to_owned()));
    assert_eq!(base(Some(14)), robots);
    assert_eq!(base(Some(15)), robots);
    assert_eq!(base(None), None, "made from no other");
    assert_eq!(base(Some(FOUNDERS)), None, "its own base");
    assert_eq!(base(Some(0)), None, "row 0 is no species");
    let gone = Some((4_000_000, String::new()));
    assert_eq!(base(Some(4_000_000)), gone, "no row of that id");
}

#[test]
fn an_empires_species_say_how_their_traits_differ_from_their_bases() {
    let robots = (
        traits(&[
            "trait_organic",
            "trait_communal",
            "trait_nomadic",
            "trait_pc_continental_preference",
        ]),
        traits(&["trait_mechanical", "trait_dry_planet_preference"]),
    );
    assert_eq!(changed_since(Some(14)), robots);
    // 15 was made from 14 too, and its own traits are no part of the difference.
    assert_eq!(changed_since(Some(15)), robots);
    let none = (Vec::new(), Vec::new());
    assert_eq!(changed_since(None), none, "made from no other");
    assert_eq!(changed_since(Some(FOUNDERS)), none, "its own base");
    assert_eq!(changed_since(Some(0)), none, "row 0 is no species");
    assert_eq!(changed_since(Some(4_000_000)), none, "no row of that id");
}

#[test]
fn a_familys_species_say_how_their_traits_differ_from_its_first() {
    let changes = |id: u32| -> Vec<(u32, Vec<String>, Vec<String>)> {
        let view = species(&open_4_5(), id);
        let rest = view.relatives.into_iter();
        rest.map(|r| (r.id, r.gained, r.lost)).collect()
    };
    let none = |id: u32| (id, Vec::new(), Vec::new());
    let wet = |id: u32| {
        let gained = traits(&["trait_wet_planet_preference"]);
        (id, gained, traits(&["trait_dry_planet_preference"]))
    };
    assert_eq!(changes(14), [wet(15), wet(19), none(27), none(30)]);
    // Not from the species whose page it is.
    assert_eq!(changes(19), [none(14), wet(15), none(27), none(30)]);
}

#[test]
fn a_family_is_every_species_of_one_base() {
    let session = open_4_5();
    let base = species(&session, 14);
    assert_eq!(base.base, None);
    assert_eq!(relatives(&base), [(15, 0), (19, 0), (27, 0), (30, 0)]);
    let made = species(&session, 19);
    assert_eq!(made.base, Some(14));
    assert_eq!(relatives(&made), [(14, 0), (15, 0), (27, 0), (30, 0)]);
    let pair = species(&session, 62);
    assert_eq!(relatives(&pair), [(63, 13_571)]);

    // Most pops first, in a family whose first species is its own `base_ref`.
    let session = open();
    let own = species(&session, 21);
    assert_eq!(own.base, None);
    assert_eq!(relatives(&own), [(54, 400), (26, 0), (28, 0), (36, 0)]);
    assert_eq!(species(&session, 54).base, Some(21));
}

/// The first species of a family may have no row, a chain leads to the same first species, and a
/// ring of them ends.
#[test]
fn a_family_reads_whatever_its_base_refs_name() {
    let session = open_4_5_edited(|gamestate| {
        let start = gamestate.find("\n\t14=\n\t{\n\t\tname_list=").expect("14");
        let end = start + gamestate[start..].find("\n\t}\n").expect("its end") + 3;
        gamestate.replace_range(start..end, "");
        let of = |id: u32, base: u32| format!("\n\t{id}=\n\t{{\n\t\tbase_ref={base}\n");
        replace_once(gamestate, &of(27, 14), &of(27, 19));
        replace_once(gamestate, &of(29, 28), &of(29, 30));
    });
    for (id, others) in [
        (15, [19, 27, 29, 30]),
        (27, [15, 19, 29, 30]),
        (29, [15, 19, 27, 30]),
    ] {
        let view = species(&session, id);
        assert_eq!(view.base, Some(14));
        let ids: Vec<u32> = view.relatives.iter().map(|r| r.id).collect();
        assert_eq!(ids, others, "species {id}");
    }
    let ring = open_4_5_edited(|gamestate| {
        let of = |id: u32, base: u32| format!("\n\t{id}=\n\t{{\n\t\tbase_ref={base}\n");
        replace_once(gamestate, &of(15, 14), &of(15, 19));
        replace_once(gamestate, &of(19, 14), &of(19, 15));
    });
    assert_eq!(species(&ring, 15).base, None);
    assert_eq!(species(&ring, 19).base, Some(15));
    assert_eq!(relatives(&species(&ring, 19)), [(15, 0)]);
}

/// Row 0 is no species, so one that names it was made from none.
#[test]
fn the_nameless_row_is_no_base() {
    let session = open_4_5_edited(|gamestate| {
        let of = |id: u32, base: u32| format!("\n\t{id}=\n\t{{\n\t\tbase_ref={base}\n");
        replace_once(gamestate, &of(27, 14), &of(27, 0));
        replace_once(gamestate, &of(29, 28), &of(29, 0));
        replace_once(gamestate, &of(30, 14), &of(30, 27));
    });
    for id in [0, 29] {
        let view = species(&session, id);
        assert!(
            view.base.is_none() && view.relatives.is_empty(),
            "{id}: {view:?}"
        );
    }
    assert_eq!(species(&session, 27).base, None);
    assert_eq!(relatives(&species(&session, 27)), [(30, 0)]);
    assert_eq!(species(&session, 30).base, Some(27));
}

#[test]
fn pops_nobody_owns_count_in_the_total_alone() {
    let session = open_4_5_edited(|gamestate| {
        let player = gamestate.find("\ncountry=").expect("countries");
        let list = player
            + gamestate[player..]
                .find("\t\towned_planets=\n")
                .expect("a list");
        let end = list + gamestate[list..].find("\n\t\t}\n").expect("its end");
        gamestate.replace_range(list..end, "\t\towned_planets=\n\t\t{");
    });
    let korinth = species(&session, 1_627_389_953);
    assert_eq!(korinth.pops, 5266);
    assert!(korinth.empires.is_empty());
    assert_eq!(held(&session, 0), [(1_627_389_953, 0, true)]);
}

/// A colony taken off its planet takes its pops out of both readers until it is undone.
#[test]
fn the_readers_follow_an_edit_and_its_undo() {
    let mut session = open_4_5();
    let read = |session: &Session| (species(session, 63), held(session, 53));
    let before = read(&session);
    session
        .apply(Op::RemoveColony { body: 6241 })
        .expect("remove the colony of country 54");
    let (after, _) = read(&session);
    assert_eq!(after.pops, before.0.pops - 900);
    assert_eq!(empires(&after), [(53, 12_671)]);
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(read(&session), before);
}

#[test]
fn an_unknown_species_or_country_and_a_scenario_read_as_not_found() {
    for session in [open(), GRAMMAR.open()] {
        for error in [
            get_species(session.doc(), 999_999).unwrap_err(),
            get_empire_species(session.doc(), 999_999).unwrap_err(),
        ] {
            assert!(matches!(error, EntityError::NotFound(_)), "{error}");
        }
    }
}
