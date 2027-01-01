//! What gives each technology, or makes it a research option: the effects that do so, across the
//! events and the definitions of `common/`, and what sets each event off.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sgf_core::cst::Node;
use ts_rs::TS;

use crate::install::inline_script::{self, ScriptFiles};
use crate::install::layers::Layout;
use crate::install::script::{Def, Names, Variables, parse_file};
use crate::install::walk::{Branch, Flow, Script, Statement, Visitor, block};
use crate::report::on_every_core;
use crate::scripts::ScriptIndex;
use crate::scripts::index::{EVENTS_DIR, ON_ACTIONS_DIR};
use crate::scripts::scope::{event_target, fires_event};

/// The sorts of thing that give a technology, as a player knows them, the plainest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GiverKind {
    AscensionPerk,
    Tradition,
    Origin,
    Civic,
    Relic,
    Patron,
    CrisisLevel,
    CrisisPerk,
    Decision,
    Edict,
    Policy,
    Building,
    Megastructure,
    ArtifactAction,
    AstralAction,
    ArchaeologicalSite,
    AstralRift,
    Anomaly,
    Situation,
    Operation,
    SpecialProject,
    Event,
}

impl GiverKind {
    /// Whether it is a step on the way from something else, such as the perk that fires an event
    /// or starts a project.
    pub(crate) fn is_step(self) -> bool {
        matches!(self, Self::Event | Self::SpecialProject)
    }
}

/// How much of a technology something gives, from the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GiftSort {
    /// Part of the research points.
    Progress,
    /// A place among the research options.
    Option,
    /// The technology itself.
    Researched,
}

/// The folders whose definitions give technologies or fire events that do, with what each holds.
pub(crate) const DIRS: [(&str, GiverKind); 18] = [
    ("common/ascension_perks", GiverKind::AscensionPerk),
    ("common/traditions", GiverKind::Tradition),
    ("common/relics", GiverKind::Relic),
    ("common/patrons", GiverKind::Patron),
    ("common/crisis_levels", GiverKind::CrisisLevel),
    ("common/menace_perks", GiverKind::CrisisPerk),
    ("common/decisions", GiverKind::Decision),
    ("common/edicts", GiverKind::Edict),
    ("common/policies", GiverKind::Policy),
    ("common/buildings", GiverKind::Building),
    ("common/megastructures", GiverKind::Megastructure),
    ("common/artifact_actions", GiverKind::ArtifactAction),
    ("common/astral_actions", GiverKind::AstralAction),
    (
        "common/archaeological_site_types",
        GiverKind::ArchaeologicalSite,
    ),
    ("common/astral_rifts", GiverKind::AstralRift),
    ("common/anomalies", GiverKind::Anomaly),
    ("common/situations", GiverKind::Situation),
    ("common/espionage_operation_types", GiverKind::Operation),
];
pub(crate) const PROJECTS_DIR: &str = "common/special_projects";

/// The effects that give a technology, with how much of it each gives.
const GIFTS: [(&str, GiftSort); 3] = [
    ("give_technology", GiftSort::Researched),
    ("add_research_option", GiftSort::Option),
    ("add_tech_progress", GiftSort::Progress),
];
const STARTS_PROJECT: &str = "enable_special_project";
/// Blocks that run no effects, or only weigh them.
const NO_EFFECTS: [&str; 8] = [
    "limit",
    "trigger",
    "potential",
    "possible",
    "allow",
    "modifier",
    "ai_chance",
    "ai_weight",
];
/// Scopes of a country other than the one the player reads of: one the script has just made.
const NEW_COUNTRY: [&str; 5] = [
    "create_country",
    "last_created_country",
    "create_rebels",
    "last_created_rebels",
    "init_effect",
];
/// The conditions that only an empire with one origin or civic meets for the whole game.
const FOUNDED_WITH: [&str; 3] = ["has_origin", "has_civic", "has_valid_civic"];

/// Something that gives a technology or leads to it; `kind` is `None` for what a player never
/// reads of, such as an on_action.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Place {
    pub(crate) kind: Option<GiverKind>,
    pub(crate) key: String,
}

impl Place {
    fn event(id: &str) -> Self {
        Self {
            kind: Some(GiverKind::Event),
            key: id.to_owned(),
        }
    }

    pub(crate) fn is_event(&self) -> bool {
        self.kind == Some(GiverKind::Event)
    }
}

/// One effect that gives a technology.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Gift {
    pub(crate) by: Place,
    pub(crate) sort: GiftSort,
    /// The origins and civics the effect asks for, any of them.
    pub(crate) founded_with: Vec<String>,
}

/// What a place's own definition says of it.
#[derive(Debug, Default)]
pub(crate) struct Written {
    /// The icon it names, as it writes it.
    pub(crate) icon: Option<String>,
    /// The keys of an event's title and text; no title for one that shows no window.
    pub(crate) title: Option<String>,
    pub(crate) text: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Givers {
    /// By the technology.
    gifts: HashMap<String, Vec<Gift>>,
    /// What fires each event and starts each special project.
    callers: HashMap<Place, Vec<Place>>,
    written: BTreeMap<Place, Written>,
}

impl Givers {
    pub(crate) fn of(&self, technology: &str) -> &[Gift] {
        self.gifts.get(technology).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn callers(&self, place: &Place) -> &[Place] {
        self.callers.get(place).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn written(&self, place: &Place) -> Option<&Written> {
        self.written.get(place)
    }
}

/// What one definition does.
#[derive(Default)]
struct Found {
    written: Written,
    gifts: Vec<(String, GiftSort, Vec<String>)>,
    starts: Vec<Place>,
}

/// Read without reporting what is wrong in the files: the registries that read these folders for
/// what is in them do that.
pub(crate) fn load(layout: &Layout, scripts: &ScriptIndex, globals: &Arc<Variables>) -> Givers {
    let effects = giving_effects(layout, scripts);
    let kinds = (DIRS.iter().map(|(dir, kind)| (*dir, Some(*kind)))).chain([
        (PROJECTS_DIR, Some(GiverKind::SpecialProject)),
        (ON_ACTIONS_DIR, None),
        (EVENTS_DIR, Some(GiverKind::Event)),
    ]);
    let files: Vec<(PathBuf, Option<GiverKind>)> = kinds
        .flat_map(|(dir, kind)| (layout.files_in(dir).into_iter()).map(move |file| (file, kind)))
        .collect();
    let read = on_every_core(&files, |(file, kind)| {
        read_file(file, *kind, layout, scripts, globals, &effects)
    });
    // The game keeps the last definition of a key.
    let places: BTreeMap<Place, Found> = read.into_iter().flatten().collect();
    let mut givers = Givers::default();
    for (by, found) in places {
        for (technology, sort, founded_with) in found.gifts {
            let gift = Gift {
                by: by.clone(),
                sort,
                founded_with,
            };
            let held = givers.gifts.entry(technology).or_default();
            if !held.contains(&gift) {
                held.push(gift);
            }
        }
        for start in found.starts.into_iter().filter(|start| *start != by) {
            let held = givers.callers.entry(start).or_default();
            if !held.contains(&by) {
                held.push(by.clone());
            }
        }
        givers.written.insert(by, found.written);
    }
    givers
}

fn read_file(
    file: &Path,
    kind: Option<GiverKind>,
    layout: &Layout,
    scripts: &ScriptIndex,
    globals: &Arc<Variables>,
    effects: &HashMap<&str, Def>,
) -> Vec<(Place, Found)> {
    let Some((root, src)) = parse_file(file, &mut Vec::new()) else {
        return Vec::new();
    };
    let (root, src) =
        inline_script::expand_file(&root, &src, &ScriptFiles::new(layout)).unwrap_or((root, src));
    let script = Script::of_file(
        &src,
        Names::of_file(root.children(), &src, Arc::clone(globals)),
    );
    let of_event = kind == Some(GiverKind::Event);
    let mut read = Vec::new();
    for node in root.children() {
        let named = |key| node.find(key, &src)?.scalar_str(&src);
        let key = match kind {
            Some(GiverKind::Event) => named("id"),
            Some(GiverKind::SpecialProject) => named("key"),
            _ => node.key_str(&src).filter(|key| !key.starts_with('@')),
        };
        let Some(key) = key.filter(|_| node.scalar_span().is_none()) else {
            continue;
        };
        if of_event && (scripts.event(key)).is_none_or(|event| event.file != file) {
            continue;
        }
        let mut reader = Reader {
            scripts,
            effects,
            of_event,
            found: Found {
                written: written(node, &src, of_event),
                ..Found::default()
            },
        };
        block(&mut reader, &script, &At::default(), node);
        let key = key.to_owned();
        read.push((Place { kind, key }, reader.found));
    }
    read
}

fn written(node: &Node, src: &[u8], of_event: bool) -> Written {
    let text = |key| {
        let node = node.find(key, src)?;
        let said = node.scalar_str(src);
        (said.or_else(|| node.find("text", src)?.scalar_str(src))).map(str::to_owned)
    };
    let hidden = || (node.find("hide_window", src)).and_then(|said| said.scalar_str(src));
    Written {
        icon: text("icon").filter(|_| !of_event),
        title: text("title").filter(|_| of_event && hidden() != Some("yes")),
        text: text("desc").filter(|_| of_event),
    }
}

/// The scripted effects that give a technology or start something, themselves or through another,
/// by key and with their inline scripts put in. Leaving out the rest keeps the walk short.
fn giving_effects<'s>(layout: &Layout, scripts: &'s ScriptIndex) -> HashMap<&'s str, Def> {
    fn keys(node: &Node, src: &[u8], out: &mut HashSet<String>) {
        for child in node.children() {
            out.extend(child.key_str(src).map(str::to_owned));
            keys(child, src, out);
        }
    }
    let files = ScriptFiles::new(layout);
    let mut rest: Vec<(&str, Def, HashSet<String>)> = scripts
        .effects()
        .filter_map(|def| {
            let key = def.node.key_str(&def.src)?;
            let def = inline_script::expand(def, &files).unwrap_or_else(|| def.clone());
            let mut called = HashSet::new();
            keys(&def.node, &def.src, &mut called);
            Some((key, def, called))
        })
        .collect();
    let tells = |key: &String| {
        // A key with a parameter in it could be any effect.
        key == STARTS_PROJECT
            || GIFTS.iter().any(|(gift, _)| gift == key)
            || fires_event(key)
            || key.contains('$')
    };
    let mut giving: HashMap<&str, Def> = HashMap::new();
    loop {
        let (more, left): (Vec<_>, Vec<_>) = rest.into_iter().partition(|(_, _, called)| {
            (called.iter()).any(|key| tells(key) || giving.contains_key(key.as_str()))
        });
        if more.is_empty() {
            return giving;
        }
        giving.extend(more.into_iter().map(|(key, def, _)| (key, def)));
        rest = left;
    }
}

/// Where a walk stands.
#[derive(Clone, Default)]
struct At {
    /// In the scope of a country the script made.
    of_new_country: bool,
    founded_with: Vec<String>,
}

struct Reader<'a> {
    scripts: &'a ScriptIndex,
    effects: &'a HashMap<&'a str, Def>,
    of_event: bool,
    found: Found,
}

impl Reader<'_> {
    fn start(&mut self, at: &At, place: Place) {
        if !at.of_new_country && !self.found.starts.contains(&place) {
            self.found.starts.push(place);
        }
    }

    fn fire(&mut self, at: &At, id: &str) {
        if self.scripts.event(id).is_some() {
            self.start(at, Place::event(id));
        }
    }

    fn is_new_country(&self, scope: &str) -> bool {
        NEW_COUNTRY.contains(&scope)
            || event_target(scope)
                .is_some_and(|target| self.scripts.country_of_target(&target).is_some())
    }
}

/// The origins and civics `limit` asks the empire itself for.
fn founded_with(script: &Script<'_>, limit: &Node, out: &mut Vec<String>) {
    for kept in script.children(limit) {
        let Some(key) = script.kept_key(&kept) else {
            continue;
        };
        if FOUNDED_WITH.contains(&&*key) {
            out.extend(script.kept_value(&kept).map(|value| value.into_owned()));
        } else if ["AND", "OR", "owner", "root"].contains(&&*key) {
            founded_with(script, kept.node, out);
        }
    }
}

impl Visitor for Reader<'_> {
    type At = At;
    type Chain = ();

    fn branch(
        &mut self,
        script: &Script<'_>,
        at: &At,
        _: Branch,
        node: &Node,
        (): &mut (),
    ) -> Flow {
        let mut at = at.clone();
        if let Some(limit) = node.find("limit", script.src()) {
            founded_with(script, limit, &mut at.founded_with);
        }
        block(self, script, &at, node)
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        let Statement { key, value, node } = statement;
        if NO_EFFECTS.contains(&key) {
            return Flow::Go;
        }
        if let Some((_, sort)) = GIFTS.iter().find(|(gift, _)| *gift == key) {
            let technology = value.map(str::to_owned);
            let technology = technology.or_else(|| script.field(node, "tech"));
            if let Some(technology) = technology.filter(|_| !at.of_new_country) {
                let gift = (technology, *sort, at.founded_with.clone());
                if !self.found.gifts.contains(&gift) {
                    self.found.gifts.push(gift);
                }
            }
            return Flow::Go;
        }
        if key == STARTS_PROJECT {
            if let Some(key) = script.field(node, "name") {
                let kind = Some(GiverKind::SpecialProject);
                self.start(at, Place { kind, key });
            }
            return Flow::Go;
        }
        if fires_event(key) {
            // The stage of a dig site names its event bare: `event = ruin.1`.
            let id = value.map(str::to_owned);
            if let Some(id) = id.or_else(|| script.field(node, "id")) {
                self.fire(at, &id);
            }
            return Flow::Go;
        }
        if let Some(value) = value {
            // A dig site or an anomaly names its events bare: `1 = anomaly.35`.
            if !self.of_event {
                self.fire(at, value);
            }
        } else if !self.of_event {
            let bare = (node.children().iter()).filter(|item| item.key_str(script.src()).is_none());
            for id in bare.filter_map(|item| script.value(item)) {
                self.fire(at, &id);
            }
        }
        let called = (self.effects.get(key)).and_then(|def| Some((def, script.call(def, node)?)));
        match called {
            Some((def, inner)) => block(self, &inner, at, &def.node),
            None if node.scalar_span().is_none() => {
                let mut at = at.clone();
                at.of_new_country |= self.is_new_country(key);
                // `every_playable_country = { limit = { has_origin = … } … }`
                if let Some(limit) = node.find("limit", script.src()) {
                    founded_with(script, limit, &mut at.founded_with);
                }
                block(self, script, &at, node)
            }
            None => Flow::Go,
        };
        Flow::Go
    }
}
