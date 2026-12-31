//! The new leader an empire is given: what a throwaway install says of one for the players of the
//! samples, then what the real one does.

use sgf_core::ops::{NewLeader, Op};
use sgf_core::projections::name::NameTemplate;
use sgf_core::session::Session;
use sgf_core::views::leader_roster::LeaderBackground;
use sgf_gamedata::GameData;
use sgf_gamedata::empires::leader_roll::roll_new_leader;

use crate::common;

const PLAYER: u32 = 0;
const SEEDS: u64 = 200;

const CLASSES: &str = "scientist = { }
envoy = { can_have_traits = no }
";
const TRAITS: &str = "smart = { leader_class = scientist }
strong = { leader_class = commander }
seasoned = { leader_class = all leader_trait_type = veteran }
";
/// The founders of the 4.4 sample use the first list and those of the 4.6 one the second.
const NAMES: &str = "HUMAN1 = { character_names = { default = {
	full_names_female = { Ada }
	full_names_male = { Bob }
} } }
HUM1 = { character_names = {
	never = { weight = 0 full_names = { Never } }
	default = { first_names = { Cy } second_names = { Dee } }
} }
";
const STRATA: &str = "worker = { leader_background_weight = 0 }
civilian = { leader_background_weight = 0 }
ruler = { leader_background_weight = 0 }
specialist = { leader_background_weight = {
	base = 0
	modifier = { add = 1 owner? = { is_country_type = default } }
	modifier = { set = 0 owner? = { has_origin = origin_unheard_of } }
} }
";

fn install(more: &[(&str, &str)]) -> (tempfile::TempDir, GameData) {
    let mut files = vec![
        ("common/leader_classes/00_classes.txt", CLASSES),
        ("common/traits/00_traits.txt", TRAITS),
        ("common/name_lists/00_names.txt", NAMES),
        ("common/pop_categories/00_strata.txt", STRATA),
    ];
    files.extend(more);
    common::hand_written(&files)
}

fn rolled(gd: &GameData, session: &Session, class: &str, seed: u64) -> NewLeader {
    roll_new_leader(gd, session, PLAYER, class, seed)
        .expect("the player")
        .expect("a leader")
}

/// The leaders of [`SEEDS`] seeds.
fn many(gd: &GameData, session: &Session, class: &str) -> Vec<NewLeader> {
    (0..SEEDS)
        .map(|seed| rolled(gd, session, class, seed))
        .collect()
}

#[test]
fn a_new_leader_is_named_and_aged_and_has_one_trait_of_their_class() {
    let (_dir, gd) = install(&[]);
    let session = common::open_4_4();
    let leaders = many(&gd, &session, "scientist");
    assert_eq!(leaders[7], rolled(&gd, &session, "scientist", 7));
    for leader in &leaders {
        let name = match leader.gender.as_deref() {
            Some("female") => "Ada",
            Some("male") => "Bob",
            other => panic!("no gender but {other:?}"),
        };
        assert_eq!(leader.name, NameTemplate::plain(name));
        assert_eq!((leader.class.as_str(), leader.level), ("scientist", 1));
        assert_eq!(leader.portrait, "human");
        assert_eq!(leader.traits, ["smart"]);
        assert!((25..=45).contains(&leader.age), "{}", leader.age);
        assert_eq!(
            leader.background,
            Some(LeaderBackground::Planet { planet: 3 })
        );
        assert_eq!(leader.background_stratum, None, "a 4.4 save writes none");
    }
    for gender in ["female", "male"] {
        let of = |leader: &&NewLeader| leader.gender.as_deref() == Some(gender);
        assert!(leaders.iter().any(|leader| of(&leader)));
    }

    let envoy = rolled(&gd, &session, "envoy", 1);
    assert!(envoy.traits.is_empty());
    let name = rolled(&gd, &common::open_4_6(), "scientist", 1).name;
    let [first, second] = ["Cy", "Dee"].map(NameTemplate::plain);
    assert_eq!(name, NameTemplate::two_part(first, second));
}

#[test]
fn ages_come_from_the_species_class_then_a_trait_then_the_defines() {
    let session = common::open_4_4();
    let ages = |more: &[(&str, &str)]| {
        let (_dir, gd) = install(more);
        let leaders = many(&gd, &session, "scientist");
        let ages = || leaders.iter().map(|leader| leader.age);
        (ages().min().expect("one"), ages().max().expect("one"))
    };
    let defines = (
        "common/defines/00_defines.txt",
        "NGameplay = { LEADER_AGE_MIN = 60 LEADER_AGE_MAX = 61 }\n",
    );
    assert_eq!(ages(&[defines]), (60, 61));
    let of_trait = (
        "common/traits/01_traits.txt",
        "trait_adaptive = { leader_age_min = 50 leader_age_max = 50 }
trait_nomadic = { leader_age_min = 70 leader_age_max = 70 }\n",
    );
    assert_eq!(ages(&[defines, of_trait]), (50, 50));
    let of_class = (
        "common/species_classes/00_classes.txt",
        "HUM = { leader_age_min = 3 leader_age_max = 3 }\n",
    );
    assert_eq!(ages(&[defines, of_trait, of_class]), (3, 3));
}

/// The game gives no gender to a leader of a class of species without them, whatever the species
/// says.
#[test]
fn a_leader_of_a_genderless_class_has_no_gender() {
    let session = common::open_4_4();
    for (gender, has) in [("no", false), ("yes", true)] {
        let class = format!("HUM = {{ gender = {gender} }}\n");
        let (_dir, gd) = install(&[("common/species_classes/00_classes.txt", &class)]);
        for leader in many(&gd, &session, "scientist") {
            assert_eq!(leader.gender.is_some(), has, "{leader:?}");
            assert!(["Ada", "Bob"].contains(&leader.name.key.as_str()));
        }
    }
}

/// The founders of a fallen empire live on six colonies, and its leaders come from any of them.
#[test]
fn a_leaders_background_is_the_colony_of_the_group_they_come_from() {
    // Every stratum weighs the same.
    let (_dir, gd) = install(&[("common/pop_categories/00_strata.txt", "")]);
    let session = common::open_4_6();
    let mut from = std::collections::BTreeMap::<u32, usize>::new();
    for seed in 0..SEEDS {
        let leader = roll_new_leader(&gd, &session, 251_658_242, "scientist", seed)
            .expect("the fallen empire")
            .expect("a leader");
        let Some(LeaderBackground::Planet { planet }) = leader.background else {
            panic!("no planet: {leader:?}");
        };
        *from.entry(planet).or_default() += 1;
    }
    assert!(from.len() > 3, "{from:?}");
}

/// Only specialists weigh anything here. The 4.4 sample has one group of them, all egalitarian,
/// and the 4.6 one a group of three ethics.
#[test]
fn a_background_is_drawn_from_the_pops_by_the_weights_of_the_strata_and_the_jobs() {
    let jobs = |weight: &str| format!("physicist = {{ {weight} }}\n");
    let share = |weight: &str| {
        let text = jobs(weight);
        let (_dir, gd) = install(&[("common/pop_jobs/00_jobs.txt", &text)]);
        let leaders = many(&gd, &common::open_4_6(), "scientist");
        let ethics: std::collections::BTreeSet<_> = leaders
            .iter()
            .filter_map(|leader| leader.ethic.as_deref())
            .collect();
        assert_eq!(ethics.len(), 3, "{ethics:?}");
        for leader in &leaders {
            assert_eq!(leader.background_stratum.as_deref(), Some("specialist"));
            assert!(leader.job.is_some());
        }
        let physicist = |leader: &&NewLeader| leader.job.as_deref() == Some("physicist");
        leaders.iter().filter(physicist).count()
    };
    let fair = share("");
    assert!(fair > 0 && fair < SEEDS as usize / 2, "{fair}");
    assert_eq!(share("leader_background_weight = -1"), 0);
    let favoured = [
        "leader_background_weight = 1000",
        "leader_background_class_weight = { scientist = 1000 official = 5 }",
        "leader_background_ethic_weight = { ethic_authoritarian = 1000 }",
        // A block with no base starts at 1.
        "leader_background_weight = { modifier = { factor = 1000 always = yes } }",
        "leader_background_class_weight = { scientist = { modifier = { factor = 1000 always = yes } } }",
    ];
    for weight in favoured {
        assert!(share(weight) > SEEDS as usize * 9 / 10, "{weight}");
    }
    assert!(share("leader_background_class_weight = { official = 1000 }") == fair);

    let (_dir, gd) = install(&[]);
    for leader in many(&gd, &common::open_4_4(), "scientist") {
        assert_eq!(leader.ethic.as_deref(), Some("ethic_egalitarian"));
        assert!(leader.job.is_some() && leader.background_stratum.is_none());
    }
}

#[test]
fn a_gestalts_leader_has_no_job() {
    let ethics = "ethic_gestalt_consciousness = { cost = 3 }\n";
    let (_dir, gd) = install(&[("common/ethics/00_ethics.txt", ethics)]);
    let mut leaders = 0;
    for session in [common::open_4_4(), common::open_4_5(), common::open_4_6()] {
        for country in session.graph().countries.iter() {
            let leader = roll_new_leader(&gd, &session, country.id, "scientist", 1);
            let Some(leader) = leader.expect("a country") else {
                continue;
            };
            if leader.ethic.as_deref() == Some("ethic_gestalt_consciousness") {
                assert_eq!((leader.job, leader.background_stratum), (None, None));
                leaders += 1;
            }
        }
    }
    assert!(leaders > 0);
}

#[test]
fn a_class_or_a_country_without_leaders_rolls_none() {
    let (_dir, gd) = install(&[]);
    let session = common::open_4_4();
    let roll = |country, class| roll_new_leader(&gd, &session, country, class, 1);
    assert_eq!(roll(PLAYER, "poet").expect("the player"), None);
    assert!(roll(999_999, "scientist").is_err());
}

#[test]
fn the_real_install_rolls_leaders_a_save_takes() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    for open in [common::open_4_4, common::open_4_5, common::open_4_6] {
        let mut session = open();
        for class in gd.leaders.leader_classes.iter() {
            for seed in 0..20 {
                let leader = rolled(gd, &session, &class.key, seed);
                let named = |key: &str| gd.loc.get(key).is_some();
                assert!(
                    leader
                        .name
                        .keys()
                        .into_iter()
                        .filter(|key| !key.starts_with('%'))
                        .all(named),
                    "{:?}",
                    leader.name
                );
                assert_ne!(leader.name.key, class.key);
                assert_eq!(
                    leader.traits.len(),
                    usize::from(class.traited),
                    "{leader:?}"
                );
                assert!(leader.ethic.is_some() && leader.job.is_some(), "{leader:?}");
            }
            let leader = rolled(gd, &session, &class.key, 1);
            let country = PLAYER;
            session
                .apply(Op::AddLeader {
                    country,
                    leader: Box::new(leader),
                })
                .expect("add the leader");
        }
    }
}
