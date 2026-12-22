//! `common/governments/authorities`: who holds power in an empire, in definition order.

use std::path::PathBuf;

use crate::install::script::Def;
use crate::registries::registry::{FromDef, InOrder};

pub type Authorities = InOrder<AuthorityDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorityDef {
    pub key: String,
    /// The definition file it was read from.
    pub source: PathBuf,
}

impl FromDef for AuthorityDef {
    const DIR: &'static str = "common/governments/authorities";

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            source: def.file.clone(),
        }
    }
}
