//! What a deletion does for what it leaves: a removed colony's leaders are free and its sector has
//! another capital, a fleet on its way to a deleted system stays, a patrol goes on, a project under
//! way has a planet, and no fleet waits for a deleted one to merge.

use sgf_core::entity::EntityKind;
use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use common::damage::{rewrite, row};
use common::diff::consistent_step;
use common::edit::{insert_after, megastructure_row, open_4_5_edited};
use common::{SAMPLE_4_6_LATE, current, entity_text, from_text, text};

fn late() -> Session {
    Session::open(SAMPLE_4_6_LATE).expect("open the late sample")
}

fn late_edited(edit: impl FnOnce(&mut String)) -> Session {
    let session = late();
    let mut gamestate = text(&session);
    edit(&mut gamestate);
    from_text(gamestate, session.doc().meta().to_vec())
}

/// `row` with the block that opens with the line `opening` taken out.
fn without(row: &str, opening: &str) -> String {
    let start = row.find(opening).expect(opening);
    let tabs: String = opening.chars().take_while(|&c| c == '\t').collect();
    let close = format!("\n{tabs}}}\n");
    let end = start + row[start..].find(&close).expect("its close") + close.len();
    format!("{}{}", &row[..start], &row[end..])
}

/// Apply `op`, and check that undo puts every byte back.
fn applied(session: &mut Session, op: Op) {
    let before = current(session);
    let sent = format!("{op:?}");
    (session.apply(op)).unwrap_or_else(|e| panic!("{sent}: {e}"));
    let mut undone = session.clone();
    undone.undo().expect("undo").expect("an edit");
    assert!(current(&undone) == before, "{sent} is not undone");
}

/// Governor 33554670 of colony 47, on planet 5730, and the sector it is the capital of.
#[test]
fn a_removed_colony_frees_its_governor_and_gives_its_sector_another_capital() {
    let mut session = late();
    let governor = entity_text(&session, EntityKind::Leader, 33_554_670);
    let sector = entity_text(&session, EntityKind::Sector, 11);
    applied(&mut session, Op::RemoveColony { body: 5730 });
    assert_eq!(
        entity_text(&session, EntityKind::Leader, 33_554_670),
        without(&governor, "\t\tlocation=\n")
    );
    // Of colonies 51, 54 and 81, 54 has the most pops.
    assert_eq!(
        entity_text(&session, EntityKind::Sector, 11),
        sector.replacen("\t\tlocal_capital=47\n", "\t\tlocal_capital=54\n", 1)
    );
}

/// Leader 67109286 governs colonies 4 and 28, both aboard arkships, and has a council seat.
#[test]
fn a_governor_of_two_colonies_keeps_the_other_and_the_council_seat() {
    let mut session = late();
    let governor = entity_text(&session, EntityKind::Leader, 67_109_286);
    let other = row(&text(&session), "colony", 4);
    let other = text(&session)[other].to_owned();
    applied(&mut session, Op::DeleteFleet { fleet: 321 });
    let left = entity_text(&session, EntityKind::Leader, 67_109_286);
    assert_eq!(left, without(&governor, "\t\tlocation=\n"));
    assert!(left.contains("\t\tcouncil_location=\n"));
    let now = text(&session);
    assert_eq!(now[row(&now, "colony", 4)], other);
}

/// Army 60 defends colony 0, on planet 7, and leader 88 is given the command of it.
#[test]
fn a_removed_colony_frees_its_general() {
    let mut session = common::open_edited(|text| {
        let at = row(text, "army", 60);
        let end = text[at.clone()].rfind("\t}").expect("its close");
        text.insert_str(at.start + end, "\t\tleader=88\n");
        rewrite(text, "leaders", 88, "\t\t\tid=0\n", "\t\t\tid=60\n");
    });
    let general = entity_text(&session, EntityKind::Leader, 88);
    let planet = planet_of(&session, 0);
    applied(&mut session, Op::RemoveColony { body: planet });
    assert_eq!(
        entity_text(&session, EntityKind::Leader, 88),
        without(&general, "\t\tlocation=\n")
    );
}

/// The planet colony `colony` is on.
fn planet_of(session: &Session, colony: u32) -> u32 {
    let text = text(session);
    let line = text
        .find(&format!("\n\t\t\tcolony={colony}\n"))
        .expect("it");
    let open = text[..line].rfind("\n\t\t{").expect("its planet");
    let id = text[..open].rsplit('\n').next().expect("its id");
    id.trim_matches(['\t', '=']).parse().expect("a number")
}

/// Remove the colony on planet `body`, and check that sector `id` of `count` systems goes.
fn sector_goes(id: u32, count: usize, body: u32) -> Session {
    let mut session = late();
    let sector = entity_text(&session, EntityKind::Sector, id);
    let numbers = |key: &str| -> Vec<u32> {
        let list = &sector[sector.find(key).expect(key) + key.len()..];
        let list = &list[..list.find('}').expect("its close")];
        list.split_whitespace()
            .filter_map(|id| id.parse().ok())
            .collect()
    };
    let systems = numbers("systems=\n\t\t{");
    assert_eq!(systems.len(), count);
    let before: Vec<String> = (systems.iter())
        .map(|&id| entity_text(&session, EntityKind::System, id))
        .collect();
    applied(&mut session, Op::RemoveColony { body });
    let now = text(&session);
    assert!(
        now[now.find("\nsectors=\n").expect("sectors")..].contains(&format!("\n\t{id}=none\n"))
    );
    let was_in = format!("\t\tsector={id}\n");
    for (&system, was) in systems.iter().zip(&before) {
        let left = was.replacen(&was_in, "\t\tsector=4294967295\n", 1);
        let system = entity_text(&session, EntityKind::System, system);
        match was.contains(&format!("\t\tplanet={body}\n")) {
            true => assert!(system.contains("\t\tsector=4294967295\n")),
            false => assert_eq!(system, left),
        }
    }
    let owner = sector.split("\t\towner=").nth(1).expect("its owner");
    let owner = owner
        .lines()
        .next()
        .expect("an id")
        .parse()
        .expect("a number");
    let country = entity_text(&session, EntityKind::Country, owner);
    let owned = country.split("\t\tsectors=\n").nth(1).expect("its sectors");
    let owned = owned.split("\n\t\t}\n").next().expect("its close");
    assert!(
        !owned
            .split_whitespace()
            .any(|owned| owned == id.to_string()),
        "{owned}"
    );
    session
}

/// Sector 23, seven systems of country 16777220 whose one colony is on planet 1050.
#[test]
fn a_sector_with_no_colony_left_goes() {
    sector_goes(23, 7, 1050);
}

/// Colony 7, on planet 116, is the capital of country 16777223 and of its core sector 5, which has
/// three more. Colony 25, in sector 14, has the most pops of those the empire keeps.
#[test]
fn a_core_sector_goes_when_the_empires_capital_moves_to_another() {
    let session = sector_goes(5, 20, 116);
    let country = entity_text(&session, EntityKind::Country, 16_777_223);
    assert!(country.contains("\t\tcapital=25\n"));
    let sector = entity_text(&session, EntityKind::Sector, 14);
    assert_eq!(sector, entity_text(&late(), EntityKind::Sector, 14));
}

/// Colony 1, on planet 26, is the capital of country 16777217 and of its core sector 1. Colony 38,
/// in the same sector, has the most pops of those the empire keeps.
#[test]
fn a_core_sector_stays_with_the_empires_capital_in_it() {
    let mut session = late();
    let sector = entity_text(&session, EntityKind::Sector, 1);
    applied(&mut session, Op::RemoveColony { body: 26 });
    assert_eq!(
        entity_text(&session, EntityKind::Sector, 1),
        sector.replacen("\t\tlocal_capital=1\n", "\t\tlocal_capital=38\n", 1)
    );
}

/// The empire of country 16777219 started in system 172 and has its capital aboard an arkship.
#[test]
fn an_empires_old_starting_system_goes() {
    let mut session = late();
    let empire = entity_text(&session, EntityKind::Country, 16_777_219);
    assert!(empire.contains("starting_system=172\n"));
    applied(&mut session, Op::DeleteSystem { system: 172 });
    let empire = entity_text(&session, EntityKind::Country, 16_777_219);
    assert!(empire.contains("starting_system=172\n"));
}

/// Sector 13 has two systems, and its colony is in the first.
#[test]
fn a_sector_goes_with_its_last_system() {
    // The colony is its capital still, in a system of another sector.
    let mut session = late_edited(|text| {
        rewrite(text, "sectors", 13, "\t\t\t34 397 \n", "\t\t\t397 \n");
        rewrite(
            text,
            "galactic_object",
            34,
            "\t\tsector=13\n",
            "\t\tsector=14\n",
        );
        rewrite(
            text,
            "sectors",
            14,
            "\t\tsystems=\n\t\t{\n\t\t\t",
            "\t\tsystems=\n\t\t{\n\t\t\t34 ",
        );
    });
    applied(&mut session, Op::DeleteSystem { system: 397 });
    let now = text(&session);
    assert!(now[now.find("\nsectors=\n").expect("sectors")..].contains("\n\t13=none\n"));
}

/// Fleets 1398, the Champions Forge Arena, and 835 are on their way to system 305.
#[test]
fn a_fleet_on_its_way_to_a_deleted_system_drops_its_order() {
    let mut session = late();
    let fleets = [835, 1398].map(|id| (id, entity_text(&session, EntityKind::Fleet, id)));
    applied(&mut session, Op::DeleteSystem { system: 305 });
    for (id, was) in fleets {
        assert_eq!(
            entity_text(&session, EntityKind::Fleet, id),
            without(&was, "\t\tcurrent_order=\n"),
            "fleet {id}"
        );
    }
}

/// Fleet 200 stands at planet 880, a step of its patrol, and fleet 202 is on its way there.
#[test]
fn a_patrol_at_a_deleted_planet_starts_its_next_step() {
    let mut session = late();
    let [at, coming] = [200, 202].map(|id| entity_text(&session, EntityKind::Fleet, id));
    applied(&mut session, Op::DeleteBody { body: 880 });
    assert_eq!(
        entity_text(&session, EntityKind::Fleet, 200),
        without(&at, "\t\t\t\tcurrent=\n")
    );
    assert_eq!(entity_text(&session, EntityKind::Fleet, 202), coming);
}

/// The two blocks of a project that say it is at planet `planet`.
fn at_planet(planet: u32) -> String {
    format!(
        "\t\t\t\tcoordinate=\n\t\t\t\t{{\n\t\t\t\t\ttype=2\n\t\t\t\t\tid={planet}\n\t\t\t\t}}\n\t\t\t\tcarrier=\n\t\t\t\t{{\n\t\t\t\t\ttype=planet\n\t\t\t\t\treference={planet}\n\t\t\t\t}}\n"
    )
}

/// Project 7 of country 184549427, whose capital is on planet 233, in progress at `planet`.
fn project_at(planet: u32) -> Session {
    late_edited(|text| {
        rewrite(
            text,
            "country",
            184_549_427,
            &at_planet(233),
            &at_planet(planet),
        );
    })
}

fn country_after(mut session: Session, op: Op) -> String {
    applied(&mut session, op);
    entity_text(&session, EntityKind::Country, 184_549_427)
}

#[test]
fn a_project_under_way_at_a_deleted_planet_goes_on_at_the_capital() {
    let late = late();
    let country = entity_text(&late, EntityKind::Country, 184_549_427);
    assert!(country.contains(&at_planet(233)));
    assert_eq!(
        country_after(project_at(234), Op::DeleteBody { body: 234 }),
        country
    );
    // Planet 3220 is in system 305.
    let left = country_after(project_at(3220), Op::DeleteSystem { system: 305 });
    assert!(left.contains(&at_planet(233)));
    // The empire's one colony is on planet 233, so it has no capital to go on at.
    let left = country_after(late, Op::DeleteBody { body: 233 });
    assert!(left.contains(&at_planet(233)));
    // One not begun is the game's to take out.
    let status = "\t\t\t\tstatus=in_progress\n";
    let mut waiting = late_edited(|text| {
        rewrite(
            text,
            "country",
            184_549_427,
            &at_planet(233),
            &at_planet(234),
        );
        rewrite(text, "country", 184_549_427, status, "");
    });
    applied(&mut waiting, Op::DeleteBody { body: 234 });
    let left = entity_text(&waiting, EntityKind::Country, 184_549_427);
    assert!(left.contains(&at_planet(234)));
}

/// The project of the empire whose capital goes is at the one it gets: colony 38, on planet 160.
#[test]
fn a_project_goes_to_the_capital_an_empire_gets() {
    let mut session = late_edited(|text| {
        let project = format!(
            "\t\t\tspecial_project=\n\t\t\t{{\n\t\t\t\tid=7000\n{}\t\t\t\tstatus=completed\n\t\t\t}}\n",
            at_planet(26)
        );
        let first = "\t\t\tspecial_project=\n";
        rewrite(
            text,
            "country",
            16_777_217,
            first,
            &format!("{project}{first}"),
        );
    });
    applied(&mut session, Op::DeleteBody { body: 26 });
    let country = entity_text(&session, EntityKind::Country, 16_777_217);
    assert!(country.contains("\t\tcapital=38\n"));
    assert!(country.contains(&format!("\t\t\t\tid=7000\n{}", at_planet(160))));
}

/// Project 11 of country 16777219, whose capital is aboard an arkship, is completed at planet 1943.
#[test]
fn a_project_goes_when_the_capital_is_aboard_an_arkship() {
    let mut session = late();
    let was = entity_text(&session, EntityKind::Country, 16_777_219);
    applied(&mut session, Op::DeleteBody { body: 1943 });
    assert_eq!(
        entity_text(&session, EntityKind::Country, 16_777_219),
        without(&was, "\t\t\tspecial_project=\n\t\t\t{\n\t\t\t\tid=11\n")
    );
}

/// Fleet 33556139 waits for fleet 16779392 alone, and 2146 for six.
#[test]
fn no_fleet_waits_for_a_deleted_one_to_merge() {
    let mut session = late();
    let [one, six] = [33_556_139, 2146].map(|id| entity_text(&session, EntityKind::Fleet, id));
    applied(&mut session, Op::DeleteFleet { fleet: 16_779_392 });
    assert_eq!(
        entity_text(&session, EntityKind::Fleet, 33_556_139),
        without(&one, "\t\tincoming_merges=\n")
    );
    applied(&mut session, Op::DeleteFleet { fleet: 2240 });
    assert_eq!(
        entity_text(&session, EntityKind::Fleet, 2146),
        six.replacen(" 2240 ", " ", 1)
    );
}

/// A mod's ring section, row 16, tied to segment 2447 of Lachium.
#[test]
fn a_ring_goes_whose_section_names_its_segment() {
    let mut session = open_4_5_edited(|text| {
        megastructure_row(text, 16, "ring_world_ruined", 203, "\t\tplanet=2447\n");
        insert_after(
            text,
            &["\ngalactic_object=\n{\n", "\n\t203=\n\t{\n", "\t\t\t10 11 "],
            "16 ",
        );
        insert_after(
            text,
            &["\n\t\t2447=\n\t\t{\n"],
            "\t\t\tmegastructures=\n\t\t\t{\n\t\t\t\t16 \n\t\t\t}\n",
        );
    });
    let op = Op::DeleteRingWorld {
        system: 203,
        radius: None,
        rings: None,
    };
    consistent_step(&mut session, "ring", op);
    let now = text(&session);
    assert!(now.contains("\n\t\t2447=none\n"));
    assert!(now.contains("\n\t16=none\n"));
}
