//! What the graph says about a nebula: where its centre may go, how wide it may be, what
//! it may be called, and (the one decision every op that changes what a cloud covers
//! shares) who joins it and who leaves.
//!
//! The game never re-derives a nebula's members from positions, so a save's writer has to
//! rewrite the member lines whenever a boundary is crossed, whether the system moved or
//! the cloud did; a scenario's members follow its radius, so its writer ignores them.
//! [`decide_membership`] is given the nebula list as the op will leave it and says who
//! moves.

use crate::emit::{coord, rounded};
use crate::message::{Message, MessageArg};
use crate::ops::OpError;
use crate::ops::rules::{check_name, named, systems, with_clauses};
use crate::projections::galaxy::{Galaxy, GalaxyGraph, Nebula, nearest_prospective};
use crate::projections::name::{NameTemplate, looks_like_key};

/// The largest radius an op will write. The sample galaxy is 500 across, so this is a
/// guard against a stray keystroke rather than a rule the game states.
const MAX_RADIUS: f64 = 1000.0;

/// One system entering or leaving a nebula's member list.
pub(crate) struct Membership {
    pub system: u32,
    pub nebula: usize,
    pub joined: bool,
}

/// Where a system will be when the op lands.
pub(crate) struct Prospect {
    pub id: u32,
    pub x: f64,
    pub y: f64,
}

/// Where a cloud stands and where it is going, with the systems its radius reaches on
/// either side of the move.
pub(crate) struct NebulaMove {
    pub name: MessageArg,
    /// The centre as it will be written, rounded to the five decimals the file holds.
    pub to: (f64, f64),
    pub covered_before: usize,
    pub covered_after: usize,
}

/// A new cloud, where it lands and what it takes from its neighbours.
pub(crate) struct NebulaAdd {
    /// Its index once written: a new nebula always lands last.
    pub index: usize,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub changes: Vec<Membership>,
    /// The systems its own member lines list, ascending.
    pub members: Vec<u32>,
}

/// The cloud an op is erasing and where its members go.
pub(crate) struct NebulaRemove {
    pub index: usize,
    pub name: MessageArg,
    /// The cloud as it stands.
    pub nebula: Nebula,
    pub changes: Vec<Membership>,
}

/// A cloud's name before and after. A name moves nothing, so nobody changes cloud.
pub(crate) struct NebulaName {
    pub index: usize,
    pub from: String,
    pub to: String,
    /// Whether the rewrite threw away a `variables` block the old name substituted into.
    pub dropped_variables: bool,
}

/// A cloud's radius before and after, and who that moves.
pub(crate) struct NebulaRadius {
    pub index: usize,
    pub name: MessageArg,
    /// `None` when the save's own radius can't be read.
    pub from: Option<f64>,
    pub to: f64,
    pub changes: Vec<Membership>,
}

/// What the graph says about moving the `index`th cloud to (x, y). Shared by both
/// formats' writers, which differ in where the centre is written and in whether member
/// lines have to follow it.
pub(crate) fn decide_move(
    graph: &GalaxyGraph,
    index: usize,
    x: f64,
    y: f64,
) -> Result<NebulaMove, OpError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(OpError::NotFinite);
    }
    let nebula = graph
        .nebulae
        .get(index)
        .ok_or(OpError::UnknownNebula(index))?;
    let to = (rounded(x), rounded(y));
    let reaches = |cx: f64, cy: f64| {
        graph
            .systems
            .values()
            .filter(|s| s.knows_place() && (s.x - cx).hypot(s.y - cy) <= nebula.radius)
            .count()
    };
    Ok(NebulaMove {
        name: named_nebula(graph, index),
        to,
        covered_before: match nebula.knows_extent() {
            true => reaches(nebula.x, nebula.y),
            false => nebula.systems.len(),
        },
        covered_after: match nebula.unplaced.radius {
            None => reaches(to.0, to.1),
            Some(_) => nebula.systems.len(),
        },
    })
}

pub(crate) fn decide_add(
    graph: &GalaxyGraph,
    x: f64,
    y: f64,
    radius: f64,
    name: Option<&str>,
) -> Result<NebulaAdd, OpError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(OpError::NotFinite);
    }
    check_radius(radius)?;
    if let Some(name) = name {
        check_name(name)?;
    }
    let index = graph.nebulae.len();
    let (x, y, radius) = (rounded(x), rounded(y), rounded(radius));
    let mut prospective = prospective(graph);
    prospective.push(Some(Nebula {
        name: NameTemplate::default(),
        x,
        y,
        radius,
        systems: Vec::new(),
        turbulence: None,
        unread: None,
        unplaced: Default::default(),
        unread_members: Default::default(),
    }));
    let changes = decide_membership(graph, &prospective, &all_systems(graph))?;
    let members = changes
        .iter()
        .filter(|c| c.joined && c.nebula == index)
        .map(|c| c.system)
        .collect();
    Ok(NebulaAdd {
        index,
        name: name.unwrap_or_default().to_owned(),
        x,
        y,
        radius,
        changes,
        members,
    })
}

pub(crate) fn decide_remove(graph: &GalaxyGraph, index: usize) -> Result<NebulaRemove, OpError> {
    let nebula = graph
        .nebulae
        .get(index)
        .ok_or(OpError::UnknownNebula(index))?
        .clone();
    let mut prospective = prospective(graph);
    prospective[index] = None;
    let changes = decide_membership(graph, &prospective, &all_systems(graph))?;
    Ok(NebulaRemove {
        index,
        name: named_nebula(graph, index),
        nebula,
        changes,
    })
}

pub(crate) fn decide_radius(
    graph: &GalaxyGraph,
    index: usize,
    radius: f64,
) -> Result<NebulaRadius, OpError> {
    check_radius(radius)?;
    let nebula = graph
        .nebulae
        .get(index)
        .ok_or(OpError::UnknownNebula(index))?;
    let to = rounded(radius);
    let mut prospective = prospective(graph);
    if let Some(patched) = &mut prospective[index] {
        patched.radius = to;
        patched.unplaced.radius = None;
    }
    let changes = decide_membership(graph, &prospective, &all_systems(graph))?;
    Ok(NebulaRadius {
        index,
        name: named_nebula(graph, index),
        from: nebula.unplaced.radius.is_none().then_some(nebula.radius),
        to,
        changes,
    })
}

/// What the graph says about renaming the `index`th cloud. Shared by both formats'
/// writers, which differ only in where the name is written.
pub(crate) fn decide_name(
    graph: &GalaxyGraph,
    index: usize,
    name: &str,
) -> Result<NebulaName, OpError> {
    check_name(name)?;
    let nebula = graph
        .nebulae
        .get(index)
        .ok_or(OpError::UnknownNebula(index))?;
    Ok(NebulaName {
        index,
        from: nebula.name.key.clone(),
        to: name.to_owned(),
        dropped_variables: false,
    })
}

/// Who joins and who leaves when the nebula list becomes `prospective` (a gap stands for
/// one the op erases) and each of `subjects` stands where it says. A system belongs to
/// the nearest cloud covering it, which is what the game itself writes; leaves come
/// before the join that follows them, systems ascending. A member of a cloud nobody knows the
/// extent of stays in it.
pub(crate) fn decide_membership(
    graph: &GalaxyGraph,
    prospective: &[Option<Nebula>],
    subjects: &[Prospect],
) -> Result<Vec<Membership>, OpError> {
    let mut changes = Vec::new();
    for subject in subjects {
        let system = graph
            .systems
            .get(&subject.id)
            .ok_or(OpError::UnknownSystem(subject.id))?;
        let cloud = system.nebula.and_then(|nebula| prospective.get(nebula));
        if cloud.is_some_and(|cloud| cloud.as_ref().is_some_and(|cloud| !cloud.knows_extent())) {
            continue;
        }
        let now = nearest_prospective(prospective, subject.x, subject.y);
        if now == system.nebula {
            continue;
        }
        if let Some(nebula) = system.nebula {
            changes.push(Membership {
                system: subject.id,
                nebula,
                joined: false,
            });
        }
        if let Some(nebula) = now {
            changes.push(Membership {
                system: subject.id,
                nebula,
                joined: true,
            });
        }
    }
    Ok(changes)
}

/// The nebula list as it stands, ready for an op to push, blank out or patch one entry.
pub(crate) fn prospective(graph: &GalaxyGraph) -> Vec<Option<Nebula>> {
    graph.nebulae.iter().cloned().map(Some).collect()
}

/// Every system the graph holds and knows the place of, at the position it holds, ascending.
pub(crate) fn all_systems(graph: &GalaxyGraph) -> Vec<Prospect> {
    let placed = graph.systems.values().filter(|system| system.knows_place());
    let mut ids: Vec<u32> = placed.map(|system| system.id).collect();
    ids.sort_unstable();
    ids.into_iter()
        .map(|id| {
            let system = &graph.systems[&id];
            Prospect {
                id,
                x: system.x,
                y: system.y,
            }
        })
        .collect()
}

/// A radius has to be a positive number the galaxy could hold.
fn check_radius(radius: f64) -> Result<(), OpError> {
    if !radius.is_finite() {
        return Err(OpError::NotFinite);
    }
    if radius <= 0.0 {
        return Err(OpError::refused(Message::new(
            "errors.reason.nebula_radius",
        )));
    }
    if radius > MAX_RADIUS {
        return Err(OpError::refused(
            Message::new("errors.reason.nebula_radius_too_large").arg("most", coord(MAX_RADIUS)),
        ));
    }
    Ok(())
}

/// What a sentence calls the `index`th cloud: its name as the map shows it, or "nebula 3" when it
/// has none.
pub(crate) fn named_nebula(galaxy: &Galaxy, index: usize) -> MessageArg {
    match galaxy.shown_name(&galaxy.nebulae[index].name) {
        shown if shown.is_empty() => Message::new("errors.at.nebula")
            .arg("id", index.to_string())
            .into(),
        shown => shown.into(),
    }
}

/// `name`, given to a cloud, as the map shows it.
fn typed(galaxy: &Galaxy, name: &str) -> String {
    galaxy.shown_name(&NameTemplate {
        literal: !looks_like_key(name),
        ..NameTemplate::plain(name)
    })
}

impl NebulaMove {
    pub fn describe(&self) -> Message {
        Message::new("ops.moved_nebula")
            .arg("nebula", self.name.clone())
            .arg("x", coord(self.to.0))
            .arg("y", coord(self.to.1))
            .arg("systems", systems(self.covered_after))
            .arg("before", self.covered_before)
    }
}

impl NebulaAdd {
    pub fn describe(&self, graph: &GalaxyGraph) -> Message {
        let added = match self.name.is_empty() {
            true => Message::new("ops.added_nebula"),
            false => Message::new("ops.added_named_nebula").arg("name", typed(graph, &self.name)),
        };
        let added = added
            .arg("x", coord(self.x))
            .arg("y", coord(self.y))
            .arg("radius", coord(self.radius));
        let covers = match self.members.len() {
            0 => Message::new("ops.clause.covers_no_systems"),
            joined => Message::new("ops.clause.joined").count(joined),
        };
        with_clauses(added, [covers])
    }
}

impl NebulaRemove {
    pub fn describe(&self, graph: &GalaxyGraph) -> Message {
        let released = self
            .changes
            .iter()
            .filter(|c| !c.joined && c.nebula == self.index)
            .count();
        let released = Message::new("ops.clause.released").count(released);
        Message::new("ops.removed_nebula")
            .arg("name", self.name.clone())
            .arg(
                "detail",
                with_clauses(released, joins_elsewhere(graph, &self.changes, self.index)),
            )
    }
}

impl NebulaName {
    pub fn describe(&self, graph: &GalaxyGraph) -> Message {
        let renamed = Message::new("ops.renamed_nebula")
            .arg("old", named_nebula(graph, self.index))
            .arg("new", typed(graph, &self.to));
        let dropped = self
            .dropped_variables
            .then(|| Message::new("ops.clause.dropped_name_variables"));
        with_clauses(renamed, dropped)
    }
}

impl NebulaRadius {
    pub fn describe(&self) -> Message {
        let set = match self.from {
            Some(from) => Message::new("ops.set_nebula_radius").arg("before", coord(from)),
            None => Message::new("ops.set_unread_nebula_radius"),
        };
        let set = set
            .arg("nebula", self.name.clone())
            .arg("radius", coord(self.to));
        with_clauses(set, traffic(&self.changes, self.index))
    }
}

/// `left <nebula>` / `joined <nebula>` per change, with the system named first when
/// `name_systems` is set: the clauses an edit's description ends with.
pub(crate) fn describe_membership(
    graph: &GalaxyGraph,
    changes: &[Membership],
    name_systems: bool,
) -> Vec<Message> {
    changes
        .iter()
        .map(|c| {
            let nebula = named_nebula(graph, c.nebula);
            let clause = match (name_systems, c.joined) {
                (true, true) => Message::new("ops.clause.system_joined_nebula"),
                (true, false) => Message::new("ops.clause.system_left_nebula"),
                (false, true) => Message::new("ops.clause.joined_nebula"),
                (false, false) => Message::new("ops.clause.left_nebula"),
            };
            let clause = clause.arg("nebula", nebula);
            match name_systems {
                true => clause.arg("system", named(graph, c.system)),
                false => clause,
            }
        })
        .collect()
}

/// `3 systems joined`, `1 system left` for the cloud `nebula`, none when nobody moved.
fn traffic(changes: &[Membership], nebula: usize) -> Vec<Message> {
    let joined = changes
        .iter()
        .filter(|c| c.joined && c.nebula == nebula)
        .count();
    let left = changes
        .iter()
        .filter(|c| !c.joined && c.nebula == nebula)
        .count();
    let joined = (joined > 0).then(|| Message::new("ops.clause.joined").count(joined));
    let left = (left > 0).then(|| Message::new("ops.clause.left").count(left));
    joined.into_iter().chain(left).collect()
}

/// `1 joined Heart of the Galaxy` per cloud that gained, `except` aside.
fn joins_elsewhere(graph: &GalaxyGraph, changes: &[Membership], except: usize) -> Vec<Message> {
    let mut gained: Vec<(usize, usize)> = Vec::new();
    for change in changes.iter().filter(|c| c.joined && c.nebula != except) {
        match gained.iter_mut().find(|(i, _)| *i == change.nebula) {
            Some((_, count)) => *count += 1,
            None => gained.push((change.nebula, 1)),
        }
    }
    gained
        .into_iter()
        .map(|(index, count)| {
            Message::new("ops.clause.count_joined_nebula")
                .count(count)
                .arg("nebula", named_nebula(graph, index))
        })
        .collect()
}
