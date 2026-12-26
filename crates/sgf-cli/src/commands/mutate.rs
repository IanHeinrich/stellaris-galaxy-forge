//! What the commands that apply ops share, and the two edits that read the install
//! (`planet-class` and `nebula add`): the ops, then a save.

use std::path::Path;

use sgf_core::document::{Error, SaveOutcome};
use sgf_core::entity::get_planet_page;
use sgf_core::ops::{ClassChange, Op, OpError, PlanetClassRule};
use sgf_core::session::{SaveConsent, Session};
use sgf_core::validate::Issue;

use sgf_gamedata::generate::naming;
use sgf_gamedata::{GameData, LoadOptions};

use super::{Outcome, Run, game_data, issue_line, print_issues, tally};

/// The draw an unnamed nebula takes its name from, so the same save names it the same way.
const NEBULA_SEED: u64 = 0;

/// Apply `ops` to a session already open, report them and save (to `out`, or in place with a
/// backup).
pub fn apply_all(mut session: Session, out: Option<&Path>, ops: Vec<Op>) -> Run {
    let issues = apply(&mut session, ops)?;
    save(session, out, &issues)
}

/// Apply `ops` in order, printing each one's description; the findings after the last.
pub fn apply(session: &mut Session, ops: Vec<Op>) -> Result<Vec<Issue>, OpError> {
    let mut issues = Vec::new();
    for op in ops {
        let result = session.apply(op)?;
        println!("{}", result.entry.description);
        issues = result.issues;
    }
    Ok(issues)
}

/// Print `issues` and save (to `out`, or in place with a backup), then print the links the ops
/// left disagreeing. One that can break the game refuses the save.
pub fn save(mut session: Session, out: Option<&Path>, issues: &[Issue]) -> Run {
    print_issues(issues);
    let consent = SaveConsent {
        mismatches: true,
        ..SaveConsent::default()
    };
    let saved = session.save_to_with(out, consent, |_| {});
    if let Ok(SaveOutcome { findings, .. }) | Err(Error::LinksBroken { findings, .. }) = &saved
        && !findings.is_empty()
    {
        for finding in findings {
            println!("{}", issue_line(finding));
        }
        println!("references: {}", tally(findings));
    }
    let outcome = saved?;
    println!("wrote {}", outcome.path.display());
    if let Some(backup) = &outcome.backup {
        println!("backup {}", backup.display());
    }
    Ok(Outcome::Ok)
}

/// `planet-class`: planet `planet` made `class`, with what the install says of its class and
/// the new one.
pub fn planet_class(
    sav: &Path,
    out: Option<&Path>,
    planet: u32,
    class: &str,
    opts: &LoadOptions,
) -> Run {
    let mut session = Session::open(sav)?;
    let held = get_planet_page(session.doc(), planet)?.class;
    let gd = game_data(opts)?;
    GameData::fit(Some(&gd), &mut session);
    let named = |class: &str| PlanetClassRule {
        class: class.to_owned(),
        change: ClassChange::Never,
        models: 0,
    };
    let op = Op::SetBodyClass {
        body: planet,
        from: named(&held),
        to: named(class),
        districts: Vec::new(),
        model: None,
    };
    let op = GameData::complete(Some(&gd), &session, op)?;
    apply_all(session, out, vec![op])
}

/// `nebula add`: a nebula named `name`, else as the app names one, from the install when
/// one is found and from the save's pool otherwise. An install `--install` names that
/// cannot be read is an error.
pub fn add_nebula(
    sav: &Path,
    out: Option<&Path>,
    (x, y, radius): (f64, f64, f64),
    name: Option<String>,
    opts: &LoadOptions,
) -> Run {
    let mut session = Session::open(sav)?;
    let name = match name {
        Some(name) => name,
        None => {
            let gd = match &opts.install {
                Some(_) => Some(game_data(opts)?),
                None => game_data(opts).ok(),
            };
            GameData::fit(gd.as_ref(), &mut session);
            naming::nebula_name(&session, gd.as_ref(), NEBULA_SEED)
        }
    };
    let op = Op::AddNebula {
        x,
        y,
        radius,
        name: Some(name),
    };
    apply_all(session, out, vec![op])
}

#[cfg(test)]
mod tests {
    use sgf_core::document::Document;

    use super::*;

    const SAMPLE_4_5: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/4.5-day-one.sav"
    );

    /// No op leaves a link broken, so the sample's entry `id` of `table` is patched to stand
    /// in for one that does. Whether saving it to a new file succeeded, and wrote the file.
    fn saved(table: &str, id: u64, from: &str, to: &str) -> (bool, bool) {
        let mut doc = Document::load(SAMPLE_4_5).expect("the sample");
        let span = doc.index().entity(table, id).expect("the entity").stmt;
        let text = String::from_utf8(span.slice(doc.original()).to_vec()).expect("utf-8");
        assert_eq!(text.matches(from).count(), 1);
        doc.replace(span, text.replacen(from, to, 1).into_bytes())
            .expect("replace");
        let session = Session::from_document(None, doc).expect("a session");
        let dir = tempfile::tempdir().expect("tempdir");
        let out = dir.path().join("out.sav");
        let result = save(session, Some(&out), &[]);
        (result.is_ok(), out.exists())
    }

    #[test]
    fn a_save_with_links_that_disagree_is_written_and_one_the_game_crashes_on_is_not() {
        let starbases = ("\t\t\t4294967295 \n", "\t\t\t35 \n");
        assert_eq!(
            saved("galactic_object", 9, starbases.0, starbases.1),
            (true, true)
        );
        let colony = ("reference=2\n", "reference=99999\n");
        assert_eq!(saved("colony", 0, colony.0, colony.1), (false, false));
    }
}
