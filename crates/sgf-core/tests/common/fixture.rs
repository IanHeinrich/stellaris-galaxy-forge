//! The scenario fixtures in `testdata/`, each read and indexed once per test binary.
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use sgf_core::document::Document;
use sgf_core::session::Session;

macro_rules! fixture {
    ($file:literal) => {
        Fixture {
            path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/", $file),
            document: LazyLock::new(|| {
                let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/", $file);
                Document::load(path).unwrap_or_else(|e| panic!("{path}: {e}"))
            }),
        }
    };
}

/// Every statement shape the scenario grammar allows, on eight systems.
pub static GRAMMAR: Fixture = fixture!("scenario_grammar.txt");
/// A scenario as Paint a Galaxy writes one: scripted seats, fallen empire zones,
/// wormhole pairs and a header of counts.
pub static PAINTED: Fixture = fixture!("paint_a_galaxy.txt");
/// The sample save's whole galaxy, exported as a plain scenario.
pub static EXPORTED: Fixture = fixture!("4.4-early.scenario.txt");
/// The sample save's whole galaxy, exported under the Paint a Galaxy profile.
pub static EXPORTED_PAINT: Fixture = fixture!("4.4-early.paint.txt");

/// Sef's block holds three ruins and three ambient objects, each as the editor writes it.
pub const THREE_EACH: &str = "static_galaxy_scenario = {
	system = {
		id = \"1\"
		name = \"Sef\"
		position = { x = 0 y = 0 }
		effect = {
			spawn_megastructure = { type = \"gateway_ruined\" orbit_distance = 10 orbit_angle = 0 random_pos = no }
			spawn_megastructure = { type = \"gateway_ruined\" orbit_distance = 20 orbit_angle = 0 random_pos = no }
			spawn_megastructure = { type = \"gateway_ruined\" orbit_distance = 30 orbit_angle = 0 random_pos = no }
			create_ambient_object = { type = \"derelict_ship_object\" location = this }
			last_created_ambient_object = { set_location = { target = prev distance = 10 angle = 0 } }
			create_ambient_object = { type = \"derelict_ship_object\" location = this }
			last_created_ambient_object = { set_location = { target = prev distance = 20 angle = 0 } }
			create_ambient_object = { type = \"derelict_ship_object\" location = this }
			last_created_ambient_object = { set_location = { target = prev distance = 30 angle = 0 } }
		}
	}
}
";

pub struct Fixture {
    pub path: &'static str,
    document: LazyLock<Document>,
}

impl Fixture {
    /// A session on the fixture, as opening its file would give.
    pub fn open(&self) -> Session {
        Session::from_document(Some(PathBuf::from(self.path)), self.document.clone())
            .expect("open the fixture")
    }

    /// A session on a copy of the fixture in `dir`, opened from that copy.
    pub fn open_copy(&self, dir: &Path) -> (Session, PathBuf) {
        let path = dir.join(Path::new(self.path).file_name().expect("a file name"));
        std::fs::write(&path, self.bytes()).expect("write the copy");
        (Session::open(&path).expect("open the copy"), path)
    }

    /// The fixture as it sits on disk: what an undo has to put back byte for byte.
    pub fn bytes(&self) -> Vec<u8> {
        self.document.original().to_vec()
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.bytes()).expect("utf-8")
    }

    /// The fixture with each `from` replaced by its `to` once, in order, opened unsaved.
    pub fn open_edited(&self, edits: &[(&str, &str)]) -> Session {
        let mut text = self.text();
        for (from, to) in edits {
            assert!(text.contains(from), "{from}");
            text = text.replacen(from, to, 1);
        }
        from_scenario_text(text)
    }
}

/// A scenario read from `text` rather than a file, opened unsaved.
pub fn from_scenario_text(text: impl AsRef<[u8]>) -> Session {
    let doc = Document::from_scenario_bytes(text.as_ref().to_vec()).expect("index the scenario");
    Session::from_document(None, doc).expect("project the scenario")
}
