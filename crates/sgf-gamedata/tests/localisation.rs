//! Localisation on the synthetic install: the line format, layering,
//! `replace/`, references and markup.

use crate::common;

use sgf_core::projections::name::{NameTemplate, NameVariable};
use sgf_gamedata::{LoadOptions, Localisation};

use common::fixture;

#[test]
fn reads_resolves_and_strips_markup() {
    let gd = common::cached_fixture();
    assert_eq!(gd.loc.language, "english");
    assert!(!gd.loc.fell_back);
    assert_eq!(gd.loc.len(), 60);
    assert_eq!(gd.loc.raw("sc_sun"), Some("$pc_sun_star$"));
    let looped = gd
        .loc
        .get("loop_a")
        .expect("a looping reference still resolves");
    assert!(looped.starts_with('$'), "{looped}");
    assert!(
        gd.loc
            .get("ORD")
            .unwrap()
            .starts_with("n100+10+(0-9):$C$th")
    );

    let cases = [
        ("pc_sun_star", Some("Sun-class Star")),
        ("sc_ember", Some("Ember-class Star")),
        ("NAME_Lair", Some("The Lair")),
        ("quoted_inner", Some("the \"Echo Beacon,\" as dubbed")),
        ("l_english", None),
        ("missing_key", None),
        ("overridden_by_replace", Some("vanilla replace")),
        ("sc_sun", Some("Sun-class Star")),
        ("chain_a", Some("start middle end")),
        ("NAME_Beast", Some("Great Beast")),
        ("d_glow_1", Some("+1")),
        ("NAME_Traders", Some("Traders of")),
        ("HUMAN1_FLEET", Some("$ORD$ Fleet")),
        ("commented", Some("text")),
        ("escaped", Some("line one\nsays \"hi\"")),
    ];
    for (key, expected) in cases {
        assert_eq!(gd.loc.get(key).as_deref(), expected, "{key}");
    }
}

#[test]
fn a_scope_placeholder_reads_as_what_it_names() {
    let (_dir, gd) = common::hand_written(&[
        ("common/scripted_variables/00_fx.txt", ""),
        (
            "localisation/english/fx_l_english.yml",
            "l_english:\n\
             fx_planet:0 \"[From.Planet.GetName] was once home to a people.\"\n\
             fx_system:0 \"Our scans of the §H[From.Planet.System.GetName]§! system show debris.\"\n\
             fx_owner:0 \"The [Root.Owner.GetName] declines.\"\n\
             fx_species:0 \"Ask the [From.GetSpeciesNamePlural].\"\n\
             fx_leader:0 \"Led by [From.Leader.GetName].\"\n\
             fx_bare:0 \"Sensors see [Root.GetName]'s orbit. [Root.GetName] is deep.\"\n\
             fx_gone:0 \"Worked by [miner.GetIcon][artisan.GetName] on [GetDate].\"\n\
             fx_ruins:0 \"$fx_name$ lie on [This.Planet.GetName].\"\n\
             fx_moon:0 \"Near the [From.GetPlanetMoon] of [Root.GetHisHer] birth.\"\n\
             fx_name:0 \"Ruins\"\n",
        ),
    ]);
    let cases = [
        ("fx_planet", "This planet was once home to a people."),
        ("fx_system", "Our scans of this system show debris."),
        ("fx_owner", "Your empire declines."),
        ("fx_species", "Ask this species."),
        ("fx_leader", "Led by your scientist."),
        ("fx_bare", "Sensors see its orbit. It is deep."),
        ("fx_gone", "Worked by  on ."),
        ("fx_ruins", "Ruins lie on this planet."),
        ("fx_moon", "Near the planet of their birth."),
    ];
    for (key, expected) in cases {
        assert_eq!(gd.loc.description(key).as_deref(), Some(expected), "{key}");
    }
    assert_eq!(
        gd.loc.get("fx_planet").as_deref(),
        Some("was once home to a people."),
        "a name drops it"
    );
}

/// The game's texts link words to a tooltip, by the words written or by the name of the thing.
#[test]
fn a_tooltip_link_in_a_description_reads_as_its_words() {
    let (_dir, gd) = common::hand_written(&[
        ("common/scripted_variables/00_fx.txt", ""),
        (
            "localisation/english/fx_l_english.yml",
            "l_english:\n\
         governor:0 \"Governor\"\n\
         concept_governor:0 \"$governor$\"\n\
         trait_aquatic:0 \"Aquatic\"\n\
         fx_links:0 \"A ['concept_governor'] may ['concept_governor', Govern] with the §Y['trait:trait_aquatic']§! trait\"\n",
        ),
    ]);
    let plain = "A Governor may Govern with the Aquatic trait";
    assert_eq!(gd.loc.description("fx_links").as_deref(), Some(plain));
    assert_eq!(
        gd.loc.rich("fx_links").as_deref(),
        Some("A Governor may Govern with the §YAquatic§! trait")
    );
}

#[test]
fn later_layers_win_and_replace_files_win_over_all() {
    let gd = common::cached_fixture_with_mods();
    assert_eq!(gd.loc.get("vanilla_only").as_deref(), Some("still here"));
    assert_eq!(gd.loc.get("overridden_by_mod").as_deref(), Some("mod one"));
    assert_eq!(
        gd.loc.get("overridden_by_replace").as_deref(),
        Some("mod two replace")
    );
    assert_eq!(gd.loc.get("mod_one_only").as_deref(), Some("from mod one"));
    assert_eq!(
        gd.loc.get("mod_two_bare").as_deref(),
        Some("from a bare localisation folder")
    );

    let (normal, replace) = gd.layout.localisation_files("english");
    let names = |files: &[std::path::PathBuf]| -> Vec<String> {
        files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    };
    assert_eq!(
        names(&normal),
        [
            "a_l_english.yml",
            "name_system_l_english.yml",
            "misc_pf.yml",
            "one_l_english.yml",
            "two_bare_l_english.yml"
        ]
    );
    assert_eq!(names(&replace), ["z_l_english.yml", "two_l_english.yml"]);

    // A file named `_l_<lang>.yml` is taken at its name; any other `.yml` is opened and picked
    // by its `l_<lang>:` header: a mod file without the suffix counts, a German one does not.
    assert_eq!(gd.loc.get("NAME_pf_Zolqhast").as_deref(), Some("Zolqhast"));
    assert_eq!(gd.loc.get("german_in_english_folder"), None);
}

fn load_language(language: &str) -> sgf_gamedata::GameData {
    let opts = LoadOptions {
        install: Some(fixture("install")),
        user_dir: Some(fixture("userdata")),
        language: language.to_owned(),
        mods: false,
    };
    sgf_gamedata::load(&opts, sgf_gamedata::Meter::silent()).expect("loads")
}

#[test]
fn a_partial_language_falls_back_to_english_per_key() {
    let gd = load_language("german");
    assert!(!gd.loc.fell_back);
    assert_eq!(gd.loc.language, "german");
    assert_eq!(
        gd.loc.get("pc_sun_star").as_deref(),
        Some("Stern der Sonnenklasse")
    );
    assert_eq!(
        gd.loc.get("sc_sun").as_deref(),
        Some("Stern der Sonnenklasse")
    );
    assert_eq!(gd.loc.get("vanilla_only").as_deref(), Some("still here"));
}

#[test]
fn an_unknown_language_falls_back_to_english() {
    let gd = load_language("klingon");
    assert!(gd.loc.fell_back);
    assert_eq!(gd.loc.language, "klingon");
    assert_eq!(gd.loc.get("pc_sun_star").as_deref(), Some("Sun-class Star"));
}

fn plain(key: &str) -> NameTemplate {
    NameTemplate::plain(key)
}

fn literal(key: &str) -> NameTemplate {
    NameTemplate {
        key: key.to_owned(),
        literal: true,
        variables: Vec::new(),
    }
}

fn template(key: &str, variables: Vec<(&str, NameTemplate)>) -> NameTemplate {
    NameTemplate {
        key: key.to_owned(),
        literal: false,
        variables: variables
            .into_iter()
            .map(|(name, value)| NameVariable {
                name: name.to_owned(),
                value,
            })
            .collect(),
    }
}

/// `2200.04.08.sav`, fleet 424: a science ship of the Pious Caloctora Voyagers.
fn lum_lusolis() -> NameTemplate {
    template(
        "PREFIX_NAME_FORMAT",
        vec![
            ("NAME", plain("PLANT4_SHIP_LumLusolis")),
            (
                "PREFIX",
                template(
                    "%ACRONYM%",
                    vec![(
                        "base",
                        template(
                            "%ADJECTIVE%",
                            vec![
                                ("adjective", plain("SPEC_Caloctora")),
                                ("1", plain("Voyagers")),
                            ],
                        ),
                    )],
                ),
            ),
        ],
    )
}

fn planet_iii() -> NameTemplate {
    template(
        "PLANET_NAME_FORMAT",
        vec![
            ("PARENT", plain("PRESCRIPTED_system_name_xt489")),
            ("NUMERAL", literal("III")),
        ],
    )
}

#[test]
fn resolves_the_sequential_name_formats_in_english() {
    let loc = &common::cached_fixture().loc;
    let seq = |fmt: &str, num: &str| {
        loc.resolve_template(&template(
            "%SEQ%",
            vec![("fmt", plain(fmt)), ("num", literal(num))],
        ))
    };
    assert_eq!(seq("HUMAN1_FLEET", "1"), "1st Fleet");
    assert_eq!(seq("HUMAN1_FLEET", "12"), "12th Fleet");
    assert_eq!(seq("HUMAN1_FLEET", "23"), "23rd Fleet");
    assert_eq!(seq("MOL3_FLEET", "14"), "XIV Armada");
    assert_eq!(seq("NUM_FORMATS", "11"), "11 b 10th 10");
    assert_eq!(seq("UNIT_FORMAT", "3"), "Unit 3");
}

#[test]
fn fills_a_format_from_its_variables() {
    let loc = &common::cached_fixture().loc;
    assert_eq!(loc.resolve_template(&literal("III")), "III");
    assert_eq!(loc.resolve_template(&planet_iii()), "Xt489 III");

    let moon = template(
        "SUBPLANET_NAME_FORMAT",
        vec![("PARENT", planet_iii()), ("NUMERAL", literal("a"))],
    );
    assert_eq!(loc.resolve_template(&moon), "Xt489 IIIa");

    let star = template(
        "STAR_NAME_1_OF_2",
        vec![("NAME", plain("SPEC_RihiNar_system"))],
    );
    assert_eq!(loc.resolve_template(&star), "Rihi'Nar A");

    let duchy = template(
        "AofB",
        vec![("1", plain("GrandDuchy")), ("2", plain("SPEC_Zelvnak"))],
    );
    assert_eq!(loc.resolve_template(&duchy), "Grand Duchy of Zelvnak");
}

#[test]
fn resolves_the_formats_the_engine_holds_in_code() {
    let loc = &common::cached_fixture().loc;
    let adjective = template(
        "%ADJECTIVE%",
        vec![
            ("adjective", plain("SPEC_Cyggan")),
            ("1", plain("Protectors")),
        ],
    );
    assert_eq!(loc.resolve_template(&adjective), "Cyggan Protectors");

    let prescripted = template(
        "%ADJ%",
        vec![(
            "1",
            template(
                "PRESCRIPTED_species_adjective_tebrid",
                vec![("1", plain("Continuum"))],
            ),
        )],
    );
    assert_eq!(loc.resolve_template(&prescripted), "Homologian Continuum");

    let leader = |key, names: &[&str]| {
        let slots = ["1", "2"].into_iter().zip(names.iter().copied().map(plain));
        loc.resolve_template(&template(key, slots.collect()))
    };
    assert_eq!(leader("%LEADER_1%", &["Yndana"]), "Yndana");
    assert_eq!(leader("%LEADER_2%", &["Wen", "Wan"]), "Wen Wan");
}

#[test]
fn appends_the_variables_no_placeholder_consumed_in_order() {
    let loc = &common::cached_fixture().loc;
    let name = template(
        "%ADJ%",
        vec![(
            "1",
            template(
                "United",
                vec![(
                    "1",
                    template(
                        "%ADJECTIVE%",
                        vec![
                            ("adjective", plain("SPEC_RihiNar")),
                            ("1", plain("Sovereignty")),
                        ],
                    ),
                )],
            ),
        )],
    );
    assert_eq!(loc.resolve_template(&name), "United Rihi'Nar Sovereignty");
}

#[test]
fn strips_a_key_with_no_localisation() {
    let loc = &common::cached_fixture().loc;
    assert_eq!(
        loc.resolve_template(&plain("NAME_Gamma_Refuge")),
        "Gamma Refuge"
    );
    let adjective = template("%ADJECTIVE%", vec![("adjective", plain("SPEC_Ti-Zru"))]);
    assert_eq!(loc.resolve_template(&adjective), "Ti-Zru");
}

#[test]
fn renders_an_acronym_from_the_initials_of_its_base_name() {
    let loc = &common::cached_fixture().loc;
    let acronym =
        |base: NameTemplate| loc.resolve_template(&template("%ACRONYM%", vec![("base", base)]));
    let nation = template(
        "AofBpfx",
        vec![("1", plain("SPEC_Athallid_planet")), ("2", plain("Nation"))],
    );
    assert_eq!(acronym(nation), "AJN");
    assert_eq!(acronym(plain("NAME_United_Nations")), "UNE");
    assert_eq!(acronym(plain("PRESCRIPTED_country_name_pious")), "PCV");
    assert_eq!(acronym(literal("")), "");
    assert_eq!(loc.resolve_template(&template("%ACRONYM%", Vec::new())), "");
}

#[test]
fn fills_a_slot_the_entry_already_resolved_to_its_generic_word() {
    let loc = &common::cached_fixture().loc;
    assert_eq!(loc.resolve_template(&lum_lusolis()), "CV Lum Lusolis");
    let mining = template(
        "shipclass_mining_station_name",
        vec![("PLANET", plain("NAME_Sol"))],
    );
    assert_eq!(loc.resolve_template(&mining), "Sol Mining Station");
    let station = template(
        "STARBASE_STATION_NAME_FORMAT_NON_PRIMARY",
        vec![("PLANET", plain("NAME_Sol"))],
    );
    assert_eq!(loc.resolve_template(&station), "Sol Station");
}

#[test]
fn stops_recursing_past_the_depth_cap() {
    let loc = &common::cached_fixture().loc;
    let mut deep = plain("Sovereignty");
    for _ in 0..20 {
        deep = template("%ADJ%", vec![("1", deep)]);
    }
    assert_eq!(loc.resolve_template(&deep), "");
}

/// The game writes `$$` where it means a literal one; the second `$` opens the placeholder.
#[test]
fn a_doubled_dollar_is_not_a_placeholder() {
    let loc = Localisation::default();
    let seq = template(
        "%SEQ%",
        vec![("fmt", plain("$$ $ORD$")), ("num", literal("2"))],
    );
    assert_eq!(loc.resolve_template(&seq), "$2ORD$");
}

#[test]
fn a_part_of_a_name_keeps_the_spaces_at_its_ends() {
    let (_dir, gd) = common::hand_written(&[
        ("common/scripted_variables/00_fx.txt", ""),
        (
            "localisation/english/a_l_english.yml",
            "\u{feff}l_english:\n High_:0 \"High \"\n _Prime:0 \" Prime\"\n SPEC_Ven:0 \"Ven\"\n SPEC_Ven_pl:0 \"Vens\"\n\
         fleet:0 \"$name$'s Fleet\"\n pair:0 \"$1$ $2$\"\n adj_NNn:0 \"*nish $1$\"\n legion:0 \" $C$.\u{a0}Legion\"\n",
        ),
    ]);
    let name = |template: NameTemplate| gd.loc.resolve_template(&template);
    let high = |base: &str| {
        template(
            "$affix$$base$",
            vec![("base", plain(base)), ("affix", plain("High_"))],
        )
    };
    assert_eq!(name(high("SPEC_Ven")), "High Ven");
    assert_eq!(name(high("SPEC_Ven_pl")), "High Vens");
    assert_eq!(
        name(template(
            "%ADJECTIVE%",
            vec![("adjective", high("SPEC_Ven")), ("1", literal("Hegemony"))]
        )),
        "High Venish Hegemony"
    );
    let prime = template(
        "$1$$2$",
        vec![("1", high("SPEC_Ven")), ("2", plain("_Prime"))],
    );
    assert_eq!(name(prime), "High Ven Prime");
    // The whole name has none, nor does a part whose last slot nothing fills.
    assert_eq!(name(plain("High_")), "High");
    let half = template("pair", vec![("1", plain("SPEC_Ven"))]);
    assert_eq!(name(template("fleet", vec![("name", half)])), "Ven's Fleet");
    let legion = template(
        "%SEQ%",
        vec![("fmt", plain("legion")), ("num", literal("2"))],
    );
    assert_eq!(name(legion), "2.\u{a0}Legion");
}

fn adjective_of(loc: &Localisation, noun: NameTemplate) -> String {
    loc.resolve_template(&template(
        "%ADJECTIVE%",
        vec![("adjective", noun), ("1", plain("Consciousness"))],
    ))
}

#[test]
fn an_adjective_follows_the_longest_ending_pattern_of_its_noun() {
    let loc = &common::cached_fixture().loc;
    let adjective = |key: &str| adjective_of(loc, plain(key));
    assert_eq!(adjective("SPEC_Hissma"), "Hissman Consciousness");
    assert_eq!(adjective("SPEC_Centauri"), "Centaurian Consciousness");
    assert_eq!(adjective("SPEC_Ganvius"), "Ganvian Consciousness");
    assert_eq!(adjective("SPEC_Cyggan"), "Cyggan Consciousness");
    assert_eq!(adjective_of(loc, literal("Dorr")), "Dorr Consciousness");
    assert_eq!(adjective_of(loc, literal("Dors")), "Dorsian Consciousness");
}

#[test]
fn an_adjective_entry_of_its_own_wins_over_the_patterns() {
    let loc = &common::cached_fixture().loc;
    assert_eq!(
        adjective_of(loc, plain("SPEC_Mishar")),
        "Mishish Consciousness"
    );
}

#[test]
fn a_noun_no_pattern_matches_takes_the_zero_letter_pattern_when_the_install_has_one() {
    let (_dir, gd) = common::hand_written(&[
        ("common/scripted_variables/00_fx.txt", ""),
        (
            "localisation/english/name_system_l_english.yml",
            "l_english:\n adj_format:0 \"adj $1$\"\n adj_NN:0 \"*oid $1$\"\n adj_NNa:0 \"*an $1$\"\n",
        ),
        ("localisation/english/fx_l_english.yml", "l_english:\n"),
    ]);
    assert_eq!(
        adjective_of(&gd.loc, literal("Hissma")),
        "Hissman Consciousness"
    );
    assert_eq!(
        adjective_of(&gd.loc, literal("Zel")),
        "Zeloid Consciousness"
    );
}

#[test]
fn the_real_install_turns_a_species_into_its_adjective() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let adjective = |key: &str| adjective_of(&gd.loc, plain(key));
    assert_eq!(adjective("SPEC_Hissma"), "Hissman Consciousness");
    assert_eq!(adjective("SPEC_Caloctora"), "Caloctoran Consciousness");
    assert_eq!(adjective("SPEC_Cyggan"), "Cyggan Consciousness");
    assert_eq!(
        adjective_of(&gd.loc, literal("Ganvius")),
        "Ganvian Consciousness"
    );
    assert_eq!(
        adjective_of(&gd.loc, literal("Centauri")),
        "Centaurian Consciousness"
    );
}

#[test]
fn the_sample_save_names_its_adjective_empires_by_the_real_patterns() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let session = common::open_4_5();
    let names: Vec<String> = session
        .graph()
        .countries
        .iter()
        .filter(|c| c.name.key.starts_with("%ADJ"))
        .map(|c| gd.loc.resolve_template(&c.name))
        .collect();
    for expected in [
        "Hissman Consciousness",
        "Nagyarian Allied Nations",
        "Qix'Lufran Combine",
        "Chimm Enterprises",
    ] {
        assert!(
            names.iter().any(|n| n == expected),
            "{expected} in {names:?}"
        );
    }
}

#[test]
fn reads_a_name_format_raw_with_its_references_kept() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    assert_eq!(gd.loc.raw("STAR_NAME_1_OF_2"), Some("$NAME$ A"));
    assert_eq!(
        gd.loc.raw("SUBPLANET_NAME_FORMAT"),
        Some("$PARENT$$NUMERAL$")
    );
    assert_ne!(gd.loc.get("STAR_NAME_1_OF_2").as_deref(), Some("$NAME$ A"));
}

/// Invented words in the shapes the game's Russian, French and German files use.
fn inflected() -> (tempfile::TempDir, sgf_gamedata::GameData) {
    common::hand_written(&[
        ("common/scripted_variables/00_fx.txt", ""),
        (
            "localisation/english/fx_l_english.yml",
            "l_english:
 sun: \"Sonn|||gen:Sonna\"
 sun_alias: \"$sun$\"
 sun_line: \"Near $sun$, far\"
 realm: \"Realma&!fem\"
 order: \"Ordo&!masc|||gen:Orda&!masc\"
 holy: \"Holyi $1$|||fem:Holya $1$|||gen,masc:Holyego $1$\"
 of: \"$1$ of $2&gen$&!1\"
 Kelt_adj: \"Keltsk|||corp:Kelt\"
 adj_format: \"adj $1$|||masc:adji $1$|||fem:adja $1$\"
 ORD: \"1:1re, def:$C$e|||masc: 1:1er, def:$C$e\"
 ORD0: \"-1, n10+(1-2):N!, def:N.\"
 fleet: \"$ORD$ Flotte\"
 fleet_masc: \"$ORD&masc$ Trupp\"
 wing: \"$ORD0$ Wing\"
 home: \"[prev.solar_system.GetName] Dom\"
 host: \"Dom [prev.solar_system.GetName&gen]\"
 plot: \"We found [From.GetName::a <1> plot|||vowel:an <1> plot] by [Root.GetLeaderName&gen].\"
",
        ),
    ])
}

#[test]
fn a_name_with_grammatical_variants_shows_its_plain_one() {
    let (_dir, gd) = inflected();
    let get = |key: &str| gd.loc.get(key).expect("a text");
    assert_eq!(get("sun"), "Sonn");
    assert_eq!(get("sun_alias"), "Sonn");
    assert_eq!(get("sun_line"), "Near Sonn, far");
    assert_eq!(get("realm"), "Realma");
    assert_eq!(gd.loc.resolve_template(&plain("order")), "Ordo");
}

#[test]
fn a_composed_name_takes_the_variants_its_parts_ask_for() {
    let (_dir, gd) = inflected();
    let name = |template: NameTemplate| gd.loc.resolve_template(&template);
    let holy = |noun: &str| template("holy", vec![("1", plain(noun))]);
    assert_eq!(name(holy("realm")), "Holya Realma");
    assert_eq!(name(holy("order")), "Holyi Ordo");

    let of = |a: NameTemplate, b: NameTemplate| template("of", vec![("1", a), ("2", b)]);
    assert_eq!(
        name(of(plain("realm"), plain("sun_alias"))),
        "Realma of Sonna"
    );
    // The genitive reaches the order inside, and only the first part's gender comes out.
    assert_eq!(
        name(of(plain("realm"), holy("order"))),
        "Realma of Holyego Orda"
    );
    assert_eq!(
        name(template(
            "holy",
            vec![("1", of(plain("realm"), plain("order")))]
        )),
        "Holya Realma of Orda"
    );
}

#[test]
fn a_name_the_game_wrote_from_a_scope_goes_where_the_text_has_it() {
    let (_dir, gd) = inflected();
    for (key, expected) in [("home", "Sonn Dom"), ("host", "Dom Sonna")] {
        let name = template(key, vec![("prev.solar_system.GetName", plain("sun"))]);
        assert_eq!(gd.loc.resolve_template(&name), expected);
    }
}

#[test]
fn an_adjective_agrees_with_the_noun_it_qualifies() {
    let (_dir, gd) = inflected();
    let adjective = |noun: &str| {
        gd.loc.resolve_template(&template(
            "%ADJECTIVE%",
            vec![("adjective", plain("Kelt")), ("1", plain(noun))],
        ))
    };
    assert_eq!(adjective("realm"), "Keltska Realma");
    assert_eq!(adjective("order"), "Keltski Ordo");
    assert_eq!(adjective("sun"), "Keltsk Sonn");
}

#[test]
fn an_ordinal_follows_the_languages_own_rules() {
    let (_dir, gd) = inflected();
    let nth = |fmt: &str, num: &str| {
        gd.loc.resolve_template(&template(
            "%SEQ%",
            vec![("fmt", plain(fmt)), ("num", literal(num))],
        ))
    };
    assert_eq!(nth("fleet", "1"), "1re Flotte");
    assert_eq!(nth("fleet", "21"), "21e Flotte");
    assert_eq!(nth("wing", "3"), "2! Wing");
    assert_eq!(nth("wing", "4"), "3. Wing");
}

#[test]
fn a_description_words_the_text_around_a_name_plainly() {
    let (_dir, gd) = inflected();
    assert_eq!(
        gd.loc.description("plot").as_deref(),
        Some("We found a plot by your scientist.")
    );
}

#[test]
fn a_description_in_another_language_marks_the_place_of_a_name() {
    let (dir, _) = common::hand_written(&[
        ("common/scripted_variables/00_fx.txt", ""),
        ("localisation/english/fx_l_english.yml", "l_english:\n"),
        (
            "localisation/german/fx_l_german.yml",
            "l_german:\n plot: \"Auf [From.GetPlanetMoon_X&dat] [From.Planet.GetName] fand [From.GetName::der <1>|||fem:die <1>] Ruinen.\"\n",
        ),
    ]);
    let gd = sgf_gamedata::load(
        &LoadOptions {
            install: Some(dir.path().join("install")),
            user_dir: Some(dir.path().join("user")),
            language: "german".to_owned(),
            mods: false,
        },
        sgf_gamedata::Meter::silent(),
    )
    .expect("loads");
    assert_eq!(
        gd.loc.description("plot").as_deref(),
        Some("Auf … fand der … Ruinen.")
    );
}
