//! Systems and empires in the undo list and the Issues tab are named by the install's
//! localisation, as the map names them.

use crate::common;

use sgf_core::ops::{NewMegastructure, NewMegastructurePlace, Op, StarBody};
use sgf_core::validate::{IssueCode, validate};
use sgf_core::views::SearchKind;

/// Kazam (216) on the 4.5 sample is named `SPEC_Kazam_system`, which the game shows as "Kaz".
const KAZAM: u32 = 216;
/// Gas giant 10 of Alari (169).
const GIANT: u32 = 10;

const INSTALL: [(&str, &str); 2] = [
    ("common/defines/00_defines.txt", ""),
    (
        "localisation/english/names_l_english.yml",
        "l_english:\n SPEC_Kazam_system:0 \"Kaz\"\n",
    ),
];

#[test]
fn a_paste_and_a_nebula_issue_name_the_system_as_the_install_does() {
    let (_dir, gd) = common::hand_written(&INSTALL);
    let mut session = common::open_4_5();
    session.set_names(gd.session_names());

    let save = session.save("errors.doing.paste_planets").expect("a save");
    let copies = save.copy_bodies(&[GIANT]).expect("a copy");
    let op = save.paste_bodies_op(KAZAM, &copies, None).expect("a paste");
    let description = session.apply(op).expect("the paste").entry.description;
    assert!(
        description.to_string().starts_with("Added planet #")
            && description.to_string().contains(" to Kaz #216 "),
        "{description}"
    );

    let mut graph = session.graph().clone();
    let (x, y) = (graph.nebulae[0].x, graph.nebulae[0].y);
    let kazam = graph.systems.get_mut(&KAZAM).expect("Kazam");
    (kazam.x, kazam.y) = (x, y);
    let messages: Vec<String> = validate(&graph)
        .into_iter()
        .filter(|issue| issue.code == IssueCode::NebulaMembership && issue.systems == [KAZAM])
        .map(|issue| issue.message.to_string())
        .collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(
        messages[0].starts_with("System 216 (Kaz) "),
        "{}",
        messages[0]
    );
}

/// Country 1 of the 4.5 sample is named by a format the install fills in, `%ADJECTIVE%`, which
/// this one makes "Nagyar Allied Union".
const EMPIRE: [(&str, &str); 2] = [
    ("common/defines/00_defines.txt", ""),
    (
        "localisation/english/names_l_english.yml",
        "l_english:\n SPEC_Nagyari:0 \"Nagyar\"\n Nations:0 \"Union\"\n",
    ),
];

#[test]
fn an_empire_is_found_and_named_by_what_the_install_makes_of_its_name() {
    let (_dir, gd) = common::hand_written(&EMPIRE);
    let mut session = common::open_4_5();
    session.set_names(gd.session_names());

    let resolve = |key: &str| gd.loc.get(key);
    let found = session.search("nagyar allied", 5, &resolve, &|_| Vec::new());
    let empires = found.hits.iter().filter(|h| h.kind == SearchKind::Country);
    assert_eq!(empires.map(|h| h.id).collect::<Vec<u32>>(), [1]);

    let op = Op::SetStoredResource {
        country: 1,
        resource: "energy".to_owned(),
        amount: 5.0,
        after: Vec::new(),
    };
    let said = session.describe_op(&op).expect("a description").to_string();
    assert!(
        said.starts_with("Set Nagyar Allied Union #1's energy "),
        "{said}"
    );
}

#[test]
fn a_damaged_empire_is_called_what_the_install_makes_of_its_name() {
    let (_dir, gd) = common::hand_written(&EMPIRE);
    let mut session = common::open_4_5_edited(|gamestate| {
        let countries = gamestate.find("\ncountry=\n{").expect("the countries");
        let row = "\n\t1=\n\t{\n";
        let at = countries + gamestate[countries..].find(row).expect("country 1");
        gamestate.insert_str(at + row.len(), "spoilt==yes\n");
    });
    session.set_names(gd.session_names());

    let issues = session.validate();
    let damaged = issues.iter().filter(|i| i.code == IssueCode::EntrySkipped);
    let said: Vec<String> = damaged.map(|issue| issue.message.to_string()).collect();
    assert_eq!(said, ["Nagyar Allied Union #1 is damaged"]);
}

/// What a planet's edit calls it with `texts` as the whole of the install's localisation.
fn called(planet: u32, texts: &str) -> String {
    let (_dir, gd) = common::hand_written(&[
        ("common/defines/00_defines.txt", ""),
        (
            "localisation/english/names_l_english.yml",
            &format!("l_english:\n{texts}"),
        ),
    ]);
    let mut session = common::open_4_5();
    session.set_names(gd.session_names());
    let entity = Some("continental_planet_earth_entity".to_owned());
    let op = Op::SetBodyModel {
        body: planet,
        entity,
    };
    let said = session.describe_op(&op).expect("a description").to_string();
    let name = said.strip_prefix("Gave ").expect("the planet");
    let (name, _) = name.split_once(" the model ").expect("the model");
    name.to_owned()
}

/// Planet 585 of the 4.5 sample is `PLANET_NAME_FORMAT` over the key `Xu_Nur` and a literal `I`,
/// and planet 3 is `HUM1_PLANET_LastargavinsShelter` alone.
#[test]
fn an_edit_names_a_planet_by_the_install_only_where_it_has_every_text_the_name_needs() {
    const FORMAT: &str = " PLANET_NAME_FORMAT:0 \"$NUMERAL$ of $PARENT$\"\n";
    const PARENT: &str = " Xu_Nur:0 \"Xu'Nur\"\n";
    const SHELTER: &str = " HUM1_PLANET_LastargavinsShelter:0 \"Lastargavin's Shelter\"\n";
    assert_eq!(called(585, &[FORMAT, PARENT].concat()), "I of Xu'Nur #585");
    assert_eq!(called(585, FORMAT), "Xu Nur I #585");
    assert_eq!(called(585, PARENT), "Xu Nur I #585");
    assert_eq!(called(3, SHELTER), "Lastargavin's Shelter #3");
    assert_eq!(called(3, FORMAT), "planet #3");
}

/// Xu Nur (1) of the 4.5 sample has the star 584 and the planet 585.
#[test]
fn an_edit_names_a_type_a_class_and_a_model_by_the_install() {
    let (_dir, gd) = common::hand_written(&[
        ("common/defines/00_defines.txt", ""),
        (
            "common/solar_system_initializers/looks.txt",
            "looks = { class = \"sc_g\" planet = { class = pc_ocean entity = \"ocean_paradise_planet_01_entity\" } }\n",
        ),
        (
            "localisation/english/names_l_english.yml",
            "l_english:\n sc_g:0 \"G Star\"\n sc_f:0 \"G Star\"\n sc_pulsar:0 \"Pulsar\"\n orbital_habitat_mining:0 \"Mining Bay\"\n",
        ),
    ]);
    let mut session = common::open_4_5();
    session.set_names(gd.session_names());
    let said = |op: Op| session.describe_op(&op).expect("a description").to_string();
    let orbital = Op::AddMegastructure {
        system: 1,
        spec: NewMegastructure {
            kind: "orbital_habitat_mining".to_owned(),
            at: NewMegastructurePlace::Free { x: 50.0, y: 0.0 },
            ..NewMegastructure::default()
        },
    };
    let added = said(orbital);
    assert!(added.contains("(Mining Bay) in Xu Nur #1"), "{added}");
    let class = Op::SetStarClass {
        system: 1,
        class: "sc_pulsar".to_owned(),
        bodies: vec![StarBody {
            body: 584,
            class: "pc_pulsar".to_owned(),
        }],
    };
    assert_eq!(
        said(class),
        "Set the star class of Xu Nur #1 from G Star to Pulsar"
    );
    let same_name = Op::SetStarClass {
        system: 1,
        class: "sc_f".to_owned(),
        bodies: vec![StarBody {
            body: 584,
            class: "pc_f_star".to_owned(),
        }],
    };
    assert_eq!(
        said(same_name),
        "Set the star class of Xu Nur #1 from sc_g to sc_f"
    );
    let model = |entity: &str| Op::SetBodyModel {
        body: 585,
        entity: Some(entity.to_owned()),
    };
    assert_eq!(
        said(model("ocean_paradise_planet_01_entity")),
        "Gave Xu Nur I #585 the model Ocean Paradise"
    );
    // One the install does not use goes by its key.
    assert_eq!(
        said(model("not_used_entity")),
        "Gave Xu Nur I #585 the model not_used_entity"
    );
}
