//! What an empire's page says of its ethics, authority and civics, and whether each civic fits:
//! read from a throwaway install with a mod over it, then from the real Stellaris install, when
//! this machine has one, against the empires of the sample saves.

use sgf_core::entity::get_government;
use sgf_core::session::Session;
use sgf_core::views::government::{EmpireGovernment, FounderSpecies};
use sgf_gamedata::GameData;
use sgf_gamedata::generate::layouts::SaveFacts;
use sgf_gamedata::views::{
    CivicFit, CivicFitView, CivicReason, CivicSeat, CivicView, EmpireKind, GovernmentView,
};

use crate::common;

const LOC: &str = "\u{feff}l_english:
 ethic_militarist:0 \"Militarist\"
 ethic_fanatic_militarist:0 \"Fanatic Militarist\"
 ethic_absolute_militarist:0 \"Absolute Militarist\"
 ethic_pacifist:0 \"Pacifist\"
 auth_imperial:0 \"Imperial\"
 auth_corporate:0 \"Corporate\"
 civic_parade:0 \"Parade\"
 civic_parade_desc:0 \"They march for §Ypeace§!.\"
 civic_parade_effects:0 \"$t$- Costs nothing\\n$t$- Looks good\\n$t$- Costs $@cost|0$\"
 t:0 \"    \"
 civic_quiet:0 \"Quiet\"
 origin_lost:0 \"Lost\"
 not_by_ship:0 \"Does NOT have a ['concept_ship', Biological] Shipset\"
";

const ETHICS: &str = "ethic_absolute_militarist = {
	cost = 3
	category = \"mil\"
	fanatic_variant = ethic_fanatic_militarist
	regular_variant = ethic_militarist
}
ethic_fanatic_militarist = {
	cost = 2
	category = \"mil\"
	absolute_variant = ethic_absolute_militarist
	regular_variant = ethic_militarist
}
ethic_militarist = {
	cost = 1
	category = \"mil\"
	absolute_variant = ethic_absolute_militarist
	fanatic_variant = ethic_fanatic_militarist
}
ethic_pacifist = { cost = 1 category = \"mil\" }
ethic_gestalt_consciousness = { cost = 3 category = \"hive\" }
";

const CIVICS: &str = "civic_parade = {
	description = civic_parade_effects
	icon = \"gfx/interface/icons/governments/civics/other.dds\"
	possible = {
		ethics = {
			OR = {
				text = anything
				value = ethic_militarist
				value = ethic_fanatic_militarist
				value = ethic_absolute_militarist
			}
		}
		civics = { NOR = { text = anything value = civic_quiet value = civic_gone } }
	}
	modifier = { country_edict_fund_add = 100 }
}
civic_quiet = {
	modification = no
	traits = { trait = trait_quiet }
	potential = {
		authority = { NOT = { value = auth_corporate } }
		species_archetype = { NOT = { value = MACHINE } }
	}
}
civic_shop = {
	alternate_civic_version = civic_quiet
	modification = {
		add = { hidden_trigger = { has_civic = civic_quiet } }
		remove = { always = no }
	}
	potential = {
		OR = {
			authority = { value = auth_corporate }
			civics = { value = civic_parade value = civic_quiet }
		}
	}
}
civic_swarm = { potential = { ethics = { value = ethic_gestalt_consciousness } } }
civic_nomads = { possible = { is_nomadic = yes } }
civic_settled = { possible = { is_nomadic = no } }
civic_enclave = { potential = { country_type = { value = enclave } } }
civic_shipless = {
	possible = { graphical_culture = { NOR = { text = not_by_ship value = biogenesis_01 } } }
}
civic_cold = {
	possible = { preferred_planet_class = { NOT = { value = pc_volcanic } } }
}
civic_asks_the_country = {
	possible = {
		country_trigger = { has_technology = tech_a }
		origin = { value = origin_lost }
	}
}
civic_vapour = { playable = { has_vapors = yes } }
civic_vapour_or_ruins = {
	playable = { OR = { has_vapors = yes host_has_dlc = \"Ruins\" } }
}
civic_vapour_and_ruins = {
	playable = { has_vapors = yes host_has_dlc = \"Ruins\" }
}
civic_no_vapour = { playable = { NOT = { has_vapors = yes } } }
civic_never_listed = { playable = { always = no } }
civic_asks_twice = {
	possible = { always = yes }
	possible = { origin = { value = origin_lost } }
}
civic_asks_only_that = { possible = { AND = { country_trigger = { has_technology = tech_a } } } }
origin_lost = { is_origin = yes }
";

const COUNCILORS: &str = "councilor_defense = { }
councilor_marcher = { civic = civic_parade }
";

fn install() -> (tempfile::TempDir, GameData) {
    common::hand_written_with_mods(
        &[
            ("localisation/english/gov_l_english.yml", LOC),
            ("common/ethics/00_ethics.txt", ETHICS),
            (
                "common/governments/authorities/00_authorities.txt",
                "auth_imperial = { }\nauth_corporate = { }\n",
            ),
            ("common/governments/civics/00_civics.txt", CIVICS),
            (
                "common/governments/councilors/00_councilors.txt",
                COUNCILORS,
            ),
            (
                "common/scripted_triggers/00_triggers.txt",
                "has_vapors = { host_has_dlc = \"Vapors\" }\n",
            ),
            (
                "common/species_classes/00_species_classes.txt",
                "MAM = { archetype = BIOLOGICAL }\nROB = { archetype = MACHINE }\n",
            ),
            (
                "gfx/interface/icons/governments/civics/other.dds",
                "any bytes",
            ),
            ("gfx/interface/icons/ethics/ethic_pacifist.dds", "any bytes"),
        ],
        &[(
            "more",
            &[
                (
                    "common/defines/more.txt",
                    "NGameplay = { ETHOS_MAX_POINTS = 4 }\n",
                ),
                ("common/governments/civics/more.txt", "civic_more = { }\n"),
            ],
        )],
    )
}

fn empire() -> EmpireGovernment {
    EmpireGovernment {
        authority: Some("auth_imperial".to_owned()),
        ethics: vec!["ethic_militarist".to_owned()],
        civics: vec!["civic_parade".to_owned()],
        origin: Some("origin_other".to_owned()),
        country_type: "default".to_owned(),
        graphical_culture: Some("mammalian_01".to_owned()),
        founder: Some(FounderSpecies {
            class: "MAM".to_owned(),
            traits: vec!["trait_pc_desert_preference".to_owned()],
        }),
        ..EmpireGovernment::default()
    }
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|&word| word.to_owned()).collect()
}

fn picked(seat: &str) -> CivicSeat {
    CivicSeat::Picked {
        seat: seat.to_owned(),
    }
}

/// A save played with every DLC the throwaway install's civics name.
fn every_dlc() -> SaveFacts {
    SaveFacts {
        dlcs: strings(&["Vapors", "Ruins"]).into_iter().collect(),
        ..SaveFacts::default()
    }
}

fn of<'v>(view: &'v GovernmentView, civic: &str) -> &'v CivicFitView {
    let mut civics = view.civics.iter();
    civics
        .find(|each| each.civic == civic)
        .unwrap_or_else(|| panic!("{civic}"))
}

/// How `civic` fits `held`: the reasons where it does not.
fn fit(gd: &GameData, held: EmpireGovernment, civic: &str) -> (CivicFit, Vec<CivicReason>) {
    let view = gd.government_view(held, &every_dlc());
    let found = of(&view, civic);
    (found.fit, found.reasons.clone())
}

fn needs(names: &[&str]) -> CivicReason {
    CivicReason::Needs {
        names: names.iter().map(|&name| name.to_owned()).collect(),
    }
}

fn excludes(name: &str) -> CivicReason {
    CivicReason::Excludes {
        names: vec![name.to_owned()],
    }
}

#[test]
fn ethics_and_civics_read_with_their_names_art_and_kind() {
    let (_dir, gd) = install();
    let ethics = gd.ethic_views();
    let costs: Vec<_> = ethics.iter().map(|e| (e.name.as_str(), e.cost)).collect();
    assert_eq!(
        costs,
        [
            ("Absolute Militarist", 3),
            ("Fanatic Militarist", 2),
            ("Militarist", 1),
            ("Pacifist", 1),
            ("Gestalt Consciousness", 3),
        ]
    );
    let militarist = &ethics[2];
    assert_eq!(militarist.axis, ethics[3].axis);
    assert_eq!(
        (militarist.regular.as_deref(), militarist.fanatic.as_deref()),
        (None, Some("ethic_fanatic_militarist"))
    );
    assert_eq!(
        ethics[3].icon.as_deref(),
        Some("icon:ethics/ethic_pacifist.dds")
    );
    assert_eq!(militarist.icon, None);
    let gestalt: Vec<bool> = ethics.iter().map(|e| e.gestalt).collect();
    assert_eq!(gestalt, [false, false, false, false, true]);
    assert_eq!(gd.authority_views()[0].name, "Imperial");
    assert_eq!(gd.empires.ethic_points, 4, "a mod's define");

    let civics = gd.civic_views();
    let civic = |key: &str| -> &CivicView {
        let mut all = civics.iter();
        all.find(|each| each.key == key).expect("the civic")
    };
    let parade = civic("civic_parade");
    assert_eq!(
        parade.icon.as_deref(),
        Some("icon:governments/civics/other.dds")
    );
    assert_eq!(
        parade.description.as_deref(),
        Some("They march for §Ypeace§!.")
    );
    assert_eq!(
        parade.effects[1..],
        ["Costs nothing".to_owned(), "Looks good".to_owned()]
    );
    assert!(parade.effects[0].starts_with("+100 "), "{parade:?}");
    assert_eq!(parade.seat.as_deref(), Some("councilor_marcher"));

    let marked = |mark: fn(&CivicView) -> bool| -> Vec<&str> {
        let marked = civics.iter().filter(|each| mark(each));
        marked.map(|each| each.key.as_str()).collect()
    };
    assert_eq!(marked(|c| c.locked), ["civic_quiet", "civic_shop"]);
    assert_eq!(marked(|c| c.start_effects), ["civic_quiet"]);
    assert_eq!(marked(|c| c.corporate), ["civic_shop"]);
    assert_eq!(marked(|c| c.gestalt), ["civic_swarm"]);
    assert_eq!(marked(|c| c.origin), ["origin_lost"]);
    assert_eq!(civic("civic_more").source.as_deref(), Some("more"));
}

#[test]
fn a_civic_fits_or_says_what_it_needs() {
    let (_dir, gd) = install();
    let fits = (CivicFit::Fits, Vec::new());
    let fails = |reason: CivicReason| (CivicFit::Fails, vec![reason]);
    let of_empire = |civic: &str| fit(&gd, empire(), civic);

    assert_eq!(of_empire("civic_parade"), fits);
    let mut peaceful = empire();
    peaceful.ethics = vec!["ethic_pacifist".to_owned()];
    assert_eq!(
        fit(&gd, peaceful.clone(), "civic_parade"),
        fails(needs(&["Militarist"])),
        "the regular ethic stands for its stronger forms"
    );
    peaceful.civics.push("civic_quiet".to_owned());
    assert_eq!(
        fit(&gd, peaceful, "civic_parade"),
        (
            CivicFit::Fails,
            vec![needs(&["Militarist"]), excludes("Quiet")]
        ),
        "only the civic it has, not every one barred"
    );

    assert_eq!(of_empire("civic_quiet"), fits);
    let mut machines = empire();
    machines.founder.as_mut().expect("a species").class = "ROB".to_owned();
    assert_eq!(
        fit(&gd, machines, "civic_quiet"),
        fails(excludes("MACHINE"))
    );

    // Either of two lists will do, and the shorter one's reason is told.
    assert_eq!(of_empire("civic_shop"), fails(needs(&["Corporate"])));
    let mut both = empire();
    both.civics.push("civic_quiet".to_owned());
    assert_eq!(fit(&gd, both, "civic_shop"), fits);

    let mut nomads = empire();
    nomads.nomadic = true;
    assert_eq!(of_empire("civic_nomads"), fails(CivicReason::NomadsOnly));
    assert_eq!(fit(&gd, nomads.clone(), "civic_nomads"), fits);
    assert_eq!(
        fit(&gd, nomads, "civic_settled"),
        fails(CivicReason::NoNomads)
    );
    assert_eq!(
        of_empire("civic_enclave"),
        fails(CivicReason::OtherCountries)
    );
    let mut living_ships = empire();
    living_ships.graphical_culture = Some("biogenesis_01".to_owned());
    let text = "Does NOT have a Biological Shipset".to_owned();
    assert_eq!(
        fit(&gd, living_ships, "civic_shipless"),
        fails(CivicReason::Rule { text })
    );
    assert_eq!(of_empire("civic_cold"), fits);
    assert_eq!(
        of_empire("civic_asks_twice"),
        fails(needs(&["Lost"])),
        "every `possible` counts"
    );
}

#[test]
fn what_the_save_does_not_answer_is_no_failure() {
    let (_dir, gd) = install();
    let unknown = (CivicFit::Unknown, Vec::new());
    assert_eq!(fit(&gd, empire(), "civic_asks_only_that"), unknown);
    assert_eq!(
        fit(&gd, empire(), "civic_asks_the_country"),
        (CivicFit::Fails, vec![needs(&["Lost"])]),
        "one known failure is enough"
    );
    let mut stranger = empire();
    stranger.founder = None;
    assert_eq!(fit(&gd, stranger.clone(), "civic_cold"), unknown);
    assert_eq!(fit(&gd, stranger, "civic_quiet"), unknown);
}

/// The seat a civic brings, only while the empire has it. Without the install that defines a
/// civic, the seat named after it.
#[test]
fn a_held_civic_names_the_seat_it_brings() {
    let (_dir, gd) = install();
    let seat = |view: &GovernmentView, civic: &str| of(view, civic).seat.clone();
    let mut held = empire();
    let view = gd.government_view(held.clone(), &every_dlc());
    assert_eq!(seat(&view, "civic_parade"), CivicSeat::None);
    held.seats = strings(&["councilor_defense", "councilor_marcher", "councilor_mod"]);
    held.civics.push("civic_mod".to_owned());
    let view = gd.government_view(held.clone(), &every_dlc());
    assert_eq!(seat(&view, "civic_parade"), picked("councilor_marcher"));
    assert_eq!(seat(&view, "civic_mod"), picked("councilor_mod"));
    assert_eq!(of(&view, "civic_mod").fit, CivicFit::Unknown);

    let bare = GovernmentView::without_game_data(held);
    assert_eq!(bare.ethic_points, 3);
    let civics: Vec<_> = bare.civics.iter().map(|c| c.civic.as_str()).collect();
    assert_eq!(civics, ["civic_parade", "civic_mod"]);
    assert_eq!(seat(&bare, "civic_mod"), picked("councilor_mod"));
}

/// A seat no install and no name explains may be any undefined civic's.
#[test]
fn a_civic_nothing_defines_may_have_a_seat_nothing_explains() {
    let (_dir, gd) = install();
    let mut held = empire();
    held.civics = strings(&["civic_parade", "civic_mod", "civic_other"]);
    held.seats = strings(&["councilor_state", "councilor_marcher", "councilor_mod"]);
    let seats = |view: &GovernmentView| {
        ["civic_parade", "civic_mod", "civic_other"].map(|civic| of(view, civic).seat.clone())
    };
    let marcher = picked("councilor_marcher");
    let named = picked("councilor_mod");
    let view = gd.government_view(held.clone(), &every_dlc());
    assert_eq!(
        seats(&view),
        [marcher.clone(), named.clone(), CivicSeat::None]
    );
    let bare = GovernmentView::without_game_data(held.clone());
    let unsure = CivicSeat::Unsure;
    assert_eq!(
        seats(&bare),
        [unsure.clone(), named.clone(), unsure.clone()]
    );

    held.seats.push("councilor_of_odd_name".to_owned());
    let view = gd.government_view(held, &every_dlc());
    assert_eq!(seats(&view), [marcher, named, unsure]);
}

/// As layouts are: by the DLC the save lists, whatever else the game asks before it lists one.
#[test]
fn a_civic_of_dlc_the_save_lacks_says_which() {
    let (_dir, gd) = install();
    let with = |dlcs: &[&str], held: EmpireGovernment| {
        let save = SaveFacts {
            dlcs: strings(dlcs).into_iter().collect(),
            ..SaveFacts::default()
        };
        gd.government_view(held, &save)
    };
    let told = |dlcs: &[&str], civic: &str| {
        let view = with(dlcs, empire());
        let found = of(&view, civic);
        assert_eq!(found.fit == CivicFit::Fails, !found.reasons.is_empty());
        found.reasons.clone()
    };
    assert_eq!(told(&[], "civic_vapour"), [needs(&["Vapors"])]);
    assert_eq!(told(&["Vapors"], "civic_vapour"), []);
    assert_eq!(
        told(&[], "civic_vapour_or_ruins"),
        [needs(&["Vapors", "Ruins"])]
    );
    assert_eq!(told(&["Ruins"], "civic_vapour_or_ruins"), []);
    assert_eq!(
        told(&[], "civic_vapour_and_ruins"),
        [needs(&["Vapors"]), needs(&["Ruins"])]
    );
    assert_eq!(
        told(&["Ruins"], "civic_vapour_and_ruins"),
        [needs(&["Vapors"])]
    );
    assert_eq!(told(&["Vapors"], "civic_no_vapour"), [excludes("Vapors")]);
    assert_eq!(told(&[], "civic_never_listed"), []);

    let mut held = empire();
    held.civics.push("civic_vapour".to_owned());
    let view = with(&[], held);
    assert_eq!(of(&view, "civic_vapour").fit, CivicFit::Fits, "it has it");
}

#[test]
fn an_empire_is_of_the_kind_the_games_triggers_make_it() {
    let (_dir, gd) = install();
    let kind = |held: EmpireGovernment| gd.government_view(held, &every_dlc()).kind;
    let founded_by = |class: &str| {
        Some(FounderSpecies {
            class: class.to_owned(),
            traits: Vec::new(),
        })
    };
    let gestalt = |authority: &str, origin: &str| EmpireGovernment {
        authority: Some(authority.to_owned()),
        ethics: strings(&["ethic_gestalt_consciousness"]),
        gestalt: true,
        origin: Some(origin.to_owned()),
        ..empire()
    };
    let machine = || EmpireGovernment {
        founder: founded_by("ROB"),
        ..empire()
    };
    let hive = || gestalt("auth_hive_mind", "origin_other");
    let intelligence = || gestalt("auth_machine_intelligence", "origin_other");
    let nomadic = |held: EmpireGovernment| EmpireGovernment {
        nomadic: true,
        ..held
    };
    for (held, expected) in [
        (empire(), EmpireKind::Regular),
        (machine(), EmpireKind::IndividualMachine),
        (hive(), EmpireKind::HiveMind),
        (intelligence(), EmpireKind::MachineIntelligence),
        (
            gestalt("auth_hive_mind", "origin_wilderness"),
            EmpireKind::Wilderness,
        ),
        (nomadic(empire()), EmpireKind::Nomadic),
        (nomadic(machine()), EmpireKind::NomadicIndividualMachine),
        (nomadic(hive()), EmpireKind::NomadicHiveMind),
        (
            nomadic(intelligence()),
            EmpireKind::NomadicMachineIntelligence,
        ),
    ] {
        assert_eq!(kind(held.clone()), Some(expected), "{held:?}");
    }

    let unsure = [
        gestalt("auth_of_a_mod", "origin_other"),
        gestalt("auth_machine_intelligence", "origin_wilderness"),
        EmpireGovernment {
            authority: Some("auth_hive_mind".to_owned()),
            ..empire()
        },
        EmpireGovernment {
            founder: founded_by("CLASS_OF_A_MOD"),
            ..empire()
        },
        EmpireGovernment {
            founder: None,
            ..empire()
        },
        EmpireGovernment {
            country_type: "fallen_empire".to_owned(),
            ..empire()
        },
    ];
    for held in unsure {
        assert_eq!(kind(held.clone()), None, "{held:?}");
    }
    assert_eq!(GovernmentView::without_game_data(empire()).kind, None);
}

/// The empires of `session` that may hold civics the game picked for them.
fn governments(session: &Session) -> Vec<(u32, EmpireGovernment)> {
    let countries = session.graph().countries.iter();
    countries
        .filter(|country| country.country_type == "default")
        .filter_map(|country| {
            let held = get_government(session.doc(), country.id).expect("the country")?;
            Some((country.id, held))
        })
        .collect()
}

/// The game gave every empire of a new galaxy civics it can have, so each reads as one that fits.
#[test]
fn the_real_install_finds_every_civic_the_game_picked_fits() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut judged = 0;
    for session in [common::open_4_4(), common::open_4_5(), common::open_4_6()] {
        let save = SaveFacts::read(&session);
        for (id, held) in governments(&session) {
            let view = gd.government_view(held, &save);
            assert!(view.kind.is_some(), "empire {id}: {:?}", view.held);
            for civic in &view.held.civics {
                let found = of(&view, civic);
                assert_eq!(found.fit, CivicFit::Fits, "empire {id}: {found:?}");
                judged += 1;
            }
        }
    }
    assert!(judged > 20, "{judged}");
}

#[test]
fn the_real_install_names_and_draws_every_ethic_and_civic() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    assert_eq!(gd.empires.ethic_points, 3);
    let ethics = gd.ethic_views();
    assert_eq!(ethics.len(), 25);
    assert!(ethics.iter().all(|e| e.icon.is_some()), "{ethics:?}");
    let civics = gd.civic_views();
    let find = |key: &str| civics.iter().find(|c| c.key == key).expect("the civic");
    let missing: Vec<&str> = civics
        .iter()
        .filter(|c| c.icon.is_none())
        .map(|c| c.key.as_str())
        .collect();
    assert_eq!(missing, [""; 0]);
    let plain = |text: &str| !text.contains(['$', '[', ']', '§', '£']);
    for civic in civics.iter().filter(|civic| !civic.origin) {
        assert!(plain(&civic.name), "{civic:?}");
        assert!(civic.effects.iter().all(|e| plain(e)), "{civic:?}");
    }
    let technocracy = find("civic_technocracy");
    assert_eq!(technocracy.name, "Technocracy");
    assert_eq!(technocracy.seat.as_deref(), Some("councilor_technocracy"));
    assert!(!technocracy.locked && !technocracy.corporate && !technocracy.gestalt);
    assert!(find("civic_fanatic_purifiers").locked);
    assert!(find("civic_franchising").corporate);
    assert!(find("civic_hive_one_mind").gestalt);

    let session = common::open_4_5();
    let held = get_government(session.doc(), 0).expect("the player");
    let mut held = held.expect("a government");
    held.ethics = vec!["ethic_fanatic_xenophobe".to_owned()];
    held.graphical_culture = Some("biogenesis_01".to_owned());
    let mut save = SaveFacts::read(&session);
    let whole = gd.government_view(held.clone(), &save);
    assert!(save.dlcs.remove("Toxoids Species Pack"));
    let view = gd.government_view(held, &save);
    let told = |civic: &str| of(&view, civic).reasons.clone();
    assert_eq!(of(&whole, "civic_scavengers").fit, CivicFit::Fits);
    assert_eq!(told("civic_scavengers"), [needs(&["Toxoids Species Pack"])]);
    assert_eq!(told("civic_technocracy"), [needs(&["Materialist"])]);
    assert_eq!(told("civic_franchising"), [needs(&["Corporate"])]);
    for civic in &view.civics {
        for reason in &civic.reasons {
            let words = match reason {
                CivicReason::Needs { names } | CivicReason::Excludes { names } => names.join(" "),
                CivicReason::Rule { text } => text.clone(),
                _ => continue,
            };
            assert!(plain(&words) && !words.contains('_'), "{civic:?}");
        }
    }
}
