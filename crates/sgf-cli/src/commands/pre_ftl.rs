//! `sgf pre-ftl-age` and `sgf remove-pre-ftl`: a save's pre-FTL civilisation moved to another
//! age or taken out, with what the install's scripts do then.

use std::path::Path;

use sgf_core::session::Session;
use sgf_gamedata::LoadOptions;
use sgf_gamedata::empires::pre_ftl::PreFtlEdit;

use super::{Run, game_data, mutate, open_fitted};

/// Move country `country` to `age`, and print what the scripts do for that age that is left out.
pub fn set_age(sav: &Path, out: Option<&Path>, country: u32, age: &str, opts: &LoadOptions) -> Run {
    let gd = game_data(opts)?;
    let session = open_fitted(sav, &gd)?;
    let edit = gd.set_pre_ftl_age(&session, country, age);
    apply(session, out, edit)
}

/// Remove country `country`, leaving its planet a tomb world with `tomb_world`.
pub fn remove(
    sav: &Path,
    out: Option<&Path>,
    country: u32,
    tomb_world: bool,
    opts: &LoadOptions,
) -> Run {
    let gd = game_data(opts)?;
    let session = open_fitted(sav, &gd)?;
    let edit = gd.delete_pre_ftl(&session, country, tomb_world);
    apply(session, out, edit)
}

fn apply(session: Session, out: Option<&Path>, edit: PreFtlEdit) -> Run {
    let outcome = mutate::apply_all(session, out, vec![edit.op])?;
    for effect in &edit.left_out {
        println!("left out: {effect}");
    }
    Ok(outcome)
}
