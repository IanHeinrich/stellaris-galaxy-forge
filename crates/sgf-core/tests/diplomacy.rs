//! How the empires of the sample saves stand with each other, against what the files say.

use std::path::Path;

use sgf_core::date::GameDate;
use sgf_core::document::Document;
use sgf_core::entity::get_diplomacy;
use sgf_core::projections::name::NameTemplate;
use sgf_core::views::diplomacy::{
    Bloc, BlocHead, Diplomacy, EmpireStanding, EmpireStandingKind, Federation, OpinionReason, Pact,
    Relation, Subject, Truce, War, WarMember, WarSide,
};

use crate::common;
use common::damage::{rewrite, section, spoil};
use common::examples::scenario;
use common::{SAMPLE, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, load, load_3_4, open_edited_sample};

fn of(path: &str) -> Diplomacy {
    get_diplomacy(&Document::load(Path::new(path)).expect("load"))
}

fn day(text: &str) -> Option<GameDate> {
    Some(text.parse().expect("a date"))
}

/// What `country` holds of `other`, which it has met.
fn held(diplomacy: &Diplomacy, country: u32, other: u32) -> Relation {
    let held = |each: &&Relation| (each.country, each.other) == (country, other);
    let found: Vec<&Relation> = diplomacy.relations.iter().filter(held).collect();
    let [relation] = found[..] else {
        panic!("{country} holds {} relations with {other}", found.len());
    };
    relation.clone()
}

fn count(diplomacy: &Diplomacy, keep: impl Fn(&Relation) -> bool) -> usize {
    (diplomacy.relations.iter().filter(|each| keep(each))).count()
}

fn holding(diplomacy: &Diplomacy, pact: Pact) -> usize {
    count(diplomacy, |each| each.pacts.contains(&pact))
}

fn member(country: u32, caller: u32) -> WarMember {
    WarMember {
        country,
        leader: false,
        caller: Some(caller),
    }
}

fn leader(country: u32) -> WarMember {
    WarMember {
        country,
        leader: true,
        caller: None,
    }
}

fn subject(agreement: u32, overlord: u32, subject: u32, preset: &str, since: &str) -> Subject {
    Subject {
        agreement,
        overlord,
        subject,
        preset: preset.to_owned(),
        since: day(since),
    }
}

#[test]
fn a_war_has_its_sides_who_called_whom_and_when_peace_can_be_forced() {
    let found = of(SAMPLE_4_5_LATE);
    let [war] = &found.wars[..] else {
        panic!("{} wars", found.wars.len());
    };
    assert_eq!(war.name.key, "war_vs_names");
    let read = War {
        id: 67_108_865,
        name: war.name.clone(),
        since: day("2390.06.12"),
        attackers: WarSide {
            members: vec![
                leader(16_777_219),
                member(16_777_220, 16_777_219),
                member(15, 16_777_220),
                member(0, 15),
                member(452_984_906, 0),
                member(1, 100_663_304),
                member(16_777_218, 1),
            ],
            goal: Some("wg_subjugation".to_owned()),
            exhaustion: 0.40499,
            forced_peace: None,
        },
        defenders: WarSide {
            members: vec![leader(16_777_221), member(16_777_225, 16_777_221)],
            goal: Some("wg_conquest".to_owned()),
            exhaustion: 0.28112,
            forced_peace: day("2410.09.02"),
        },
    };
    assert_eq!(*war, read);
}

#[test]
fn federations_have_their_president_members_and_associates() {
    let found = of(SAMPLE_4_5_LATE);
    let [first, second] = &found.federations[..] else {
        panic!("{} federations", found.federations.len());
    };
    let league = Federation {
        id: 1,
        name: first.name.clone(),
        kind: "default_federation".to_owned(),
        leader: Some(16_777_221),
        members: vec![16_777_225, 16_777_221],
        associates: vec![],
        level: 2,
        experience: 3468.0775,
        cohesion: 100.0,
        since: day("2273.09.21"),
    };
    assert_eq!(*first, league);
    assert_ne!(first.name, NameTemplate::default());
    assert_eq!(second.leader, Some(16_777_219));
    assert_eq!(
        second.members,
        [15, 16_777_219, 0, 452_984_906, 16_777_220, 1, 16_777_218]
    );
    assert_eq!(second.associates, [285_212_749]);
    assert_eq!((second.level, second.experience), (4, 16470.53));
}

#[test]
fn subjects_have_their_overlord_and_the_kind_of_agreement() {
    let found = of(SAMPLE_4_5_LATE);
    let bulwark = "preset_bulwark_mean_03";
    let scholarium = "preset_scholarium_mean_01";
    let ids: Vec<u32> = found.subjects.iter().map(|each| each.agreement).collect();
    let [a, b, c, d, e] = ids[..] else {
        panic!("{} subjects", ids.len());
    };
    let read = [
        subject(a, 16_777_219, 1, bulwark, "2298.04.01"),
        subject(
            b,
            16_777_219,
            16_777_218,
            "preset_vassal_mean_03",
            "2298.06.04",
        ),
        subject(
            c,
            16_777_219,
            16_777_220,
            "preset_protectorate",
            "2269.03.06",
        ),
        subject(d, 15, 0, bulwark, "2294.10.17"),
        subject(e, 15, 452_984_906, scholarium, "2335.03.16"),
    ];
    assert_eq!(found.subjects, read);
    assert_eq!(a, 16_777_217);
}

#[test]
fn a_bloc_is_a_federation_or_an_overlord_outside_one_with_its_subjects() {
    let found = of(SAMPLE_4_6_LATE);
    let [federation] = &found.federations[..] else {
        panic!("{} federations", found.federations.len());
    };
    // 16777219 is an associate of the federation, which makes it no member.
    assert_eq!(federation.associates, [16_777_219]);
    let blocs = [
        Bloc {
            head: BlocHead::Federation(federation.id),
            countries: vec![
                6,
                16_777_220,
                16_777_221,
                16_777_223,
                16_777_224,
                67_108_921,
                184_549_427,
                285_212_705,
            ],
        },
        Bloc {
            head: BlocHead::Overlord(16_777_219),
            countries: vec![14, 16_777_217, 16_777_219, 16_777_225],
        },
    ];
    assert_eq!(found.blocs, blocs);
}

/// The counts are of the `relation` blocks with `communications` in each file.
#[test]
fn relations_hold_what_each_country_has_of_the_others_it_has_met() {
    let found = of(SAMPLE_4_5_LATE);
    assert_eq!(found.relations.len(), 2318);
    assert_eq!(count(&found, |each| each.level.is_some()), 970);
    assert_eq!(count(&found, |each| each.closed_borders), 305);
    assert_eq!(count(&found, |each| each.favours > 0), 18);
    assert_eq!(holding(&found, Pact::Alliance), 44);
    assert_eq!(holding(&found, Pact::Commercial), 34);
    assert_eq!(holding(&found, Pact::Research), 28);
    assert_eq!(holding(&found, Pact::Migration), 24);
    assert_eq!(holding(&found, Pact::NonAggression), 2);
    assert_eq!(holding(&found, Pact::Embassy), 64);
    let one = Relation {
        country: 16_777_219,
        other: 1,
        level: Some(759.0),
        reasons: held(&found, 16_777_219, 1).reasons,
        trust: 100.0,
        favours: 0,
        pacts: vec![Pact::Alliance, Pact::Embassy],
        rival: false,
        closed_borders: false,
        // It names truce 83886083, which is over.
        truce: None,
    };
    assert_eq!(held(&found, 16_777_219, 1), one);
    assert_eq!(count(&found, |each| each.truce.is_some()), 0);

    let found = of(SAMPLE_4_6_LATE);
    assert_eq!(found.relations.len(), 1742);
    assert_eq!(count(&found, |each| each.truce.is_some()), 114);
    let one = held(&found, 16_777_217, 6);
    assert_eq!((one.level, one.trust), (Some(351.0), 49.3));
    let contracts = OpinionReason {
        modifier: "opinion_completed_contract_small".to_owned(),
        value: 985.75,
    };
    let of_overlord = held(&found, 16_777_217, 16_777_219);
    assert_eq!(of_overlord.reasons[0], contracts);
    let war = Truce {
        since: day("2298.05.04"),
        kind: "war".to_owned(),
    };
    assert_eq!(one.truce, Some(war));
}

#[test]
fn an_early_or_old_save_has_relations_and_no_wars() {
    let found = get_diplomacy(&load());
    assert_eq!(found.relations.len(), 196);
    let alliance = BlocHead::Federation(found.federations[0].id);
    let together = Bloc {
        head: alliance,
        countries: vec![51, 52, 16_777_223],
    };
    assert_eq!(found.blocs, [together]);
    assert_eq!((found.wars.len(), found.unread), (0, 0));

    let found = get_diplomacy(&load_3_4());
    assert_eq!(found.relations.len(), 392);
    assert_eq!(count(&found, |each| each.level.is_some()), 29);
    assert_eq!(count(&found, |each| each.closed_borders), 3);
    assert!(!found.empires.is_empty());
    let rest = Diplomacy {
        empires: vec![],
        relations: vec![],
        ..found
    };
    assert_eq!(rest, Diplomacy::default());
}

#[test]
fn only_what_deals_as_an_empire_is_one() {
    let found = of(SAMPLE_4_5_LATE);
    let of_kind = |kind| {
        let empires = found.empires.iter();
        let ids: Vec<u32> = (empires.filter(|each| each.kind == kind))
            .map(|each: &EmpireStanding| each.country)
            .collect();
        ids.len()
    };
    assert_eq!(of_kind(EmpireStandingKind::Empire), 11);
    assert_eq!(of_kind(EmpireStandingKind::Fallen), 1);
    assert_eq!(of_kind(EmpireStandingKind::Awakened), 1);
}

#[test]
fn a_scenario_has_no_diplomacy() {
    assert_eq!(get_diplomacy(scenario().doc()), Diplomacy::default());
}

/// No sample save has a rival, a defensive pact or a guarantee. The lines are as 4.6.2 writes them.
#[test]
fn a_rival_a_defensive_pact_and_a_guarantee_are_each_held_by_one_side() {
    let session = open_edited_sample(SAMPLE, |gamestate, _| {
        let of_51 = "\t\t\t\towner=16777223\n\t\t\t\tcountry=51\n";
        let held = "\t\t\t\tdefensive_pact=1\n\t\t\t\tguarantee=1\n\t\t\t\tis_rival=yes\n\t\t\t\ttruce=7\n";
        rewrite(
            gamestate,
            "country",
            16_777_223,
            of_51,
            &format!("{of_51}{held}"),
        );
        let truces = section(gamestate, "truce");
        let row = "\t7=\n\t{\n\t\tstart_date=\"2205.01.01\"\n\t\ttruce_type=alliance\n\t}\n";
        gamestate.replace_range(truces, &format!("truce=\n{{\n{row}}}"));
    });
    let found = get_diplomacy(session.doc());
    let one = held(&found, 16_777_223, 51);
    assert!(one.rival);
    let pacts = [
        Pact::Alliance,
        Pact::Defensive,
        Pact::Guarantee,
        Pact::Migration,
        Pact::Embassy,
    ];
    assert_eq!(one.pacts, pacts);
    let truce = Truce {
        since: day("2205.01.01"),
        kind: "alliance".to_owned(),
    };
    assert_eq!(one.truce, Some(truce));

    let other = held(&found, 51, 16_777_223);
    assert_eq!((other.rival, other.truce), (false, None));
    assert_eq!(
        other.pacts,
        [Pact::Alliance, Pact::Migration, Pact::Embassy]
    );
}

#[test]
fn what_cannot_be_read_is_counted_and_the_rest_is_there() {
    let session = open_edited_sample(SAMPLE, |gamestate, _| {
        spoil(gamestate, "country", 51);
    });
    let found = get_diplomacy(session.doc());
    assert_eq!(found.unread, 1);
    assert_eq!(count(&found, |each| each.country == 51), 0);
    assert_eq!(found.federations.len(), 1);
    assert_eq!(held(&found, 16_777_223, 51).other, 51);
}
