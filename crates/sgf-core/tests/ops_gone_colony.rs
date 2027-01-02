//! A planet that still names a colony the save no longer has, as a long game leaves some, is read
//! and edited as the uncolonised planet it is, and keeps the line.

use sgf_core::entity::{EntityAddr, EntityKind, get_entity, get_planet_page};
use sgf_core::ops::{ClassChange, Op, PlanetClassRule};
use sgf_core::session::Session;

use crate::common;
use common::diff::plain_report;
use common::edit::{planet_text, replace_once, system_text};
use common::references::{assert_consistent, check, described};
use common::{
    SAMPLE_4_5, SAMPLE_4_5_LATE, SAMPLE_4_6, SAMPLE_4_6_LATE, assert_refusals, entity_text, holds,
    open_edited_sample, planets, text,
};

/// A late save's savannah planet whose colony is gone.
struct Gone {
    path: &'static str,
    body: u32,
    colony: u32,
    system: u32,
    /// A neighbouring system.
    to: u32,
    /// For the names of the snapshots.
    version: &'static str,
}

impl Gone {
    fn open(&self) -> Session {
        let mut session = Session::open(self.path).expect("open");
        session.warm_details().expect("build details");
        session
    }

    #[track_caller]
    fn assert_uncolonised(&self, session: &Session) {
        let page = get_planet_page(session.doc(), self.body).expect("its page");
        assert_eq!(page.colony, None);

        let addr = EntityAddr::new(EntityKind::Planet, self.body);
        let view = get_entity(session.doc(), addr, &[]).expect("its data");
        let labels: Vec<String> = view.overview.iter().map(|f| f.label.to_string()).collect();
        assert_eq!(labels, ["Class", "Size", "Orbits", "Deposits"]);

        let bodies = planets(session, self.system);
        let raw = bodies.iter().find(|b| b.id == self.body).expect("the body");
        assert_eq!((raw.colonised, raw.colony, raw.pops), (false, None, 0));

        let line = format!("\n\t\t\tcolony={}\n", self.colony);
        assert!(planet_text(session, self.body).contains(&line));
    }

    /// `op` on a copy of `opened`, which an undo puts back as the file was.
    #[track_caller]
    fn edited(&self, opened: &Session, op: Op) -> (Session, String) {
        let mut session = opened.clone();
        let result = session.apply(op).expect("an uncolonised planet's edit");
        let report = plain_report(&session, &result);
        let mut undone = session.clone();
        undone.undo().expect("undo").expect("an op to undo");
        assert!(holds(&undone, opened.doc().original()), "undo drifted");
        (session, report)
    }

    /// Read the planet, then change its class, move it and delete it.
    fn check(&self) -> Session {
        let opened = self.open();
        let (body, system) = (self.body, self.system);
        self.assert_uncolonised(&opened);

        let named = [
            format!("colony #{}", self.colony),
            format!("planet #{body}"),
        ];
        let findings = described(&check(opened.doc().original()));
        let about = |(_, said, _): &&(_, String, _)| named.iter().any(|name| said.contains(name));
        assert_eq!(findings.iter().find(about), None);

        let barren = Op::SetBodyClass {
            body,
            from: rule("pc_savannah", ClassChange::Any),
            to: rule("pc_barren", ClassChange::Uncolonised),
            districts: Vec::new(),
            model: None,
        };
        let (changed, _) = self.edited(&opened, barren);
        let was = planet_text(&opened, body);
        let is = was.replacen("\"pc_savannah\"", "\"pc_barren\"", 1);
        let mut expected = text(&opened);
        replace_once(&mut expected, &was, &is);
        assert!(holds(&changed, expected.as_bytes()), "only the class");
        self.assert_uncolonised(&changed);

        let says = format!("There's no colony on planet #{body}.");
        assert_refusals(
            &mut opened.clone(),
            [(Op::RemoveColony { body }, says.as_str())],
        );

        let to = self.to;
        let (moved, report) = self.edited(&opened, Op::MoveBodyToSystem { body, to, at: None });
        common::snapshot(&format!("gone_colony_move_{}", self.version), &report);
        assert_consistent(&moved, "move");

        let (deleted, report) = self.edited(&opened, Op::DeleteBody { body });
        common::snapshot(&format!("gone_colony_delete_{}", self.version), &report);
        assert_consistent(&deleted, "delete");

        let queries = opened.save("clearing").expect("a save");
        let clearing = queries.ring_world_clearing(system).expect("the clearing");
        assert!(clearing.bodies.contains(&body));
        assert_eq!(clearing.colonies, [0; 0]);
        opened
    }
}

fn rule(class: &str, change: ClassChange) -> PlanetClassRule {
    PlanetClassRule {
        class: class.to_owned(),
        change,
        models: 3,
    }
}

#[test]
fn a_4_5_planet_whose_colony_is_gone_is_uncolonised() {
    let gone = Gone {
        path: SAMPLE_4_5_LATE,
        body: 4200,
        colony: 155,
        system: 381,
        to: 232,
        version: "4_5",
    };
    gone.check();
}

#[test]
fn a_4_6_planet_whose_colony_is_gone_is_uncolonised_and_goes_with_its_system() {
    let gone = Gone {
        path: SAMPLE_4_6_LATE,
        body: 3732,
        colony: 74,
        system: 365,
        to: 208,
        version: "4_6",
    };
    let opened = gone.check();
    let (deleted, _) = gone.edited(&opened, Op::DeleteSystem { system: 365 });
    let edited = text(&deleted);
    for id in 3727..=3733 {
        assert!(edited.contains(&format!("\n\t\t{id}=none\n")), "{id}");
    }
    assert!(edited.contains("\n\t365=none\n"));
    assert_consistent(&deleted, "delete the system");
}

/// The game leaves the row a tombstone until a later colony takes its slot.
#[test]
fn a_colony_left_as_a_tombstone_is_no_colony() {
    let session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        name_colony(gamestate, 585, 999);
        replace_once(gamestate, "\ncolony=\n{", "\ncolony=\n{\n\t999=none");
    });
    let page = get_planet_page(session.doc(), 585).expect("its page");
    assert_eq!(page.colony, None);
}

/// The game leaves a `capital` that names a dead colony as it is.
#[test]
fn a_capital_that_is_gone_stands_in_no_system() {
    let session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        name_colony(gamestate, 585, 999);
        let country = gamestate.find("\ncountry=\n").expect("the countries");
        let capital = "\n\t\tcapital=";
        let at = country + gamestate[country..].find(capital).expect("a capital") + capital.len();
        let end = at + gamestate[at..].find('\n').expect("its line's end");
        gamestate.replace_range(at..end, "999");
    });
    let first = &session.graph().countries[0];
    assert_eq!((first.id, first.capital_system), (0, None));
}

/// Arkship 6 of the 4.6 sample with the id of a colony that is gone aboard.
#[test]
fn a_ship_whose_colony_is_gone_takes_none_to_another_system() {
    let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let ships = gamestate.find("\nships=\n").expect("the ships");
        let ship = ships + gamestate[ships..].find("\n\t6=\n").expect("ship 6");
        let key = "\n\t\tcolony=";
        let at = ship + gamestate[ship..].find(key).expect("its colony") + key.len();
        gamestate.replace_range(at..=at, "999");
    });
    let ship = entity_text(&session, EntityKind::Ship, 6);
    assert!(ship.contains("\n\t\tcolony=999\n"), "{ship}");
    let fleet = ship
        .lines()
        .find_map(|line| line.strip_prefix("\t\tfleet="))
        .expect("its fleet");
    let fleet = fleet.parse().expect("an id");
    session
        .apply(Op::MoveFleet {
            fleet,
            system: 467,
            at: (30.0, 40.0),
            body: None,
        })
        .expect("move the arkship");
    let system = system_text(&session, 467);
    assert!(system.contains(&format!("\t\t\t{fleet} \n")), "{system}");
    assert!(!system.contains("ship_colonies="), "{system}");
}

/// Planet 21 of the 4.5 sample, under country 1's mining station in its home system.
#[test]
fn a_planet_whose_colony_is_gone_goes_with_its_station_to_another_empire() {
    let mut session =
        open_edited_sample(SAMPLE_4_5, |gamestate, _| name_colony(gamestate, 21, 999));
    let held = |session: &Session| {
        let planet = planet_text(session, 21);
        assert!(planet.contains("\n\t\t\tcolony=999\n"), "{planet}");
        let controller = planet
            .lines()
            .find_map(|line| line.strip_prefix("\t\t\tcontroller="))
            .expect("its controller")
            .to_owned();
        let [from, to] = [1, 0].map(|country| controlled_planets(session, country));
        (controller, from, to)
    };
    let of_1 = vec![18, 15, 26, 17, 20, 19, 27, 24, 21];
    let of_0 = vec![2, 0, 14, 13, 10, 8];
    assert_eq!(held(&session), ("1".to_owned(), of_1, of_0));

    let country = Some(0);
    session
        .apply(Op::SetSystemOwner {
            system: 463,
            country,
        })
        .expect("hand the system over");
    let of_0 = vec![2, 0, 14, 13, 10, 8, 15, 17, 18, 19, 20, 21, 24, 26, 27];
    assert_eq!(held(&session), ("0".to_owned(), Vec::new(), of_0));

    session.undo().expect("undo").expect("an op to undo");
    assert!(holds(&session, session.doc().original()), "undo drifted");
}

/// Country `id`'s `controlled_planets`, in the save's order.
fn controlled_planets(session: &Session, id: u32) -> Vec<u32> {
    let country = entity_text(session, EntityKind::Country, id);
    let (_, list) = country
        .split_once("\n\t\tcontrolled_planets=\n\t\t{")
        .expect("the list");
    let (list, _) = list.split_once('}').expect("the list's end");
    list.split_whitespace()
        .map(|id| id.parse().expect("an id"))
        .collect()
}

/// Write planet `planet`, which has no colony, as naming colony `colony`.
fn name_colony(gamestate: &mut String, planet: u32, colony: u32) {
    let table = gamestate.find("\nplanets=\n").expect("the planets");
    let row = format!("\n\t\t{planet}=\n");
    let start = table + gamestate[table..].find(&row).expect("the planet");
    let class = "\n\t\t\tplanet_class=";
    let at = start + gamestate[start..].find(class).expect("its class");
    gamestate.insert_str(at, &format!("\n\t\t\tcolony={colony}"));
}
