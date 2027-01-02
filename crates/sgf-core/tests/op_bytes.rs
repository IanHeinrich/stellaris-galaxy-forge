//! The bytes every op writes: a line for each example of [`one_of_each`] and each class change of a
//! built world with a hash of the
//! file it leaves. A line that moves means the op writes something else than it did, and the
//! hash can't say what. To see it, write the example's text out on both commits and compare:
//!
//! ```text
//! SGF_EXAMPLE=MoveSystem SGF_EXAMPLE_DIR=/tmp/old cargo test -p sgf-core --test integration op_bytes
//! git diff --no-index /tmp/old /tmp/new
//! ```

use std::fmt::Write as _;
use std::path::PathBuf;

use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::DocumentKind;

use crate::common;
use common::examples::bodies::built_world_changes;
use common::examples::{self, one_of_each};
use common::{current, written};

/// The op whose examples go to a folder, and the folder.
struct WriteOut {
    op: String,
    dir: PathBuf,
}

impl WriteOut {
    fn asked() -> Option<Self> {
        let op = std::env::var("SGF_EXAMPLE").ok();
        let dir = std::env::var_os("SGF_EXAMPLE_DIR").map(PathBuf::from);
        match (op, dir) {
            (None, None) => None,
            (Some(op), Some(dir)) => Some(Self { op, dir }),
            _ => panic!("SGF_EXAMPLE names the op and SGF_EXAMPLE_DIR the folder: set both"),
        }
    }

    fn write(&self, session: &Session) {
        std::fs::create_dir_all(&self.dir).expect("make the folder");
        let write = |part: &str, bytes: &[u8]| {
            let path = self.dir.join(format!("{}.{part}", self.op));
            std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        };
        match session.kind() {
            DocumentKind::Save => {
                write("gamestate", &current(session));
                write("meta", session.doc().meta());
            }
            DocumentKind::Scenario => write("scenario", &current(session)),
        }
    }
}

#[test]
fn every_op_writes_the_bytes_it_did() {
    let write_out = WriteOut::asked();
    let mut lines = String::new();
    let mut line = |name: &str, mut session: Session, op: Op| {
        let kind = session.kind();
        session
            .apply(op)
            .unwrap_or_else(|e| panic!("{name} on a {kind:?}: {e}"));
        writeln!(lines, "{name} {kind:?} {}", written::hash(&session)).unwrap();
        if let Some(out) = write_out.as_ref().filter(|out| out.op == name) {
            out.write(&session);
        }
    };
    let examples = one_of_each();
    if let Some(out) = &write_out {
        let known = examples.iter().any(|example| example.name() == out.op);
        assert!(known, "SGF_EXAMPLE names no op: {}", out.op);
    }
    for example in examples {
        let name = example.name();
        if let Some(op) = example.save {
            line(name, (example.open_save)(), op);
        }
        if let Some(op) = example.scenario {
            line(name, examples::scenario(), op);
        }
    }
    for (change, session, op) in built_world_changes() {
        line(&format!("SetBodyClass, {change}"), session, op);
    }
    common::snapshot("every_op", &lines);
}
