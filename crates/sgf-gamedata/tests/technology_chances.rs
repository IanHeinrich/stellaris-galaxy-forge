//! How likely the technologies window says a technology is among an empire's next options: in a
//! throwaway install whose chances can be worked out, then over the real one when this machine has
//! it.

use std::time::Instant;

use sgf_core::ops::{Op, TechnologyLevel};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::views::{
    ChanceReason, ChanceView, ResearchView, TechnologyChance, TechnologyStatus,
};

use crate::common::{self, INSTALL, PLAYSET};

const LOC: &str = "\u{feff}l_english:
 tech_start:0 \"First Steps\"
 tech_never:0 \"Last Steps\"
";

/// Twenty technologies of one weight, and one each that something changes the weight of.
fn technologies() -> String {
    let like = |key: &str, more: &str| {
        format!(
            "{key} = {{ area = society tier = 1 category = {{ x }} cost = 1 weight = 10 {more} }}\n"
        )
    };
    let modifier = |key: &str, text: &str| {
        like(
            key,
            &format!("weight_modifier = {{ modifier = {{ {text} }} }}"),
        )
    };
    let mut text = (0..20)
        .map(|n| like(&format!("tech_plain_{n}"), ""))
        .collect::<String>();
    text += "tech_start = { area = physics tier = 0 category = { x } start_tech = yes weight = 1 }
tech_never = { area = physics tier = 0 category = { x } weight = 0 }\n";
    text += &modifier("tech_loud", "factor = 3 has_technology = tech_start");
    text += &modifier(
        "tech_hushed",
        "factor = 0.01 NOT = { has_technology = tech_never }",
    );
    text += &modifier("tech_odd", "factor = 50 has_relic = r_cup");
    text += &modifier("tech_old", "factor = 0 years_passed > 1000");
    text
}

fn files(technologies: &str) -> Vec<(&str, &str)> {
    vec![
        ("localisation/english/t_l_english.yml", LOC),
        ("common/technology/a.txt", technologies),
        ("common/technology/category/a.txt", "x = { }"),
        ("common/technology/tier/a.txt", "0 = { } 1 = { }"),
    ]
}

/// The 4.5 sample's player with the first technology alone.
fn beginner() -> Session {
    let mut session = common::open_4_5();
    let now = sgf_core::entity::get_technologies(session.doc(), 0).expect("the player");
    let now = now.expect("one that researches").technologies;
    let gone = (now.into_iter()).map(|each| TechnologyLevel { level: 0, ..each });
    let gained = TechnologyLevel {
        technology: "tech_start".to_owned(),
        level: 1,
    };
    session
        .apply(Op::SetTechnologies {
            country: 0,
            technologies: gone.chain([gained]).collect(),
        })
        .expect("swaps what it has researched");
    session
}

fn research(gd: &GameData, session: &Session, id: u32) -> ResearchView {
    (gd.research_view(session, id).expect("a country")).expect("one that researches")
}

fn chance(gd: &GameData, session: &Session, key: &str) -> Option<ChanceView> {
    let at = (gd.technology_views().iter()).position(|each| each.key == key);
    research(gd, session, 0).standings[at.expect("defined")]
        .chance
        .clone()
}

#[test]
fn a_chance_follows_the_weight_and_says_what_changed_it() {
    let text = technologies();
    let (_dir, gd) = common::hand_written(&files(&text));
    let session = beginner();
    // The player gets three options in each area, one of society's being there always. So a plain
    // one has three draws at 10 in some 240.
    let estimate = |key: &str| chance(&gd, &session, key).expect("could come up").estimate;
    let about = |percent| TechnologyChance::About { percent };
    assert_eq!(estimate("tech_plain_0"), about(15));
    assert_eq!(estimate("tech_loud"), about(35));
    assert_eq!(estimate("tech_hushed"), TechnologyChance::VeryUnlikely);
    assert_eq!(estimate("tech_odd"), TechnologyChance::Unread);
    assert_eq!(estimate("tech_old"), about(15));
    assert_eq!(chance(&gd, &session, "tech_start"), None);
    assert_eq!(chance(&gd, &session, "tech_never"), None);

    let reasons = |key: &str| chance(&gd, &session, key).expect("could come up").reasons;
    let reason = |more, with, name: &str| ChanceReason {
        more,
        with,
        name: name.to_owned(),
    };
    assert_eq!(reasons("tech_loud"), [reason(true, true, "First Steps")]);
    assert_eq!(reasons("tech_hushed"), [reason(false, false, "Last Steps")]);
    assert_eq!(reasons("tech_plain_0"), []);
}

#[test]
fn an_area_with_a_mods_technologies_has_words_alone() {
    let text = technologies();
    let added = "tech_modded = { area = society tier = 1 category = { x } cost = 1 weight = 10 }";
    let mods = [("A Mod", &[("common/technology/mod.txt", added)][..])];
    let (_dirs, gd) = common::hand_written_with_mods(&files(&text), &mods);
    let session = beginner();
    let estimate = |key: &str| chance(&gd, &session, key).expect("could come up").estimate;
    assert_eq!(estimate("tech_modded"), TechnologyChance::Unlikely);
    assert_eq!(estimate("tech_loud"), TechnologyChance::SomeChance);
}

/// How long the window's answer for every empire took at the worst, and how many of each estimate
/// it gave.
fn survey(gd: &GameData, session: &Session) {
    let mut worst = std::time::Duration::ZERO;
    let mut told = std::collections::BTreeMap::<String, usize>::new();
    let empires = (session.graph().countries.iter()).filter(|c| c.country_type == "default");
    for id in empires.map(|country| country.id) {
        let started = Instant::now();
        let view = research(gd, session, id);
        worst = worst.max(started.elapsed());
        for standing in &view.standings {
            assert_eq!(
                standing.chance.is_some(),
                standing.status == TechnologyStatus::CanBeOffered
            );
            if let Some(chance) = &standing.chance {
                let told = told.entry(format!("{:?}", chance.estimate)).or_default();
                *told += 1;
                assert!(chance.reasons.len() <= 3);
                assert!((chance.reasons.iter()).all(|r| !r.name.contains(['$', '['])));
            }
        }
    }
    eprintln!(
        "{} technologies, {worst:?} at most, {told:?}",
        gd.technology_views().len()
    );
}

#[test]
fn the_games_technologies_have_a_chance_where_they_could_come_up() {
    let Some(gd) = INSTALL.as_ref() else { return };
    for session in [common::open_4_5(), common::open_4_6()] {
        survey(gd, &session);
    }
}

#[test]
fn the_technologies_of_the_enabled_mods_have_a_chance_too() {
    let Some(gd) = PLAYSET.as_ref() else { return };
    survey(gd, &common::open_4_6());
}
#[test]
fn zz_look() {
    let Ok(path) = std::env::var("SGF_LOOK") else { return };
let held; let gd = if let Ok(user) = std::env::var("SGF_LOOK_USER") { held = sgf_gamedata::load(&sgf_gamedata::LoadOptions { user_dir: Some(user.into()), ..Default::default() }, sgf_gamedata::Meter::silent()).unwrap(); &held } else { INSTALL.as_ref().unwrap() };
    let session = Session::open(std::path::Path::new(&path)).unwrap();
    for c in session.graph().countries.iter().filter(|c| c.country_type == "default") {
        std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("SGF_DEBUG_CHANCES").unwrap()).map(|mut f| { use std::io::Write; writeln!(f, "EMPIRE {}", c.id).unwrap() }).unwrap();
        let st = Instant::now(); let v = research(gd, &session, c.id); println!("TIME {} {:?}", c.id, st.elapsed());
        for (s, t) in v.standings.iter().zip(gd.technology_views()) { if let Some(ch) = &s.chance { println!("LOOK {} {} {:?}", c.id, t.key, ch); } }
    }
}
