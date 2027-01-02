//! What the `.asset` and `.gfx` files of `gfx/models` say about models: each entity's mesh,
//! scale, locators, attachments, mesh settings and planet surface, each `pdxmesh`'s file, and
//! every texture by file name. An entity is resolved into the meshes it draws, each with the
//! chain of attachments that places it, without reading any `.mesh` file.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use sgf_core::cst::Node;

use super::mesh::{Material, MeshFile};
use super::space::Affine;
use crate::install::layers::Layout;
use crate::install::script::{last_scalar, parse_graphics_file};
use crate::textures::Input;
use crate::textures::planet_disc::{self, EntitySurface};
use crate::{Diagnostic, Meter};

/// The culture the game falls back to for a model with none of the culture asked for.
pub(super) const FALLBACK_CULTURE: &str = "mammalian_01";
/// The culture a model key names for what no empire owns: the game draws its bare entity.
pub(crate) const NO_CULTURE: &str = "none";
/// How many `attach` and `clone` steps are followed from the entity asked for.
const DEPTH: usize = 6;
/// The locator every assembly attaches its parts at, the model's origin when no file
/// places it.
pub(super) const ROOT: &str = "root";
/// Where models, their definitions and their textures are.
pub(crate) const MODELS_DIR: &str = "gfx/models";

#[derive(Debug, Default)]
pub(crate) struct Assets {
    entities: HashMap<String, Entity>,
    meshes: HashMap<String, MeshDef>,
    /// Each `animation`'s `.anim` file, relative to a layer root, by its name.
    animations: HashMap<String, String>,
    /// Every `.dds` under `gfx/models` by its lowercased file name; a later layer's wins.
    textures: HashMap<String, PathBuf>,
    /// What each `.mesh` file read so far draws with, by the file as it was read.
    materials: Mutex<HashMap<Input, Arc<Materials>>>,
}

/// What a `.mesh` file draws with: each shape's name and, for each of its meshes, its
/// material and whether it has any triangles.
#[derive(Debug)]
pub(super) struct Materials(pub(super) Vec<(String, Vec<(Material, bool)>)>);

impl Materials {
    pub(super) fn of(mesh: &MeshFile) -> Self {
        let shapes = mesh.shapes.iter().map(|shape| {
            let meshes = shape
                .meshes
                .iter()
                .map(|m| (m.material.clone(), !m.triangles.is_empty()))
                .collect();
            (shape.name.clone(), meshes)
        });
        Self(shapes.collect())
    }
}

#[derive(Debug, Default, Clone)]
pub(in crate::textures) struct Entity {
    /// The folder of its `.asset` file, relative to a layer root.
    dir: String,
    pdxmesh: Option<String>,
    pub(in crate::textures) clone: Option<String>,
    /// Its `scale` as written, a file variable replaced by its value.
    pub(in crate::textures) scale: Option<String>,
    locators: Vec<(String, Affine)>,
    /// Each `attach`: the locator and the entity attached there.
    attach: Vec<(String, String)>,
    settings: Vec<MeshSettings>,
    /// The animation of its mesh, by its `id`, that its `default_state` plays.
    idle: Option<String>,
    /// Whether it names a mesh, mesh settings, an attachment, a particle or a state of its own.
    pub(in crate::textures) draws: bool,
    /// What it has for a planet surface. One that draws only other things keeps the surface
    /// of the entity of its name it replaces.
    pub(in crate::textures) surface: Option<EntitySurface>,
}

#[derive(Debug, Clone)]
struct MeshDef {
    file: String,
    scale: f32,
    settings: Vec<MeshSettings>,
    /// Each `animation`'s `id` and the name of the animation it is.
    animations: Vec<(String, String)>,
}

/// A `meshsettings` block: what the shape's mesh at `index` is drawn with, in place of what
/// its `.mesh` file stores.
#[derive(Debug, Clone, Default, Hash)]
pub(super) struct MeshSettings {
    pub(super) shape: String,
    pub(super) index: usize,
    pub(super) shader: Option<String>,
    pub(super) diffuse: Option<String>,
    pub(super) normal: Option<String>,
    pub(super) specular: Option<String>,
}

impl MeshSettings {
    /// Whether this block is for mesh `index` of `shape`. A Maya path (`group|shape`) matches
    /// its last part too.
    pub(super) fn matches(&self, shape: &str, index: usize) -> bool {
        let last = |s: &str| s.rsplit('|').next().unwrap_or(s).to_owned();
        self.index == index && (self.shape == shape || last(&self.shape) == last(shape))
    }
}

/// One step of the chain from a model's origin to one of its parts.
#[derive(Debug, Clone, Hash)]
pub(super) enum Step {
    Fixed(Affine),
    /// A locator or joint of the `.mesh` file `file`, read when the model is drawn. A part
    /// placed at a locator the file lacks is not drawn, unless the locator is [`ROOT`].
    Locator {
        file: String,
        name: String,
    },
}

/// One mesh file an entity draws, and the steps that place it.
#[derive(Debug, Hash)]
pub(super) struct Placed {
    /// The `.mesh` file, relative to a layer root.
    pub(super) file: String,
    /// The folder of the `.asset` file that named it.
    pub(super) asset_dir: String,
    pub(super) steps: Vec<Step>,
    /// The entity's own settings, then its `pdxmesh`'s.
    pub(super) settings: Vec<MeshSettings>,
}

impl Assets {
    /// What the model files of `layout` say; a file that cannot be read or parsed is reported
    /// and adds nothing.
    pub(crate) fn read(
        layout: &Layout,
        diagnostics: &mut Vec<Diagnostic>,
        meter: &mut Meter<'_>,
    ) -> Self {
        let mut assets = Self::default();
        let files = model_files(layout);
        meter.expect(files.len());
        for (dir, path) in files {
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase());
            match ext.as_deref() {
                Some("asset") => {
                    if let Some((root, src)) = parse_graphics_file(&path, diagnostics) {
                        assets.read_asset(&dir, &root, &src);
                    }
                }
                Some("gfx") => {
                    if let Some((root, src)) = parse_graphics_file(&path, diagnostics) {
                        assets.read_gfx(&root, &src);
                    }
                }
                Some("dds") => {
                    if let Some(name) = path.file_name() {
                        let name = name.to_string_lossy().to_ascii_lowercase();
                        assets.textures.insert(name, path);
                    }
                }
                _ => {}
            }
            meter.tick();
        }
        assets
    }

    fn read_asset(&mut self, dir: &str, root: &Node, src: &[u8]) {
        let vars = Vars::of(root, src);
        for node in root.find_all("animation", src) {
            let name = last_scalar(node, "name", src);
            if let (Some(name), Some(file)) = (name, last_scalar(node, "file", src)) {
                let file = format!("{dir}/{}", file.replace('\\', "/"));
                self.animations.insert(name.to_owned(), file);
            }
        }
        for node in root
            .children()
            .iter()
            .filter(|n| n.key_str(src) == Some("entity"))
        {
            let Some(name) = last_scalar(node, "name", src) else {
                continue;
            };
            let locators = node
                .find_all("locator", src)
                .filter_map(|l| {
                    let name = last_scalar(l, "name", src)?;
                    let position = vars.triple(l, "position", src).unwrap_or([0.0; 3]);
                    let rotation = vars.triple(l, "rotation", src).unwrap_or([0.0; 3]);
                    let scale = vars.number(l, "scale", src).unwrap_or(1.0);
                    Some((
                        name.to_owned(),
                        Affine::from_euler(rotation, scale, position),
                    ))
                })
                .collect();
            let attach = node
                .find_all("attach", src)
                .flat_map(Node::children)
                .filter_map(|a| {
                    let locator = a.key_str(src)?;
                    let entity = a.scalar_str(src).filter(|e| !e.is_empty())?;
                    Some((locator.to_owned(), entity.to_owned()))
                })
                .collect();
            let (draws, surface) = planet_disc::entity_surface(node, dir, src);
            let surface =
                surface.or_else(|| self.entities.get(name).filter(|_| draws)?.surface.clone());
            let entity = Entity {
                dir: dir.to_owned(),
                pdxmesh: last_scalar(node, "pdxmesh", src).map(str::to_owned),
                clone: last_scalar(node, "clone", src).map(str::to_owned),
                scale: last_scalar(node, "scale", src)
                    .and_then(|s| vars.resolve(s))
                    .map(str::to_owned),
                locators,
                attach,
                settings: settings(node, &vars, src),
                idle: idle(node, src),
                draws,
                surface,
            };
            self.entities.insert(name.to_owned(), entity);
        }
    }

    fn read_gfx(&mut self, root: &Node, src: &[u8]) {
        let vars = Vars::of(root, src);
        for types in root
            .children()
            .iter()
            .filter(|n| n.key_str(src) == Some("objectTypes"))
        {
            for mesh in types.find_all("pdxmesh", src) {
                let name = last_scalar(mesh, "name", src);
                let file = last_scalar(mesh, "file", src);
                if let (Some(name), Some(file)) = (name, file) {
                    let def = MeshDef {
                        file: file.replace('\\', "/"),
                        scale: vars.number(mesh, "scale", src).unwrap_or(1.0),
                        settings: settings(mesh, &vars, src),
                        animations: mesh
                            .find_all("animation", src)
                            .filter_map(|a| {
                                let text = |key| last_scalar(a, key, src).map(str::to_owned);
                                Some((text("id")?, text("type")?))
                            })
                            .collect(),
                    };
                    self.meshes.insert(name.to_owned(), def);
                }
            }
        }
    }

    /// The first of `<culture>_<entity>` for each of `cultures` in turn, then
    /// `mammalian_01_<entity>` and `<entity>`, that an `.asset` file defines. For
    /// [`NO_CULTURE`], `<entity>` comes first.
    pub(super) fn entity_name(&self, cultures: &[String], entity: &str) -> Option<String> {
        if cultures.iter().any(|c| c == NO_CULTURE) && self.entities.contains_key(entity) {
            return Some(entity.to_owned());
        }
        let cultures = cultures.iter().map(String::as_str);
        self.drawn_in(cultures.chain([FALLBACK_CULTURE]), entity)
            .map(|culture| cultured(culture, entity))
            .or_else(|| {
                self.entities
                    .contains_key(entity)
                    .then(|| entity.to_owned())
            })
    }

    /// The culture a row nobody owns has to name for its model `entity` to be drawn:
    /// [`FALLBACK_CULTURE`] when it has a `<culture>_<entity>`, else the first of `cultures`
    /// that has one. `None` when `<entity>` itself is defined, which the game draws for no
    /// culture, and when none has one.
    pub(crate) fn unowned_culture<'c>(
        &self,
        cultures: impl Iterator<Item = &'c str>,
        entity: &str,
    ) -> Option<&'c str> {
        if self.entities.contains_key(entity) {
            return None;
        }
        self.drawn_in([FALLBACK_CULTURE].into_iter().chain(cultures), entity)
    }

    /// The first of `cultures` whose `<culture>_<entity>` an `.asset` file defines.
    fn drawn_in<'c>(
        &self,
        mut cultures: impl Iterator<Item = &'c str>,
        entity: &str,
    ) -> Option<&'c str> {
        cultures.find(|culture| self.entities.contains_key(&cultured(culture, entity)))
    }

    /// Whether an `.asset` file defines the entity `name`.
    pub(crate) fn defines(&self, name: &str) -> bool {
        self.entities.contains_key(name)
    }

    /// Whether the entity `name` attaches others.
    pub(crate) fn attaches(&self, name: &str) -> bool {
        self.defined(name).is_some_and(|e| !e.attach.is_empty())
    }

    /// `name` as the last `.asset` file to define it writes it.
    pub(in crate::textures) fn defined(&self, name: &str) -> Option<&Entity> {
        self.entities.get(name)
    }

    /// The `.mesh` file of model `mesh`, relative to a layer root.
    pub(in crate::textures) fn mesh_file(&self, mesh: &str) -> Option<&str> {
        self.meshes.get(mesh).map(|def| def.file.as_str())
    }

    /// The `.anim` file each `.mesh` file that entity `name` draws, itself and through what it
    /// attaches, starts with, by the `.mesh` file; both are relative to a layer root.
    pub(super) fn idles(&self, name: &str) -> BTreeMap<String, String> {
        let mut idles = BTreeMap::new();
        self.gather_idles(name, &mut Vec::new(), &mut idles);
        idles
    }

    fn gather_idles(
        &self,
        name: &str,
        path: &mut Vec<String>,
        idles: &mut BTreeMap<String, String>,
    ) {
        if path.len() > DEPTH || path.iter().any(|p| p == name) {
            return;
        }
        let Some(entity) = self.entity(name, DEPTH) else {
            return;
        };
        let own = || {
            let mesh = self.meshes.get(entity.pdxmesh.as_ref()?)?;
            let id = entity.idle.as_ref()?;
            let (_, animation) = mesh.animations.iter().find(|(own, _)| own == id)?;
            Some((mesh.file.clone(), self.animations.get(animation)?.clone()))
        };
        idles.extend(own());
        path.push(name.to_owned());
        for (_, attached) in &entity.attach {
            self.gather_idles(attached, path, idles);
        }
        path.pop();
    }

    /// Every mesh file `name` draws, itself and through what it attaches, with the steps that
    /// place it; `None` when no `.asset` file defines `name`.
    pub(super) fn resolve(&self, name: &str) -> Option<Vec<Placed>> {
        self.entities.get(name)?;
        let mut placed = Vec::new();
        self.place(name, &[], &mut Vec::new(), &mut placed);
        Some(placed)
    }

    /// An attached entity no `.asset` file defines draws nothing.
    fn place(&self, name: &str, steps: &[Step], path: &mut Vec<String>, placed: &mut Vec<Placed>) {
        if path.len() > DEPTH || path.iter().any(|p| p == name) {
            return;
        }
        let Some(entity) = self.entity(name, DEPTH) else {
            return;
        };
        let mut own = steps.to_vec();
        let scale = entity.scale.as_deref().and_then(number).unwrap_or(1.0);
        own.push(Step::Fixed(Affine::scale(scale)));
        let drawn = entity.pdxmesh.as_ref().and_then(|m| self.meshes.get(m));
        let in_mesh = |def: &MeshDef| Step::Fixed(Affine::scale(def.scale));
        path.push(name.to_owned());
        for (locator, child) in &entity.attach {
            let at = match entity.locators.iter().find(|(n, _)| n == locator) {
                Some((_, t)) => vec![Step::Fixed(*t)],
                None => match drawn {
                    Some(def) => vec![
                        in_mesh(def),
                        Step::Locator {
                            file: def.file.clone(),
                            name: locator.clone(),
                        },
                    ],
                    None if locator == ROOT => Vec::new(),
                    None => continue,
                },
            };
            let mut chain = own.clone();
            chain.extend(at);
            self.place(child, &chain, path, placed);
        }
        path.pop();
        if let Some(def) = drawn {
            let mut settings = entity.settings.clone();
            settings.extend(def.settings.iter().cloned());
            own.push(in_mesh(def));
            placed.push(Placed {
                file: def.file.clone(),
                asset_dir: entity.dir.clone(),
                steps: own,
                settings,
            });
        }
    }

    /// `name`'s definition, with what it leaves out taken from the entity it `clone`s.
    fn entity(&self, name: &str, depth: usize) -> Option<Entity> {
        let own = self.entities.get(name)?;
        let Some(source) = own
            .clone
            .as_deref()
            .filter(|_| depth > 0)
            .and_then(|c| self.entity(c, depth - 1))
        else {
            return Some(own.clone());
        };
        Some(Entity {
            pdxmesh: own.pdxmesh.clone().or(source.pdxmesh),
            clone: None,
            scale: own.scale.clone().or(source.scale),
            locators: or_inherited(&own.locators, &source.locators),
            attach: or_inherited(&own.attach, &source.attach),
            settings: or_inherited(&own.settings, &source.settings),
            idle: own.idle.clone().or(source.idle),
            ..own.clone()
        })
    }

    /// What the `.mesh` file `input` draws with, read by `read` only when that file has not
    /// been read as it is now; `None` when it cannot be read.
    pub(super) fn materials(
        &self,
        input: &Input,
        read: impl FnOnce() -> Result<Arc<MeshFile>, String>,
    ) -> Option<Arc<Materials>> {
        let held = self
            .materials
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(materials) = held.get(input) {
            return Some(Arc::clone(materials));
        }
        drop(held);
        let materials = Arc::new(Materials::of(&*read().ok()?));
        self.materials
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(input.clone(), Arc::clone(&materials));
        Some(materials)
    }

    /// The texture file `name` names for a mesh in `mesh_dir` of an entity in `asset_dir`:
    /// the path as written, beside the mesh, beside the `.asset`, then any file of that name
    /// under `gfx/models`.
    pub(super) fn texture(
        &self,
        layout: &Layout,
        name: &str,
        mesh_dir: &str,
        asset_dir: &str,
    ) -> Option<PathBuf> {
        let name = name.replace('\\', "/");
        if name.is_empty() {
            return None;
        }
        let file = name.rsplit('/').next().unwrap_or(&name);
        [
            name.clone(),
            format!("{mesh_dir}/{file}"),
            format!("{asset_dir}/{file}"),
        ]
        .iter()
        .find_map(|rel| layout.resolve_file(rel))
        .or_else(|| self.textures.get(&file.to_ascii_lowercase()).cloned())
    }
}

/// `own`, or what the cloned entity has when `own` is empty.
fn or_inherited<T: Clone>(own: &[T], source: &[T]) -> Vec<T> {
    if own.is_empty() { source } else { own }.to_vec()
}

/// The entity that draws `entity` in `culture`.
fn cultured(culture: &str, entity: &str) -> String {
    format!("{culture}_{entity}")
}

/// The `.asset`, `.gfx` and `.dds` files under `gfx/models` in the layers of `layout`, each
/// with its folder relative to its layer root, as [`Layout::files_under`] finds them.
fn model_files(layout: &Layout) -> Vec<(String, PathBuf)> {
    layout.files_under(MODELS_DIR, &["asset", "gfx", "dds"])
}

/// Where `locator` sits in `mesh`'s bind pose: one of its locators, moved with its joint when
/// it has one, or a joint of that name.
pub(super) fn locate(mesh: &MeshFile, locator: &str) -> Option<Affine> {
    let joint = |name: &str| {
        mesh.shapes
            .iter()
            .flat_map(|s| &s.joints)
            .find(|j| j.name == name)
            .map(|j| Affine::from_columns(&j.inverse_bind).inverse())
    };
    if let Some(l) = mesh.locators.iter().find(|l| l.name == locator) {
        let own = Affine::from_quaternion(l.rotation, l.position);
        let parent = l.parent.as_deref().and_then(joint);
        return Some(parent.map_or(own, |p| p.then_before(own)));
    }
    joint(locator)
}

/// The animation of the first state named as the entity's `default_state`.
fn idle(entity: &Node, src: &[u8]) -> Option<String> {
    let state = last_scalar(entity, "default_state", src)?;
    entity
        .find_all("state", src)
        .find(|s| last_scalar(s, "name", src) == Some(state))
        .and_then(|s| last_scalar(s, "animation", src))
        .map(str::to_owned)
}

fn settings(node: &Node, vars: &Vars<'_>, src: &[u8]) -> Vec<MeshSettings> {
    node.find_all("meshsettings", src)
        .filter_map(|m| {
            let text = |key: &str| last_scalar(m, key, src).map(str::to_owned);
            Some(MeshSettings {
                shape: text("name")?,
                index: vars
                    .number(m, "index", src)
                    .map_or(0, |i| i.max(0.0) as usize),
                shader: text("shader"),
                diffuse: text("texture_diffuse"),
                normal: text("texture_normal"),
                specular: text("texture_specular"),
            })
        })
        .collect()
}

/// A file's own `@name = value` variables.
struct Vars<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> Vars<'a> {
    fn of(root: &Node, src: &'a [u8]) -> Self {
        Self(
            root.children()
                .iter()
                .filter_map(|n| Some((n.key_str(src)?.strip_prefix('@')?, n.scalar_str(src)?)))
                .collect(),
        )
    }

    /// `text`, or the value of the variable `@<name>` it names.
    fn resolve<'t>(&'t self, text: &'t str) -> Option<&'t str> {
        match text.strip_prefix('@') {
            Some(name) => self.0.get(name).copied(),
            None => Some(text),
        }
    }

    fn value(&self, text: &str) -> Option<f32> {
        number(self.resolve(text)?)
    }

    fn number(&self, node: &Node, key: &str, src: &[u8]) -> Option<f32> {
        self.value(last_scalar(node, key, src)?)
    }

    /// The three numbers of `key = { x y z }`.
    fn triple(&self, node: &Node, key: &str, src: &[u8]) -> Option<[f32; 3]> {
        let block = node.find_all(key, src).last()?;
        let numbers: Vec<f32> = block
            .children()
            .iter()
            .filter_map(|c| self.value(c.scalar_str(src)?))
            .collect();
        match numbers[..] {
            [x, y, z, ..] => Some([x, y, z]),
            _ => None,
        }
    }
}

fn number(text: &str) -> Option<f32> {
    text.trim_end_matches('f').parse().ok()
}
