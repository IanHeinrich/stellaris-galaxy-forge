//! Systems and empires in the undo list and the Issues tab are named by the install's
//! localisation, as the map names them.

use crate::common;

use sgf_core::ops::Op;
use sgf_core::validate::{IssueCode, validate};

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
        messages[0].starts_with("system 216 (Kaz) "),
        "{}",
        messages[0]
    );
}

/// Country 1 of the 4.5 sample is named by a format the install fills in, `%ADJECTIVE%`.
#[test]
fn a_damaged_empire_is_called_what_the_install_makes_of_its_name() {
    let install = [
        ("common/defines/00_defines.txt", ""),
        (
            "localisation/english/names_l_english.yml",
            "l_english:\n SPEC_Nagyari:0 \"Nagyar\"\n Nations:0 \"Union\"\n",
        ),
    ];
    let (_dir, gd) = common::hand_written(&install);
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
