//! Saves made to take far more memory, or stack, than their size once they are read.
use std::path::Path;
use std::time::{Duration, Instant};

use sgf_core::cst;
use sgf_core::document::{self, Document};
use sgf_core::entity::{EntityAddr, EntityKind, get_entity};
use sgf_core::ops::Op;
use sgf_core::scan::{self, Value};
use sgf_core::session::{Session, SessionError};
use sgf_core::validate::IssueCode;
use sgf_core::views::FlagValue;

use crate::common::SAMPLE;

/// The deepest a block may nest, and the stack the command line's main thread has on Windows,
/// the smallest a save is read on.
const DEEPEST: usize = 4_000;
const SMALLEST_STACK: usize = 1 << 20;

#[test]
fn an_index_records_up_to_its_limit_and_refuses_one_statement_more() {
    // Three top-level statements and two with ids; `x`, the bare items and what stands inside
    // an entity are not recorded.
    let text = b"a=1\nb={ 0={ 9=1 } 1=none x=1 5 6 }\nc={ 1 2 }\n";
    let whole = scan::scan_within(text, 5).expect("five");
    assert_eq!((whole.sections().len(), whole.entities("b").len()), (3, 2));
    let refused = scan::scan_within(text, 4).expect_err("one more");
    assert_eq!(refused.offset, 35, "at `c`");
    assert_eq!(
        refused.to_string(),
        "it holds far more than the game writes, so it may be damaged or made to crash the app"
    );
}

#[test]
fn a_tree_holds_up_to_its_limit_and_refuses_one_node_more() {
    // `a`, `b`, its two items and the last `c`, which only the end of the text completes.
    let text = b"a=1 b={ 1 2 } c";
    assert_eq!(cst::parse_within(text, 0, 5).unwrap().children().len(), 3);
    let refused = cst::parse_within(text, 0, 4).expect_err("one more");
    assert_eq!(refused.offset, text.len());
    assert_eq!(
        refused.message().key,
        "errors.too_many_statements",
        "{refused}"
    );
}

#[test]
fn a_save_of_millions_of_tiny_statements_is_refused_not_indexed() {
    let text = b"a=1\n".repeat(4_000_001);
    // The check a written save gets agrees with the reader that opens it.
    let checked = scan::check(&text).expect_err("refused");
    let refused = Document::from_bytes(text, Vec::new()).expect_err("refused");
    let document::Error::Scan(scanned) = &refused else {
        panic!("{refused:?}")
    };
    assert_eq!(*scanned, checked);
    assert_eq!(
        refused.to_string(),
        "gamestate: it holds far more than the game writes, so it may be damaged or made to \
         crash the app"
    );
}

/// The sample with `text` first inside entity 0 of `section`.
fn sample_with(section: &str, text: &str) -> Document {
    let sample = Document::load(Path::new(SAMPLE)).expect("load");
    let src = sample.original();
    let Value::Block { open, .. } = sample.index().entity(section, 0).unwrap().value else {
        panic!("a block")
    };
    let text = [&src[..=open], text.as_bytes(), &src[open + 1..]].concat();
    Document::from_bytes(text, sample.meta().to_vec()).expect("index")
}

/// Open `doc`, report it to the app and read the page of entity 0 of `kind`, on the smallest
/// stack. Returns what the issues say of the entries that can't be read.
fn open_on_a_small_stack(
    doc: Document,
    kind: EntityKind,
) -> Result<Result<Vec<String>, String>, SessionError> {
    std::thread::Builder::new()
        .stack_size(SMALLEST_STACK)
        .spawn(move || {
            let session = Session::from_document(None, doc)?;
            let opened = session.open_result().expect("report");
            serde_json::to_string(&opened).expect("serialise");
            let addr = EntityAddr { kind, id: 0 };
            let unread: Vec<String> = opened
                .issues
                .iter()
                .filter(|issue| issue.code == IssueCode::EntrySkipped)
                .map(|issue| issue.message.to_string())
                .collect();
            Ok(match get_entity(session.doc(), addr, &[]) {
                Ok(page) => {
                    serde_json::to_string(&page).expect("serialise");
                    Ok(unread)
                }
                Err(refused) => Err(format!("{}; {refused}", unread.join("; "))),
            })
        })
        .unwrap()
        .join()
        .expect("the thread")
}

/// Open the sample with blocks `depth` deep inside its first system, whose own block is the
/// first level.
fn open_nested(depth: usize) -> Result<Vec<String>, String> {
    let nest = ["x={".repeat(depth - 1), "}".repeat(depth - 1)].concat();
    let nested = sample_with("galactic_object", &nest);
    open_on_a_small_stack(nested, EntityKind::System).expect("open")
}

#[test]
fn a_name_nested_as_deep_as_blocks_may_be_opens() {
    // Each name inside a name is three blocks: `variables`, the variable and its `value`.
    let names = (DEEPEST - 2) / 3;
    let name = [
        "name={ key=\"%A%\" ",
        &"variables={ { key=\"1\" value={ key=\"%A%\" ".repeat(names),
        &"} } } ".repeat(names),
        "} ",
    ]
    .concat();
    let system = sample_with("galactic_object", &name);
    let opened = open_on_a_small_stack(system, EntityKind::System);
    assert_eq!(opened.expect("open a system so named"), Ok(Vec::new()));
    let country = sample_with("country", &name);
    let opened = open_on_a_small_stack(country, EntityKind::Country);
    assert_eq!(opened.expect("open an empire so named"), Ok(Vec::new()));
}

#[test]
fn a_planet_a_system_lists_again_is_read_once() {
    let bodies = |text: &str| {
        let doc = sample_with("galactic_object", text);
        let session = Session::from_document(None, doc).expect("open");
        let system = &session.graph().systems[&0];
        system.bodies.clone().expect("the system's bodies").len()
    };
    // The first planet system 0 lists.
    assert_eq!(bodies(&"planet=636 ".repeat(1_000)), bodies(""));
}

#[test]
fn hundreds_of_thousands_of_flags_are_read_at_once_each_with_its_first_value() {
    const FLAGS: usize = 300_000;
    let names: String = (0..FLAGS).map(|i| format!("made_{i}=1 ")).collect();
    let doc = sample_with("galactic_object", &format!("flags={{ {names} made_0=2 }} "));
    let started = Instant::now();
    let session = Session::from_document(None, doc).expect("open");
    let took = started.elapsed();
    let flags = &session.graph().systems[&0].flags;
    assert_eq!(flags.len(), FLAGS);
    assert_eq!(flags[0].name, "made_0");
    assert_eq!(flags[0].value, FlagValue::Plain { date: 1 });
    // Under a second when each flag is looked up once, over a minute when it is compared with
    // every flag before it.
    assert!(took < Duration::from_secs(15), "took {took:?}");
}

#[test]
fn an_edit_of_a_planet_past_a_limit_says_why_in_the_players_words() {
    let sample = Document::load(Path::new(SAMPLE)).expect("load");
    let src = sample.original();
    let Value::Block { open, close } = sample.index().section("planets").unwrap().value else {
        panic!("a block")
    };
    let planets = scan::scan_range(src, open + 1..close).expect("index the planets");
    let Value::Block { open, .. } = planets.entity("planet", 636).unwrap().value else {
        panic!("a planet")
    };
    let nest = ["x={".repeat(DEEPEST), "}".repeat(DEEPEST)].concat();
    let text = [&src[..=open], nest.as_bytes(), &src[open + 1..]].concat();
    let doc = Document::from_bytes(text, sample.meta().to_vec()).expect("index");
    // Opening reads no more of a planet than its class and size, unless it is a capital.
    let mut session = Session::from_document(None, doc).expect("open");
    let refused = session
        .apply(Op::SetBodySize {
            body: 636,
            size: 20,
        })
        .expect_err("refused");
    assert_eq!(refused.message().key, "errors.entity.parse", "{refused}");
}

#[test]
fn blocks_nested_to_the_limit_are_read_and_a_system_with_deeper_ones_is_an_issue_not_a_crash() {
    assert_eq!(open_nested(DEEPEST), Ok(Vec::new()));
    let nested = "its blocks are nested far deeper than the game writes them, so it may be damaged \
                  or made to crash the app";
    for depth in [DEEPEST + 1, 200_000] {
        assert_eq!(
            open_nested(depth),
            Err(format!(
                "system 0 can't be read: {nested}; system 0: {nested}"
            ))
        );
    }
}
