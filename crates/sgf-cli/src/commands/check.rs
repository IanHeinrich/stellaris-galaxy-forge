//! `sgf check`: whether a save is sound. It writes back byte for byte, the validator finds no
//! error and every reference rule holds. A shape the editor doesn't know is listed beside the
//! verdict.

use std::error::Error;
use std::path::Path;
use std::time::Instant;

use serde_json::json;
use sgf_core::archive;
use sgf_core::document::{self, Document};
use sgf_core::session::Session;
use sgf_core::validate::{self, Issue, references};

use super::{Outcome, Run, errors, issue_line, roundtrip, saves_only, tally};

/// Findings of one kind printed before the rest are only counted.
const SHOWN: usize = 10;

pub fn run(sav: &Path, against: Option<&Path>, json: bool) -> Run {
    for path in [Some(sav), against].into_iter().flatten() {
        if saves_only("check", path).is_some() {
            return Ok(Outcome::Unreadable);
        }
    }
    let report = match Report::of(sav, against) {
        Ok(report) => report,
        Err(e) => {
            eprintln!("error: {e}");
            return Ok(Outcome::Unreadable);
        }
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&report.json())?);
    } else {
        report.print();
    }
    Ok(match report.passed() {
        true => Outcome::Ok,
        false => Outcome::Failed,
    })
}

/// A check's answer and the seconds it took.
struct Timed<T> {
    found: T,
    seconds: f64,
}

fn timed<T, E>(check: impl FnOnce() -> Result<T, E>) -> Result<Timed<T>, E> {
    let start = Instant::now();
    let found = check()?;
    Ok(Timed {
        found,
        seconds: start.elapsed().as_secs_f64(),
    })
}

struct Report<'a> {
    sav: &'a Path,
    against: Option<&'a Path>,
    version: String,
    bytes: usize,
    systems: usize,
    /// How the save written back differs, or `None` when it is byte-identical.
    roundtrip: Timed<Option<String>>,
    validate: Timed<Vec<Issue>>,
    references: Timed<Vec<Issue>>,
    unfamiliar: Vec<String>,
}

impl<'a> Report<'a> {
    fn of(sav: &'a Path, against: Option<&'a Path>) -> Result<Self, Box<dyn Error>> {
        let session = Session::open(sav)?;
        let doc = session.doc();
        let mut report = Self {
            sav,
            against,
            version: archive::parse_meta(doc.meta())?.version,
            bytes: doc.original().len(),
            systems: session.graph().systems.len(),
            roundtrip: timed(|| round_trip(doc))?,
            validate: timed(|| Ok::<_, Box<dyn Error>>(session.validate()))?,
            references: timed(|| references::check(doc.original(), doc.index()))?,
            unfamiliar: session.unfamiliar(),
        };
        if let Some(against) = against {
            let original = Session::open(against)?;
            let doc = original.doc();
            let referenced = references::check(doc.original(), doc.index())?;
            for (before, after) in [
                (original.validate(), &mut report.validate.found),
                (referenced, &mut report.references.found),
            ] {
                *after = validate::added(&before, std::mem::take(after));
            }
            let known = original.unfamiliar();
            report.unfamiliar.retain(|line| !known.contains(line));
        }
        Ok(report)
    }

    fn passed(&self) -> bool {
        self.roundtrip.found.is_none()
            && errors(&self.validate.found) == 0
            && errors(&self.references.found) == 0
    }

    fn print(&self) {
        println!(
            "{}, {:.1} MB, {} systems",
            self.version,
            self.bytes as f64 / 1e6,
            self.systems
        );
        if let Some(against) = self.against {
            println!("only findings that {} does not have", against.display());
        }
        println!(
            "roundtrip: {} ({:.2} s)",
            self.roundtrip.found.as_deref().unwrap_or("byte-identical"),
            self.roundtrip.seconds
        );
        println!(
            "validate: {} ({:.2} s)",
            tally(&self.validate.found),
            self.validate.seconds
        );
        print_findings(&self.validate.found);
        println!(
            "references: {} from {} rules ({:.2} s)",
            tally(&self.references.found),
            references::RULE_COUNT,
            self.references.seconds
        );
        print_findings(&self.references.found);
        if self.unfamiliar.is_empty() {
            println!("unfamiliar: none");
        } else {
            println!("unfamiliar: the editor does not know this shape");
            for line in &self.unfamiliar {
                println!("  {line}");
            }
        }
        let verdict = if self.passed() { "passed" } else { "failed" };
        println!("check: {verdict}");
    }

    fn json(&self) -> serde_json::Value {
        json!({
            "save": self.sav.display().to_string(),
            "against": self.against.map(|path| path.display().to_string()),
            "version": self.version,
            "bytes": self.bytes,
            "systems": self.systems,
            "passed": self.passed(),
            "roundtrip": {
                "identical": self.roundtrip.found.is_none(),
                "difference": self.roundtrip.found,
                "seconds": self.roundtrip.seconds,
            },
            "validate": {
                "issues": self.validate.found,
                "seconds": self.validate.seconds,
            },
            "references": {
                "rules": references::RULE_COUNT,
                "issues": self.references.found,
                "seconds": self.references.seconds,
            },
            "unfamiliar": self.unfamiliar,
        })
    }
}

/// Write `doc` to a temporary file, and say how what it holds differs. A write that fails its
/// own read-back is a difference too.
fn round_trip(doc: &Document) -> Result<Option<String>, Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let copy = dir.path().join("copy.sav");
    match doc.save_as(&copy) {
        Ok(_) => Ok(roundtrip::difference(doc, &copy)?),
        Err(document::Error::Archive(archive::Error::Unverified { detail, .. })) => {
            Ok(Some(detail.to_string()))
        }
        Err(e) => Err(e.into()),
    }
}

/// Print the findings indented, errors first, and no more than [`SHOWN`] of a kind.
fn print_findings(issues: &[Issue]) {
    let kind = |issue: &Issue| (issue.severity, issue.code, issue.message.key.clone());
    let mut sorted: Vec<&Issue> = issues.iter().collect();
    sorted.sort_by_key(|issue| kind(issue));
    for alike in sorted.chunk_by(|a, b| kind(a) == kind(b)) {
        for issue in alike.iter().take(SHOWN) {
            println!("  {}", issue_line(issue));
        }
        if alike.len() > SHOWN {
            println!(
                "  {} {}: {} more like these",
                alike[0].severity,
                alike[0].code,
                alike.len() - SHOWN
            );
        }
    }
}
