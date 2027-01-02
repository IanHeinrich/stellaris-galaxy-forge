//! What the technologies window says of each technology and of an empire's chance of it: read
//! from a throwaway install, then from the real Stellaris install, when this machine has one,
//! against the empires of the sample saves.

use sgf_core::ops::{Op, ResearchArea, TechnologyLevel};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::empires::technology_offers::Founders;
use sgf_gamedata::registries::technology_unlocks::{ShipPartSort, UnlockKind};
use sgf_gamedata::views::{
    EffectView, ResearchView, TechnologyBar, TechnologyStanding, TechnologyStatus, TechnologyView,
    UnlockView,
};

use crate::common::{self, INSTALL, PLAYSET};

const LOC: &str = "\u{feff}l_english:
 tech_hulls:0 \"Bigger Hulls\"
 tech_hulls_desc:0 \"Ships get bigger.\"
 tech_hulls_machine_intelligence:0 \"Larger Frames\"
 tech_brood:0 \"Brood Growth\"
 tech_hulls_title:0 \"§HUnlocks Ship:§! Big Ship\"
 tech_hulls_extra:0 \"§HUnlocks Building:§! Dry Dock\"
 voidcraft:0 \"Voidcraft\"
 big_ship:0 \"Big Ship\"
 SMALL_GUN:0 \"Small Gun\"
 GUN:0 \"Gun\"
 GUN_DESC:0 \"It shoots.\"
 all_thrusters:0 \"Thrusters\"
 FAST_THRUSTERS:0 \"Fast Thrusters\"
 relay:0 \"Relay\"
 relay_two:0 \"Relay Two\"
 mod_ship_speed_mult:0 \"Ship Speed\"
 civic_parade:0 \"Parade\"
 ethic_pacifist:0 \"Pacifist\"
 ethic_militarist:0 \"Militarist\"
";

const TECHNOLOGIES: &str = "@cost = 500
tech_start = { area = engineering tier = 0 category = { voidcraft } start_tech = yes weight = 1 }
tech_plates = { area = engineering tier = 1 category = { voidcraft } cost = @cost weight = 10 }
tech_rivets = { area = engineering tier = 1 category = { voidcraft } cost = @cost weight = 10 }
tech_brood = { area = society tier = 1 category = { voidcraft } cost = @cost weight = 10 }
tech_hulls = {
	area = engineering
	tier = 2
	category = { voidcraft }
	cost = @cost
	is_rare = yes
	prerequisites = { tech_start OR = { tech_plates tech_brood } }
	weight = 10
	modifier = { ship_speed_mult = 0.1 }
	technology_swap = { name = tech_brood trigger = { always = no } }
	prereqfor_desc = {
		ship = { title = tech_hulls_title desc = x }
		building = { title = tech_hulls_extra desc = x }
	}
}
tech_endless = {
	area = engineering tier = 2 category = { voidcraft } cost = @cost levels = -1
	prerequisites = { tech_hulls } weight = 10
}
tech_thrice = { area = engineering tier = 1 category = { voidcraft } cost = @cost levels = 3 weight = 10 }
tech_gift = { area = physics tier = 1 category = { voidcraft } cost = @cost weight = 0 }
tech_wreck = { area = physics tier = 1 category = { voidcraft } cost = @cost is_reverse_engineerable = yes }
tech_lost = { area = physics tier = 1 category = { voidcraft } cost = @cost weight = 1 prerequisites = { tech_of_a_mod } }
tech_march = {
	area = physics tier = 1 category = { voidcraft } cost = @cost weight = 1
	potential = { warlike = yes NOT = { has_civic = civic_parade } }
}
tech_story = {
	area = physics tier = 1 category = { voidcraft } cost = @cost weight = 1
	potential = { has_country_flag = heard_the_story }
}
tech_relic = {
	area = physics tier = 1 category = { voidcraft } cost = @cost weight = 1
	potential = { has_relic = r_cup }
}
tech_long = { area = society tier = 1 category = { voidcraft } cost = @cost weight = 1 prerequisites = { tech_brood } }
tech_fleet = {
	area = engineering tier = 1 category = { voidcraft } cost = @cost weight = 1
	prerequisites = { OR = { tech_story tech_long } }
	technology_swap = { name = tech_hulls trigger = { always = no } area = physics }
	technology_swap = {
		name = tech_brood area = society category = { swarm }
		trigger = { NOT = { has_civic = civic_parade } }
	}
}
tech_eager = {
	area = engineering tier = 0 category = { voidcraft } start_tech = yes
	starting_potential = { has_country_flag = heard_the_story }
}
tech_unlikely = {
	area = physics tier = 1 category = { voidcraft } cost = @cost weight = 5
	weight_modifier = { modifier = { factor = 0 NOT = { has_technology = tech_brood } } }
}
";

fn install() -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        ("localisation/english/t_l_english.yml", LOC),
        ("common/technology/a.txt", TECHNOLOGIES),
        ("common/technology/category/a.txt", "voidcraft = { }"),
        (
            "common/technology/tier/a.txt",
            "0 = { } 1 = { previously_unlocked = 0 } 2 = { previously_unlocked = 2 }",
        ),
        (
            "common/scripted_triggers/a.txt",
            "warlike = { OR = { has_ethic = ethic_militarist has_ethic = ethic_pacifist } }",
        ),
        ("common/ship_sizes/a.txt", "big_ship = { prerequisites = { tech_hulls } }"),
        (
            "common/component_templates/a.txt",
            "weapon_component_template = { key = SMALL_GUN component_set = GUN prerequisites = { tech_hulls } }
             weapon_component_template = { key = LARGE_GUN component_set = GUN prerequisites = { tech_hulls } }
             utility_component_template = { key = FAST_THRUSTERS component_set = all_thrusters prerequisites = { tech_hulls } }",
        ),
        (
            "common/component_sets/a.txt",
            "component_set = { key = GUN } component_set = { key = all_thrusters required_component_set = yes }",
        ),
        (
            "common/megastructures/a.txt",
            "relay = { potential = { has_technology = tech_plates } }
             relay_two = { upgrade_from = { relay } potential = { has_technology = tech_plates } }",
        ),
    ])
}

/// The 4.5 sample's player with `held` alone, each as often as it says.
fn holding(held: &[(&str, u32)]) -> Session {
    let mut session = common::open_4_5();
    let now = sgf_core::entity::get_technologies(session.doc(), 0).expect("the player");
    let now = now.expect("one that researches").technologies;
    let gone = (now.into_iter()).map(|each| TechnologyLevel { level: 0, ..each });
    let gained = (held.iter()).map(|(key, level)| TechnologyLevel {
        technology: (*key).to_owned(),
        level: *level,
    });
    session
        .apply(Op::SetTechnologies {
            country: 0,
            technologies: gone.chain(gained).collect(),
        })
        .expect("swaps what it has researched");
    session
}

fn research(gd: &GameData, session: &Session, id: u32) -> ResearchView {
    (gd.research_view(session, id).expect("a country")).expect("one that researches")
}

fn catalogue(gd: &GameData) -> Vec<TechnologyView> {
    gd.technology_views()
}

/// How the technology `key` stands, its `needs` and `dependents` by key.
fn standing(
    gd: &GameData,
    session: &Session,
    key: &str,
) -> (TechnologyStanding, Vec<String>, Vec<String>) {
    let all = catalogue(gd);
    let at = all
        .iter()
        .position(|each| each.key == key)
        .expect("defined");
    let standing = research(gd, session, 0).standings[at].clone();
    let keys = |places: &[u32]| -> Vec<String> {
        places
            .iter()
            .map(|&place| all[place as usize].key.clone())
            .collect()
    };
    let (needs, dependents) = (keys(&standing.needs), keys(&standing.dependents));
    (standing, needs, dependents)
}

#[test]
fn a_technology_reads_with_its_other_names_and_all_it_unlocks() {
    let (_dir, gd) = install();
    let all = catalogue(&gd);
    let hulls = all
        .iter()
        .find(|each| each.key == "tech_hulls")
        .expect("it");
    assert_eq!(hulls.name, "Bigger Hulls");
    assert_eq!(hulls.other_names, ["Brood Growth", "Larger Frames"]);
    assert_eq!(hulls.description.as_deref(), Some("Ships get bigger."));
    assert_eq!((hulls.area, hulls.tier), (ResearchArea::Engineering, 2));
    assert_eq!(
        (&hulls.category[..], hulls.cost),
        ("Voidcraft", Some(500.0))
    );
    assert!(hulls.rare && !hulls.repeatable);
    assert_eq!(
        hulls.requires,
        [vec!["tech_start"], vec!["tech_plates", "tech_brood"]]
    );
    let effect = |name: &str, amount: &str| EffectView {
        name: name.to_owned(),
        amount: amount.to_owned(),
        icon: None,
    };
    assert_eq!(hulls.effects, [effect("Ship Speed", "+10%")]);
    let unlock = |name: &str, kind| UnlockView {
        name: name.to_owned(),
        kind,
        icon: None,
        description: None,
        part: None,
    };
    // The two guns are sizes of one, and the tooltip's ship is the one found already.
    assert_eq!(
        hulls.unlocks,
        [
            unlock("Big Ship", Some(UnlockKind::Ship)),
            UnlockView {
                description: Some("It shoots.".to_owned()),
                part: Some(ShipPartSort::Weapon),
                ..unlock("Gun", Some(UnlockKind::ShipPart))
            },
            UnlockView {
                part: Some(ShipPartSort::Core),
                ..unlock("Fast Thrusters", Some(UnlockKind::ShipPart))
            },
            unlock("Dry Dock", None),
        ]
    );
    let plates = all
        .iter()
        .find(|each| each.key == "tech_plates")
        .expect("it");
    assert_eq!(
        plates.unlocks,
        [unlock("Relay", Some(UnlockKind::Megastructure))]
    );
    let repeats = |key: &str| {
        let each = all.iter().find(|each| each.key == key).expect("it");
        (each.repeatable, each.most)
    };
    assert_eq!(repeats("tech_endless"), (true, None));
    assert_eq!(repeats("tech_thrice"), (true, Some(3)));
}

#[test]
fn each_technology_says_how_it_stands_and_why() {
    let (_dir, gd) = install();
    let session = holding(&[("tech_start", 1), ("tech_plates", 1), ("tech_thrice", 3)]);
    let status = |key: &str| standing(&gd, &session, key).0.status;
    assert_eq!(status("tech_plates"), TechnologyStatus::Researched);
    assert_eq!(status("tech_thrice"), TechnologyStatus::Researched);
    assert_eq!(status("tech_rivets"), TechnologyStatus::CanBeOffered);
    assert_eq!(status("tech_hulls"), TechnologyStatus::TierLocked);
    assert_eq!(status("tech_endless"), TechnologyStatus::NeedsOthers);
    assert_eq!(status("tech_gift"), TechnologyStatus::FromEvents);
    assert_eq!(status("tech_wreck"), TechnologyStatus::FromEventsOrDebris);
    assert_eq!(status("tech_lost"), TechnologyStatus::NeedsMod);
    assert_eq!(status("tech_unlikely"), TechnologyStatus::NoChance);

    let relic = standing(&gd, &session, "tech_relic").0;
    assert_eq!(relic.status, TechnologyStatus::MayBeOffered);
    assert_eq!(relic.unread, ["has_relic"]);
    let story = standing(&gd, &session, "tech_story").0;
    assert_eq!(story.status, TechnologyStatus::CantBeOffered);
    assert_eq!(story.barred, [TechnologyBar::NotYet]);
    // Either ethic would do, so they read as one need, through the trigger that asks for them.
    let march = standing(&gd, &session, "tech_march").0;
    let names = vec!["Militarist".to_owned(), "Pacifist".to_owned()];
    assert_eq!(march.barred, [TechnologyBar::Needs { names }]);

    let tiers = research(&gd, &session, 0).tiers;
    let second = (tiers.iter()).find(|t| t.area == ResearchArea::Engineering && t.tier == 2);
    let second = second.expect("a second tier");
    // The one it can repeat does not count towards opening a tier.
    assert_eq!((second.has, second.needs), (1, 2));
}

#[test]
fn what_an_empire_is_barred_by_reads_in_words_where_forge_reads_it() {
    let asks = [
        ("tech_fire", "is_infernal_empire = yes"),
        ("tech_late", "years_passed > 1000"),
        ("tech_early", "NOT = { years_passed > -1 }"),
        ("tech_wide", "num_owned_planets > 1000"),
    ];
    let text = asks.map(|(key, ask)| {
        format!("{key} = {{ area = physics tier = 0 weight = 1 potential = {{ {ask} }} }}\n")
    });
    let (_dir, gd) = common::hand_written(&[
        ("localisation/english/t_l_english.yml", LOC),
        ("common/technology/a.txt", &text.concat()),
    ]);
    let session = holding(&[]);
    let barred = asks.map(|(key, _)| standing(&gd, &session, key).0.barred);
    let founders = Founders::Infernals;
    assert_eq!(
        barred,
        [
            [TechnologyBar::FoundedBy { founders }],
            [TechnologyBar::NotYet],
            [TechnologyBar::TooLate],
            [TechnologyBar::Planets],
        ]
    );
}

/// The archetype of the class of species that founded an empire settles both, each way round.
#[test]
fn what_founded_an_empire_reads_in_words_as_what_bars_it() {
    let session = holding(&[]);
    let government = sgf_core::entity::get_government(session.doc(), 0).expect("the player");
    let founder = government.and_then(|government| government.founder);
    let class = founder.expect("a founding species").class;
    let asks = [
        ("tech_machines", "is_individual_machine = yes"),
        ("tech_no_machines", "is_individual_machine = no"),
        ("tech_lithoids", "is_lithoid_empire = yes"),
        ("tech_no_lithoids", "is_lithoid_empire = no"),
    ];
    let text = asks.map(|(key, ask)| {
        format!("{key} = {{ area = physics tier = 0 weight = 1 potential = {{ {ask} }} }}\n")
    });
    let barred = |archetype: &str| {
        let classes = format!("{class} = {{ archetype = {archetype} }}");
        let (_dir, gd) = common::hand_written(&[
            ("localisation/english/t_l_english.yml", LOC),
            ("common/species_classes/a.txt", &classes),
            ("common/technology/a.txt", &text.concat()),
        ]);
        asks.map(|(key, _)| standing(&gd, &session, key).0.barred)
    };
    let machines = Founders::IndividualMachines;
    let lithoids = Founders::Lithoids;
    let only = |founders| vec![TechnologyBar::FoundedBy { founders }];
    let not = |founders| vec![TechnologyBar::NotFoundedBy { founders }];
    assert_eq!(
        barred("MACHINE"),
        [vec![], not(machines), only(lithoids), vec![]]
    );
    assert_eq!(
        barred("LITHOID"),
        [only(machines), vec![], vec![], not(lithoids)]
    );
    assert_eq!(
        barred("BIOLOGICAL"),
        [only(machines), vec![], only(lithoids), vec![]]
    );
}

#[test]
fn what_an_empire_can_pick_from_comes_before_what_it_could_be_offered() {
    let (_dir, gd) = install();
    let mut session = holding(&[("tech_start", 1)]);
    let keep = Op::SetTechnologyOnOffer {
        country: 0,
        technology: "tech_rivets".to_owned(),
        keep: true,
    };
    session.apply(keep).expect("keeps it");
    let research = Op::SetCurrentResearch {
        country: 0,
        area: ResearchArea::Engineering,
        research: Some(sgf_core::ops::CurrentResearch {
            technology: "tech_plates".to_owned(),
            progress: 0.0,
        }),
    };
    session.apply(research).expect("researches it");
    let status = |key: &str| standing(&gd, &session, key).0.status;
    assert_eq!(status("tech_rivets"), TechnologyStatus::KeptOnOffer);
    assert_eq!(status("tech_plates"), TechnologyStatus::Researching);
}

#[test]
fn what_a_technology_needs_comes_first_to_last_and_what_relies_on_it_goes_with_it() {
    let (_dir, gd) = install();
    let bare = holding(&[("tech_start", 1)]);
    // Either plates or brood would do; the first of the two is taken.
    assert_eq!(
        standing(&gd, &bare, "tech_endless").1,
        ["tech_plates", "tech_hulls"]
    );
    let full = holding(&[
        ("tech_start", 1),
        ("tech_plates", 1),
        ("tech_hulls", 1),
        ("tech_endless", 4),
    ]);
    assert_eq!(
        standing(&gd, &full, "tech_plates").2,
        ["tech_hulls", "tech_endless"]
    );
    // With brood too, the hulls stand without the plates.
    let both = holding(&[
        ("tech_start", 1),
        ("tech_plates", 1),
        ("tech_brood", 1),
        ("tech_hulls", 1),
    ]);
    assert!(standing(&gd, &both, "tech_plates").2.is_empty());
}

#[test]
fn of_several_ways_to_a_technology_the_one_open_to_the_empire_is_taken() {
    let (_dir, gd) = install();
    let bare = holding(&[("tech_start", 1)]);
    // The story alone would be shorter, but the empire is barred from it.
    assert_eq!(
        standing(&gd, &bare, "tech_fleet").1,
        ["tech_brood", "tech_long"]
    );
}

#[test]
fn a_technology_stands_as_another_to_the_empires_its_swap_holds_for() {
    let (_dir, gd) = install();
    let session = holding(&[("tech_start", 1), ("tech_fleet", 1)]);
    let shown = standing(&gd, &session, "tech_fleet").0.shown_as;
    let shown = shown.expect("the second swap holds");
    assert_eq!(
        (&shown.name[..], shown.area, &shown.category[..]),
        ("Brood Growth", ResearchArea::Society, "Swarm")
    );
    // So it opens no tier of engineering.
    let tiers = research(&gd, &session, 0).tiers;
    let second = (tiers.iter()).find(|t| t.area == ResearchArea::Engineering && t.tier == 2);
    assert_eq!(second.map(|tier| tier.has), Some(0));
    assert!(standing(&gd, &session, "tech_hulls").0.shown_as.is_none());
}

#[test]
fn an_empire_starts_only_with_what_it_has_the_potential_for() {
    let (_dir, gd) = install();
    let session = holding(&[("tech_start", 1), ("tech_eager", 1)]);
    assert!(standing(&gd, &session, "tech_start").0.starting);
    assert!(!standing(&gd, &session, "tech_eager").0.starting);
}

/// The check of the rules against the game itself: no empire a player could have is judged barred
/// from a technology the game dealt it, and each stands in the area it was dealt in.
#[test]
fn the_game_offers_no_empire_what_it_is_judged_barred_from() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let all = catalogue(gd);
    let mut dealt = 0;
    for session in [common::open_4_4(), common::open_4_5(), common::open_4_6()] {
        let empires = (session.graph().countries.iter()).filter(|c| c.country_type == "default");
        for id in empires.map(|country| country.id) {
            let view = research(gd, &session, id);
            let options: Vec<&String> = view.held.areas.iter().flat_map(|a| &a.options).collect();
            for (each, standing) in all.iter().zip(&view.standings) {
                if options.contains(&&each.key) {
                    dealt += 1;
                    assert_eq!(standing.barred, [], "{} for empire {id}", each.key);
                    let area = (standing.shown_as.as_ref()).map_or(each.area, |as_| as_.area);
                    let dealt = view.held.areas.iter().find(|a| a.area == area);
                    let dealt = dealt.is_some_and(|a| a.options.contains(&each.key));
                    assert!(dealt, "{} for empire {id} in {area:?}", each.key);
                }
            }
        }
    }
    assert!(dealt > 200, "{dealt}");
}

#[test]
fn every_technology_of_the_game_has_a_name_and_an_icon() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let all = catalogue(gd);
    assert!(all.len() > 600, "{}", all.len());
    let bare =
        (all.iter()).filter(|each| each.icon.is_none() || each.name.contains(['$', '[', '_']));
    assert_eq!(bare.map(|each| &each.key[..]).collect::<Vec<_>>(), [""; 0]);
}

#[test]
fn the_technologies_of_the_enabled_mods_read() {
    let Some(gd) = PLAYSET.as_ref() else { return };
    let started = std::time::Instant::now();
    let all = catalogue(gd);
    let session = common::open_4_6();
    let view = research(gd, &session, 0);
    let modded = all.iter().filter(|each| each.source.is_some()).count();
    eprintln!(
        "{} technologies, {modded} from mods, in {:?}",
        all.len(),
        started.elapsed()
    );
    assert_eq!(view.standings.len(), all.len());
}

/// The game has words for all but its hulls, their sections and some computers, and a picture for
/// all but some megastructures, blockers and the like.
#[test]
fn what_the_games_technologies_unlock_has_a_picture_and_a_description() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let all = catalogue(gd);
    let known =
        || (all.iter().flat_map(|each| &each.unlocks)).filter(|unlock| unlock.kind.is_some());
    let bare: Vec<&str> = known()
        .filter(|unlock| match unlock.kind {
            Some(UnlockKind::Ship | UnlockKind::ShipSection) => false,
            Some(UnlockKind::ShipPart) => unlock.icon.is_none(),
            Some(UnlockKind::Building | UnlockKind::District | UnlockKind::Edict) => {
                unlock.icon.is_none() || unlock.description.is_none()
            }
            _ => unlock.description.is_none(),
        })
        .map(|unlock| &unlock.name[..])
        .collect();
    assert_eq!(bare, [""; 0]);
    assert!(all.iter().all(|each| each.category_icon.is_some()));
    let mut unlocks = all.iter().flat_map(|each| &each.unlocks);
    assert!(unlocks.all(|unlock| unlock.icon.is_some()));
    let part = |name: &str| known().find(|unlock| unlock.name == name)?.part;
    assert_eq!(part("Gamma Laser"), Some(ShipPartSort::Weapon));
}
