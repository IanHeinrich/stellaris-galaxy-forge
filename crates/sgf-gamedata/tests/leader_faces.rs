//! Which portrait a leader is drawn with, and how it is framed: on a throwaway install of a few
//! portraits, then on the real Stellaris install when this machine has one.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use image::{Rgba, RgbaImage};
use sgf_core::projections::name::NameTemplate;
use sgf_core::views::leaders::{LeaderDesign, LeaderEmpire, LeaderFace, LeaderPosting, LeaderView};
use sgf_gamedata::{GameData, RegistryKind};

use crate::common;
use crate::common::meshes::{MeshData, anim_file, cuboid, mesh_file, solid};

const PORTRAITS: &str = "\u{feff}character = {
	size = { x = 400 y = 200 }
	entity = {
		position = { x = 0 y = 0 }
		scale = 10
	}
}
portraits = {
	elf_male = { entity = \"face_entity\" clothes_selector = \"robes\" attachment_selector = \"hair\" }
	elf_female_1 = { entity = \"face_entity\" clothes_selector = \"robes\" attachment_selector = \"bald\" }
	elf_female_2 = { entity = \"face_entity\" clothes_selector = \"robes\" attachment_selector = \"bald\" }
	elf_king = { entity = \"face_entity\" }
	paragon = {
		entity = \"face_entity\"
		clothes_selector = \"robes\"
		character_textures = { \"gfx/red.dds\" }
		custom_mid_close_up_position_offset = { x = 100 y = 0 }
		custom_mid_close_up_scale = 0.5
	}
	painted = { entity = \"face_entity\" character_textures = {
		tied_texture = { texture = \"gfx/red.dds\" evolution_variants = { 0 } }
		\"gfx/blue.dds\"
	} }
	attached = { entity = \"attached_entity\" character_textures = { \"gfx/red.dds\" } }
	unseen = { entity = \"face_entity\" }
	lifted = { entity = \"lifted_entity\" character_textures = { \"gfx/red.dds\" } }
	evolving = {
		entity = \"face_entity\"
		portrait_evolution = { variants = { { value = { } trigger = { has_become_psionic = yes } } } }
	}
	looped = { entity = \"looped_entity\" character_textures = { \"gfx/red.dds\" } }
	misbound = { entity = \"misbound_entity\" character_textures = { \"gfx/red.dds\" } }
	backdrop = { entity = \"backdrop_entity\" character_textures = { \"gfx/red.dds\" } }
	truncated = { entity = \"truncated_entity\" character_textures = { \"gfx/red.dds\" } }
	malformed = { entity = \"malformed_entity\" character_textures = { \"gfx/red.dds\" } }
	flat = { spriteType = \"GFX_flat\" }
}
portrait_groups = {
	elf_king = {
		default = elf_king
		leader = {
			add = {
				trigger = { gender = female }
				portraits = { elf_female_1 }
			}
		}
	}
	elf = {
		default = elf_male
		species = {
			add = { portraits = { paragon } }
		}
		leader = {
			add = {
				trigger = { OR = { gender = male gender = indeterminable } }
				portraits = { elf_male }
			}
			add = {
				trigger = { OR = { gender = female gender = indeterminable } }
				portraits = { elf_female_1 elf_female_2 not_in_any_file }
			}
			set = {
				trigger = { leader_class = envoy species = { is_species_class = FAE } }
				portraits = { painted }
			}
		}
		ruler = {
			add = {
				trigger = { owner = { has_authority = auth_imperial } }
				portraits = { elf_king }
			}
			add = {
				trigger = { owner = { has_ethic = ethic_pacifist } }
				portraits = { painted }
			}
		}
	}
}
";

const SELECTORS: &str = "robes = {
	default = \"gfx/plain.dds\"
	pop = {
		default = \"gfx/rags.dds\"
		\"gfx/worker.dds\" = { is_pop_category = worker }
	}
	leader = {
		\"gfx/lab.dds\" = { leader_class = scientist }
		\"gfx/general.dds\" = { leader_class = commander leader_should_wear_general_uniform = yes }
		\"gfx/admiral.dds\" = { leader_class = commander leader_should_wear_general_uniform = no }
	}
	ruler = {
		default = \"gfx/crown.dds\"
		\"gfx/war.dds\" = { owner = { is_at_war = yes } }
		\"gfx/junta.dds\" = { owner = { has_militarist_government = yes NOT = { has_authority = auth_imperial } } }
	}
}
hair = {
	default = \"gfx/short.dds\"
	leader = {
		random = {
			trigger = { always = no }
			list = { \"gfx/never.dds\" }
		}
		random = {
			trigger = { leader_class = scientist }
			list = { \"gfx/short.dds\" \"gfx/long.dds\" \"gfx/bun.dds\" }
		}
	}
}
bald = {
	default = \"gfx/transparent.dds\"
}
";

const TRIGGERS: &str = "leader_should_wear_general_uniform = {
	exists = planet
}
has_militarist_government = {
	OR = {
		has_government = gov_junta
		has_government = gov_star_empire
	}
}
";

const ENTITIES: &str = "entity = {
	name = \"face_entity\"
	pdxmesh = \"face_mesh\"
}
entity = {
	name = \"attached_entity\"
	attach = { \"root\" = \"lifted_entity\" }
}
";

const MESHES: &str = "objectTypes = {
	pdxmesh = { name = \"face_mesh\" file = \"gfx/models/face.mesh\" }
}
";

/// The entity `<name>_entity`, which draws `<name>.mesh` and stands as `<name>.anim` starts, the
/// animation its second state names.
fn standing(name: &str) -> String {
    format!(
        "entity = {{
	name = \"{name}_entity\"
	pdxmesh = \"{name}_mesh\"
	default_state = \"idle\"
	state = {{ name = \"wave\" animation = \"wave\" }}
	state = {{ name = \"idle\" animation = \"stand\" }}
}}
animation = {{
	name = \"{name}_stand_animation\"
	file = \"{name}.anim\"
}}
"
    )
}

/// The model of [`standing`]'s `<name>_entity`.
fn standing_mesh(name: &str) -> String {
    format!(
        "objectTypes = {{
	pdxmesh = {{
		name = \"{name}_mesh\"
		file = \"gfx/models/{name}.mesh\"
		animation = {{ id = \"wave\" type = \"{name}_wave_animation\" }}
		animation = {{ id = \"stand\" type = \"{name}_stand_animation\" }}
	}}
}}
"
    )
}

/// A mod's entity attached to itself thirty times over.
fn looped() -> String {
    let attach = "	attach = { \"root\" = \"looped_entity\" }\n".repeat(30);
    format!("entity = {{\n	name = \"looped_entity\"\n	pdxmesh = \"face_mesh\"\n{attach}}}\n")
}

/// A card from `left` and `foot` to `right` and `top`, facing the camera.
fn card([left, foot, right, top]: [f32; 4], z: f32, shader: &'static str) -> MeshData {
    MeshData {
        positions: vec![
            [left, foot, z],
            [right, foot, z],
            [right, top, z],
            [left, top, z],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        shader,
        ..cuboid(1.0, 1.0, 1.0)
    }
}

/// A character card 8 units across and 10 up from the origin, with a clothes card over its lower
/// half.
fn face_mesh() -> Vec<u8> {
    mesh_file(&[(
        "faceShape",
        vec![
            card([-4.0, 0.0, 4.0, 10.0], 0.0, "PdxMeshPortrait"),
            card([-4.0, 0.0, 4.0, 5.0], -1.0, "PdxMeshPortraitClothes"),
        ],
    )])
}

/// A character card made at `sides`, bound to a joint made at `spine`.
fn bound_mesh(sides: [f32; 4], spine: [f32; 3]) -> Vec<u8> {
    let bound = MeshData {
        spine: Some(spine),
        ..card(sides, 0.0, "PdxMeshPortrait")
    };
    mesh_file(&[("boundShape", vec![bound])])
}

fn files() -> Vec<(&'static str, Vec<u8>)> {
    let text = |text: &str| text.as_bytes().to_vec();
    let stands = ["lifted", "misbound", "backdrop", "truncated", "malformed"];
    let entities = ENTITIES.to_owned() + &stands.map(standing).concat() + &looped();
    let meshes = MESHES.to_owned() + &stands.map(standing_mesh).concat();
    let stand = |spine: [f32; 3]| anim_file(&[("root", [0.0; 3]), ("spine", spine)]);
    let mut cut = stand([4.0, 0.0, 0.0]);
    cut.truncate(cut.len() - 6);
    let face = [-4.0, 0.0, 4.0, 10.0];
    vec![
        ("gfx/portraits/portraits/00_portraits.txt", text(PORTRAITS)),
        (
            "gfx/portraits/asset_selectors/00_clothes.txt",
            text(SELECTORS),
        ),
        ("common/scripted_triggers/00_triggers.txt", text(TRIGGERS)),
        ("gfx/models/face.asset", text(&entities)),
        ("gfx/models/face.gfx", text(&meshes)),
        ("gfx/models/face.mesh", face_mesh()),
        // Made 30 units up, and brought down and 4 units right.
        (
            "gfx/models/lifted.mesh",
            bound_mesh([-4.0, 30.0, 4.0, 40.0], [0.0, 30.0, 0.0]),
        ),
        ("gfx/models/lifted.anim", stand([4.0, 0.0, 0.0])),
        // Made in the frame, but bound to a joint 30 units over where it stands.
        (
            "gfx/models/misbound.mesh",
            bound_mesh(face, [0.0, 30.0, 0.0]),
        ),
        ("gfx/models/misbound.anim", stand([0.0; 3])),
        // Moved to cover the whole frame, with every corner past it.
        (
            "gfx/models/backdrop.mesh",
            bound_mesh([5.0, 5.0, 65.0, 35.0], [0.0; 3]),
        ),
        ("gfx/models/backdrop.anim", stand([-35.0, -10.0, 0.0])),
        ("gfx/models/truncated.mesh", bound_mesh(face, [0.0; 3])),
        ("gfx/models/truncated.anim", cut),
        ("gfx/models/malformed.mesh", bound_mesh(face, [0.0; 3])),
        ("gfx/models/malformed.anim", text("not an animation")),
        ("gfx/red.dds", solid([255, 0, 0, 255])),
        ("gfx/blue.dds", solid([0, 0, 255, 255])),
        ("gfx/plain.dds", solid([0, 255, 0, 255])),
        ("gfx/crown.dds", solid([0, 0, 0, 0])),
    ]
}

pub fn leader(id: u32, portrait: &str, class: &str, gender: &str) -> LeaderView {
    LeaderView {
        id,
        name: NameTemplate::default(),
        renamable: true,
        class: class.to_owned(),
        tier: None,
        level: 1,
        experience: 0.0,
        age: 30,
        immortal: false,
        immortal_trait: None,
        hired: None,
        traits: Vec::new(),
        trait_picks: 0,
        portrait: portrait.to_owned(),
        gender: Some(gender.to_owned()),
        species: Some(7),
        design: None,
        ruler: false,
        heir: false,
        council_seat: None,
        posting: None,
        flags: Vec::new(),
        face: None,
    }
}

fn empire(government: &str, authority: &str) -> LeaderEmpire {
    LeaderEmpire {
        government: Some(government.to_owned()),
        authority: Some(authority.to_owned()),
        species_classes: BTreeMap::from([(7, "FAE".to_owned())]),
        species_traits: BTreeMap::new(),
    }
}

/// The key a leader of `empire` is drawn with, and whether it is settled.
fn face(gd: &GameData, leader: LeaderView, empire: &LeaderEmpire) -> Option<(String, bool)> {
    let mut leaders = [leader];
    gd.resolve_leader_faces(&mut leaders, empire);
    let [leader] = leaders;
    leader.face.map(|LeaderFace { key, exact }| (key, exact))
}

fn settled(key: &str) -> Option<(String, bool)> {
    Some((key.to_owned(), true))
}

fn guessed(key: &str) -> Option<(String, bool)> {
    Some((key.to_owned(), false))
}

#[test]
fn a_design_and_a_lone_portrait_settle_the_face() {
    let (_dir, gd) = common::hand_written_bytes(&files());
    let empire = empire("gov_junta", "auth_dictatorial");
    let designed = |texture, clothes, attachment| LeaderView {
        ruler: true,
        design: Some(LeaderDesign {
            portrait: "elf_male".to_owned(),
            texture,
            attachment,
            clothes,
        }),
        ..leader(1, "elf", "official", "male")
    };
    assert_eq!(
        face(&gd, designed(Some(0), Some(4), Some(2)), &empire),
        settled("portrait:elf_male:clothes4:attach2")
    );
    // What the save numbers and the install lacks is dressed by the triggers.
    assert_eq!(
        face(&gd, designed(Some(9), Some(99), None), &empire),
        guessed("portrait:elf_male:clothes8")
    );
    for past in [
        designed(Some(9), Some(4), Some(2)),
        designed(Some(0), Some(4), Some(99)),
    ] {
        let (key, exact) = face(&gd, past, &empire).expect("a face");
        assert!(!exact, "{key}");
    }
    let bare = |attachment| {
        let mut bare = designed(Some(0), Some(0), attachment);
        bare.design.as_mut().expect("a design").portrait = "elf_king".to_owned();
        face(&gd, bare, &empire)
    };
    assert_eq!(bare(Some(0)), settled("portrait:elf_king"));
    assert_eq!(bare(Some(3)), guessed("portrait:elf_king"), "no selector");
    // A design whose portrait the install lacks leaves the leader's own, which may not be it.
    let mut gone = designed(Some(0), None, None);
    gone.portrait = "elf_king".to_owned();
    gone.ruler = false;
    gone.design.as_mut().expect("a design").portrait = "gone".to_owned();
    assert_eq!(face(&gd, gone, &empire), guessed("portrait:elf_king"));
    assert_eq!(
        face(&gd, leader(1, "paragon", "official", "female"), &empire),
        settled("portrait:paragon")
    );
    let painted = face(&gd, leader(1, "painted", "official", "female"), &empire);
    assert!(!painted.expect("a face").1, "one of two colours");
    assert_eq!(
        face(&gd, leader(1, "evolving", "official", "female"), &empire),
        guessed("portrait:evolving"),
        "what the portrait turns into is not drawn"
    );
    for missing in ["flat", "nobody"] {
        assert_eq!(
            face(&gd, leader(1, missing, "official", "male"), &empire),
            None
        );
    }
}

#[test]
fn a_group_gives_each_leader_a_member_its_triggers_allow_and_keeps_it() {
    let (_dir, gd) = common::hand_written_bytes(&files());
    let empire = empire("gov_star_empire", "auth_imperial");
    let drawn = |class: &str, gender: &str, ruler: bool| -> BTreeSet<String> {
        (0..40)
            .map(|id| {
                let one = || LeaderView {
                    ruler,
                    ..leader(id, "elf", class, gender)
                };
                let first = face(&gd, one(), &empire).expect("a face");
                assert_eq!(face(&gd, one(), &empire).as_ref(), Some(&first));
                first.0.split(':').nth(1).expect("a name").to_owned()
            })
            .collect()
    };
    let of = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<BTreeSet<_>>();
    assert_eq!(drawn("official", "male", false), of(&["elf_male"]));
    assert_eq!(
        drawn("official", "female", false),
        of(&["elf_female_1", "elf_female_2"])
    );
    assert_eq!(drawn("envoy", "female", false), of(&["painted"]));
    assert_eq!(drawn("official", "female", true), of(&["elf_king"]));
    // A save leaves out the gender of a species that has none, which its triggers name.
    let genderless: BTreeSet<String> = (0..40)
        .map(|id| {
            let one = LeaderView {
                gender: None,
                ..leader(id, "elf", "official", "")
            };
            let (key, exact) = face(&gd, one, &empire).expect("a face");
            assert!(!exact, "{key}");
            key.split(':').nth(1).expect("a name").to_owned()
        })
        .collect();
    assert_eq!(
        genderless,
        of(&["elf_male", "elf_female_1", "elf_female_2"])
    );
    // The group and one of its portraits share a name.
    let king = |gender| face(&gd, leader(1, "elf_king", "official", gender), &empire);
    assert_eq!(king("male"), settled("portrait:elf_king"));
    assert_eq!(king("female"), settled("portrait:elf_female_1"));
    // No trigger allows a ruler of another authority a portrait, so the default is theirs.
    let republic = self::empire("gov_republic", "auth_democratic");
    let ruler = LeaderView {
        ruler: true,
        ..leader(1, "elf", "official", "female")
    };
    let (key, exact) = face(&gd, ruler, &republic).expect("a face");
    assert!(key.starts_with("portrait:elf_male"), "{key}");
    assert!(!exact, "an ethic is no trigger the save's leader answers");
}

#[test]
fn a_species_has_the_face_of_a_leader_of_it() {
    let (_dir, gd) = common::hand_written_bytes(&files());
    let drawn = |portrait: &str, gender: Option<&str>| {
        let class = Some("FAE".to_owned());
        let face = gd.species_face(9, portrait.to_owned(), class, gender.map(str::to_owned));
        Some(face?.key)
    };
    let of = |gender| drawn("elf", gender).expect("a face");
    assert!(of(Some("male")).starts_with("portrait:elf_male"));
    assert!(of(Some("female")).starts_with("portrait:elf_female"));
    assert_eq!(of(Some("not_set")), of(None), "either gender's");
    assert_eq!(drawn("flat", None).or(drawn("", None)), None);
}

#[test]
fn clothes_and_hair_follow_the_class_the_posting_and_the_government() {
    let (_dir, gd) = common::hand_written_bytes(&files());
    let empire = empire("gov_junta", "auth_dictatorial");
    let posted = |class: &str, kind: &str| LeaderView {
        posting: Some(LeaderPosting {
            kind: kind.to_owned(),
            id: None,
            name: None,
        }),
        ..leader(3, "elf_male", class, "male")
    };
    // plain, rags, worker, lab, general, admiral, crown, war, junta.
    assert_eq!(
        face(&gd, posted("official", "planet"), &empire),
        settled("portrait:elf_male")
    );
    assert_eq!(
        face(&gd, posted("commander", "planet"), &empire),
        settled("portrait:elf_male:clothes4")
    );
    // A ship may be a transport, whose general the trigger dresses otherwise.
    assert_eq!(
        face(&gd, posted("commander", "ship"), &empire),
        guessed("portrait:elf_male:clothes5")
    );
    assert_eq!(
        face(&gd, posted("official", "ship"), &empire),
        settled("portrait:elf_male")
    );
    let hair: BTreeSet<String> = (0..40)
        .map(|id| {
            let scientist = leader(id, "elf_male", "scientist", "male");
            let (key, exact) = face(&gd, scientist, &empire).expect("a face");
            assert!(!exact, "{key}");
            key
        })
        .collect();
    assert_eq!(
        hair,
        ["", ":attach2", ":attach3"]
            .map(|worn| format!("portrait:elf_male:clothes3{worn}"))
            .into()
    );

    let ruler = || LeaderView {
        ruler: true,
        ..leader(3, "elf_male", "commander", "male")
    };
    // Whether the empire is at war is not asked of the save, so it is no reason to dress for it.
    assert_eq!(
        face(&gd, ruler(), &empire),
        guessed("portrait:elf_male:clothes8")
    );
    let imperial = self::empire("gov_star_empire", "auth_imperial");
    assert_eq!(
        face(&gd, ruler(), &imperial),
        guessed("portrait:elf_male:clothes6")
    );
}

#[test]
fn a_mods_portraits_replace_the_games_and_a_reload_reads_them_again() {
    let own = files();
    let dir = tempfile::tempdir().expect("temp dir");
    let install = dir.path().join("install");
    for (rel, bytes) in own.iter().chain(&[
        ("launcher-settings.json", Vec::new()),
        ("localisation/english/fx_l_english.yml", Vec::new()),
    ]) {
        let file = install.join(rel);
        fs::create_dir_all(file.parent().expect("a folder")).expect("the install tree");
        fs::write(file, bytes).expect("an install file");
    }
    let user = dir.path().join("user");
    let rel = "gfx/portraits/portraits/zz_more.txt";
    let root = common::add_mod(
        &user,
        "faces",
        &[
            (
                rel,
                "portraits = {\n\tparagon = { entity = \"face_entity\" clothes_selector = \"robes\" }\n}\n",
            ),
            (
                "gfx/portraits/asset_selectors/zz_more.txt",
                "robes = {\n\tdefault = \"gfx/plain.dds\"\n\tleader = {\n\t\t\"gfx/blue.dds\" = { always = yes }\n\t}\n}\n",
            ),
        ],
    );
    common::enable(&user, &["faces"]);
    let before = common::load_tree(&install, Some(&user), true);
    let nobody = LeaderEmpire::default();
    let paragon = |gd: &GameData| {
        face(
            gd,
            leader(1, "paragon", "official", "male"),
            &LeaderEmpire::default(),
        )
    };
    assert_eq!(paragon(&before), settled("portrait:paragon:clothes1"));
    assert_eq!(
        face(&before, leader(1, "elf_king", "official", "male"), &nobody),
        settled("portrait:elf_king"),
        "the game's other portraits stay"
    );

    let changed = root.join(rel);
    fs::write(
        &changed,
        "portraits = {\n\tparagon = { entity = \"face_entity\" }\n}\n",
    )
    .expect("rewrite the portraits");
    let kind = RegistryKind::classify(&before.layout, &changed).expect("a registry reads it");
    let (rebuilt, _) = before.rebuild(&BTreeSet::from([kind]));
    assert_eq!(paragon(&rebuilt), settled("portrait:paragon"));
}

fn bake(gd: &GameData, key: &str) -> RgbaImage {
    let (_cache, textures) = common::temp_textures();
    let png = gd
        .texture_png(&textures, key)
        .unwrap_or_else(|e| panic!("{key}: {e}"));
    image::load_from_memory(&png).expect("a PNG").to_rgba8()
}

const CLEAR: Rgba<u8> = Rgba([0; 4]);
const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);

/// The frame is 400 by 200 at 10 pixels a unit, and the card shows the middle half of its width.
/// The face is 80 by 100 of it, standing on its lower edge.
#[test]
fn a_portrait_is_framed_as_the_leader_card_frames_it() {
    let (_dir, gd) = common::hand_written_bytes(&files());
    let image = bake(&gd, "portrait:painted:px200");
    assert_eq!(image.dimensions(), (200, 189));
    assert_eq!(*image.get_pixel(55, 180), CLEAR, "beside the face");
    assert_eq!(*image.get_pixel(65, 180), RED);
    assert_eq!(*image.get_pixel(100, 95), RED);
    assert_eq!(*image.get_pixel(100, 80), CLEAR, "over the face");

    // Made far over the frame, and brought down and 4 units right by how its idle starts.
    for key in ["portrait:lifted:px200", "portrait:attached:px200"] {
        let image = bake(&gd, key);
        assert_eq!(*image.get_pixel(95, 180), CLEAR, "{key}");
        assert_eq!(*image.get_pixel(105, 180), RED, "{key}");
        assert_eq!(*image.get_pixel(175, 95), RED, "{key}");
        assert_eq!(*image.get_pixel(175, 80), CLEAR, "{key}");
    }

    let backdrop = bake(&gd, "portrait:backdrop:px200");
    for at in [(10, 10), (100, 95), (190, 180)] {
        assert_eq!(*backdrop.get_pixel(at.0, at.1), RED, "{at:?}");
    }

    // Half the size and 100 of its frame's pixels to the right, dressed in what is nearest.
    let image = bake(&gd, "portrait:paragon:px200");
    assert_eq!(*image.get_pixel(100, 180), CLEAR);
    assert_eq!(*image.get_pixel(190, 180), GREEN);
    assert_eq!(*image.get_pixel(190, 150), RED);

    let (_cache, textures) = common::temp_textures();
    for (key, why) in [
        (
            "portrait:painted:tex2",
            "portrait `painted` has 2 character texture(s), not 2",
        ),
        ("portrait:unseen", "has nothing to draw"),
        ("portrait:nobody", "no portrait or portrait group `nobody`"),
        ("portrait:flat", "no portrait or portrait group `flat`"),
    ] {
        let error = gd.texture(&textures, key).error.expect("no picture");
        assert!(error.contains(why), "{error}");
    }
}

/// A mesh bound to joints that would take it out of the frame, and one whose animation does not
/// read, stand where they were made.
#[test]
fn a_mesh_no_pose_places_stays_where_it_was_made() {
    let (_dir, gd) = common::hand_written_bytes(&files());
    for name in ["misbound", "truncated", "malformed"] {
        let image = bake(&gd, &format!("portrait:{name}:px200"));
        assert_eq!(*image.get_pixel(55, 180), CLEAR, "{name}");
        assert_eq!(*image.get_pixel(65, 180), RED, "{name}");
        assert_eq!(*image.get_pixel(135, 95), RED, "{name}");
        assert_eq!(*image.get_pixel(145, 95), CLEAR, "{name}");
    }
}

#[test]
fn an_entity_attached_to_itself_is_drawn_once() {
    let (_dir, gd) = common::hand_written_bytes(&files());
    let image = bake(&gd, "portrait:looped:px200");
    assert_eq!(*image.get_pixel(65, 180), RED);
}

#[test]
fn the_real_install_has_a_face_for_every_group_whatever_the_leader() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let empire = empire("gov_representative_democracy", "auth_democratic");
    let mut keys = BTreeSet::new();
    for group in ["human", "humanoid_elf", "sd_mam_robot", "pla2"] {
        for class in ["official", "commander", "scientist", "envoy"] {
            for (gender, ruler) in [("male", false), ("female", false), ("female", true)] {
                let one = LeaderView {
                    ruler,
                    ..leader(536_870_938, group, class, gender)
                };
                let (key, _) = face(gd, one, &empire).expect(group);
                keys.insert(key);
            }
        }
    }
    let (_cache, textures) = common::temp_textures();
    let keys: Vec<String> = keys.into_iter().collect();
    for view in gd.textures(&textures, &keys) {
        assert_eq!(view.error, None, "{}", view.key);
        assert_eq!((view.width, view.height), (234, 292), "{}", view.key);
    }

    let scientist = leader(1, "human", "scientist", "female");
    let (key, exact) = face(gd, scientist, &empire).expect("a scientist");
    assert!(
        key.starts_with("portrait:human_female_0") && !exact,
        "{key}"
    );
}
