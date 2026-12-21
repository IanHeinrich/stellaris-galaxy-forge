//! Quotes and backslashes inside quoted text, which the game writes as `\"` and `\\`: read as
//! part of the text, shown without their backslashes and written back with them.

use sgf_core::archive;
use sgf_core::entity::get_entity;
use sgf_core::entity::views::{EntityAddr, EntityKind, NodeValue, ScalarForm};
use sgf_core::ops::{Op, free_star_names};
use sgf_core::projections::galaxy::GalaxyGraph;
use sgf_core::session::Session;

use crate::common;
use common::edit::{ALARI, insert_after, planet_text, replace_once, system_text};
use common::examples::sol_habitat;
use common::{
    SAMPLE_4_5, assert_refusals, country, current, findings, holds, open_4_5, open_edited_sample,
    reopened,
};

const PLAYER: u32 = 0;

/// One quote and one opening brace, so a reader that ends the text early counts both wrong.
const BIO: &str = r#"Their homeworld, \"Meridia's Light, is 12\" across, {roughly} \" and { warm"#;

/// The 4.5 sample with its player empire and Alari named `written`, as the file holds it.
fn named(written: &str) -> Session {
    named_with(written, |_| {})
}

/// [`named`], with `edit` applied to the gamestate too.
fn named_with(written: &str, edit: impl FnOnce(&mut String)) -> Session {
    open_edited_sample(SAMPLE_4_5, |gamestate, meta| {
        for text in [&mut *gamestate, meta] {
            let header = "\nname=\"Test Empire\"\n";
            replace_once(text, header, &format!("\nname=\"{written}\"\n"));
        }
        replace_once(
            gamestate,
            "\t\t\tkey=\"Test Empire\"\n",
            &format!("\t\t\tkey=\"{written}\"\n"),
        );
        *gamestate = gamestate.replace("\"SPEC_Alari_system\"", &format!("\"{written}\""));
        edit(gamestate);
    })
}

fn system_name(graph: &GalaxyGraph) -> &str {
    &graph.systems[&ALARI].name.key
}

#[test]
fn a_save_holding_escaped_quotes_opens_whole_and_saves_unchanged() {
    // An odd number of quotes, which leaves every later quote paired wrongly if one is missed.
    let mut session = named_with(r#"The 12\" {Realm"#, |gamestate| {
        let species = gamestate.find("\nspecies_db=").expect("species_db");
        let at = species + gamestate[species..].find("\n\t\tname=").expect("a species");
        gamestate.insert_str(at, &format!("\n\t\tspecies_bio=\"{BIO}\""));
    });
    let plain = "The 12\" {Realm";
    assert_eq!(system_name(session.graph()), plain);
    assert_eq!(country(&session.graph().countries, PLAYER).name_key, plain);
    let meta = archive::parse_meta(session.doc().meta()).expect("read meta");
    assert_eq!(meta.name, plain);

    let sample = open_4_5();
    assert_eq!(session.graph().systems.len(), sample.graph().systems.len());
    assert_eq!(
        session.graph().countries.len(),
        sample.graph().countries.len()
    );
    assert_eq!(findings(&session).len(), findings(&sample).len());

    let bytes = current(&session);
    let meta = session.doc().meta().to_vec();
    let reopened = reopened(&mut session);
    assert!(holds(&reopened, &bytes));
    assert_eq!(reopened.doc().meta(), meta);
}

#[test]
fn a_rename_replaces_the_whole_of_a_quoted_name() {
    let mut session = named(r#"The \"Free\" Realm"#);
    session
        .apply(Op::RenameEmpire {
            country: PLAYER,
            name: "Plain Realm".to_owned(),
            value: None,
            custom_name: true,
        })
        .expect("rename");
    let text = String::from_utf8(current(&session)).expect("utf-8");
    assert!(text.contains("\nname=\"Plain Realm\"\ndate="));
    assert!(text.contains("\t\t\tkey=\"Plain Realm\"\n\t\t\tliteral=yes\n"));
    let meta = String::from_utf8(session.doc().meta().to_vec()).expect("utf-8");
    assert!(meta.contains("\nname=\"Plain Realm\"\ndate="));
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(current(&session), session.doc().original());
}

/// An add refuses a quote in a name, so the pool offers none that has one.
#[test]
fn a_pool_name_with_a_quote_is_not_offered() {
    let session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        insert_after(
            gamestate,
            &["\n\tstar_names=\n\t{"],
            "\n\t\t\"The \\\"Eye\\\"\"",
        );
    });
    assert_eq!(
        free_star_names(session.doc()),
        free_star_names(open_4_5().doc())
    );
}

/// The habitat's name carries its system's, so it has to be written the way the system's is.
#[test]
fn a_habitat_copies_its_systems_name_as_the_game_wrote_it() {
    for (written, plain) in [
        (r#"The \"Light\""#, "The \"Light\""),
        (r"Light's End\\", r"Light's End\"),
        (r#"\\\"{"#, "\\\"{"),
    ] {
        let mut session = named(written);
        assert_eq!(system_name(session.graph()), plain);
        let name = session.graph().systems[&ALARI].name.clone();
        let result = session.apply(sol_habitat()).expect("add a habitat");
        let habitat = result.created.planets[0];
        let text = planet_text(&session, habitat);
        assert!(text.contains(&format!("key=\"{written}\"\n")), "{text}");

        let reopened = reopened(&mut session);
        assert_eq!(reopened.graph().systems[&ALARI].name, name);
        assert_eq!(planet_text(&reopened, habitat), text);
        assert!(system_text(&reopened, ALARI).contains(&format!("key=\"{written}\"\n")));
    }
}

#[test]
fn a_typed_quote_is_refused_and_so_is_a_value_that_never_closes() {
    let mut session = open_4_5();
    let rename = |name: &str, value: Option<&str>| Op::RenameEmpire {
        country: PLAYER,
        name: name.to_owned(),
        value: value.map(str::to_owned),
        custom_name: true,
    };
    assert_refusals(
        &mut session,
        [
            (
                rename("The \"Free\" Realm", None),
                r#""The \"Free\" Realm" cannot be written as a name"#,
            ),
            (
                rename("Realm", Some(r#""Realm\""#)),
                r#""\"Realm\\\"" cannot be written as a name value"#,
            ),
        ],
    );
}

#[test]
fn an_entity_page_shows_the_text_without_its_backslashes() {
    let session = named(r#"The \"Free\" Realm"#);
    let addr = EntityAddr::new(EntityKind::Country, PLAYER);
    let page = get_entity(session.doc(), addr, &["name".to_owned()]).expect("the country's name");
    let key = page
        .nodes
        .iter()
        .find(|node| node.key.as_deref() == Some("key"));
    let NodeValue::Scalar { text, form } = &key.expect("the name's key").value else {
        panic!("a scalar");
    };
    assert_eq!(text, "The \"Free\" Realm");
    assert_eq!(*form, ScalarForm::Quoted);
}
