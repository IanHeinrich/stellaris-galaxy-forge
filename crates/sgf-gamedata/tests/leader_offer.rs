//! The trait picks a level raised in the editor brings: what a throwaway install offers the
//! leaders of the samples, then what the real one does.

use sgf_core::document::Document;
use sgf_core::entity::get_leaders;
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::empires::leader_offer::leader_level_op;
use sgf_gamedata::registries::leader_traits::LeaderTraitKind;

use crate::common;

const PLAYER: u32 = 0;
/// The 4.4 player's scientist, level 2 with Adaptable and Roamer; not a ruler nor a councillor.
const SCIENTIST: u32 = 687_865_873;

/// The 4.4 player is a democracy, egalitarian and xenophile, of the default origin.
const TRAITS: &str = "leader_trait_adaptable = { leader_class = all }
leader_trait_roamer = { leader_class = all replace_traits = { roamer_0 } opposites = { rooted } }
roamer_0 = { leader_class = all }
rooted = { leader_class = all }
steady = { leader_class = all opposites = { leader_trait_adaptable } }
orphan_2 = { leader_class = all replace_traits = { orphan } }
event_only = { leader_class = all randomized = no }
technical = { leader_class = all prerequisites = { tech_lasers } }
general = { leader_class = commander }
grumpy = { leader_class = all leader_trait_type = negative }
fated = { leader_class = all leader_trait_type = destiny }
fated_2 = { leader_class = all leader_trait_type = destiny replace_traits = { fated } }
weightless = { leader_class = all selectable_weight = 0 }
unsure = { leader_class = all leader_potential_add = { is_immortal = no } }
for_hives = { leader_class = all leader_potential_add = { hive_mind = yes } }
for_rulers = { leader_class = all leader_potential_add = { is_ruler = yes } }
for_the_rich = { leader_class = all leader_potential_add = { host_has_dlc = \"Not This One\" } }
open = { leader_class = { scientist } leader_potential_add = {
	is_pool_leader = no
	exists = owner
	owner? = { hive_mind = no has_ethic = ethic_xenophile has_origin = origin_default }
	FROM = { has_valid_civic = civic_beacon_of_liberty is_country_type = default }
	has_trait = leader_trait_roamer
	NOT = { has_trait = rooted }
} }
plain = { leader_class = all }
seasoned = { leader_class = all leader_trait_type = veteran selectable_weight = 1000000 }
subclass_a = { leader_class = scientist leader_trait_type = subclass }
subclass_b = { leader_class = scientist leader_trait_type = subclass
	leader_potential_add = { NAND = { exists = owner owner = { hive_mind = yes } } }
}
subclass_c = { leader_class = official leader_trait_type = subclass }
subclass_d = { leader_class = scientist leader_trait_type = subclass
	leader_potential_add = { owner = { hive_mind = yes } }
}
";

fn install(more: &str) -> (tempfile::TempDir, GameData) {
    install_offering(more, 2)
}

/// An install with `more` traits that offers `options` at a level.
fn install_offering(more: &str, options: usize) -> (tempfile::TempDir, GameData) {
    let defines = format!("NGameplay = {{\n\tDEFAULT_TRAIT_OPTIONS_ON_LEVEL_UP = {options}\n}}\n");
    let traits = format!("{TRAITS}{more}");
    common::hand_written(&[
        ("common/traits/00_traits.txt", &traits),
        ("common/defines/00_defines.txt", &defines),
        (
            "common/scripted_triggers/00_triggers.txt",
            "hive_mind = {\n\thas_authority = auth_hive_mind\n}\n",
        ),
        (
            "common/governments/civics/00_civics.txt",
            "civic_beacon_of_liberty = {\n\tpossible = { ethics = { value = ethic_fanatic_egalitarian } }\n}\n",
        ),
    ])
}

/// The offer of the op that raises the scientist from `from` to `to`.
fn offered(gd: &GameData, from: u32, to: u32) -> Vec<String> {
    let mut session = common::open_4_4();
    if from != 2 {
        set_level(&mut session, SCIENTIST, from);
    }
    offer_of(gd, &session, SCIENTIST, to)
}

fn set_level(session: &mut Session, leader: u32, level: u32) {
    let offer = Vec::new();
    let set = Op::SetLeaderLevel {
        leader,
        level,
        offer,
        top_level: None,
    };
    session.apply(set).expect("set the level");
}

fn offer_of(gd: &GameData, session: &Session, id: u32, to: u32) -> Vec<String> {
    let op = leader_level_op(Some(gd), session, PLAYER, id, to).expect("the op");
    let Op::SetLeaderLevel {
        leader,
        level,
        offer,
        ..
    } = op
    else {
        panic!("a level, not {op:?}");
    };
    assert_eq!((leader, level), (id, to));
    offer
}

/// The 4.4 sample as played without the Galactic Paragons DLC.
fn without_paragons() -> Session {
    let sample = common::open_4_4();
    let meta = String::from_utf8(sample.doc().meta().to_vec()).expect("utf-8");
    let played = meta.replacen("\t\"Galactic Paragons\"\n", "", 1);
    assert_ne!(played, meta);
    let doc = Document::from_bytes(sample.doc().original().to_vec(), played.into_bytes());
    Session::from_document(None, doc.expect("index the save")).expect("open the save")
}

fn sorted(mut keys: Vec<String>) -> Vec<String> {
    keys.sort();
    keys
}

#[test]
fn an_offer_holds_only_what_the_game_would_let_the_leader_pick() {
    let (_dir, gd) = install("");
    let offer = offered(&gd, 2, 5);
    assert_eq!(sorted(offer.clone()), ["open", "plain"]);
    assert_eq!(offered(&gd, 2, 3), offer, "the same roll each time");

    // A higher tier of a trait they have comes first and on top of the two.
    let higher = "roamer_2 = { leader_class = all replace_traits = { leader_trait_roamer } }
adaptable_2 = { leader_class = all replace_traits = { leader_trait_adaptable } }
";
    let (_dir, gd) = install(higher);
    let offer = offered(&gd, 2, 3);
    assert!(["roamer_2", "adaptable_2"].contains(&offer[0].as_str()));
    assert_eq!(sorted(offer[1..].to_vec()), ["open", "plain"]);
}

/// The empire is read as edited, and a civic its ethics no longer fit is inactive.
#[test]
fn an_edit_of_the_empires_ethics_or_civics_changes_what_its_leaders_are_offered() {
    let asks = |key: &str, what: &str| {
        format!(
            "{key} = {{ leader_class = all leader_potential_add = {{ owner = {{ {what} }} }} }}\n"
        )
    };
    let more = [
        asks("militant", "has_ethic = ethic_militarist"),
        asks(
            "keeper",
            "is_nomadic = no has_civic = civic_beacon_of_liberty",
        ),
        asks("liberal", "has_valid_civic = civic_beacon_of_liberty"),
    ]
    .concat();
    // So many options that the offer is every trait open to the leader.
    let (_dir, gd) = install_offering(&more, 20);
    let mut session = common::open_4_4();
    let offer = |session: &Session| sorted(offer_of(&gd, session, SCIENTIST, 3));
    assert_eq!(offer(&session), ["keeper", "liberal", "open", "plain"]);
    let ethics = [
        "ethic_fanatic_militarist",
        "ethic_militarist",
        "ethic_xenophile",
    ];
    let ethics = ethics.map(str::to_owned).to_vec();
    let country = PLAYER;
    session
        .apply(Op::SetEmpireEthics { country, ethics })
        .expect("new ethics");
    assert_eq!(offer(&session), ["keeper", "militant", "plain"]);
    let civic = "civic_beacon_of_liberty".to_owned();
    session
        .apply(Op::RemoveCivic {
            country,
            civic,
            seat: None,
        })
        .expect("one civic less");
    assert_eq!(offer(&session), ["militant", "plain"]);
}

/// The game offers no veteran trait before a veteran class, though one here asks for none.
#[test]
fn a_veteran_trait_waits_for_a_veteran_class() {
    let (_dir, gd) = install("");
    for (from, to) in [(2, 3), (4, 5)] {
        assert_eq!(sorted(offered(&gd, from, to)), ["open", "plain"]);
    }
    let mut session = common::open_4_4();
    let class = Op::AddLeaderTrait {
        leader: SCIENTIST,
        r#trait: "subclass_a".to_owned(),
        replaces: Vec::new(),
    };
    session.apply(class).expect("a veteran class");
    let offer = offer_of(&gd, &session, SCIENTIST, 3);
    assert!(offer.contains(&"seasoned".to_owned()), "{offer:?}");

    // Without Galactic Paragons no leader has a class, and the traits are offered to all.
    let mut session = without_paragons();
    set_level(&mut session, SCIENTIST, 3);
    let offer = offer_of(&gd, &session, SCIENTIST, 4);
    assert_eq!(sorted(offer), ["open", "plain", "seasoned"]);
}

#[test]
fn a_level_of_its_own_offers_the_veteran_classes_and_another_destiny_traits() {
    let (_dir, gd) = install("");
    assert_eq!(offered(&gd, 3, 4), ["subclass_a", "subclass_b"]);
    assert_eq!(offered(&gd, 7, 10), ["fated"]);
    assert_eq!(sorted(offered(&gd, 4, 5)), ["open", "plain"]);

    let session = common::open_4_4();
    let lowered = leader_level_op(Some(&gd), &session, PLAYER, SCIENTIST, 1).expect("the op");
    let bare = leader_level_op(None, &session, PLAYER, SCIENTIST, 9).expect("the op");
    for op in [lowered, bare] {
        assert!(matches!(op, Op::SetLeaderLevel { offer, .. } if offer.is_empty()));
    }
    assert!(leader_level_op(Some(&gd), &session, 999_999, SCIENTIST, 9).is_err());
}

#[test]
fn the_real_install_offers_every_class_two_new_traits_or_its_veteran_classes() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    for open in [common::open_4_4, common::open_4_5] {
        let session = open();
        let leaders = get_leaders(session.doc(), session.graph(), PLAYER).expect("the player");
        for leader in leaders.iter().filter(|leader| leader.class != "envoy") {
            let offer = offer_of(gd, &session, leader.id, leader.level + 1);
            let defs: Vec<_> = offer
                .iter()
                .map(|key| gd.leaders.leader_traits.get(key).expect("a trait"))
                .collect();
            let new = defs.iter().filter(|def| def.replaces.is_empty()).count();
            assert_eq!(new, 2, "{}: {offer:?}", leader.class);
            assert!(offer.len() <= 3, "{offer:?}");
            for def in defs {
                assert_eq!(def.kind, LeaderTraitKind::Basic, "{}", def.key);
                assert!(!leader.traits.contains(&def.key));
            }

            let mut session = open();
            set_level(&mut session, leader.id, 3);
            let classes = offer_of(gd, &session, leader.id, 4);
            assert_eq!(classes.len(), 4, "{}: {classes:?}", leader.class);
        }
    }
}
