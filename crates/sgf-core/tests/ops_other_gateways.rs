//! Gateways of a type of their own, as the install says a bypass type is one: added with
//! connections to every other of the type or with none, as the install says where it leads, moved
//! and deleted, and refused when the install says nothing of the type.

use sgf_core::entity::views::EntityKind;
use sgf_core::format::save::ring_world::{GatewayLinks, RingWorldTypes};
use sgf_core::ops::{MegastructurePlace, Op};
use sgf_core::session::Session;

use crate::common;
use crate::ops_add_megastructure::{add, at_point, remove};
use common::diff::consistent_step;
use common::edit::{bypass_ids, bypass_table, replace_once, system_text};
use common::{assert_refusals, current, entity_text, open_4_5, open_edited_sample, text};

const TYPE: &str = "other_gateway";

fn told(mut session: Session, links: GatewayLinks) -> Session {
    let types = RingWorldTypes::default().with_gateways([(TYPE.to_owned(), links)]);
    session.set_ring_world_types(types);
    session
}

fn build(system: u32) -> Op {
    build_as(system, true)
}

fn build_as(system: u32, active: bool) -> Op {
    add(system, at_point("other_gateway_restored", TYPE, active))
}

fn shift(megastructure: u32) -> Op {
    Op::MoveMegastructure {
        megastructure,
        at: MegastructurePlace::Free { x: 80.0, y: -160.0 },
        marks: Default::default(),
    }
}

fn delete(megastructure: u32) -> Op {
    Op::DeleteMegastructure {
        megastructure,
        dismantle: None,
        marks: Default::default(),
    }
}

/// Bypass `id`'s row in the table.
fn bypass(session: &Session, id: u32) -> String {
    let text = text(session);
    let table = bypass_table(&text);
    let start = table.find(&format!("\n\t{id}=\n")).expect("the row") + 1;
    let end = start + table[start..].find("\n\t}").expect("its end");
    table[start..end].to_owned()
}

/// The ids bypass `id` lists under `key`.
fn ids(session: &Session, id: u32, key: &str) -> Vec<u32> {
    let row = bypass(session, id);
    let Some((_, list)) = row.split_once(&format!("\t\t{key}=\n\t\t{{\n")) else {
        return Vec::new();
    };
    let ids = list.split_once('}').expect("its end").0;
    ids.split_whitespace()
        .map(|id| id.parse().expect("an id"))
        .collect()
}

/// A type that leads to every other of its kind is linked as the base game's gateways are: an
/// inactive one too, in `connections` alone. The base game's own four stay as they are.
#[test]
fn a_type_that_leads_to_every_other_is_connected() {
    let mut session = told(open_4_5(), GatewayLinks::EveryOther);
    let gateways = [3, 4, 5, 6].map(|id| bypass(&session, id));
    consistent_step(&mut session, "the first", build(1));
    consistent_step(&mut session, "the second", build(216));
    consistent_step(&mut session, "one that is shut", build_as(2, false));
    let links = |session: &Session, key| [23, 24, 25].map(|id| ids(session, id, key));
    assert_eq!(
        links(&session, "connections"),
        [vec![24, 25], vec![23, 25], vec![23, 24]]
    );
    assert_eq!(
        links(&session, "active_connections"),
        [vec![24], vec![23], vec![]]
    );
    assert_eq!([3, 4, 5, 6].map(|id| bypass(&session, id)), gateways);

    session.apply(remove(18)).expect("take the shut one out");
    assert_eq!(ids(&session, 23, "connections"), [24]);
    assert_eq!(ids(&session, 24, "connections"), [23]);
    consistent_step(&mut session, "the delete", delete(16));
    assert!(ids(&session, 24, "connections").is_empty());
    assert!(ids(&session, 24, "active_connections").is_empty());
}

/// Rows 16 and 17 and their bypasses 23 and 24 take the ids past the sample's highest.
#[test]
fn two_that_lead_to_one_other_are_added_unconnected_moved_and_deleted() {
    let mut session = told(open_4_5(), GatewayLinks::OneOther);
    let gateways = [3, 4, 5, 6].map(|id| bypass(&session, id));
    consistent_step(&mut session, "the first", build(1));
    consistent_step(&mut session, "the second", build(216));
    for (id, row) in [(23, 16), (24, 17)] {
        let bypass = bypass(&session, id);
        assert!(bypass.contains(&format!("type=\"{TYPE}\"")), "{bypass}");
        assert!(bypass.contains(&format!("id={row}\n")), "{bypass}");
        for key in ["connections=", "active_connections=", "linked_to="] {
            assert!(!bypass.contains(key), "{bypass}");
        }
    }
    assert_eq!([3, 4, 5, 6].map(|id| bypass(&session, id)), gateways);

    consistent_step(&mut session, "the move", shift(16));
    let row = entity_text(&session, EntityKind::Megastructure, 16);
    assert!(row.contains("x=80\n") && row.contains("y=-160\n"), "{row}");
    assert!(row.contains("bypass=23\n"), "{row}");

    session.apply(remove(17)).expect("take the second out");
    consistent_step(&mut session, "the delete", delete(16));
    assert_eq!(current(&session), session.doc().original());
}

/// Gateways 3 and 4 of the 4.5 sample, rows 6 and 7, made the other type and linked to each
/// other as a script links them.
#[test]
fn one_from_the_file_moves_with_its_link_and_leaves_none_behind() {
    let edited = open_edited_sample(common::SAMPLE_4_5, |text, _| {
        for (id, other) in [(3, 4), (4, 3)] {
            let start = text.find("\nbypasses=\n{\n").expect("the bypasses");
            let start = start
                + text[start..]
                    .find(&format!("\n\t{id}=\n"))
                    .expect("the row");
            let end = start + text[start..].find("\n\t}\n").expect("its end") + 3;
            let owner = id + 3;
            let row = format!(
                "\n\t{id}=\n\t{{\n\t\ttype=\"{TYPE}\"\n\t\tactive=no\n\t\tconnections=\n\t\t{{\n\t\t\t{other} \n\t\t}}\n\t\tlinked_to={other}\n\t\towner=\n\t\t{{\n\t\t\ttype=6\n\t\t\tid={owner}\n\t\t}}\n\t}}"
            );
            text.replace_range(start..end, &row);
        }
    });
    let mut session = told(edited, GatewayLinks::OneOther);
    let linked = bypass(&session, 4);
    consistent_step(&mut session, "the move", shift(6));
    assert_eq!(bypass(&session, 4), linked);
    consistent_step(&mut session, "the delete", delete(6));
    assert!(!bypass_ids(&session).contains(&3));
    let left = bypass(&session, 4);
    assert!(
        !left.contains("linked_to=3") && !left.contains("\t3 "),
        "{left}"
    );
    assert!(!system_text(&session, 116).contains("bypasses="));
}

#[test]
fn a_type_the_install_says_nothing_of_is_refused() {
    let mut session = open_edited_sample(common::SAMPLE_4_5, |text, _| {
        replace_once(
            text,
            "\n\t3=\n\t{\n\t\ttype=\"gateway\"",
            &format!("\n\t3=\n\t{{\n\t\ttype=\"{TYPE}\""),
        );
    });
    assert_refusals(
        &mut session,
        [
            (
                build(1),
                "Can't add other_gateway_restored there, because adding it hasn't been tested in game.",
            ),
            (
                shift(6),
                "Can't move Gateway ruined #6, because moving it hasn't been tested in game.",
            ),
            (
                delete(6),
                "Can't delete Gateway ruined #6, because deleting it hasn't been tested in game.",
            ),
        ],
    );
}
