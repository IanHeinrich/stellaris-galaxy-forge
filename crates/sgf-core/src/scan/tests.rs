use super::*;

const FIXTURE: &[u8] = b"\"quoted_key\"=\"1\"\nrandom={ 0 1 }\nlist={ 54 55 56 }\nmixed={ { 24 { intel=0 } } }\ntable=\n{\n\t0=\n\t{\n\t\tx=1 y=\"{\"\n\t}\n1=\n{\n\ta=\"b\" c=d\n}\n\t2={ }\n\t3=\n\t{\n\t}\n\tcount=3\n\t4=scalar\n\t5=\n\t{\n\t}\n\t6=\n\t}\nlast=\t\t\"v\"\n";

fn text(span: Span) -> &'static str {
    std::str::from_utf8(span.slice(FIXTURE)).unwrap()
}

/// Counted by its bare quotes, `a` holds an odd number, so a scan that ends one early
/// reads the rest of the file inside out.
#[test]
fn escaped_quotes_and_the_braces_between_them_are_text() {
    let src = br#"name="The 12\" {Realm"
species={ 0={ bio="is 12\" across } \"{ # and" end="x\\" } 1={ } }
last="v"
"#;
    for mode in [Mode::Save, Mode::Script] {
        let index = scan_range_with(src, 0..src.len(), mode).unwrap();
        assert!(index.coverage_gaps(src).is_empty(), "{mode:?}");
        let stmt = |span: Span| std::str::from_utf8(span.slice(src)).unwrap();
        let name = index.section("name").unwrap().stmt;
        assert_eq!(stmt(name), r#"name="The 12\" {Realm""#);
        let ids: Vec<_> = index.entities("species").iter().map(|e| e.id).collect();
        assert_eq!(ids, [0, 1], "{mode:?}");
        assert_eq!(stmt(index.section("last").unwrap().stmt), r#"last="v""#);
    }
    let open = br#"a={ 0={ b="x\" } }"#;
    assert_eq!(scan(open).unwrap_err().reason, "unterminated block");
    let open = br#"a="x\""#;
    assert_eq!(scan(open).unwrap_err().reason, "unterminated quote");
}

#[test]
fn quirks_partition_the_fixture() {
    let index = scan(FIXTURE).unwrap();
    // The only residue is the non-numeric statement inside `table`.
    let gaps: Vec<_> = index
        .coverage_gaps(FIXTURE)
        .into_iter()
        .map(|g| text(g).trim())
        .collect();
    assert_eq!(gaps, ["count=3"]);
    let keys: Vec<_> = index
        .sections()
        .iter()
        .map(|s| key_name(FIXTURE, s))
        .collect();
    assert_eq!(
        keys,
        ["quoted_key", "random", "list", "mixed", "table", "last"]
    );

    let Value::Scalar(v) = index.section("quoted_key").unwrap().value else {
        panic!("scalar")
    };
    assert_eq!(text(v), "\"1\"");
    assert_eq!(
        text(index.section("random").unwrap().stmt),
        "random={ 0 1 }"
    );
    assert_eq!(
        text(index.section("mixed").unwrap().stmt),
        "mixed={ { 24 { intel=0 } } }"
    );
    let Value::Scalar(v) = index.section("last").unwrap().value else {
        panic!("scalar")
    };
    assert_eq!(text(v), "\"v\"");

    let ids: Vec<_> = index.entities("table").iter().map(|e| e.id).collect();
    assert_eq!(ids, [0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(
        text(index.entity("table", 0).unwrap().stmt),
        "0=\n\t{\n\t\tx=1 y=\"{\"\n\t}"
    );
    assert_eq!(
        text(index.entity("table", 1).unwrap().stmt),
        "1=\n{\n\ta=\"b\" c=d\n}"
    );
    assert_eq!(text(index.entity("table", 2).unwrap().stmt), "2={ }");
    assert_eq!(text(index.entity("table", 3).unwrap().stmt), "3=\n\t{\n\t}");
    assert_eq!(text(index.entity("table", 5).unwrap().stmt), "5=\n\t{\n\t}");
    let four = index.entity("table", 4).unwrap();
    assert_eq!(text(four.stmt), "4=scalar");
    assert!(matches!(four.value, Value::Scalar(_)));
    // `6=` with no value before the closing brace: the empty scalar sits right
    // after the `=`, as in the CST, so the statement is exactly `6=`.
    let six = index.entity("table", 6).unwrap();
    assert_eq!(text(six.stmt), "6=");
    assert!(matches!(six.value, Value::Scalar(v) if v.is_empty()));
    assert!(index.entity("table", 7).is_none());
    assert!(index.entities("random").is_empty());
}

#[test]
fn duplicate_keys_keep_file_order() {
    let src = b"a=1\nb={ }\na=\n{\n\t7={ }\n}\n";
    let index = scan(src).unwrap();
    let a: Vec<_> = index.sections_named("a").map(|s| s.stmt.start).collect();
    assert_eq!(a, [0, 10]);
    assert_eq!(index.entity("a", 7).map(|e| e.id), Some(7));
    assert!(index.coverage_gaps(src).is_empty());
}

#[test]
fn errors_carry_offsets() {
    assert_eq!(
        scan(b"a={ b={ }").unwrap_err(),
        ScanError {
            offset: 2,
            reason: "unterminated block"
        }
    );
    assert_eq!(scan(b"a=\"x").unwrap_err().reason, "unterminated quote");
    assert_eq!(scan(b"}").unwrap_err().offset, 0);
    assert_eq!(scan(b"=1").unwrap_err().reason, "expected a token");
}

#[test]
fn a_block_without_ids_is_stepped_through_past_an_equals_sign_out_of_place() {
    for block in ["a= b=2", "=1 b=2", "a==1 b=2", "a=1 b= ="] {
        let src = format!("n={{ {block} }}\nt={{ 1={{ }} }}\n");
        let index = scan(src.as_bytes()).unwrap();
        assert_eq!(index.sections().len(), 2, "{block}");
        assert!(index.entity("t", 1).is_some(), "{block}");
        assert!(check(src.as_bytes()).is_ok(), "{block}");
        let script = scan_range_with(src.as_bytes(), 0..src.len(), Mode::Script);
        assert_eq!(script.unwrap_err().reason, "expected a token", "{block}");
    }
}

/// The id of a row may be what is missing.
#[test]
fn a_table_with_an_equals_sign_out_of_place_is_refused() {
    for src in [&b"t={ 1={ } ={ } }"[..], b"t={ ={ } 1={ } }"] {
        let at = src.windows(2).position(|w| w == b" =").unwrap() + 1;
        let refused = ScanError {
            offset: at,
            reason: "expected a token",
        };
        assert_eq!(scan(src).unwrap_err(), refused);
        assert_eq!(check(src).unwrap_err(), refused);
    }
}

#[test]
fn script_mode_skips_comments_around_and_inside_statements() {
    let src: &[u8] =
        b"# lead { a } \"q\"\nfoo=1\n# mid { b } \"q\"\nbar={\n\t# inner { c } \"q\"\n\tx=1\n}\n# tail { d } \"q\"\n";
    let index = scan_range_with(src, 0..src.len(), Mode::Script).unwrap();
    let text = |span: Span| std::str::from_utf8(span.slice(src)).unwrap();
    let keys: Vec<_> = index.sections().iter().map(|s| key_name(src, s)).collect();
    assert_eq!(keys, ["foo", "bar"]);
    assert_eq!(text(index.section("foo").unwrap().stmt), "foo=1");
    assert_eq!(
        text(index.section("bar").unwrap().stmt),
        "bar={\n\t# inner { c } \"q\"\n\tx=1\n}"
    );
}

#[test]
fn script_mode_comment_after_a_hash_in_a_nested_quote() {
    let src: &[u8] =
        b"a = {\n\tb = { name = \"x#y\" }\n\tc = { d = 1 # } not a close\n\t}\n}\ne = 1\n";
    let index = scan_range_with(src, 0..src.len(), Mode::Script).unwrap();
    let text = |span: Span| std::str::from_utf8(span.slice(src)).unwrap();
    let keys: Vec<_> = index.sections().iter().map(|s| key_name(src, s)).collect();
    assert_eq!(keys, ["a", "e"]);
    assert_eq!(
        text(index.section("a").unwrap().stmt),
        "a = {\n\tb = { name = \"x#y\" }\n\tc = { d = 1 # } not a close\n\t}\n}"
    );
}

#[test]
fn script_mode_trailing_comment_after_single_line_block() {
    let src: &[u8] = b"system = { id = \"1\" } # x } y\n";
    let index = scan_range_with(src, 0..src.len(), Mode::Script).unwrap();
    let text = |span: Span| std::str::from_utf8(span.slice(src)).unwrap();
    let section = index.section("system").unwrap();
    let Value::Block { close, .. } = section.value else {
        panic!("block")
    };
    assert_eq!(close, src.iter().position(|&b| b == b'}').unwrap());
    assert_eq!(text(section.stmt), "system = { id = \"1\" }");
}

#[test]
fn script_mode_hash_inside_quotes_is_not_a_comment() {
    let text = |src: &'static [u8], span: Span| std::str::from_utf8(span.slice(src)).unwrap();

    let scalar: &[u8] = b"name = \"a#b\"\nnext=1\n";
    let index = scan_range_with(scalar, 0..scalar.len(), Mode::Script).unwrap();
    let Value::Scalar(v) = index.section("name").unwrap().value else {
        panic!("scalar")
    };
    assert_eq!(text(scalar, v), "\"a#b\"");
    assert!(index.section("next").is_some());

    let nested: &[u8] = b"outer={ inner={ x=\"a#b\" } } after=1\n";
    let index = scan_range_with(nested, 0..nested.len(), Mode::Script).unwrap();
    assert!(index.section("after").is_some());
}

#[test]
fn save_mode_treats_hash_as_ordinary_text() {
    let src: &[u8] = b"a=1\n#override=99\nb=2\n";
    let script = scan_range_with(src, 0..src.len(), Mode::Script).unwrap();
    let save = scan_range_with(src, 0..src.len(), Mode::Save).unwrap();
    let script_keys: Vec<_> = script.sections().iter().map(|s| key_name(src, s)).collect();
    let save_keys: Vec<_> = save.sections().iter().map(|s| key_name(src, s)).collect();
    // The two modes agree everywhere but the comment: script mode skips it, save
    // mode reads `#override` as an ordinary key.
    assert_eq!(script_keys, ["a", "b"]);
    assert_eq!(save_keys, ["a", "#override", "b"]);
}

#[test]
fn coverage_gaps_yields_comments_on_a_script() {
    let src: &[u8] = b"# lead\na=1\n# mid\nb=2\n# tail\n";
    let index = scan_range_with(src, 0..src.len(), Mode::Script).unwrap();
    let text = |span: Span| std::str::from_utf8(span.slice(src)).unwrap();
    let gaps: Vec<_> = index
        .coverage_gaps(src)
        .into_iter()
        .map(|g| text(g).trim())
        .collect();
    assert_eq!(gaps, ["# lead", "# mid", "# tail"]);
}

#[test]
fn scenario_fixture_sections_and_entities() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/scenario_grammar.txt"
    );
    let bytes = std::fs::read(path).unwrap();
    let outer = scan_range_with(&bytes, 0..bytes.len(), Mode::Script).unwrap();
    let root = outer.section("static_galaxy_scenario").unwrap();
    let Value::Block { open, close } = root.value else {
        panic!("block")
    };
    let index = scan_range_with(&bytes, open + 1..close, Mode::Script).unwrap();
    assert_eq!(index.sections_named("system").count(), 8);
    assert_eq!(index.sections_named("add_hyperlane").count(), 8);
    assert_eq!(index.sections_named("prevent_hyperlane").count(), 1);
    assert_eq!(index.sections_named("nebula").count(), 2);
    assert_eq!(index.sections_named("coordinate_transform").count(), 1);
    let starts: Vec<_> = index
        .sections_named("system")
        .map(|s| s.stmt.start)
        .collect();
    let mut sorted = starts.clone();
    sorted.sort_unstable();
    assert_eq!(starts, sorted);
}
