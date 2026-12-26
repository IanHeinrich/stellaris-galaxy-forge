//! One app with the save open: what a row reads, the targets it picks and the edits it sends.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::{Value, json};
use sgf_app_lib::state::document::held;
use sgf_core::ops::{ClassChange, Op, PreFtlAgeStart, PreFtlRemains, TombWorld};
use sgf_core::projections::galaxy::{CountryNode, GalaxyGraph, SystemNode};
use sgf_core::session::Session;
use sgf_core::views::details::{BodyRole, PlanetSummary, SystemDetails};
use sgf_core::views::leaders::LeaderView;
use sgf_core::views::{SaveReply, SgfError};
use sgf_gamedata::views::PlanetClassView;
use tauri::test::MockRuntime;
use tauri::{Manager, WebviewWindow};

use crate::common::{game_data_webview, invoke, open};

/// How many targets a row looks for before it sends the first the editor takes.
pub const TRIES: usize = 12;
/// How many systems' details are read at a time.
const AT_A_TIME: usize = 40;

/// Why a row made no edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Miss {
    NoTarget(String),
    Refused(String),
    Panicked(String),
}

impl std::fmt::Display for Miss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoTarget(what) => write!(f, "no target: {what}"),
            Self::Refused(why) => write!(f, "refused: {why}"),
            Self::Panicked(why) => write!(f, "panicked: {why}"),
        }
    }
}

pub fn no_target<T>(what: &str) -> Result<T, Miss> {
    Err(Miss::NoTarget(what.to_owned()))
}

pub type Tried = Result<(), Miss>;

/// What an edit is of, so that the next edit in the same save takes another.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    System(u32),
    Country(u32),
    Leader(u32),
    Species(u32),
    Fleet(u32),
    Nebula(usize),
    /// A precursor of an empire.
    Precursor(u32, String),
}

/// An edit as the app sends it: an op of its own, or a command that builds one.
pub enum Edit {
    Op(Box<Op>),
    Command(&'static str, Value),
}

impl Edit {
    pub fn of(op: Op) -> Self {
        Self::Op(Box::new(op))
    }

    /// The op an edit file gives for this edit, without what the install fills in.
    fn bare(&self) -> Option<Op> {
        let (kind, args) = match self {
            Self::Op(op) => return Some(without_filled(Op::clone(op))),
            Self::Command("delete_megastructure", args) => ("DeleteMegastructure", args),
            Self::Command("delete_ring_world", args) => ("DeleteRingWorld", args),
            Self::Command(..) => return None,
        };
        let mut value = args.clone();
        value["type"] = kind.into();
        Some(serde_json::from_value(value).expect("an op of the command's arguments"))
    }
}

/// `op` without the parts the app fills in from the install before it sends it.
fn without_filled(mut op: Op) -> Op {
    match &mut op {
        Op::SetPreFtlAge { name, start, .. } => {
            *name = None;
            *start = PreFtlAgeStart::default();
        }
        Op::DeletePreFtl {
            leave: PreFtlRemains::TombWorld(world),
            ..
        } => *world = TombWorld::default(),
        Op::SetStoredResource { after, .. } => after.clear(),
        Op::RemoveCivic { seat, .. } => *seat = None,
        Op::SetLeaderLevel { offer, .. } => offer.clear(),
        Op::AddLeaderTrait { replaces, .. } => replaces.clear(),
        _ => {}
    }
    op
}

/// The op the app would send as `value`, without the fields only an undo or the shell fills.
pub fn op(value: Value) -> Edit {
    Edit::of(serde_json::from_value(value.clone()).unwrap_or_else(|e| panic!("{e}: {value}")))
}

/// The entities an add answers with.
#[derive(Deserialize)]
pub struct Added {
    pub planets: Vec<u32>,
    pub megastructures: Vec<u32>,
}

/// A megastructure of a system, and the point and body it stands at.
#[derive(Debug, Clone)]
pub struct Structure {
    pub system: u32,
    pub id: u32,
    pub planet: Option<u32>,
    pub at: (f64, f64),
}

/// How many kinds of thing something holds, then how many things: what a row that takes or moves
/// all of it picks its target by.
pub type Holds = (usize, usize);

fn holds(counts: &[usize]) -> Holds {
    let kinds = counts.iter().filter(|&&count| count > 0).count();
    (kinds, counts.iter().sum())
}

fn system_holds(d: &SystemDetails) -> Holds {
    let bodies = |want: fn(&PlanetSummary) -> bool| d.planets.iter().filter(|p| want(p)).count();
    let stations = d.fleets_present.iter().filter(|fleet| fleet.station);
    let stations = stations.count();
    holds(&[
        bodies(|p| p.colonised),
        bodies(|p| p.anomaly.is_some()),
        usize::from(d.starbase.is_some()),
        d.other_starbases.len(),
        stations,
        d.fleets_present.len() - stations,
        d.megastructures.len(),
        d.sites.len(),
        d.wormholes.len(),
        d.belts.len(),
    ])
}

fn body_holds(d: &SystemDetails, body: &PlanetSummary) -> Holds {
    let orbiting = |station: bool| {
        (d.fleets_present.iter())
            .filter(|fleet| fleet.station == station && fleet.orbits == Some(body.id))
            .count()
    };
    let rings = d.other_starbases.iter();
    holds(&[
        usize::from(body.colonised),
        usize::from(body.anomaly.is_some()),
        d.planets
            .iter()
            .filter(|p| p.parent == Some(body.id))
            .count(),
        rings.filter(|s| s.planet == Some(body.id)).count(),
        orbiting(true),
        orbiting(false),
        d.sites.iter().filter(|s| s.planet == body.id).count(),
        body.deposit_keys.len(),
        body.permanent_modifiers.as_ref().map_or(0, Vec::len),
    ])
}

pub struct Run {
    webview: WebviewWindow<MockRuntime>,
    source: PathBuf,
    /// The date of the save.
    pub date: String,
    /// The version of the game that wrote the save.
    pub version: String,
    classes: BTreeMap<String, PlanetClassView>,
    pub taken: BTreeSet<Target>,
    /// The targets the editor refused before it took another.
    pub passed_over: Vec<String>,
    /// The op last sent, `None` after a command.
    pub sent: Option<&'static str>,
    /// Each edit the editor took, oldest first, as an edit file gives it: with nothing the install
    /// fills in. `None` for a command
    /// that builds more than its arguments name.
    pub ops: Vec<Option<Op>>,
}

impl Run {
    pub fn open(source: &Path) -> Self {
        let webview = game_data_webview().expect("no Stellaris install was found");
        let meta = open(&webview, source).meta.expect("a save, not a scenario");
        let classes: Vec<PlanetClassView> =
            invoke(&webview, "get_planet_classes", json!({})).expect("the planet classes");
        Self {
            webview,
            source: source.to_owned(),
            date: meta.date,
            version: meta.version,
            classes: classes.into_iter().map(|c| (c.key.clone(), c)).collect(),
            taken: BTreeSet::new(),
            passed_over: Vec::new(),
            sent: None,
            ops: Vec::new(),
        }
    }

    pub fn reopen(&mut self) {
        open(&self.webview, &self.source);
        self.taken.clear();
    }

    /// What `f` reads in the open save. The save is free again after it, for the next command.
    pub fn read<T>(&self, f: impl FnOnce(&Session) -> T) -> T {
        f(held(self.webview.app_handle())
            .as_ref()
            .expect("the save is open"))
    }

    /// What `f` makes of the open save, which it may edit past the app's commands.
    pub fn change<T>(&self, f: impl FnOnce(&mut Session) -> T) -> T {
        let mut open = held(self.webview.app_handle());
        f(open.as_mut_without_edits().expect("the save is open"))
    }

    pub fn call<T: DeserializeOwned>(&self, command: &str, args: Value) -> Result<T, Miss> {
        invoke(&self.webview, command, args).map_err(|e: SgfError| match e.message.key.as_str() {
            "errors.app.crashed" => Miss::Panicked(format!("{command}: {}", e.message)),
            _ => Miss::Refused(e.message.to_string()),
        })
    }

    pub fn send(&mut self, edit: Edit) -> Tried {
        let bare = edit.bare();
        let (command, args) = match edit {
            Edit::Op(op) => {
                self.sent = Some(op.name());
                ("apply_op", json!({ "op": op }))
            }
            Edit::Command(command, args) => {
                self.sent = None;
                (command, args)
            }
        };
        self.call::<IgnoredAny>(command, args)?;
        self.ops.push(bare);
        Ok(())
    }

    /// Makes the first of `picks` the editor takes, and takes its targets. `what` is what `picks`
    /// was to hold, for when it is empty.
    pub fn first(&mut self, what: &str, picks: Vec<(Vec<Target>, Edit)>) -> Tried {
        let mut miss = Miss::NoTarget(what.to_owned());
        for (targets, edit) in picks {
            self.pass_over(&miss);
            match self.send(edit) {
                Ok(()) => {
                    self.taken.extend(targets);
                    return Ok(());
                }
                Err(crash @ Miss::Panicked(_)) => return Err(crash),
                Err(refused) => miss = refused,
            }
        }
        Err(miss)
    }

    /// Keeps why the editor refused a target, when another is to be tried.
    pub fn pass_over(&mut self, miss: &Miss) {
        if let Miss::Refused(why) = miss
            && !self.passed_over.contains(why)
        {
            self.passed_over.push(why.clone());
        }
    }

    /// Makes, by the row `make`, two of what another row is to change, for a save that has none.
    /// The first is free for that row. The second stays, so that the change is no plain undo.
    pub fn make_two(&mut self, make: fn(&mut Self) -> Tried) -> Tried {
        let before = self.taken.clone();
        make(self)?;
        let first = &self.taken - &before;
        make(self)?;
        self.taken = &self.taken - &first;
        Ok(())
    }

    /// The descriptions of the edits made, oldest first.
    pub fn made(&self) -> Vec<String> {
        self.read(|s| {
            let history = s.history();
            history
                .undo
                .iter()
                .map(|entry| entry.description.to_string())
                .collect()
        })
    }

    /// Undoes the edits after the first `kept`.
    pub fn back_to(&self, kept: usize) -> Tried {
        while self.read(|s| s.history().undo.len()) > kept {
            self.call::<IgnoredAny>("undo", json!({}))?;
        }
        Ok(())
    }

    /// Whether the save reads byte for byte as the file it was opened from.
    pub fn same_as_source(&self) -> bool {
        self.read(|s| {
            let mut left = s.doc().original();
            s.doc()
                .pieces()
                .all(|piece| match left.strip_prefix(piece) {
                    Some(rest) => {
                        left = rest;
                        true
                    }
                    None => false,
                })
                && left.is_empty()
        })
    }

    /// Writes the save to `path` by Save as, or by Save a copy when Save as holds it back for links
    /// the edits broke; what it finds broken.
    pub fn save(&self, path: &Path) -> Result<Vec<String>, Miss> {
        let args = json!({ "path": path, "force": false, "acceptMismatches": false });
        let findings = match self.call("save_as", args)? {
            SaveReply::Saved(_) => return Ok(Vec::new()),
            SaveReply::LinksBroken { findings } | SaveReply::LinksDisagree { findings } => findings,
        };
        self.call::<IgnoredAny>("save_copy", json!({ "path": path }))?;
        Ok((findings.iter())
            .map(|issue| issue.message.to_string())
            .collect())
    }

    pub fn player(&self) -> Result<u32, Miss> {
        match self.read(|s| s.graph().player_country) {
            Some(country) => Ok(country),
            None => no_target("the save has no player"),
        }
    }

    pub fn country(&self, id: u32) -> CountryNode {
        self.read(|s| s.graph().countries.iter().find(|c| c.id == id).cloned())
            .expect("a country of the save")
    }

    /// The countries of type `kind`: those no edit has taken first, the player's before the rest.
    pub fn countries(&self, kind: &str) -> Vec<u32> {
        self.read(|s| {
            let graph = s.graph();
            let mut ids: Vec<u32> = (graph.countries.iter())
                .filter(|c| c.country_type == kind)
                .map(|c| c.id)
                .collect();
            ids.sort_by_key(|&id| {
                (
                    self.taken.contains(&Target::Country(id)),
                    Some(id) != graph.player_country,
                )
            });
            ids
        })
    }

    pub fn empires(&self) -> Vec<u32> {
        self.countries("default")
    }

    /// The leaders of the empires that no edit has taken and `want` holds for, with their empires.
    pub fn leaders(
        &self,
        want: impl Fn(&LeaderView) -> bool,
    ) -> Result<Vec<(u32, LeaderView)>, Miss> {
        let mut found = Vec::new();
        for country in self.empires() {
            let leaders: Vec<LeaderView> = self.call("get_leaders", json!({ "id": country }))?;
            let free = |l: &LeaderView| !self.taken.contains(&Target::Leader(l.id));
            found.extend(
                (leaders.into_iter())
                    .filter(|l| free(l) && want(l))
                    .map(|l| (country, l)),
            );
            if found.len() >= TRIES {
                break;
            }
        }
        Ok(found)
    }

    pub fn capital_system(&self) -> Option<u32> {
        self.read(|s| player_capital(s.graph()))
    }

    /// The systems of the empires' capitals, those of pre-FTL civilisations left out.
    pub fn capitals(&self) -> Vec<u32> {
        self.read(|s| {
            (s.graph().countries.iter())
                .filter(|c| c.country_type != "primitive")
                .filter_map(|c| c.capital_system)
                .collect()
        })
    }

    /// The systems no edit has taken, without the player's capital and any added since the save
    /// was opened: the player's own first, each group from the capital outwards.
    pub fn systems(&self) -> Vec<u32> {
        self.read(|s| {
            let graph = s.graph();
            let capital = player_capital(graph);
            let (x, y) = centre(graph);
            let far = |node: &SystemNode| (node.x - x).hypot(node.y - y);
            let mut nodes: Vec<&SystemNode> = (graph.order.iter())
                .filter_map(|id| graph.systems.get(id))
                .filter(|node| !node.added && Some(node.id) != capital)
                .filter(|node| !self.taken.contains(&Target::System(node.id)))
                .collect();
            nodes.sort_by(|a, b| {
                let own = |node: &SystemNode| {
                    Reverse(node.owner.is_some() && node.owner == graph.player_country)
                };
                own(a).cmp(&own(b)).then(far(a).total_cmp(&far(b)))
            });
            nodes.into_iter().map(|node| node.id).collect()
        })
    }

    pub fn node(&self, system: u32) -> SystemNode {
        self.read(|s| s.graph().systems[&system].clone())
    }

    pub fn details(&self, systems: &[u32]) -> Result<Vec<SystemDetails>, Miss> {
        self.call("get_system_details", json!({ "ids": systems }))
    }

    /// What `want` makes of the details of `systems`, the first [`TRIES`] it makes something of.
    pub fn sites_among<T>(
        &self,
        systems: &[u32],
        want: impl Fn(&SystemDetails) -> Option<T>,
    ) -> Result<Vec<(u32, T)>, Miss> {
        let mut found = Vec::new();
        for some in systems.chunks(AT_A_TIME) {
            let details = self.details(some)?;
            found.extend(details.iter().filter_map(|d| Some((d.id, want(d)?))));
            if found.len() >= TRIES {
                break;
            }
        }
        found.truncate(TRIES);
        Ok(found)
    }

    pub fn sites<T>(
        &self,
        want: impl Fn(&SystemDetails) -> Option<T>,
    ) -> Result<Vec<(u32, T)>, Miss> {
        self.sites_among(&self.systems(), want)
    }

    /// What `want` makes of the details of every free system, those that hold the most first.
    pub fn fullest<T>(
        &self,
        want: impl Fn(&SystemDetails) -> Option<T>,
    ) -> Result<Vec<(u32, T)>, Miss> {
        let mut found = Vec::new();
        for some in self.systems().chunks(AT_A_TIME) {
            let details = self.details(some)?;
            found.extend((details.iter()).filter_map(|d| Some((system_holds(d), d.id, want(d)?))));
        }
        found.sort_by_key(|(holds, ..)| Reverse(*holds));
        Ok((found.into_iter())
            .map(|(_, system, made)| (system, made))
            .collect())
    }

    /// The bodies of every free system `want` holds for, those that hold the most first.
    pub fn fullest_bodies(
        &self,
        want: impl Fn(&PlanetSummary) -> bool,
    ) -> Result<Vec<(u32, PlanetSummary)>, Miss> {
        let found = self.fullest(|d| {
            let bodies: Vec<(Holds, PlanetSummary)> = (d.planets.iter())
                .filter(|p| want(p))
                .map(|p| (body_holds(d, p), p.clone()))
                .collect();
            (!bodies.is_empty()).then_some(bodies)
        })?;
        let mut bodies: Vec<(u32, (Holds, PlanetSummary))> = (found.into_iter())
            .flat_map(|(system, bodies)| bodies.into_iter().map(move |body| (system, body)))
            .collect();
        bodies.sort_by_key(|(_, (holds, _))| Reverse(*holds));
        Ok((bodies.into_iter())
            .map(|(system, (_, body))| (system, body))
            .collect())
    }

    /// A body `want` holds for from each of the nearest systems with one.
    pub fn bodies(
        &self,
        want: impl Fn(&PlanetSummary) -> bool,
    ) -> Result<Vec<(u32, PlanetSummary)>, Miss> {
        self.sites(|d| d.planets.iter().find(|p| want(p)).cloned())
    }

    pub fn class(&self, key: &str) -> Option<&PlanetClassView> {
        self.classes.get(key)
    }

    pub fn classes(&self) -> impl Iterator<Item = &PlanetClassView> {
        self.classes.values()
    }

    /// An uncolonised planet or moon of an ordinary class: no star, asteroid, habitat or segment.
    pub fn plain(&self, body: &PlanetSummary) -> bool {
        self.ordinary(body) && !body.colonised
    }

    /// As [`Self::plain`], with a colony.
    pub fn settled(&self, body: &PlanetSummary) -> bool {
        self.ordinary(body) && body.colonised
    }

    fn ordinary(&self, body: &PlanetSummary) -> bool {
        matches!(body.role, BodyRole::Planet | BodyRole::Moon)
            && self.class(&body.class).is_some_and(|class| {
                class.change == ClassChange::Any
                    && !class.star
                    && class.asteroid != Some(true)
                    && class.ringworld != Some(true)
            })
    }

    pub fn plain_planet(&self, body: &PlanetSummary) -> bool {
        self.plain(body) && body.role == BodyRole::Planet && body.parent.is_none()
    }

    pub fn is_asteroid(&self, body: &PlanetSummary) -> bool {
        self.class(&body.class)
            .is_some_and(|class| class.asteroid == Some(true))
    }

    /// The megastructures of the systems no edit has taken.
    pub fn structures(&self) -> Result<Vec<Structure>, Miss> {
        let sites = self.sites(|d| {
            let rows: Vec<Structure> = (d.megastructures.iter())
                .map(|row| Structure {
                    system: d.id,
                    id: row.id,
                    planet: row.planet,
                    at: row.at.unwrap_or_default(),
                })
                .collect();
            (!rows.is_empty()).then_some(rows)
        })?;
        Ok(sites.into_iter().flat_map(|(_, rows)| rows).collect())
    }

    /// Points with room for a system, from the player's capital outwards.
    pub fn free_spots(&self, clear: f64) -> Vec<(f64, f64)> {
        self.read(|s| {
            let graph = s.graph();
            let (x, y) = centre(graph);
            let inside = |(px, py): (f64, f64)| {
                let out = px.hypot(py);
                out < graph.galaxy_radius - clear && out > graph.core_radius + clear
            };
            let spaced = |(px, py): (f64, f64)| {
                (graph.systems.values()).all(|node| (node.x - px).hypot(node.y - py) >= clear)
            };
            (1..200)
                .flat_map(|ring| (0..24).map(move |turn| (ring, turn)))
                .map(|(ring, turn)| {
                    let out = clear + f64::from(ring) * 4.0;
                    let angle = f64::from(turn) * std::f64::consts::TAU / 24.0;
                    (
                        (x + out * angle.cos()).round(),
                        (y + out * angle.sin()).round(),
                    )
                })
                .filter(|&point| inside(point) && spaced(point))
                .take(TRIES)
                .collect()
        })
    }
}

fn player_capital(graph: &GalaxyGraph) -> Option<u32> {
    let player = graph.player_country?;
    graph
        .countries
        .iter()
        .find(|c| c.id == player)?
        .capital_system
}

/// The point the player knows best: their capital, else the galaxy's centre.
fn centre(graph: &GalaxyGraph) -> (f64, f64) {
    player_capital(graph)
        .and_then(|id| graph.systems.get(&id))
        .map_or((0.0, 0.0), SystemNode::position)
}
