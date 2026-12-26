//! Deleting a 4.6 system with what stands in it: each kind of contents written as the game
//! leaves it a month after its own removal, and undone byte for byte.

use sgf_core::entity::views::EntityKind;

use crate::common;
use crate::ops_delete_system::{HOMEWORLD, OCCIDAN, TWO_STARBASES, delete, open_4_6_edited};
use common::diff::{consistent_step, round_trip, snapshot_step};
use common::edit::{insert_after, replace_once};
use common::{current, open_4_6};

/// The sample without the saved event target `name` on system `system`.
fn untargeted(system: u32, name: &str) -> sgf_core::session::Session {
    open_4_6_edited(|text| {
        let block = format!(
            "saved_event_target=\n{{\n\ttype=galactic_object\n\tid={system}\n\topener_id=4294967295\n\tname=\"{name}\"\n}}\n"
        );
        replace_once(text, &block, "");
    })
}

/// Each kind of contents on the system the sample holds it in, deleted and snapshot.
#[test]
fn each_kind_goes_as_the_game_leaves_it() {
    for (name, system, description) in [
        (
            "owner_starbase_colony",
            478,
            "Deleted Zowod #478 and 4 lanes, with 1 colony, 1 starbase and 3 fleets",
        ),
        (
            "two_starbases",
            TWO_STARBASES,
            "Deleted Dmaxi #67 and 4 lanes, with 2 starbases and 3 fleets",
        ),
        ("fleet", 12, "Deleted Kunides #12 and 3 lanes, with 1 fleet"),
        (
            "unowned_megastructure",
            17,
            "Deleted Trabano #17 and 4 lanes, with 1 megastructure",
        ),
        (
            "gateway",
            32,
            "Deleted Aruz #32 and 4 lanes, with 1 megastructure",
        ),
        (
            "wormhole",
            307,
            "Deleted Pulcor #307 and 3 lanes, with 1 wormhole pair",
        ),
        (
            "lgate",
            321,
            "Deleted Iskanders Pride #321 and 2 lanes, with 1 megastructure",
        ),
        (
            "catapult",
            54,
            "Deleted Birana #54 and 2 lanes, with 1 megastructure",
        ),
        (
            "pre_ftl",
            HOMEWORLD,
            "Deleted Kuhlehm #86 and 2 lanes, with 1 colony and 1 pre-FTL country",
        ),
    ] {
        let mut session = open_4_6();
        let result = snapshot_step(&mut session, name, delete(system));
        assert_eq!(result.entry.description.to_string(), description);
        assert!(session.system(system).is_none());
    }
}

/// A marauder empire's home, too large to snapshot: its starbase and 19 fleets go, and undo
/// puts them back.
#[test]
fn a_marauder_home_goes() {
    let mut session = open_4_6();
    let result = consistent_step(&mut session, "marauders", delete(2));
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted Bir Zun #2 and 5 lanes, with 1 starbase and 19 fleets"
    );
}

/// An owned megastructure and a shroud tunnel stand in systems a saved event target names;
/// without the target, they go.
#[test]
fn an_owned_megastructure_and_a_shroud_tunnel_go() {
    let mut session = untargeted(50, "mindwarden_enclave_system");
    let result = snapshot_step(&mut session, "owned_megastructure", delete(50));
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted Halvam #50 and 2 lanes, with 1 starbase and 1 megastructure"
    );
    let mut session = open_4_6_edited(|text| {
        for name in ["shroud_tunnel_nexus", "shroudwalker_enclave_system"] {
            let block = format!(
                "saved_event_target=\n{{\n\ttype=galactic_object\n\tid=9\n\topener_id=4294967295\n\tname=\"{name}\"\n}}\n"
            );
            replace_once(text, &block, "");
        }
    });
    let result = snapshot_step(&mut session, "shroud_tunnel", delete(9));
    assert!(
        result
            .entry
            .description
            .to_string()
            .ends_with("with 1 starbase and 1 shroud tunnel"),
        "{}",
        result.entry.description
    );
}

/// A system in a sector leaves the sector's `systems`.
#[test]
fn a_sectors_system_leaves_it() {
    let mut session = open_4_6_edited(|text| {
        replace_once(
            text,
            "\t\tsystems=\n\t\t{\n\t\t\t459 \n\t\t}\n",
            "\t\tsystems=\n\t\t{\n\t\t\t459 516 \n\t\t}\n",
        );
        let table = text.find("\ngalactic_object=\n").expect("the systems");
        let at = table + text[table..].find("\n\t516=\n").expect("Occidan");
        let from = "\t\tsector=4294967295\n";
        let sector = at + text[at..].find(from).expect("its sector");
        text.replace_range(sector..sector + from.len(), "\t\tsector=0\n");
    });
    snapshot_step(&mut session, "sector", delete(OCCIDAN));
    let text = common::text(&session);
    assert!(text.contains("\t\tsystems=\n\t\t{\n\t\t\t459 \n\t\t}\n"));
}

/// A pre-FTL homeworld with a ruined ring world goes with its rows; undo and redo write back
/// and take out the country again.
#[test]
fn a_pre_ftl_country_comes_back_with_its_homeworld() {
    round_trip(open_4_6(), delete(457));
    let mut session = open_4_6();
    session.apply(delete(HOMEWORLD)).expect("delete");
    let gone = current(&session);
    assert!(common::text(&session).contains("\n\t234881050=none\n"));
    session.undo().expect("undo").expect("the deletion");
    assert_eq!(current(&session), session.doc().original());
    session.redo().expect("redo").expect("the deletion");
    assert_eq!(current(&session), gone);
}

/// A caravaneer's home goes with its fleets, and the saved event targets naming them stay
/// for the game, as 4.6.0 leaves a target whose entity is gone.
#[test]
fn a_caravaneer_home_leaves_its_event_targets() {
    let mut session = open_4_6();
    consistent_step(&mut session, "caravaneers", delete(28));
    let target =
        "\ttype=fleet\n\tid=156\n\topener_id=4294967295\n\tname=\"CaravaneerCustomCapital\"\n";
    assert!(common::text(&session).contains(target));
}

/// The preview gives the description the deletion would have, or its refusal, and writes
/// nothing.
#[test]
fn a_preview_describes_without_deleting() {
    let session = open_4_6();
    assert_eq!(
        session.describe_op(&delete(478)).map(|m| m.to_string()),
        Ok("Deleted Zowod #478 and 4 lanes, with 1 colony, 1 starbase and 3 fleets".to_owned())
    );
    assert_eq!(
        session.describe_op(&delete(459)).map_err(|m| m.to_string()),
        Err("Can't delete Korinth system #459, because it holds an empire's capital.".to_owned())
    );
    assert!(session.system(478).is_some());
    assert!(!session.is_dirty());
}

/// Another country's relation with the pre-FTL country goes, and a spy network on it becomes
/// a tombstone, as the game leaves them a month on.
#[test]
fn a_pre_ftl_countrys_relations_and_spy_networks_go() {
    let relation = "\t\t\trelation=\n\t\t\t{\n\t\t\t\towner=251658242\n\t\t\t\tcountry=234881050\n\t\t\t\tcontact=yes\n\t\t\t\tforeign_envoys=\n\t\t\t\t{\n\t\t\t\t\t234881082 \n\t\t\t\t}\n\t\t\t}\n";
    let network = "\nspy_networks=\n{\n\t0=\n\t{\n\t\towner=17\n\t\ttarget=";
    let mut session = open_4_6_edited(|text| {
        common::edit::insert_after(text, &["\t\trelations_manager=\n\t\t{\n"], relation);
        replace_once(
            text,
            &format!("{network}234881040\n"),
            &format!("{network}234881050\n"),
        );
    });
    consistent_step(&mut session, "relations", delete(HOMEWORLD));
    let text = common::text(&session);
    assert!(!text.contains(relation));
    assert!(text.contains("\nspy_networks=\n{\n\t0=none\n"));
}

/// The sample with the `from` that follows the last of `anchors` made `to`.
fn edited_where(anchors: &[&str], from: &str, to: &str) -> sgf_core::session::Session {
    open_4_6_edited(|text| {
        let mut at = 0;
        for anchor in anchors {
            at += text[at..]
                .find(anchor)
                .unwrap_or_else(|| panic!("{anchor:?}"));
        }
        at += text[at..].find(from).unwrap_or_else(|| panic!("{from:?}"));
        text.replace_range(at..at + from.len(), to);
    })
}

/// What names the system from elsewhere and goes with it, each snapshot: a dig site, a cosmic
/// storm's cluster and path, a psionic aura it is the source of with a system in it, an astral
/// rift, and a waystation network listing its starbase.
#[test]
fn what_names_it_goes_with_it() {
    let mut session = edited_where(
        &["\narchaeological_sites=\n", "\t\t0=\n"],
        "\t\t\t\tid=566\n",
        "\t\t\t\tid=5440\n",
    );
    snapshot_step(&mut session, "dig_site", delete(OCCIDAN));

    let storm = "\t\t0=\n\t\t{\n\t\t\ttype=\"gravity_storm\"\n\t\t\tstorm_current_path_index=2\n\t\t\tcluster=\n\t\t\t{\n\t\t\t\tobjects=\n\t\t\t\t{\n\t\t\t\t\t77 516 562 \n\t\t\t\t}\n\t\t\t}\n\t\t\tpath=\n\t\t\t{\n\t\t\t\t516 562 77 \n\t\t\t}\n\t\t}\n\t\t1=none\n";
    let mut session = open_4_6_edited(|text| {
        insert_after(text, &["\nstorms=\n{\n\tstorms=\n\t{\n"], storm);
    });
    snapshot_step(&mut session, "storm", delete(OCCIDAN));
    let text = common::text(&session);
    assert!(text.contains("\t\t\tstorm_current_path_index=1\n"));

    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\npsionic_auras=\n{\n\tpsionic_auras=\n\t{\n"],
            "\t\t0=\n\t\t{\n\t\t\tcountry=0\n\t\t\tsystem=516\n\t\t}\n\t\t1=none\n",
        );
        for system in ["516", "562"] {
            let at = text.find("\ngalactic_object=\n").expect("the systems");
            let at = at
                + text[at..]
                    .find(&format!("\n\t{system}=\n"))
                    .expect("the system");
            let at = at + text[at..].find("\t\touter_radius=").expect("its radius");
            text.insert_str(at, "\t\tpsionic_aura=0\n");
        }
    });
    snapshot_step(&mut session, "aura", delete(OCCIDAN));

    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\nastral_rifts=\n{\n\trifts=\n\t{\n"],
            "\t\t0=\n\t\t{\n\t\t\tcoordinate=\n\t\t\t{\n\t\t\t\torigin=516\n\t\t\t}\n\t\t}\n\t\t1=none\n",
        );
    });
    snapshot_step(&mut session, "rift", delete(OCCIDAN));

    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\nwaystation_networks=\n{\n"],
            "\t0=\n\t{\n\t\twaystations=\n\t\t{\n\t\t\t6 13 \n\t\t}\n\t}\n",
        );
    });
    snapshot_step(&mut session, "waystation", delete(TWO_STARBASES));
}

/// The app hears of the stations a network has left, on undo and redo too, though the one
/// that goes ran no wayline.
#[test]
fn the_other_stations_of_a_network_hear_of_it() {
    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\nwaystation_networks=\n{\n"],
            "\t0=\n\t{\n\t\twaystations=\n\t\t{\n\t\t\t6 13 45 \n\t\t}\n\t}\n",
        );
    });
    let whole = session.graph().waystations.clone();
    let rest: Vec<_> = whole
        .iter()
        .filter(|station| station.system != TWO_STARBASES)
        .cloned()
        .collect();
    assert_eq!((whole.len(), rest.len()), (3, 2));
    let applied = session.apply(delete(TWO_STARBASES)).expect("delete");
    let delta = session.edit_result(applied).delta;
    assert_eq!(delta.waystations, Some(rest.clone()));
    assert_eq!(delta.waylines, None);
    let undone = session.undo().expect("undo").expect("an op");
    assert_eq!(session.edit_result(undone).delta.waystations, Some(whole));
    let redone = session.redo().expect("redo").expect("an op");
    assert_eq!(session.edit_result(redone).delta.waystations, Some(rest));
}

/// The colonies of arkships in the system that are no capital go with them. The 4.5 sample
/// has two, and only a 4.6 save takes the deletion.
#[test]
fn arkships_colonies_go() {
    let mut session = common::open_edited_sample(common::SAMPLE_4_5, |_, meta| {
        *meta = meta.replacen("v4.5", "v4.6", 1);
    });
    let result = snapshot_step(&mut session, "arkships", delete(239));
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted Scorpio #239 and 4 lanes, with 2 colonies, 2 starbases and 2 fleets"
    );
    let text = common::text(&session);
    assert!(text.contains("\n\t28=none\n\t29=none\n"));
}

/// An army aboard a ship that goes goes with it. No colony lists one that is aboard.
#[test]
fn armies_aboard_ships_go() {
    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\nships=\n{\n", "\n\t653=\n\t{\n"],
            "\t\tarmy=164\n",
        );
        *text = text.replace("\t\t\t164 165 166 167 \n", "\t\t\t165 166 167 \n");
    });
    let result = consistent_step(&mut session, "carried", delete(12));
    assert!(
        common::text(&session).contains("\n\t164=none\n"),
        "{result:?}"
    );
}

/// A colony on a planet with no owner goes with nobody's lists.
#[test]
fn a_colony_with_no_owner_goes() {
    let mut session = edited_where(
        &["\nplanets=\n", "\n\t\t1170=\n"],
        "\t\t\towner=234881050\n",
        "",
    );
    consistent_step(&mut session, "ownerless", delete(HOMEWORLD));
}

/// A fleet's template goes with it and leaves its owner's `fleet_template_manager`, as the game
/// takes one.
#[test]
fn a_fleets_template_goes_with_it() {
    let mut session = open_4_6();
    let before = common::text(&session);
    let templates = |text: &str| {
        let at = text.find("\nfleet_template=\n").expect("the templates");
        let end = at + text[at..].find("\n}\n").expect("their end");
        text[at..end].to_owned()
    };
    let block = templates(&before);
    let at = block.find("\t\tfleet=130\n").expect("its template");
    let id = block[..at].rsplit('\t').nth(1).expect("its id");
    let id = id.split('=').next().expect("its id").to_owned();
    consistent_step(&mut session, "template", delete(12));
    let after = common::text(&session);
    assert!(
        templates(&after).contains(&format!("\n\t{id}=none\n")),
        "{id}"
    );
}

/// A megastructure the pre-FTL country owns goes with the country, which no edit of its
/// lists overlaps.
#[test]
fn a_pre_ftl_countrys_own_megastructure_goes_with_it() {
    let mut session = open_4_6_edited(|text| {
        let at = text.find("\nmegastructures=\n{\n").expect("the rows");
        let at = at + text[at..].find("\n\t5=\n").expect("the catapult");
        let origin = at + text[at..].find("\t\t\torigin=54\n").expect("its origin");
        text.replace_range(
            origin..origin + "\t\t\torigin=54\n".len(),
            "\t\t\torigin=86\n",
        );
        let listed = "\t\tmegastructures=\n\t\t{\n\t\t\t5 \n\t\t}\n";
        *text = text.replacen(listed, "", 1);
        insert_after(text, &["\ngalactic_object=\n{\n", "\n\t86=\n\t{\n"], listed);
        insert_after(
            text,
            &["\nmegastructures=\n{\n", "\n\t5=\n\t{\n"],
            "\t\towner=234881050\n",
        );
        insert_after(
            text,
            &["\ncountry=\n{\n", "\n\t234881050=\n\t{\n"],
            "\t\towned_megastructures=\n\t\t{\n\t\t\t5 \n\t\t}\n",
        );
    });
    let result = consistent_step(&mut session, "owned", delete(HOMEWORLD));
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted Kuhlehm #86 and 2 lanes, with 1 colony, 1 megastructure and 1 pre-FTL country"
    );
}

/// A system with no lane says none in its description.
#[test]
fn an_isolated_system_names_no_lanes() {
    let mut session = open_4_6();
    session.apply(delete(562)).expect("its only neighbour");
    let result = session.apply(delete(OCCIDAN)).expect("delete");
    assert_eq!(result.entry.description.to_string(), "Deleted Occidan #516");
}

/// A pre-FTL country edited as a station's controller and an anomaly's finder in its own
/// homeworld goes as its tombstone, written over those edits.
#[test]
fn a_pre_ftl_country_edited_as_a_controller_goes_whole() {
    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\nplanets=\n", "\n\t\t1168=\n\t\t{\n"],
            "\t\t\tcontroller=234881050\n\t\t\tshipclass_orbital_station=130\n",
        );
        insert_after(
            text,
            &["\ncountry=\n{\n", "\n\t234881050=\n\t{\n"],
            "\t\tevents=\n\t\t{\n\t\t\tanomalies=\n\t\t\t{\n\t\t\t\t1169 \n\t\t\t}\n\t\t}\n",
        );
    });
    consistent_step(&mut session, "controller", delete(HOMEWORLD));
    assert!(common::text(&session).contains("\n\t234881050=none\n"));
}

/// A starbase its system's `starbases` leaves out, as a mercenary enclave's is, goes with its
/// station's fleet rather than leaving a starbase with a dead station.
#[test]
fn an_unlisted_starbase_goes_with_its_station() {
    let mut session = edited_where(
        &["\ngalactic_object=\n", "\n\t478=\n", "\t\tstarbases=\n"],
        "\t\t\t13 \n",
        "\t\t\t4294967295 \n",
    );
    let result = consistent_step(&mut session, "unlisted", delete(478));
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted Zowod #478 and 4 lanes, with 1 colony, 1 starbase and 3 fleets"
    );
    let text = common::text(&session);
    let starbases = &text[text.find("\nstarbase_mgr=\n").expect("the starbases")..];
    assert!(starbases.contains("\n\t\t13=none\n"));
}

/// A starbase whose station's fleet stands in another system, as the game left one in a 4.5.2
/// save, takes the fleet out of that system's `fleet_presence` too.
#[test]
fn a_station_fleet_standing_elsewhere_leaves_the_system_it_stands_in() {
    let mut session = open_4_6_edited(|text| {
        let mut within = |anchors: &[&str], from: &str, to: &str| {
            let at = anchors.iter().fold(0, |at, anchor| {
                at + text[at..].find(anchor).expect("the anchor")
            });
            let at = at + text[at..].find(from).expect("the text");
            text.replace_range(at..at + from.len(), to);
        };
        within(
            &["\nfleet=\n", "\n\t25=\n", "\t\tmovement_manager=\n"],
            "origin=478\n",
            "origin=12\n",
        );
        let presence = "\t\tfleet_presence=\n";
        within(
            &["\ngalactic_object=\n", "\n\t478=\n", presence],
            "25 303 ",
            "303 ",
        );
        within(
            &["\ngalactic_object=\n", "\n\t12=\n", presence],
            "\t\t\t130 ",
            "\t\t\t130 25 ",
        );
    });
    consistent_step(&mut session, "elsewhere", delete(478));
    let fleets = &common::text(&session);
    let fleets = &fleets[fleets.find("\nfleet=\n").expect("the fleets")..];
    assert!(fleets.contains("\n\t25=none\n"));
}

/// Another empire's observation station over a pre-FTL world leaves its owner's
/// `owned_fleets` and `sensor_range_fleets`, though the pre-FTL country controls the planet.
#[test]
fn an_observation_station_leaves_its_owners_lists() {
    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\nplanets=\n", "\n\t\t1170=\n\t\t{\n"],
            "\t\t\tshipclass_orbital_station=130\n",
        );
    });
    consistent_step(&mut session, "observation", delete(HOMEWORLD));
    let text = common::text(&session);
    let country = text.find("\ncountry=\n{\n").expect("the countries");
    let nine = country + text[country..].find("\n\t9=\n\t{\n").expect("country 9");
    let end = nine + text[nine..].find("\n\t}\n").expect("its end");
    let nine = &text[nine..end];
    assert!(!nine.contains("\t\t\t\t\tfleet=130\n"), "owned_fleets");
    let sensors = &nine[nine.find("\t\tsensor_range_fleets=").expect("its sensors")..];
    let sensors = &sensors[..sensors.find('}').expect("their end")];
    assert!(
        !sensors.split_whitespace().any(|id| id == "130"),
        "{sensors}"
    );
}

/// The sample with `insert` written before system `system`'s `outer_radius`.
fn in_system(text: &mut String, system: u32, insert: &str) {
    let at = text.find("\ngalactic_object=\n").expect("the systems");
    let at = at
        + text[at..]
            .find(&format!("\n\t{system}=\n"))
            .expect("the system");
    let at = at + text[at..].find("\t\touter_radius=").expect("its radius");
    text.insert_str(at, insert);
}

/// Two rows saved on death, listed out of id order, are logged in one `map` and one `objects`
/// block of the empty dead table, the `map` lines in id order.
#[test]
fn rows_saved_on_death_are_logged_in_one_block() {
    let mut session = open_4_6_edited(|text| {
        for id in [11, 12] {
            insert_after(
                text,
                &["\nmegastructures=\n{\n", &format!("\n\t{id}=\n\t{{\n")],
                "\t\tsave_on_death=1\n",
            );
        }
        let at = text.find("\ngalactic_object=\n").expect("the systems");
        let at = at + text[at..].find("\n\t457=\n").expect("the system");
        let at = at + text[at..].find("\t\t\t11 12 \n").expect("its rows");
        text.replace_range(at..at + 9, "\t\t\t12 11 ");
    });
    consistent_step(&mut session, "logged", delete(457));
    let object = "\t\t{\n\t\t\ttype=\"ring_world_ruined\"\n\t\t\tsolar_system=457\n\t\t}\n";
    let dead = format!(
        "\ndead_mega_structure=\n{{\n\tmap=\n\t{{\n\t\t11=1\n\t\t12=0\n\t}}\n\tobjects=\n\t{{\n\t\t0=\n{object}\t\t1=\n{object}\t}}\n}}\n"
    );
    let text = common::text(&session);
    let at = text
        .find("\ndead_mega_structure=\n")
        .expect("the dead table");
    assert!(text[at..].starts_with(&dead), "{}", &text[at..at + 300]);
}

/// A system in two psionic auras, the second the system's own, keeps only the first.
#[test]
fn a_system_in_two_auras_keeps_the_other() {
    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\npsionic_auras=\n{\n\tpsionic_auras=\n\t{\n"],
            "\t\t0=\n\t\t{\n\t\t\tcountry=0\n\t\t\tsystem=77\n\t\t}\n\t\t1=\n\t\t{\n\t\t\tcountry=0\n\t\t\tsystem=516\n\t\t}\n\t\t2=none\n",
        );
        in_system(text, 562, "\t\tpsionic_aura=0\n\t\tpsionic_aura=1\n");
    });
    consistent_step(&mut session, "aura", delete(OCCIDAN));
    let other = common::entity_text(&session, EntityKind::System, 562);
    assert!(other.contains("\tpsionic_aura=0\n"), "{other}");
    assert!(!other.contains("psionic_aura=1"), "{other}");
}

/// A storm whose current step is the system, last on its path, stands on the step before.
#[test]
fn a_storm_on_its_last_step_steps_back() {
    let storm = "\t\t0=\n\t\t{\n\t\t\ttype=\"gravity_storm\"\n\t\t\tstorm_current_path_index=2\n\t\t\tpath=\n\t\t\t{\n\t\t\t\t562 77 516 \n\t\t\t}\n\t\t}\n\t\t1=none\n";
    let mut session = open_4_6_edited(|text| {
        insert_after(text, &["\nstorms=\n{\n\tstorms=\n\t{\n"], storm);
    });
    consistent_step(&mut session, "storm", delete(OCCIDAN));
    let text = common::text(&session);
    assert!(text.contains("\t\t\tstorm_current_path_index=1\n"));
}
