//! What each op says it relies on: with everything else in the save made impossible to read, an
//! op still writes what it does on the healthy save.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_core::scan::{self, Entity, Index, Value};
use sgf_core::session::Session;
use sgf_core::validate::links::Table;

use crate::common;
use common::damage::NONSENSE;
use common::examples::one_of_each;
use common::{current, from_text};

/// One op, the session it applies to and the edit that session was opened with.
struct Case {
    name: String,
    session: Session,
    first: Option<Op>,
    op: Op,
    healthy: OnceCell<Vec<u8>>,
}

fn cases() -> Vec<Case> {
    let examples = one_of_each().into_iter().filter_map(|example| {
        Some(Case {
            name: example.name().to_owned(),
            session: (example.open_save)(),
            first: example.first.map(|first| first()),
            op: example.save?,
            healthy: OnceCell::new(),
        })
    });
    examples.chain(further()).collect()
}

/// A second example of each op whose first doesn't reach the code that reads other tables: an
/// owned system with stations, a body with a ring, a leader with a post, a system of a nebula. And
/// batches of ops of different kinds.
fn further() -> impl Iterator<Item = Case> {
    let moved = |system, x, y| Op::MoveSystem { system, x, y };
    let day_one = [
        moved(166, -200.0, 0.0),
        Op::SwapSystems {
            system: 166,
            with: 1,
        },
        Op::IsolateSystem { system: 1 },
        Op::SetSystemOwner {
            system: 2,
            country: None,
        },
        Op::SetSystemOwner {
            system: 5,
            country: Some(0),
        },
        Op::SetSystemOwner {
            system: 1,
            country: Some(0),
        },
        Op::DeleteFleet { fleet: 42 },
        Op::DeleteSystem { system: 2 },
        Op::DeleteSystem { system: 5 },
        Op::DeleteSystem { system: 588 },
        Op::MoveBody {
            system: 67,
            body: 106,
            radius: 170.0,
            angle: 20.0,
        },
        Op::MoveBodyToSystem {
            body: 9,
            to: 56,
            at: None,
        },
        Op::DeleteBody { body: 9 },
        Op::RemoveColony { body: 147 },
        Op::RemoveLeader { leader: 86 },
        Op::SetLeaderEmpire {
            leader: 99,
            country: 0,
        },
        batch(vec![
            moved(166, -200.0, 0.0),
            Op::DeleteFleet { fleet: 170 },
            Op::AddLane {
                a: 1,
                b: 166,
                bridge: false,
            },
        ]),
        batch(vec![
            Op::RemoveLeader { leader: 86 },
            Op::AddDigSite {
                body: 360,
                site_type: "site_lost_moments".to_owned(),
                difficulty: 1,
            },
            Op::IsolateSystem { system: 1 },
        ]),
    ];
    let ringed = [
        Op::MoveBody {
            system: 38,
            body: 936,
            radius: 150.0,
            angle: 20.0,
        },
        Op::DeleteMegastructure {
            megastructure: 4,
            dismantle: None,
            marks: Default::default(),
        },
    ];
    let case = |open: fn() -> Session| {
        move |op: Op| Case {
            name: format!("{op:?}").chars().take(90).collect(),
            session: open(),
            first: None,
            op,
            healthy: OnceCell::new(),
        }
    };
    let day_one = day_one.into_iter().map(case(common::open_4_6));
    day_one.chain(ringed.into_iter().map(case(common::open_4_5)))
}

fn batch(ops: Vec<Op>) -> Op {
    Op::Batch {
        description: Message::text("several edits"),
        ops,
    }
}

/// The two starbases of system 67, the ships that move with them and their queues.
const STARBASES: [u32; 2] = [5, 6];
const SHIPS: std::ops::RangeInclusive<u32> = 54..=69;
const QUEUES: [u32; 2] = [14, 15];

/// The rows of `table` in the save `session` was opened with.
fn rows(session: &Session, table: Table) -> Vec<Entity> {
    rows_of(session.doc().original(), session.doc().index(), table)
}

fn rows_of(src: &[u8], index: &Index, table: Table) -> Vec<Entity> {
    let mut index = Cow::Borrowed(index);
    let mut path = table.path().split('/').peekable();
    while let Some(key) = path.next() {
        if path.peek().is_none() {
            return index.entities(key).to_vec();
        }
        let Some(Value::Block { open, close }) = index.section(key).map(|section| section.value)
        else {
            return Vec::new();
        };
        index = Cow::Owned(scan::scan_range(src, open + 1..close).expect("a block"));
    }
    Vec::new()
}

/// The save `session` was opened with, and every row `spoils` picks made impossible to read.
fn spoilt(session: &Session, spoils: impl Fn(Table, u32) -> bool) -> Session {
    let mut at: Vec<usize> = Vec::new();
    for table in Table::all() {
        for row in rows(session, table) {
            if let Value::Block { open, .. } = row.value
                && spoils(table, u32::try_from(row.id).expect("an id"))
            {
                at.push(open + 1);
            }
        }
    }
    at.sort_unstable();
    let src = std::str::from_utf8(session.doc().original()).expect("utf-8");
    let mut out = String::with_capacity(src.len() + at.len() * NONSENSE.len());
    let mut from = 0;
    for at in at {
        out.push_str(&src[from..at]);
        out.push_str(NONSENSE);
        from = at;
    }
    out.push_str(&src[from..]);
    from_text(out, session.doc().original_meta().to_vec())
}

/// What `case`'s op writes, or why it is refused, on `session`, once the first edit is made. The
/// lines that spoil a row are left out.
fn outcome(mut session: Session, case: &Case) -> Result<Vec<u8>, String> {
    for op in case.ops() {
        session.apply(op.clone()).map_err(|e| e.to_string())?;
    }
    let bytes = current(&session);
    let mut out = Vec::with_capacity(bytes.len());
    let mut from = 0;
    for at in memchr::memmem::find_iter(&bytes, NONSENSE) {
        out.extend_from_slice(&bytes[from..at]);
        from = at + NONSENSE.len();
    }
    out.extend_from_slice(&bytes[from..]);
    Ok(out)
}

/// The rows of each table the save held that `case`'s op writes on the save as it is.
fn written(case: &Case) -> BTreeSet<(Table, u32)> {
    let (src, bytes) = (case.session.doc().original(), case.healthy());
    let index = scan::scan(bytes).expect("scan");
    let mut written = BTreeSet::new();
    for table in Table::all().filter(|&table| !case.relies_on(table)) {
        let after = rows_of(bytes, &index, table);
        let after: BTreeMap<u64, _> = after.iter().map(|row| (row.id, row.stmt)).collect();
        for row in rows(&case.session, table) {
            let now = after.get(&row.id).map(|stmt| stmt.slice(bytes));
            if matches!(row.value, Value::Block { .. }) && now != Some(row.stmt.slice(src)) {
                written.insert((table, u32::try_from(row.id).expect("an id")));
            }
        }
    }
    written
}

impl Case {
    /// What its op writes on the save as it is.
    fn healthy(&self) -> &[u8] {
        self.healthy.get_or_init(|| {
            let mut session = self.session.clone();
            let applied = session.apply(self.op.clone());
            applied.unwrap_or_else(|e| panic!("{}: {e}", self.name));
            current(&session)
        })
    }

    fn ops(&self) -> impl Iterator<Item = &Op> {
        self.first.iter().chain([&self.op])
    }

    /// Which file its session was opened from.
    fn sample(&self) -> usize {
        self.session.doc().original().as_ptr() as usize
    }

    fn relies_on(&self, table: Table) -> bool {
        self.ops().any(|op| op.relies().includes(table))
    }

    fn names(&self, table: Table) -> BTreeSet<u32> {
        self.ops().flat_map(|op| op.names(table)).collect()
    }

    /// The rows of `table` the op names or reads by following what it names, which its writer
    /// refuses itself: the system a named body stands in, the bodies of a named system, and the
    /// few an op follows further.
    fn reads(&self, table: Table, stands_in: &BTreeMap<u32, u32>) -> BTreeSet<u32> {
        let mut bodies = self.names(Table::Planet);
        let mut rows = self.names(table);
        match (&self.op, table) {
            (Op::RemoveDeposit { .. }, _) => bodies.extend([5]),
            (Op::RemoveDigSite { .. }, _) => bodies.extend([1023]),
            (Op::SetMegastructureType { .. }, _) => bodies.extend([936]),
            (Op::RecruitLeader { .. }, Table::Country) => rows.extend([0]),
            (Op::MoveBody { system: 67, .. }, Table::Starbase) => rows.extend(STARBASES),
            (Op::MoveBody { system: 67, .. }, Table::Ship) => rows.extend(SHIPS),
            (Op::MoveBody { system: 67, .. }, Table::Queue) => rows.extend(QUEUES),
            (Op::MoveWormhole { .. }, Table::System) => rows.extend([489]),
            (Op::DeleteMegastructure { .. }, Table::System) => rows.extend([38, 116]),
            _ => {}
        }
        let mut systems = self.names(Table::System);
        systems.extend(bodies.iter().filter_map(|body| stands_in.get(body)));
        match table {
            Table::System => rows.extend(systems),
            Table::Planet => {
                rows.extend(&bodies);
                let there = stands_in
                    .iter()
                    .filter(|(_, system)| systems.contains(system));
                rows.extend(there.map(|(body, _)| body));
            }
            _ => {}
        }
        rows
    }
}

/// The system each body stands in, as the systems list them.
fn stands_in(session: &Session) -> BTreeMap<u32, u32> {
    let src = session.doc().original();
    let mut systems = BTreeMap::new();
    for row in rows(session, Table::System) {
        let text = std::str::from_utf8(row.stmt.slice(src)).expect("utf-8");
        let planets = text
            .lines()
            .filter_map(|line| line.trim().strip_prefix("planet="));
        let id = u32::try_from(row.id).expect("an id");
        systems.extend(planets.filter_map(|planet| Some((planet.parse().ok()?, id))));
    }
    systems
}

/// With no row of any other table readable, but the few an op names or follows, an op writes what
/// it does on the healthy save. One that would be refused or write something else relies on a
/// table it doesn't say.
#[test]
fn an_op_needs_nothing_it_doesnt_say_it_relies_on() {
    type Rows = BTreeMap<Table, BTreeSet<u32>>;
    let mut samples: BTreeMap<usize, BTreeMap<u32, u32>> = BTreeMap::new();
    let mut groups: BTreeMap<(usize, Vec<Table>), (Rows, Vec<Case>)> = BTreeMap::new();
    for case in cases() {
        let stands_in = samples
            .entry(case.sample())
            .or_insert_with(|| stands_in(&case.session));
        let spare: Vec<Table> = Table::all().filter(|&t| !case.relies_on(t)).collect();
        let group = groups.entry((case.sample(), spare.clone())).or_default();
        for table in spare {
            let kept = group.0.entry(table).or_default();
            kept.extend(case.reads(table, stands_in));
            if table == Table::System && kept.is_empty() {
                // A save with no system that can be read doesn't open.
                kept.insert(0);
            }
        }
        for (table, row) in written(&case) {
            group.0.entry(table).or_default().insert(row);
        }
        group.1.push(case);
    }
    let mut wrong = Vec::new();
    for (kept, cases) in groups.into_values() {
        let spoilt = spoilt(&cases[0].session, |table, id| {
            kept.get(&table).is_some_and(|rows| !rows.contains(&id))
        });
        for case in cases {
            match outcome(spoilt.clone(), &case) {
                Ok(written) if written == case.healthy() => {}
                Ok(_) => wrong.push(format!("{} writes something else", case.name)),
                Err(refused) => wrong.push(format!("{} is refused: {refused}", case.name)),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How many of the rows an op writes in a table are spoilt, each in a save of its own.
const SPOILT: usize = 1;

/// With an entry an op names made unreadable, or one it writes in a table it doesn't say it relies
/// on, the op is refused or writes what it does on the healthy save.
#[test]
fn an_op_is_refused_when_an_entry_it_names_or_writes_cant_be_read() {
    let mut groups: BTreeMap<(usize, Table, u32), Vec<Rc<Case>>> = BTreeMap::new();
    for case in cases().into_iter().map(Rc::new) {
        let written = written(&case);
        for table in Table::all() {
            let mut ids = case.names(table);
            let written = written
                .iter()
                .filter(|row| row.0 == table && !ids.contains(&row.1));
            let written: Vec<_> = written.take(SPOILT).collect();
            ids.extend(written.into_iter().map(|row| row.1));
            for id in ids {
                let cases = groups.entry((case.sample(), table, id)).or_default();
                cases.push(Rc::clone(&case));
            }
        }
    }
    let mut wrong = Vec::new();
    for ((_, table, id), cases) in groups {
        let spoilt = spoilt(&cases[0].session, |t, row| (t, row) == (table, id));
        for case in cases {
            if outcome(spoilt.clone(), &case).is_ok_and(|written| written != case.healthy()) {
                wrong.push(format!("{} without {table:?} {id}", case.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
