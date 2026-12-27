//! Search by id, name and what a system holds, on the real sample save.
use std::collections::BTreeSet;

use sgf_core::message::Message;
use sgf_core::projections::galaxy::{StarClasses, display_name};
use sgf_core::search::NameResolver;
use sgf_core::session::Session;
use sgf_core::views::{SearchHit, SearchKind};

use crate::common;
use common::{open, open_4_5};

fn no_loc(_: &str) -> Option<String> {
    None
}

fn no_special(_: u32) -> Vec<&'static str> {
    Vec::new()
}

fn find(s: &Session, query: &str, limit: usize, loc: NameResolver<'_>) -> Vec<SearchHit> {
    s.search(query, limit, loc, &no_special).hits
}

/// What the palette shows without game data, as `app/src/lib/names.ts` resolves the template.
fn shown(h: &SearchHit) -> String {
    display_name(&h.name_key)
}

fn of_kind(hits: &[SearchHit], kind: SearchKind) -> Vec<SearchHit> {
    hits.iter().filter(|h| h.kind == kind).cloned().collect()
}

/// Each hit on a line of its own, every field as the app receives it.
fn report(hits: &[SearchHit]) -> String {
    hits.iter()
        .map(|h| serde_json::to_string(h).expect("a hit as JSON"))
        .collect::<Vec<String>>()
        .join("\n")
}

#[test]
fn finds_systems_by_name_and_id() {
    let s = open();

    let hits = of_kind(&find(&s, "gamma", 10, &no_loc), SearchKind::System);
    assert_eq!(hits[0].id, 0, "{hits:?}");
    assert_eq!(hits[0].name_key, "NAME_Gamma_Refuge");
    assert_eq!(shown(&hits[0]), "Gamma Refuge");
    assert_eq!(hits[0].system_id, Some(0));
    assert_eq!(hits[0].position, Some([-144.22, 57.36]));
    assert!(hits.len() <= 10);

    // Exact display name, any case, with or without the prefix.
    assert_eq!(find(&s, "Gamma Refuge", 10, &no_loc)[0].id, 0);
    assert_eq!(find(&s, "  gamma refuge ", 10, &no_loc)[0].id, 0);
    assert_eq!(find(&s, "NAME_Gamma_Refuge", 10, &no_loc)[0].id, 0);

    // An id wins over any name match.
    let hits = of_kind(&find(&s, "0", 10, &no_loc), SearchKind::System);
    assert_eq!(hits[0].id, 0);
    assert!(hits.iter().filter(|h| h.id == 0).count() == 1);
    assert_eq!(find(&s, "790", 10, &no_loc)[0].id, 790);

    // A word-start match ranks above a mid-word substring, ties by id.
    let hits = of_kind(&find(&s, "refuge", 10, &no_loc), SearchKind::System);
    assert_eq!(hits[0].id, 0);
    let ids: Vec<u32> = hits.iter().map(|h| h.id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted, "same rank, id ascending");

    assert!(find(&s, "", 10, &no_loc).is_empty());
    assert!(find(&s, "   ", 10, &no_loc).is_empty());
    assert!(find(&s, "no such system anywhere", 10, &no_loc).is_empty());
}

#[test]
fn matches_the_resolved_name_and_carries_the_template() {
    let s = open();
    let loc = |key: &str| (key == "NAME_Gamma_Refuge").then(|| "The Haven".to_owned());

    let hits = find(&s, "haven", 10, &loc);
    assert_eq!(hits[0].id, 0, "{hits:?}");
    assert_eq!(
        hits[0].name.key, "NAME_Gamma_Refuge",
        "the UI resolves the name"
    );
    assert_eq!(find(&s, "The Haven", 10, &loc)[0].id, 0);

    // The key still matches when the localised text does not.
    assert_eq!(find(&s, "gamma refuge", 10, &loc)[0].id, 0);

    // Unresolved systems fall back to the display form of the key.
    let other = find(&s, "790", 10, &loc);
    assert_eq!(other[0].id, 790);
    assert!(
        !shown(&other[0]).starts_with("NAME_"),
        "{}",
        shown(&other[0])
    );
}

#[test]
fn respects_the_limit_within_each_kind() {
    let s = common::warmed();
    let all = of_kind(&find(&s, "a", 1000, &no_loc), SearchKind::System);
    assert!(all.len() > 3, "{}", all.len());
    let three = find(&s, "a", 3, &no_loc);
    assert_eq!(of_kind(&three, SearchKind::System).len(), 3);
    assert_eq!(of_kind(&three, SearchKind::Planet).len(), 3);
    assert_eq!(of_kind(&three, SearchKind::System), all[..3]);
    assert!(find(&s, "a", 0, &no_loc).is_empty());
}

#[test]
fn hits_come_back_grouped_by_kind() {
    let s = common::warmed();
    let hits = find(&s, "a", 5, &no_loc);
    let kinds: Vec<SearchKind> = hits.iter().map(|h| h.kind).collect();
    let mut grouped = kinds.clone();
    grouped.sort();
    assert_eq!(
        kinds, grouped,
        "star types first, then systems, countries, planets, fleets, nebulae"
    );
    for kind in [
        SearchKind::StarType,
        SearchKind::System,
        SearchKind::Country,
        SearchKind::Planet,
        SearchKind::Fleet,
        SearchKind::Nebula,
    ] {
        assert!(!of_kind(&hits, kind).is_empty(), "no {kind:?} hit");
    }
}

#[test]
fn finds_a_planet_a_country_a_fleet_and_a_nebula() {
    let s = common::warmed();

    let earth = of_kind(&find(&s, "earth", 5, &no_loc), SearchKind::Planet);
    assert_eq!(shown(&earth[0]), "Earth");
    assert_eq!(earth[0].system_id, Some(217), "Earth is in Sol");
    common::snapshot("earth", &report(&find(&s, "earth", 5, &no_loc)));

    let man = of_kind(&find(&s, "commonwealth", 5, &no_loc), SearchKind::Country);
    assert_eq!(shown(&man[0]), "Commonwealth of Man");
    assert_eq!(man[0].system_id, Some(4), "its capital's system");
    assert_eq!(man[0].country_type.as_deref(), Some("default"));
    assert!(man[0].system_count.is_some_and(|n| n > 0));
    common::snapshot(
        "commonwealth",
        &report(&find(&s, "commonwealth", 5, &no_loc)),
    );

    let drake = of_kind(&find(&s, "ether drake", 5, &no_loc), SearchKind::Fleet);
    assert_eq!(shown(&drake[0]), "Ether Drake");
    assert!(drake[0].system_id.is_some(), "the system it sits in");
    assert!(drake[0].owner.is_some(), "the country running it");
    common::snapshot("ether_drake", &report(&find(&s, "ether drake", 5, &no_loc)));

    // A templated name travels whole, so the UI resolves it instead of showing the stand-in.
    let trans = of_kind(&find(&s, "commonwealth", 5, &no_loc), SearchKind::Fleet);
    assert_eq!(trans[0].name.key, "TRANS_FLEET_NAME");
    assert_eq!(
        trans[0]
            .name
            .variables
            .iter()
            .map(|v| v.name.as_str())
            .collect::<Vec<&str>>(),
        ["COUNTRY", "NUMBER"]
    );

    let miasma = of_kind(&find(&s, "miasma", 5, &no_loc), SearchKind::Nebula);
    assert_eq!(shown(&miasma[0]), "Phantom Streak Miasma");
    assert_eq!(miasma[0].system_id, None, "a nebula has its own position");
    common::snapshot("miasma", &report(&find(&s, "miasma", 5, &no_loc)));
}

#[test]
fn search_never_builds_the_details_projection_and_warming_widens_it() {
    let mut s = open();
    let hits = find(&s, "earth", 5, &no_loc);
    assert!(s.built_details().is_none(), "search built the details");
    assert!(of_kind(&hits, SearchKind::Planet).is_empty());
    assert!(of_kind(&hits, SearchKind::Fleet).is_empty());
    // Systems, countries and nebulae come from the galaxy projection alone.
    assert!(!of_kind(&find(&s, "miasma", 5, &no_loc), SearchKind::Nebula).is_empty());
    let man = of_kind(&find(&s, "commonwealth", 5, &no_loc), SearchKind::Country);
    assert_eq!(shown(&man[0]), "Commonwealth of Man");

    s.warm_details().expect("build details");
    s.warm_details().expect("warming twice is a no-op");
    assert!(s.built_details().is_some());
    let hits = find(&s, "earth", 5, &no_loc);
    assert_eq!(shown(&of_kind(&hits, SearchKind::Planet)[0]), "Earth");
    assert!(!of_kind(&find(&s, "ether drake", 5, &no_loc), SearchKind::Fleet).is_empty());
}

#[test]
fn an_empire_without_a_capital_goes_where_its_fleet_is() {
    let mut s = common::open_4_5();
    s.warm_details().expect("build details");
    let hits = find(&s, "automated dreadnought", 5, &no_loc);
    let empire = &of_kind(&hits, SearchKind::Country)[0];
    let fleet = &of_kind(&hits, SearchKind::Fleet)[0];
    assert_eq!(empire.system_count, Some(0), "a guardian owns no system");
    assert_eq!(empire.system_id, fleet.system_id);
    assert!(empire.position.is_some());
}

#[test]
fn a_hit_carries_the_position_of_what_it_locates() {
    let s = common::warmed();
    let sol = of_kind(&find(&s, "sol", 5, &no_loc), SearchKind::System);
    assert!(sol[0].position.is_some());

    // An unowned system carries no owner; the palette, not sgf-core, calls it unclaimed.
    let unowned = of_kind(&find(&s, "790", 5, &no_loc), SearchKind::System);
    assert_eq!(unowned[0].owner, None, "{:?}", unowned[0]);
}

#[test]
fn finds_systems_by_what_they_hold() {
    let s = common::warmed();
    let systems = |query: &str| of_kind(&find(&s, query, 20, &no_loc), SearchKind::System);
    let ids = |hits: &[SearchHit]| -> BTreeSet<u32> { hits.iter().map(|h| h.id).collect() };
    let matched = |hits: &[SearchHit]| -> Vec<Option<String>> {
        hits.iter().map(|h| h.matched_on.clone()).collect()
    };

    let salvager = systems("salvager");
    assert_eq!(salvager[0].id, 17, "{salvager:?}");
    assert_eq!(
        salvager[0].matched_on.as_deref(),
        Some("salvager_enclave_init_01")
    );
    common::snapshot("salvager", &report(&salvager));

    let gaia = systems("gaia");
    // The systems whose text names a Gaia world, an L-Gate, a wormhole's end or a gateway.
    let gaia_worlds = [40, 48, 85, 110, 148, 150, 265, 398, 446, 521, 527, 780, 789];
    assert_eq!(ids(&gaia), BTreeSet::from(gaia_worlds));
    assert!(
        gaia.iter()
            .all(|h| h.matched_on.as_deref() == Some("pc_gaia"))
    );
    let loc = |key: &str| (key == "pc_gaia").then(|| "Gaia World".to_owned());
    let localised = of_kind(&find(&s, "gaia world", 20, &loc), SearchKind::System);
    assert_eq!(ids(&localised), BTreeSet::from(gaia_worlds));
    assert_eq!(localised[0].matched_on.as_deref(), Some("Gaia World"));

    let lgates = systems("l-gate");
    assert_eq!(ids(&lgates), BTreeSet::from([6, 108, 208, 287, 400, 499]));
    assert!(
        lgates
            .iter()
            .all(|h| h.matched_on.as_deref() == Some("L-Gate"))
    );
    assert!(
        lgates
            .iter()
            .all(|h| h.matched_bypass.as_deref() == Some("l_gate"))
    );
    assert_eq!(salvager[0].matched_bypass, None);
    assert_eq!(
        ids(&systems("wormhole")),
        BTreeSet::from([52, 128, 131, 150, 186, 200, 294, 324, 372, 449, 788, 789])
    );
    assert_eq!(
        ids(&systems("gateway")),
        BTreeSet::from([88, 101, 111, 125, 158, 164, 166, 183])
    );

    // Filler words and mid-word hits match nothing by content.
    for query in ["system", "age", "init", "01", "star", "g"] {
        assert!(
            systems(query).iter().all(|h| h.matched_on.is_none()),
            "{query}"
        );
    }

    // Every name match ranks before every content match.
    let black = systems("black");
    let first_content = black.iter().position(|h| h.matched_on.is_some());
    let first_content = first_content.expect("a black hole with another name");
    assert!(first_content > 0);
    assert!(matched(&black[first_content..]).iter().all(Option::is_some));
    common::snapshot("black", &report(&black[..first_content + 3]));
}

#[test]
fn a_special_kind_matches_only_when_game_data_names_it() {
    let s = open();
    let without = of_kind(&find(&s, "leviathan", 50, &no_loc), SearchKind::System);
    assert!(without.iter().all(|h| h.id != 31), "{without:?}");

    let lair = |id: u32| {
        if id == 31 {
            vec!["edits.special.leviathan.label"]
        } else {
            Vec::new()
        }
    };
    let with = of_kind(
        &s.search("leviathan", 50, &no_loc, &lair).hits,
        SearchKind::System,
    );
    let hit = with.iter().find(|h| h.id == 31).expect("the lair");
    assert_eq!(hit.matched_on.as_deref(), Some("Leviathan"));
    assert_eq!(
        hit.matched_special,
        Some(Message::new("edits.special.leviathan.label"))
    );
}

/// The 4.4 sample's guardians are fleets whose `settings` have `is_boss`: the Elderly Tiyanki
/// in system 110 and four more. No system flag says so of 789, which holds the Psionic Entity.
#[test]
fn a_system_is_found_by_the_guardian_in_it() {
    let s = common::warmed();
    let found = |query: &str| {
        of_kind(&find(&s, query, 100, &no_loc), SearchKind::System)
            .into_iter()
            .filter(|h| h.matched_special == Some(Message::new("details.fleets.guardian")))
            .map(|h| (h.id, h.matched_on))
            .collect::<Vec<_>>()
    };
    let guardian = Some("Guardian".to_owned());
    assert!(
        found("guardian").contains(&(789, guardian.clone())),
        "{:?}",
        found("guardian")
    );
    assert!(found("guard").contains(&(789, guardian)));
    assert!(found("leviathan").is_empty());
}

#[test]
fn every_located_system_is_returned_beyond_the_limit() {
    let s = common::warmed();
    let all = s.search("gaia", 100, &no_loc, &no_special);
    let few = s.search("gaia", 2, &no_loc, &no_special);
    assert_eq!(of_kind(&few.hits, SearchKind::System).len(), 2);
    assert_eq!(few.systems, all.systems);
    assert!(
        few.systems.windows(2).all(|w| w[0] < w[1]),
        "ascending, no repeats"
    );

    // A planet locates its system; a nebula locates none.
    let earth = s.search("earth", 5, &no_loc, &no_special);
    assert!(earth.systems.contains(&217), "{:?}", earth.systems);
    let miasma = s.search("miasma", 5, &no_loc, &no_special);
    assert!(miasma.systems.is_empty(), "{:?}", miasma.systems);
}

/// The precursor regions the 4.5 sample flags: the flag, the name the install gives it, the
/// query that finds it and how many systems carry it.
const REGIONS: [(&str, &str, &str, usize); 7] = [
    ("precursor_1", "Vultaum", "vultaum", 82),
    ("precursor_2", "Yuht", "yuht", 88),
    ("precursor_3", "First League", "first league", 82),
    ("precursor_4", "Irassian", "irassian", 85),
    ("precursor_5", "Cybrex", "cybrex", 90),
    ("precursor_zroni_1", "Zroni", "zroni", 85),
    ("precursor_adakkaria", "adAkkaria", "adakkaria", 73),
];

#[test]
fn a_flag_matches_by_its_localised_name() {
    let s = common::open_4_5();
    let loc = |key: &str| {
        REGIONS
            .iter()
            .find(|(flag, ..)| *flag == key)
            .map(|(_, name, ..)| (*name).to_owned())
    };
    let flagged = |flag: &str| -> Vec<u32> {
        let mut ids: Vec<u32> = s
            .graph()
            .systems
            .values()
            .filter(|system| system.has_flag(flag))
            .map(|system| system.id)
            .collect();
        ids.sort_unstable();
        ids
    };
    let found = |query: &str, loc: NameResolver<'_>| -> Vec<SearchHit> {
        of_kind(&find(&s, query, 1000, loc), SearchKind::System)
    };
    let ids = |hits: &[SearchHit]| -> Vec<u32> {
        let mut ids: Vec<u32> = hits.iter().map(|h| h.id).collect();
        ids.sort_unstable();
        ids
    };

    for (flag, name, query, count) in REGIONS {
        let hits = found(query, &loc);
        assert_eq!(hits.len(), count, "{query}");
        assert_eq!(ids(&hits), flagged(flag), "{query}");
        assert!(
            hits.iter().all(|h| h.matched_on.as_deref() == Some(name)),
            "{query}"
        );
        if !flag.contains(query) {
            assert!(found(query, &no_loc).is_empty(), "{query} without a name");
        }
    }
}

/// The names the base game's localisation gives the star classes the samples hold.
fn star_loc(key: &str) -> Option<String> {
    let name = match key {
        "sc_b" => "Class B Star",
        "sc_a" => "Class A Star",
        "sc_f" => "Class F Star",
        "sc_g" => "Class G Star",
        "sc_k" => "Class K Star",
        "sc_m" => "Class M Star",
        "sc_m_giant" => "Class M Red Giant",
        "sc_t" => "Class T Brown Dwarf",
        "sc_black_hole" => "Black Hole",
        "sc_neutron_star" => "Neutron Star",
        "sc_pulsar" => "Pulsar",
        _ if key.starts_with("sc_binary_") => "Binary Stars",
        _ if key.starts_with("sc_trinary_") => "Trinary Stars",
        _ => return None,
    };
    Some(name.to_owned())
}

/// The star classes of the star type hits for `query`, in the order they come back.
fn star_types(s: &Session, query: &str, loc: NameResolver<'_>) -> Vec<String> {
    of_kind(&find(s, query, 50, loc), SearchKind::StarType)
        .iter()
        .map(|h| h.star_class.clone().expect("a star type names its class"))
        .collect()
}

/// Every system of `class`, ascending.
fn of_class(s: &Session, class: &str) -> Vec<u32> {
    let mut ids: Vec<u32> = s
        .graph()
        .systems
        .values()
        .filter(|system| system.star_class == class)
        .map(|system| system.id)
        .collect();
    ids.sort_unstable();
    ids
}

/// Every system holding a star body of planet class `body`, ascending.
fn with_star(s: &Session, body: &str) -> Vec<u32> {
    let mut ids: Vec<u32> = s
        .graph()
        .systems
        .values()
        .filter(|system| system.bodies.iter().flatten().any(|b| b.class == body))
        .map(|system| system.id)
        .collect();
    ids.sort_unstable();
    ids
}

/// The systems of the first star type hit for `query`.
fn systems_of_type(s: &Session, query: &str) -> Vec<u32> {
    of_kind(&find(s, query, 50, &star_loc), SearchKind::StarType)[0]
        .systems
        .clone()
        .expect("a star type lists its systems")
}

#[test]
fn a_letter_class_is_found_by_its_letter_in_any_common_form() {
    let s = open();
    for query in [
        "g",
        "G",
        "g star",
        "g class",
        "class g",
        "g-class",
        "G-Class",
        "class g star",
    ] {
        assert_eq!(star_types(&s, query, &no_loc), ["sc_g"], "{query}");
        assert_eq!(star_types(&s, query, &star_loc), ["sc_g"], "{query}");
    }
    for (letter, class) in [
        ("b", "sc_b"),
        ("a", "sc_a"),
        ("f", "sc_f"),
        ("k", "sc_k"),
        ("m", "sc_m"),
    ] {
        assert_eq!(star_types(&s, letter, &star_loc), [class], "{letter}");
    }
    // The 4.4 sample's brown dwarfs are all in binary and trinary systems.
    assert!(of_class(&s, "sc_t").is_empty());
    assert_eq!(star_types(&s, "t", &star_loc), ["sc_t"]);
    assert_eq!(star_types(&open_4_5(), "t", &star_loc), ["sc_t"]);

    // One letter that is no class, or only starts a longer key or name, finds no star type.
    for query in ["x", "p", "n", "c", "s"] {
        assert!(star_types(&s, query, &star_loc).is_empty(), "{query}");
    }
}

#[test]
fn a_star_type_hit_counts_and_locates_every_system_with_its_star() {
    let s = open();
    let result = s.search("g", 5, &no_loc, &no_special);
    let yellow = s.search("yellow", 5, &no_loc, &no_special);
    let hits = of_kind(&result.hits, SearchKind::StarType);
    let g = &hits[0];
    let systems = with_star(&s, "pc_g_star");
    assert!(systems.len() > 5, "more than the limit");
    assert_eq!(g.name.key, "sc_g", "the UI localises the class");
    assert_eq!(
        g.name_key, "g",
        "without game data, the key without its prefix"
    );
    assert_eq!(g.system_count, Some(u32::try_from(systems.len()).unwrap()));
    assert_eq!(g.systems.as_deref(), Some(systems.as_slice()));
    assert_eq!(g.system_id, None);
    assert_eq!(g.position, None);
    assert!(
        !systems.iter().all(|id| result.systems.contains(id)),
        "only the names \"g\" starts ring"
    );
    assert!(yellow.systems.is_empty(), "{:?}", yellow.systems);
    assert_eq!(
        of_kind(&yellow.hits, SearchKind::StarType)[0]
            .systems
            .as_deref(),
        Some(systems.as_slice()),
        "the hit lists the systems it rings when taken"
    );

    // The group comes before the systems a name matches.
    let kinds: Vec<SearchKind> = result.hits.iter().map(|h| h.kind).collect();
    assert_eq!(kinds[0], SearchKind::StarType, "{kinds:?}");
    assert!(kinds.contains(&SearchKind::System), "{kinds:?}");

    let m_giant = &of_kind(&find(&s, "red giant", 5, &star_loc), SearchKind::StarType)[0];
    assert_eq!(m_giant.name_key, "m giant");
    common::snapshot(
        "pulsar",
        &report(&of_kind(
            &find(&s, "pulsar", 5, &star_loc),
            SearchKind::StarType,
        )),
    );
}

#[test]
fn a_star_type_is_found_by_a_colour_word() {
    let s = open();
    for loc in [&no_loc as NameResolver<'_>, &star_loc] {
        assert_eq!(star_types(&s, "yellow", loc), ["sc_g"]);
        assert_eq!(star_types(&s, "Yellow star", loc), ["sc_g"]);
        assert_eq!(star_types(&s, "orange", loc), ["sc_k"]);
        assert_eq!(star_types(&s, "red", loc), ["sc_m", "sc_m_giant"]);
        assert_eq!(star_types(&s, "blue", loc), ["sc_b"]);
        assert_eq!(star_types(&s, "white", loc), ["sc_a", "sc_f"]);
        assert_eq!(
            star_types(&s, "yel", loc),
            ["sc_g"],
            "a colour's first letters"
        );
    }
    assert_eq!(star_types(&s, "brown", &no_loc), ["sc_t"]);
    assert_eq!(star_types(&open_4_5(), "brown", &no_loc), ["sc_t"]);
}

#[test]
fn a_star_type_counts_every_star_in_a_system() {
    let s = open();
    let pulsars = systems_of_type(&s, "pulsar");
    assert_eq!(pulsars, with_star(&s, "pc_pulsar"));
    assert!(
        pulsars.len() > of_class(&s, "sc_pulsar").len(),
        "binaries with a pulsar count"
    );

    // An X-ray binary is a class A star around a pulsar.
    let binary = of_class(&s, "sc_binary_1")[0];
    for query in ["binary", "a", "pulsar"] {
        assert!(systems_of_type(&s, query).contains(&binary), "{query}");
    }
    assert!(!systems_of_type(&s, "g").contains(&binary));

    // Two class B stars count their system once.
    let twin = of_class(&s, "sc_binary_5")[0];
    let b = systems_of_type(&s, "b");
    assert_eq!(b.iter().filter(|&&id| id == twin).count(), 1);
    assert_eq!(b, with_star(&s, "pc_b_star"));
}

#[test]
fn a_star_type_is_found_by_its_key_and_localised_name_at_a_word_start() {
    let s = open();
    for loc in [&no_loc as NameResolver<'_>, &star_loc] {
        assert_eq!(star_types(&s, "pul", loc), ["sc_pulsar"]);
        assert_eq!(star_types(&s, "PULSAR", loc), ["sc_pulsar"]);
        assert_eq!(star_types(&s, "black", loc), ["sc_black_hole"]);
        assert_eq!(star_types(&s, "hole", loc), ["sc_black_hole"]);
        assert_eq!(star_types(&s, "neutron", loc), ["sc_neutron_star"]);
        assert!(star_types(&s, "ulsar", loc).is_empty(), "mid-word");
    }
    // Only the localised name says "dwarf" or "binary stars".
    assert!(star_types(&open_4_5(), "dwarf", &no_loc).is_empty());
    assert_eq!(star_types(&open_4_5(), "dwarf", &star_loc), ["sc_t"]);
    assert!(star_types(&s, "binary stars", &no_loc).is_empty());
    assert!(!star_types(&s, "binary stars", &star_loc).is_empty());
}

#[test]
fn classes_the_localisation_names_alike_are_one_star_type() {
    let s = open();
    let binaries: Vec<String> = (1..=10).map(|n| format!("sc_binary_{n}")).collect();
    let mut every: Vec<u32> = binaries.iter().flat_map(|c| of_class(&s, c)).collect();
    every.sort_unstable();

    let named = of_kind(&find(&s, "binary", 50, &star_loc), SearchKind::StarType);
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0].star_class.as_deref(), Some("sc_binary_1"));
    assert_eq!(named[0].systems.as_deref(), Some(every.as_slice()));

    // Without game data each class is its own type, named by its key.
    let keyed = star_types(&s, "binary", &no_loc);
    let mut sorted = binaries.clone();
    sorted.sort();
    assert_eq!(keyed, sorted);
}

#[test]
fn a_scenario_has_no_star_types() {
    let mut s = common::fixture::EXPORTED.open();
    let initializers = s
        .graph()
        .systems
        .values()
        .map(|system| (system.initializer.clone(), "sc_g".to_owned()))
        .collect();
    s.set_star_classes(StarClasses {
        initializers,
        ..StarClasses::default()
    });
    assert!(
        s.graph()
            .systems
            .values()
            .any(|system| system.star_class == "sc_g")
    );
    assert!(star_types(&s, "g", &star_loc).is_empty());
    assert!(star_types(&s, "yellow", &star_loc).is_empty());
}
