//! `sgf apply`: the ops that edit files hold, applied in order, then a save.

use std::fmt::Display;
use std::path::{Path, PathBuf};

use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_gamedata::{GameData, LoadOptions};

use super::{Run, game_data, game_data_or_warn, mutate};

/// Apply the op each of `edits` holds to the document at `sav`, with what the file leaves out
/// filled in from the install, then save it (to `out`, or in place with a backup). Nothing is
/// written or reported when a file does not parse or an op is refused. An install `--install`
/// names that cannot be read is an error, and with none found the ops go as the files give them.
pub fn run(sav: &Path, out: Option<&Path>, edits: &[PathBuf], opts: &LoadOptions) -> Run {
    let ops = edits
        .iter()
        .map(|path| read(path).map(|op| (path, op)))
        .collect::<Result<Vec<_>, _>>()?;
    let mut session = Session::open(sav)?;
    let gd = match &opts.install {
        Some(_) => Some(game_data(opts)?),
        None => game_data_or_warn(opts, "applying the edits without game data"),
    };
    GameData::fit(gd.as_ref(), &mut session);
    let mut descriptions = Vec::new();
    let mut issues = Vec::new();
    for (path, op) in ops {
        let name = op.name();
        let refused = |e: &dyn Display| format!("{}: {name}: {e}", path.display());
        let op = match &gd {
            Some(gd) => GameData::complete(Some(gd), &session, op).map_err(|e| refused(&e))?,
            None => op,
        };
        let result = session.apply(op).map_err(|e| refused(&e))?;
        descriptions.push(result.entry.description);
        issues = result.issues;
    }
    for description in descriptions {
        println!("{description}");
    }
    mutate::save(session, out, &issues)
}

fn read(path: &Path) -> Result<Op, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}
