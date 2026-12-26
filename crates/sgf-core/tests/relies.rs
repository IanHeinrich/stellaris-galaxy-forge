//! What each op says it relies on: with everything else in the save made impossible to read, an
//! op still writes what it does on the healthy save. And with a row that names what an op takes
//! away made impossible to read, the op is refused.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::rc::Rc;

use sgf_core::message::Message;
use sgf_core::ops::{Op, PreFtlRemains, Relies};
use sgf_core::scan::{self, Entity, Index, Value};
use sgf_core::session::Session;
use sgf_core::validate::links::Table;

use crate::common;
use common::damage::NONSENSE;
use common::examples::one_of_each;
use common::{SAMPLE, SAMPLE_4_6, SAMPLE_4_6_LATE, current, from_text};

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
                days: None,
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

/// How a row is made impossible to read.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Damage {
    /// By a line at its head, all else in it as it was.
    Head,
    /// In the line that names what the op takes away: `station=99` becomes `station==99`.
    Line,
    /// All of it, no text of it left.
    Whole,
}

const WHOLE: &str = "==whole";

/// The save `session` was opened with, and every row `spoils` picks made impossible to read, each
/// as `damage` says. `line` is where the line in the one row starts that [`Damage::Line`] spoils.
fn spoilt(
    session: &Session,
    damage: Damage,
    line: usize,
    spoils: impl Fn(Table, u32) -> bool,
) -> Session {
    let src = std::str::from_utf8(session.doc().original()).expect("utf-8");
    let mut at: Vec<(usize, usize)> = Vec::new();
    for table in Table::all() {
        for row in rows(session, table) {
            if let Value::Block { open, close } = row.value
                && spoils(table, u32::try_from(row.id).expect("an id"))
            {
                at.push((open + 1, close));
            }
        }
    }
    at.sort_unstable();
    let mut out = String::with_capacity(src.len() + at.len() * NONSENSE.len());
    let mut from = 0;
    for (at, close) in at {
        let at = if damage == Damage::Line { line } else { at };
        out.push_str(&src[from..at]);
        from = at;
        match damage {
            Damage::Head => out.push_str(NONSENSE),
            Damage::Line => {
                from += src[at..].find('=').expect("a key");
                out.push_str(&src[at..from]);
                out.push('=');
            }
            Damage::Whole => {
                writeln!(out, "{WHOLE}{at}").expect("a string");
                from = close;
            }
        }
    }
    out.push_str(&src[from..]);
    from_text(out, session.doc().original_meta().to_vec())
}

/// `bytes`, a spoilt save an op was applied to, with what [`spoilt`] did to `src` undone.
fn mended(bytes: &[u8], src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    let mut from = 0;
    for at in memchr::memmem::find_iter(bytes, b"==") {
        if bytes[..at].ends_with(b"spoilt") {
            out.extend_from_slice(&bytes[from..at - "spoilt".len()]);
            from = at + "==yes\n".len();
        } else if bytes[at..].starts_with(WHOLE.as_bytes()) {
            let end = at + memchr::memchr(b'\n', &bytes[at..]).expect("a line");
            let digits = std::str::from_utf8(&bytes[at + WHOLE.len()..end]).expect("digits");
            let start: usize = digits.parse().expect("a place");
            out.extend_from_slice(&bytes[from..at]);
            out.extend_from_slice(&src[start..close_of(src, start)]);
            from = end + 1;
        } else {
            out.extend_from_slice(&bytes[from..=at]);
            from = at + 2;
        }
    }
    out.extend_from_slice(&bytes[from..]);
    out
}

/// Where the block closes whose content starts at `start`.
fn close_of(src: &[u8], start: usize) -> usize {
    let mut depth = 0;
    let braces = memchr::memchr2_iter(b'{', b'}', &src[start..]);
    let close = braces.map(|at| start + at).find(|&at| {
        depth += if src[at] == b'{' { 1 } else { -1 };
        depth < 0
    });
    close.expect("a closing brace")
}

/// What `case`'s op writes, or why it is refused, on `session`, once the first edit is made. The
/// rows that were spoilt are mended.
fn outcome(mut session: Session, case: &Case) -> Result<Vec<u8>, String> {
    for op in case.ops() {
        session.apply(op.clone()).map_err(|e| e.to_string())?;
    }
    Ok(mended(&current(&session), case.session.doc().original()))
}

/// The rows of the tables `of` that the save held and `case`'s op writes on the save as it is.
fn written(case: &Case, of: impl Fn(Table) -> bool) -> BTreeSet<(Table, u32)> {
    let (src, bytes) = (case.session.doc().original(), case.healthy());
    let index = scan::scan(bytes).expect("scan");
    let mut written = BTreeSet::new();
    for table in Table::all().filter(|&table| of(table)) {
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

    /// The systems with a lane to one the op names.
    fn neighbours(&self) -> BTreeSet<u32> {
        let systems = &self.session.graph().systems;
        let named = self.names(Table::System);
        let named = named.iter().filter_map(|id| systems.get(id));
        named
            .flat_map(|system| system.lanes.iter().map(|lane| lane.to))
            .collect()
    }

    fn edits_nebula(&self) -> bool {
        self.op.named_nebula().is_some() || matches!(self.op, Op::AddNebula { .. })
    }

    /// The rows of `table` the op names or reads by following what it names, or refuses itself: the
    /// systems on a lane with a named one, the system a named body stands in, the bodies of a named
    /// system or of one a nebula gains or loses, and the few an op follows further.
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
        if self.edits_nebula() {
            let written = written(self, |table| table == Table::System);
            systems.extend(written.into_iter().map(|(_, system)| system));
        }
        if let Op::AddNebula { x, y, radius, .. } = self.op {
            let near = self.session.graph().systems.values();
            let near = near.filter(|at| (at.x - x).hypot(at.y - y) <= radius);
            systems.extend(near.map(|system| system.id));
        }
        if self.ops().any(|op| op.relies().neighbours) {
            systems.extend(self.neighbours());
        }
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
        for (table, row) in written(&case, |table| !case.relies_on(table)) {
            group.0.entry(table).or_default().insert(row);
        }
        group.1.push(case);
    }
    let mut wrong = Vec::new();
    for (kept, cases) in groups.into_values() {
        let spoilt = spoilt(&cases[0].session, Damage::Head, 0, |table, id| {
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

/// The line of row `id` of `table` that `case`'s op takes out or changes first, or the one with the
/// key of the list it takes something out of.
fn changed_line(case: &Case, table: Table, id: u32) -> Option<usize> {
    let find = |rows: Vec<Entity>| rows.into_iter().find(|row| row.id == u64::from(id));
    let row = find(rows(&case.session, table))?;
    let healthy = case.healthy();
    let after = find(rows_of(healthy, &scan::scan(healthy).expect("scan"), table));
    let before = row.stmt.slice(case.session.doc().original());
    let after = after.map_or(&[][..], |row| row.stmt.slice(healthy));
    let same = before.iter().zip(after).take_while(|(a, b)| a == b).count();
    let line = |to: usize| {
        before[..to]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |at| at + 1)
    };
    let mut start = line(same);
    // The first line is the row's own id.
    while start > 0 {
        let end = before[start..].iter().position(|&b| b == b'\n')?;
        if before[start..start + end].contains(&b'=') {
            return Some(row.stmt.start + start);
        }
        start = line(start - 1);
    }
    None
}

/// With an entry an op names made unreadable, or one it writes in a table it doesn't say it relies
/// on, the op is refused or writes what it does on the healthy save. A system that can't be read
/// stays as it is when a nebula it stands in changes, which the game does too.
#[test]
fn an_op_is_refused_when_an_entry_it_names_or_writes_cant_be_read() {
    type Spoils = (usize, Table, u32, Option<usize>);
    let mut groups: BTreeMap<Spoils, Vec<Rc<Case>>> = BTreeMap::new();
    for case in cases().into_iter().map(Rc::new) {
        let left = |table| case.edits_nebula() && table == Table::System;
        let written = written(&case, |table| !case.relies_on(table) && !left(table));
        for table in Table::all() {
            let mut ids = case.names(table);
            let written = written
                .iter()
                .filter(|row| row.0 == table && !ids.contains(&row.1));
            let written: Vec<_> = written.take(SPOILT).map(|row| row.1).collect();
            for &id in &written {
                if let Some(line) = changed_line(&case, table, id) {
                    let spoils = (case.sample(), table, id, Some(line));
                    groups.entry(spoils).or_default().push(Rc::clone(&case));
                }
            }
            ids.extend(written);
            for id in ids {
                let spoils = (case.sample(), table, id, None);
                groups.entry(spoils).or_default().push(Rc::clone(&case));
            }
        }
    }
    let mut wrong = Vec::new();
    for ((_, table, id, line), cases) in groups {
        let damages = match line {
            Some(_) => &[Damage::Line][..],
            None => &[Damage::Head, Damage::Whole],
        };
        for &damage in damages {
            let session = &cases[0].session;
            let spoilt = spoilt(session, damage, line.unwrap_or(0), |t, row| {
                (t, row) == (table, id)
            });
            for case in &cases {
                if outcome(spoilt.clone(), case).is_ok_and(|written| written != case.healthy()) {
                    wrong.push(format!("{} without {table:?} {id} ({damage:?})", case.name));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An op says each kind of row it takes out of the save, but for the cloud of a system that leaves a
/// nebula, which only that system lists.
#[test]
fn an_op_says_each_kind_of_row_it_takes_away() {
    let mut wrong = BTreeSet::new();
    for case in cases() {
        let healthy = case.healthy();
        let index = scan::scan(healthy).expect("scan");
        for table in Table::all() {
            let says = |relies: Relies| {
                let clouds = relies.neighbours || case.edits_nebula();
                relies.takes(table) || clouds && table == Table::AmbientObject
            };
            if case.ops().any(|op| says(op.relies())) {
                continue;
            }
            let block = |row: &Entity| matches!(row.value, Value::Block { .. });
            let left = rows_of(healthy, &index, table).into_iter().filter(block);
            let left: BTreeSet<u64> = left.map(|row| row.id).collect();
            let gone = (rows(&case.session, table).into_iter())
                .find(|row| block(row) && !left.contains(&row.id));
            if let Some(gone) = gone {
                wrong.insert(format!("{}: {table:?} {}", case.name, gone.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Each names what the op takes away in a line that can't be read, and the op says which row that
/// is, whether the line or the whole row is spoilt.
#[test]
fn a_row_that_names_what_goes_away_holds_the_op_back() {
    let (day_one, late) = (SAMPLE_4_6, SAMPLE_4_6_LATE);
    let fleet = |fleet| Op::DeleteFleet { fleet };
    let to_186 = Op::MoveFleet {
        fleet: 33_555_511,
        system: 186,
        at: (100.0, 0.0),
        body: None,
    };
    let pre_ftl = Op::DeletePreFtl {
        country: 43,
        leave: PreFtlRemains::Planet,
    };
    let leader = Op::RemoveLeader { leader: 86 };
    let empire = Op::SetLeaderEmpire {
        leader: 86,
        country: 234_881_028,
    };
    let system = Op::DeleteSystem { system: 50 };
    let station = "shipclass_orbital_station=303\n";
    let colony = 553_648_128;
    let cases = [
        (day_one, fleet(22), Table::Starbase, 10, "station=99\n"),
        (
            day_one,
            fleet(22),
            Table::Country,
            251_658_242,
            "fleet=22\n",
        ),
        (day_one, fleet(303), Table::Planet, 167, station),
        (late, to_186, Table::Site, 28, "excavator_fleet=33555511\n"),
        (SAMPLE, pre_ftl, Table::Planet, 2061, "colony=33\n"),
        (day_one, system, Table::Starbase, 44, "station=1033\n"),
        (
            day_one,
            leader.clone(),
            Table::CouncilPosition,
            100_663_304,
            "leader=86\n",
        ),
        (day_one, leader, Table::Colony, colony, "governor=86\n"),
        (
            day_one,
            empire.clone(),
            Table::CouncilPosition,
            100_663_304,
            "leader=86\n",
        ),
        (day_one, empire, Table::Colony, colony, "governor=86\n"),
    ];
    let mut wrong = Vec::new();
    for (path, op, table, id, line) in cases {
        let session = Session::open(path).expect("the sample");
        let mut healthy = session.clone();
        healthy
            .apply(op.clone())
            .unwrap_or_else(|e| panic!("{op:?}: {e}"));
        let row = rows(&session, table)
            .into_iter()
            .find(|row| row.id == u64::from(id));
        let stmt = row.expect("the row").stmt;
        let text = std::str::from_utf8(stmt.slice(session.doc().original())).expect("utf-8");
        let at = stmt.start + text.find(&format!("\t{line}")).expect("the line") + 1;
        for damage in [Damage::Line, Damage::Whole, Damage::Head] {
            let mut spoilt = spoilt(&session, damage, at, |t, row| (t, row) == (table, id));
            let applied = spoilt.apply(op.clone()).map(|_| "it is applied".to_owned());
            let refused = applied.unwrap_or_else(|refused| refused.to_string());
            let held = format!("#{id} is damaged, so this can't be done. See Issues.");
            if !refused.ends_with(&held) {
                wrong.push(format!(
                    "{op:?} with {table:?} {id} ({damage:?}): {refused}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
