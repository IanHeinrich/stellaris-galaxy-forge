//! The header of a scenario: its statements in file order and the few read as values.

use crate::keys::scenario as keys;
use crate::lexer;
use crate::overlay::Anchor;
use crate::projections::galaxy::HeaderField;

/// One header statement: the field the app sees and the slot an op rewrites.
#[derive(Clone, Debug, PartialEq)]
pub struct HeaderStmt {
    pub field: HeaderField,
    pub anchor: Anchor,
}

/// The scalars a scenario carries before its systems, as the current bytes read them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScenarioHeader {
    /// Every statement that is not a system, hyperlane or nebula, in file order,
    /// duplicates kept: the game takes the first of a repeated key.
    pub statements: Vec<HeaderStmt>,
    pub name: String,
    pub core_radius: Option<f64>,
    /// `coordinate_transform` is present, so the positions in the file are not the ones
    /// the game plots.
    pub has_coordinate_transform: bool,
    /// Where a key the header lacks is inserted: the line start of the first system,
    /// hyperlane or nebula statement, else the scenario's own insertion slot.
    pub insert_at: usize,
    /// What such a statement is indented with: the last header statement's indentation.
    pub indent: Vec<u8>,
}

impl ScenarioHeader {
    /// The header as the app lists it.
    pub fn fields(&self) -> Vec<HeaderField> {
        self.statements.iter().map(|s| s.field.clone()).collect()
    }

    /// The first statement of `key`, which is the one the game reads.
    pub fn get(&self, key: &str) -> Option<&HeaderStmt> {
        self.statements.iter().find(|s| s.field.key == key)
    }

    /// Every statement of `key`, in file order.
    pub fn all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a HeaderStmt> {
        self.statements.iter().filter(move |s| s.field.key == key)
    }
}

/// The few header keys the editor reads as values rather than as raw text, from the
/// fields just listed.
pub(super) fn read_scalars(header: &mut ScenarioHeader) {
    let scalar = |key: &str| {
        let text = &header.get(key)?.field.value;
        (!text.starts_with('{')).then(|| lexer::scalar_text(text.as_bytes()).into_owned())
    };
    let name = scalar(keys::NAME).unwrap_or_default();
    let core_radius = scalar(keys::CORE_RADIUS).and_then(|s| s.parse().ok());
    header.has_coordinate_transform = header.get(keys::COORDINATE_TRANSFORM).is_some();
    header.name = name;
    header.core_radius = core_radius;
}
