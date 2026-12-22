//! `common/technology_ages/preftl`: the ages a pre-FTL civilisation goes through, from the first
//! to the last. The game follows `next_age` from one to the next and numbers them that way.

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{Def, Variables};
use crate::registries::registry::{self, FromDef, InOrder};

pub type PreFtlAges = InOrder<PreFtlAgeDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreFtlAgeDef {
    pub key: String,
    /// The age after this one; `None` for the last.
    pub next: Option<String>,
}

impl FromDef for PreFtlAgeDef {
    const DIR: &'static str = "common/technology_ages/preftl";

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            next: def.scalar("next_age").map(str::to_owned),
        }
    }
}

/// Every age, each before the one it leads to, chain after chain in file order. Ages that lead
/// round to each other follow the rest.
pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> PreFtlAges {
    let ages: PreFtlAges = registry::load_in_order(layout, globals, diagnostics);
    let followers: HashSet<&str> = ages.iter().filter_map(|age| age.next.as_deref()).collect();
    let (starts, rest): (Vec<_>, Vec<_>) = ages
        .iter()
        .partition(|age| !followers.contains(age.key.as_str()));
    let mut listed = HashSet::new();
    let mut ordered = VecDeque::new();
    // Last chain first, each put ahead of what is listed, so that one joining another partway
    // comes before the age it leads to.
    let mut heads = starts;
    heads.extend(rest);
    for head in heads.into_iter().rev() {
        let mut next = Some(head);
        let mut chain = Vec::new();
        while let Some(age) = next.filter(|age| listed.insert(age.key.as_str())) {
            chain.push((age.key.clone(), age.clone()));
            next = age.next.as_deref().and_then(|key| ages.get(key));
        }
        for age in chain.into_iter().rev() {
            ordered.push_front(age);
        }
    }
    ordered.into_iter().collect()
}
