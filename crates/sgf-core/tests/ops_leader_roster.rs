//! Hiring, adding, dismissing and moving leaders on the sample saves: the diff each writes is
//! snapshotted, the lists read as changed, the inverse writes the original bytes back, and no
//! reference is broken that was not before.

use sgf_core::entity::views::EntityKind;
use sgf_core::entity::{get_leader_candidates, get_leaders, get_new_leader_defaults};
use sgf_core::ops::{Op, SavedTable};
use sgf_core::projections::name::{NameTemplate, NameVariable};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{LeaderBackground, NewLeader};
use sgf_core::views::leaders::{LeaderDesign, LeaderView};

use crate::common;
use common::diff::snapshot_step;
use common::{assert_refusals, current, entity_text, holds, open, open_4_5, open_4_6};

const PLAYER: u32 = 0;
/// The 4.4 player's ruler, whose `design` repeats their name.
const RULER: u32 = 671_088_662;
/// The 4.4 player's scientist, in command of ship 1.
const SCIENTIST: u32 = 687_865_873;
/// The fifth of the 4.4 player's twelve candidates, of whom 490 is the last.
const CANDIDATE: u32 = 16_777_268;
const LAST_CANDIDATE: u32 = 490;
/// A 4.4 empire, with its ruler, its head of research on ship 7 and its envoy at first
/// contact 7.
const OTHER: u32 = 1;
const OTHER_RULER: u32 = 905_969_679;
const COUNCILLOR: u32 = 654_311_435;
const CONTACT_ENVOY: u32 = 822_083_597;
/// Another, with its heir, who is its envoy to the only federation, and its envoy to country 52.
const THIRD: u32 = 16_777_223;
const HEIR: u32 = 16_777_280;
const EMBASSY_ENVOY: u32 = 48;
/// The 4.4 sample's first dead leader, `178=none`, and the id their slot gives next.
const DEAD: u32 = 178;
const REUSED: u32 = 16_777_394;

fn recruit(leader: u32) -> Op {
    Op::RecruitLeader { leader }
}

fn dismiss(leader: u32) -> Op {
    Op::RemoveLeader { leader }
}

fn move_to(leader: u32, country: u32) -> Op {
    Op::SetLeaderEmpire { leader, country }
}

fn add(country: u32, leader: NewLeader) -> Op {
    let leader = Box::new(leader);
    Op::AddLeader { country, leader }
}

fn word(key: &str) -> NameTemplate {
    NameTemplate {
        key: key.to_owned(),
        ..NameTemplate::default()
    }
}

fn typed(name: &str) -> NameTemplate {
    NameTemplate {
        literal: true,
        ..word(name)
    }
}

/// A scientist of the kind the UI makes: the defaults of `country`, with a rolled name.
fn scientist(session: &Session, country: u32) -> NewLeader {
    let defaults = get_new_leader_defaults(session.doc(), country)
        .expect("the country")
        .expect("one that has leaders");
    let part = |name: &str, key| NameVariable {
        name: name.to_owned(),
        value: word(key),
    };
    NewLeader {
        class: "scientist".to_owned(),
        species: defaults.species,
        portrait: defaults.portrait,
        name: NameTemplate {
            variables: vec![part("1", "HUMAN1_CHR_Guo"), part("2", "HUMAN1_CHR_Ouyang")],
            ..word("%LEADER_2%")
        },
        age: 34,
        level: 1,
        gender: Some("female".to_owned()),
        traits: vec!["leader_trait_adaptable".to_owned()],
        ethic: defaults.ethic,
        job: Some("physicist".to_owned()),
        background_stratum: defaults.stratum.then(|| "specialist".to_owned()),
        background: defaults.background,
        ..NewLeader::default()
    }
}

/// A leader with everything a hired paragon has.
fn paragon(session: &Session, country: u32) -> NewLeader {
    NewLeader {
        class: "commander".to_owned(),
        portrait: "par_renown_02".to_owned(),
        name: typed("Captain Io"),
        level: 5,
        tier: Some("leader_tier_renowned".to_owned()),
        traits: vec![
            "subclass_commander_admiral".to_owned(),
            "leader_trait_principled_2".to_owned(),
        ],
        job: None,
        background_stratum: None,
        background: None,
        flags: vec!["renowned_militarist2".to_owned()],
        custom_description: Some("militarist2_desc".to_owned()),
        custom_catch_phrase: Some("militarist2_catch_phrase".to_owned()),
        design: Some(LeaderDesign {
            portrait: "par_renown_02".to_owned(),
            texture: Some(0),
            attachment: Some(0),
            clothes: Some(0),
        }),
        ..scientist(session, country)
    }
}

fn owned(session: &Session, country: u32) -> Vec<LeaderView> {
    get_leaders(session.doc(), session.graph(), country).expect("the country")
}

fn owns(session: &Session, country: u32, leader: u32) -> bool {
    owned(session, country).iter().any(|l| l.id == leader)
}

fn pool(session: &Session, country: u32) -> Vec<u32> {
    let pool = get_leader_candidates(session.doc(), country).expect("the country");
    pool.leaders.iter().map(|leader| leader.id).collect()
}

fn last_made(session: &Session) -> u32 {
    let text = common::text(session);
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix("last_created_leader="));
    line.expect("the counter").parse().expect("an id")
}

/// [`snapshot_step`] `op` on `session`, and check that its inverse, `restores` whole entities or
/// not, writes the original bytes. Returns the session as edited.
#[track_caller]
fn step(mut session: Session, op: Op, restores: bool, snapshot: &str) -> Session {
    let inverse = snapshot_step(&mut session, snapshot, op).inverse;
    assert_eq!(matches!(inverse, Op::RestoreEntities { .. }), restores);
    let edited = session.clone();
    session.apply_inverse(inverse).expect("the inverse");
    assert!(holds(&session, session.doc().original()), "{snapshot}");
    edited
}

/// The lines of the save that name `leader`, whose id no other table has.
fn naming(session: &Session, leader: u32) -> Vec<String> {
    let id = leader.to_string();
    let names = |line: &str| line.split([' ', '\t', '=']).any(|word| word == id);
    let text = common::text(session);
    let lines = text.lines().filter(|line| names(line));
    lines.map(|line| line.trim().to_owned()).collect()
}

#[test]
fn a_hired_candidate_leaves_the_pool_and_the_last_takes_their_place() {
    let today = "2206.11.16".parse().expect("a date");
    let was = pool(&open(), PLAYER);
    assert_eq!((was[4], was[11]), (CANDIDATE, LAST_CANDIDATE));
    let mut session = step(open(), recruit(CANDIDATE), true, "recruited_4_4");
    let hired = owned(&session, PLAYER);
    let hired = hired.iter().find(|l| l.id == CANDIDATE).expect("hired");
    assert_eq!(hired.hired, Some(today));
    let left = pool(&session, PLAYER);
    assert_eq!(left[4], LAST_CANDIDATE);
    assert_eq!(left[..4], was[..4]);
    assert_eq!(left[5..], was[5..11]);

    // The one now in the middle goes the same way, and the list goes with its last id.
    let first = left[0];
    for leader in left {
        session.apply(recruit(leader)).expect("hired");
    }
    assert!(pool(&session, PLAYER).is_empty());
    assert!(owns(&session, PLAYER, first));
    let country = entity_text(&session, EntityKind::Country, PLAYER);
    let module = country.find("standard_leader_module=").expect("its module");
    assert!(
        country[module..]
            .starts_with("standard_leader_module=\n\t\t\t{\n\t\t\t\tenabled=yes\n\t\t\t}")
    );

    for (session, leader, name) in [
        (open(), LAST_CANDIDATE, "recruited_the_last_4_4"),
        (open_4_5(), pool(&open_4_5(), PLAYER)[1], "recruited_4_5"),
        (open_4_6(), pool(&open_4_6(), PLAYER)[1], "recruited_4_6"),
    ] {
        assert!(owns(
            &step(session, recruit(leader), true, name),
            PLAYER,
            leader
        ));
    }
}

#[test]
fn a_new_leader_takes_a_dead_slot_first_and_reads_as_given() {
    let new = scientist(&open(), PLAYER);
    let session = step(open(), add(PLAYER, new.clone()), false, "added_4_4");
    assert_eq!(last_made(&session), REUSED);
    let leaders = owned(&session, PLAYER);
    let added = leaders.iter().find(|l| l.id == REUSED).expect("added");
    assert_eq!((added.age, added.level), (new.age, new.level));
    assert_eq!((&added.name, &added.traits), (&new.name, &new.traits));
    assert_eq!(added.species, Some(new.species));
    assert_eq!(added.hired, Some("2206.11.16".parse().expect("a date")));
    assert!(added.posting.is_none() && added.council_seat.is_none());

    // No leader of the 4.6 sample is dead, and its version writes a stratum.
    let new = scientist(&open_4_6(), PLAYER);
    assert!(new.background_stratum.is_some());
    let session = step(open_4_6(), add(PLAYER, new), false, "added_4_6");
    assert!(owns(&session, PLAYER, 113));
    assert_eq!(last_made(&session), 113);

    let session = open_4_5();
    let new = paragon(&session, PLAYER);
    let session = step(session, add(PLAYER, new), false, "added_paragon_4_5");
    let id = last_made(&session);
    let leaders = owned(&session, PLAYER);
    let added = leaders.iter().find(|l| l.id == id).expect("added");
    assert_eq!(added.tier.as_deref(), Some("leader_tier_renowned"));
    assert_eq!(added.flags, ["renowned_militarist2"]);
    assert!(added.renamable && added.design.is_some());
}

#[test]
fn an_added_leader_dismissed_gives_the_slot_back() {
    for mut session in [open(), open_4_6()] {
        let mut states = vec![current(&session)];
        let mut ids = Vec::new();
        for new in [scientist(&session, PLAYER), paragon(&session, PLAYER)] {
            session.apply(add(PLAYER, new)).expect("added");
            ids.push(last_made(&session));
            states.push(current(&session));
        }
        for &id in ids.iter().rev() {
            let added = states.pop().expect("a state");
            let result = session.apply(dismiss(id)).expect("dismissed");
            assert!(holds(&session, states.last().expect("the one before")));
            session.apply_inverse(result.inverse).expect("added again");
            assert!(holds(&session, &added), "{id}: the inverse of a dismissal");
            session.undo().expect("undo").expect("the add");
        }
    }
}

/// The slot of a leader dismissed is the next to take, and gives back their tombstone.
#[test]
fn a_new_leader_may_take_the_slot_of_one_dismissed() {
    let mut session = open_4_6();
    let gone = 85;
    let hired = session.apply(recruit(gone));
    hired.expect("85 is a candidate");
    session.apply(dismiss(gone)).expect("dismissed");
    let dismissed = current(&session);
    let new = scientist(&session, PLAYER);
    session.apply(add(PLAYER, new)).expect("added");
    let id = gone + (1 << 24);
    assert_eq!(last_made(&session), id);
    let level = |leader| Op::SetLeaderLevel {
        leader,
        level: 3,
        offer: Vec::new(),
    };
    assert_refusals(
        &mut session,
        [
            (level(gone), "leader 85 does not exist"),
            (dismiss(gone), "leader 85 does not exist"),
        ],
    );
    session.apply(level(id)).expect("the new one is edited");
    session.undo().expect("undo").expect("the level");
    session.apply(dismiss(id)).expect("dismissed");
    assert!(holds(&session, &dismissed));
}

#[test]
fn a_dismissed_leader_leaves_only_their_tombstone() {
    for (leader, country, snapshot) in [
        (SCIENTIST, PLAYER, "dismissed_scientist"),
        (COUNCILLOR, OTHER, "dismissed_councillor"),
        (OTHER_RULER, OTHER, "dismissed_ruler"),
        (CONTACT_ENVOY, OTHER, "dismissed_envoy_at_a_first_contact"),
    ] {
        assert!(naming(&open(), leader).len() > 2, "{leader}");
        let session = step(open(), dismiss(leader), true, snapshot);
        assert_eq!(naming(&session, leader), [format!("{leader}=none")]);
        assert!(!owns(&session, country, leader));
    }
    // These ids are other tables' too, so the snapshots show what named the leader.
    step(
        open(),
        dismiss(HEIR),
        true,
        "dismissed_heir_at_a_federation",
    );
    step(
        open(),
        dismiss(EMBASSY_ENVOY),
        true,
        "dismissed_envoy_at_an_empire",
    );
}

#[test]
fn a_moved_leader_leaves_their_posts_and_joins_the_other_empire() {
    for (leader, from, to, snapshot) in [
        (COUNCILLOR, OTHER, PLAYER, "moved_councillor"),
        (RULER, PLAYER, OTHER, "moved_ruler"),
        (HEIR, THIRD, PLAYER, "moved_heir_at_a_federation"),
        (
            CONTACT_ENVOY,
            OTHER,
            PLAYER,
            "moved_envoy_at_a_first_contact",
        ),
    ] {
        let session = step(open(), move_to(leader, to), true, snapshot);
        assert!(!owns(&session, from, leader));
        let leaders = owned(&session, to);
        let moved = leaders.iter().find(|l| l.id == leader).expect("moved");
        assert!(moved.posting.is_none() && moved.council_seat.is_none());
        assert!(!moved.ruler && !moved.heir);
        assert!(
            owned(&session, from)
                .iter()
                .all(|l| !l.ruler || l.id != leader)
        );
        let text = entity_text(&session, EntityKind::Leader, leader);
        assert!(text.contains(&format!("\t\tcountry={to}\n\t\tcreator={from}\n")));
    }
    // One an op added is moved as any other, and dismissed from where they went.
    let mut session = open();
    let new = scientist(&session, PLAYER);
    session.apply(add(PLAYER, new)).expect("added");
    session.apply(move_to(REUSED, OTHER)).expect("moved");
    assert!(owns(&session, OTHER, REUSED) && !owns(&session, PLAYER, REUSED));
    session.apply(dismiss(REUSED)).expect("dismissed");
    assert!(holds(&session, session.doc().original()));
}

/// The 4.5 sample's player has an idle envoy and a scientist. Each place no sample names a
/// leader in is written into it, as the late saves of `docs/format-notes.md` have it.
#[test]
fn a_leader_leaves_the_posts_only_a_later_save_has() {
    let envoy = envoy_4_5();
    let session = common::open_edited_sample(common::SAMPLE_4_5, |gamestate, _| {
        let mut put = |from: &str, to: &str| {
            assert!(gamestate.contains(from), "{from:?}");
            *gamestate = gamestate.replacen(from, to, 1);
        };
        put(
            "\nspy_networks=\n{\n\t0=\n\t{\n",
            &format!("\nspy_networks=\n{{\n\t0=\n\t{{\n\t\tleader={envoy}\n"),
        );
        put(
            "\ngalactic_community=\n{\n",
            &format!("\ngalactic_community=\n{{\n\temissaries=\n\t{{\n\t\t{envoy} \n\t}}\n"),
        );
        put(
            "\npatron_relations=\n{\n\t0=\n\t{\n",
            &format!(
                "\npatron_relations=\n{{\n\t0=\n\t{{\n\t\tleaders=\n\t\t{{\n\t\t\t4294967295 {envoy} 4294967295 \n\t\t}}\n"
            ),
        );
        let rift = format!(
            "\t\t0=\n\t\t{{\n\t\t\texplorer_fleet=4294967295\n\t\t\tleader={envoy}\n\t\t\texplorer=0\n\t\t\tstatus=finished\n\t\t}}\n"
        );
        put(
            "\nspy_networks=\n",
            &format!(
                "\nsaved_leaders=\n{{\n\tsgf_saved={envoy}\n\tsgf_other=1\n}}\nsaved_event_target=\n{{\n\ttype=leader\n\tid={envoy}\n\topener_id=4294967295\n\tname=\"sgf_target\"\n}}\nastral_rifts=\n{{\n\trifts=\n\t{{\n{rift}\t}}\n}}\nspy_networks=\n"
            ),
        );
    });
    let edited = step(
        session.clone(),
        dismiss(envoy),
        true,
        "dismissed_from_later_posts",
    );
    // The finished rift and the event target keep them, as the game leaves both.
    assert_eq!(
        naming(&edited, envoy),
        [
            format!("id={envoy}"),
            format!("leader={envoy}"),
            format!("{envoy}=none"),
        ]
    );
    step(session, move_to(envoy, 1), true, "moved_from_later_posts");
}

/// The first of the 4.5 player's envoys with no post, whose id no other table has.
fn envoy_4_5() -> u32 {
    let session = open_4_5();
    owned(&session, PLAYER)
        .iter()
        .find(|l| l.class == "envoy" && l.posting.is_none() && naming(&session, l.id).len() == 2)
        .expect("an idle envoy")
        .id
}

/// A first contact that is over keeps its envoy, whoever is gone since.
#[test]
fn a_finished_first_contact_keeps_its_leader() {
    let line = format!("leader={CONTACT_ENVOY}");
    let session = common::open_edited(|gamestate| {
        let contact = gamestate
            .find(&format!("\t\t\t{line}\n"))
            .expect("the contact");
        let status = "status=in_progress";
        let at = contact + gamestate[contact..].find(status).expect("its status");
        gamestate.replace_range(at..at + status.len(), "status=finished");
    });
    let edited = step(
        session,
        dismiss(CONTACT_ENVOY),
        true,
        "dismissed_after_the_contact",
    );
    assert!(naming(&edited, CONTACT_ENVOY).contains(&line));
}

#[test]
fn what_the_save_cannot_take_is_refused() {
    // Every country of the samples has a list of leaders, the tiyanki among them.
    let mut session = common::open_edited(|gamestate| {
        let tiyanki = gamestate
            .find("\n\t18=\n\t{\n\t\tcustom_name=")
            .expect("country 18");
        let list = "\t\towned_leaders=\n";
        let at = tiyanki + gamestate[tiyanki..].find(list).expect("its leaders");
        let end = at + gamestate[at..].find("\t\t}\n").expect("their end") + 4;
        gamestate.replace_range(at..end, "");
    });
    let new = scientist(&session, PLAYER);
    let with = |change: fn(&mut NewLeader)| {
        let mut new = new.clone();
        change(&mut new);
        add(PLAYER, new)
    };
    let none = 18;
    let no_leaders = "country 18 has no leaders of its own, so it takes none";
    let defaults = get_new_leader_defaults(session.doc(), none);
    assert_eq!(defaults.expect("the country"), None);
    assert_refusals(
        &mut session,
        [
            (recruit(DEAD), "leader 178 does not exist"),
            (recruit(999_999), "leader 999999 does not exist"),
            (
                recruit(RULER),
                "leader 671088662 cannot change: no empire has them as a candidate",
            ),
            (dismiss(DEAD), "leader 178 does not exist"),
            (
                dismiss(CANDIDATE),
                "leader 16777268 cannot change: no empire has them as a leader",
            ),
            (move_to(DEAD, OTHER), "leader 178 does not exist"),
            (
                move_to(CANDIDATE, OTHER),
                "leader 16777268 cannot change: no empire has them as a leader",
            ),
            (move_to(SCIENTIST, 999_999), "country 999999 does not exist"),
            (move_to(SCIENTIST, none), no_leaders),
            (
                move_to(SCIENTIST, PLAYER),
                "leader #687865873 is already empire #0's",
            ),
            (add(999_999, new.clone()), "country 999999 does not exist"),
            (add(none, new.clone()), no_leaders),
            (with(|l| l.level = 0), "a leader's level may not be zero"),
            (
                with(|l| l.species = 999_999),
                "species 999999 does not exist",
            ),
            (
                with(|l| l.background = Some(LeaderBackground::Planet { planet: 999_999 })),
                "planet 999999 does not exist",
            ),
            (
                with(|l| l.background = Some(LeaderBackground::Ship { ship: 999_999 })),
                "ship 999999 does not exist",
            ),
            (with(|l| l.class.clear()), "empty text for: a leader class"),
            (with(|l| l.name.key.clear()), "empty text for: a name"),
        ],
    );
}

#[test]
fn a_leader_kept_as_dead_is_refused() {
    let head = format!("\n\t{SCIENTIST}=\n\t{{\n");
    let mut session = common::open_edited(|gamestate| {
        let died = format!("{head}\t\tdeath_date=\t\t\"2206.01.01\"\n");
        *gamestate = gamestate.replacen(&head, &died, 1);
    });
    let gone = "leader 687865873 does not exist";
    assert_refusals(
        &mut session,
        [
            (dismiss(SCIENTIST), gone),
            (move_to(SCIENTIST, OTHER), gone),
        ],
    );
}

/// A reopened save reads as the session did.
#[test]
fn a_saved_roster_reads_back() {
    let mut session = open();
    let new = scientist(&session, PLAYER);
    for op in [
        recruit(CANDIDATE),
        dismiss(SCIENTIST),
        add(PLAYER, new),
        move_to(COUNCILLOR, PLAYER),
    ] {
        session.apply(op).expect("applies");
    }
    let reopened = common::reopened(&mut session);
    for country in [PLAYER, OTHER] {
        assert_eq!(owned(&reopened, country), owned(&session, country));
        assert_eq!(pool(&reopened, country), pool(&session, country));
    }
}

#[test]
fn a_restore_names_a_leaders_posts_by_their_tables() {
    let mut session = open();
    let inverse = session.apply(dismiss(HEIR)).expect("dismissed").inverse;
    let Op::RestoreEntities { entities, .. } = inverse else {
        panic!("not a restore");
    };
    let tables: Vec<SavedTable> = entities.iter().map(|entity| entity.table).collect();
    assert_eq!(
        tables,
        [
            SavedTable::Country,
            SavedTable::Leader,
            SavedTable::Federation
        ]
    );
}
