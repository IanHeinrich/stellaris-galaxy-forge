//! `common/governments`: the types of government, in definition order, with the civics alone
//! that make an AI country's government one.

use crate::install::script::Def;
use crate::registries::registry::{FromDef, InOrder};

pub type Governments = InOrder<GovernmentDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernmentDef {
    pub key: String,
    /// The civics its `possible` asks for, where it asks an AI country for civics and nothing
    /// else; empty for any other type.
    pub civics: Vec<String>,
}

impl FromDef for GovernmentDef {
    const DIR: &'static str = "common/governments";

    fn read(key: String, def: &Def) -> Self {
        let asked = def.node.find("possible", &def.src).map(|possible| {
            possible
                .children()
                .iter()
                .map(|line| (line.key_str(&def.src), line.scalar_str(&def.src)))
                .filter(|asked| *asked != (Some("is_ai"), Some("yes")))
                .map(|(key, value)| match key {
                    Some("has_valid_civic") => value.map(str::to_owned),
                    _ => None,
                })
                .collect::<Option<Vec<String>>>()
        });
        Self {
            key,
            civics: asked.flatten().unwrap_or_default(),
        }
    }
}

impl Governments {
    /// The first type an AI country's `civics` alone make its government, as the game picks
    /// the first of those it can have.
    pub fn of_civics(&self, civics: &[String]) -> Option<&GovernmentDef> {
        self.iter().find(|def| {
            !def.civics.is_empty() && def.civics.iter().all(|civic| civics.contains(civic))
        })
    }
}
