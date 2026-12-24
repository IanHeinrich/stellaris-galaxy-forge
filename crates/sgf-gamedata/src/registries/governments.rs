//! `common/governments`: the types of government, in definition order, with what each asks of a
//! country and how much it weighs.

use std::path::Path;

use crate::condition::{Condition, Subject};
use crate::install::script::Def;
use crate::registries::registry::{FromDef, InOrder};
use crate::weight::Weight;

/// The folder whose own files define the types, below `common/`.
const TYPES_FOLDER: &str = "governments";

pub type Governments = InOrder<GovernmentDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct GovernmentDef {
    pub key: String,
    /// What it asks of a country; `None` when it asks nothing.
    pub possible: Option<Condition>,
    pub weight: Weight,
}

impl FromDef for GovernmentDef {
    const DIR: &'static str = "common/governments";

    /// The folders below it hold the civics, authorities and council seats.
    fn skip(def: &Def) -> bool {
        let folder = def.file.parent().and_then(Path::file_name);
        !folder.is_some_and(|name| name.eq_ignore_ascii_case(TYPES_FOLDER))
    }

    fn read(key: String, def: &Def) -> Self {
        let possible = def.node.find("possible", &def.src);
        Self {
            key,
            possible: possible.map(|possible| Condition::of_def(possible, def)),
            weight: Weight::read(&def.node, "weight", def, 0.0)
                .unwrap_or_else(|| Weight::fixed(0.0)),
        }
    }
}

/// The type of government the game gives a country.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Assigned<'a> {
    Type(&'a GovernmentDef),
    /// This one could be it: what it asks or weighs cannot be judged.
    Unsure(&'a GovernmentDef),
    /// The country can have none.
    None,
}

impl Governments {
    /// The type the game gives the country `subject` judges: the heaviest of those it can have,
    /// the first of them when several weigh the same.
    pub(crate) fn assigned(&self, subject: &dyn Subject) -> Assigned<'_> {
        let mut open = Vec::new();
        for (at, def) in self.iter().enumerate() {
            let possible = match &def.possible {
                Some(possible) => possible.evaluate(subject),
                None => Some(true),
            };
            if possible != Some(false) {
                open.push((at, def, possible, def.weight.range(subject)));
            }
        }
        let mut best: Option<(usize, &GovernmentDef, f64)> = None;
        for &(at, def, possible, (least, _)) in &open {
            if possible == Some(true) && best.is_none_or(|(_, _, weight)| least > weight) {
                best = Some((at, def, least));
            }
        }
        let rival = open.iter().find(|&&(at, _, _, (_, most))| {
            best.is_none_or(|(first, _, weight)| {
                at != first && (most > weight || (most == weight && at < first))
            })
        });
        match (rival, best) {
            (Some(&(_, def, ..)), _) => Assigned::Unsure(def),
            (None, Some((_, def, _))) => Assigned::Type(def),
            (None, None) => Assigned::None,
        }
    }
}
