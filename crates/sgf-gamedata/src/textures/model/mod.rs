//! `model:<culture>:<entity>[:yaw<degrees>][:tilt<degrees>][:px<pixels>]`: a megastructure's
//! or starbase's model, its meshes read from their `.mesh` files, turned by the yaw about its
//! up axis and drawn from above at the map's slight tilt, or at the key's own and brighter for a
//! thumbnail, at the size the game draws it or the pixel cap if smaller.
//! The entity is looked up as `<culture>_<entity>`, then `mammalian_01_<entity>`, then
//! `<entity>`; for the culture `none`, what no empire owns, `<entity>` first. Skipped: skinned animation (the bind pose is drawn), particles, specular and
//! environment light, bloom, atmospheres, and additive and scrolling extras such as the Dyson
//! Sphere's rays. A planet the model holds, as the Arc Furnace's, hides what is behind it but
//! is left clear, so the editor's own planet shows through. Which faces are drawn and how a
//! mesh blends follow its shader's name, as [`drawn_as`] reads it.

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use image::RgbaImage;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::layers::is_clear;
use super::planet_disc::SURFACE_MESH;
use super::{Input, TextureError, encode_png};
use crate::GameData;
use crate::install::layers::Layout;
use crate::mod_compatibility::{SHADERS, Shaders};
use assets::{Materials, Placed, ROOT, Step};
use mesh::MeshFile;
use space::{Affine, Vec3};

mod assets;
mod mesh;
mod portrait;
mod pose;
mod raster;
mod space;

pub(crate) use assets::{Assets, MODELS_DIR, NO_CULTURE};
pub(super) use portrait::PortraitJob;

/// Shaders whose meshes are not drawn: collision volumes, glows added over the model, effects
/// drawn by scrolling their texture, such as the Hyper Relay's portal, and planet atmospheres.
const SKIPPED_SHADERS: [&str; 4] = ["Collision", "Additive", "AnimateUV", "Atmosphere"];
/// Where planet textures are: a sphere about the model's origin drawn with one is the planet
/// the model is built round.
const PLANET_TEXTURES: &str = "gfx/models/planets/";
/// How far a sphere's farthest vertex may be from its centre, against its nearest.
const SPHERE_SPREAD: f32 = 1.3;
/// How far a planet's centre may be from the model's origin, as a share of its radius.
const PLANET_OFF_CENTRE: f32 = 0.15;
/// The radius of the [`SURFACE_MESH`] sphere every planet and star model of the game has, in the
/// model's own units, but for a black hole's.
const SHARED_SPHERE: f64 = 4.455;
/// The least and the most width a texture is decoded at, or the nearest mip level to it: the
/// sprite's longer side, within these.
const MIN_TEXTURE_WIDTH: u32 = 512;
const MAX_TEXTURE_WIDTH: u32 = 2048;

/// Where a model sprite goes: its size in save units, and where the model's origin falls in
/// it, as a share of its width and height from the top left.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelPlacement {
    pub width: f64,
    pub height: f64,
    pub anchor_x: f64,
    pub anchor_y: f64,
}

impl ModelPlacement {
    /// The placement of the sprite drawn `by` times as large; the anchor stays.
    pub(crate) fn scaled(self, by: f64) -> Self {
        Self {
            width: self.width * by,
            height: self.height * by,
            ..self
        }
    }
}

/// A model's extent in save units: save x, save y and height above its origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelBounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl ModelBounds {
    pub fn size(&self) -> [f64; 3] {
        std::array::from_fn(|k| self.max[k] - self.min[k])
    }
}

/// A model resolved from its `.asset` and `.gfx` definitions and its `.mesh` files: what its
/// cache name covers.
pub(super) struct ModelJob {
    entity: String,
    /// The turn about model Y, in whole degrees.
    yaw: u16,
    /// The camera's degrees off straight down, when the key sets them.
    tilt: Option<u8>,
    /// The most pixels along the sprite's longer side, when the key caps it.
    px: Option<u32>,
    layout: Layout,
    assets: Arc<Assets>,
    parts: Vec<Part>,
    /// Every texture the drawn meshes are drawn with, those their own materials name included.
    textures: Vec<Input>,
}

/// A mesh file the model draws: where it is placed, the file, and the textures its
/// `meshsettings` name. A file in no layer is `None`, and the part is not drawn.
#[derive(Debug, Hash)]
struct Part {
    placed: Placed,
    input: Option<Input>,
    named: Vec<Option<Input>>,
}

/// A part with its `.mesh` file read, and the meshes of it that are drawn.
struct Loaded {
    /// The `.mesh` file, relative to a layer root.
    file: String,
    transform: Affine,
    mesh: Arc<MeshFile>,
    looks: Vec<Look>,
}

/// One mesh of a part that is drawn, by its shape and its place in the shape, with its maps.
struct Look {
    shape: usize,
    mesh: usize,
    diffuse: Option<PathBuf>,
    normal: Option<PathBuf>,
    specular: Option<PathBuf>,
    /// The maps the mesh's own material names, which settings may have replaced.
    material: [Option<PathBuf>; 3],
    /// Drawn with a texture from [`PLANET_TEXTURES`].
    planet_textured: bool,
    /// The shader it is drawn with.
    shader: String,
    drawn: Drawn,
}

/// How a shader's meshes are drawn.
#[derive(Debug, Clone, Copy)]
struct Drawn {
    blend: raster::Blend,
    /// Both faces of each triangle are drawn.
    double_sided: bool,
    /// The specular map's red marks what takes the empire colour.
    empire_mask: bool,
}

/// The model bakes running across every request: a full-size bake holds a few hundred MB.
static BAKING: Bakes = Bakes::at_most(4);
/// The portrait bakes running, counted apart so the map's models never wait for one.
static PORTRAITS_BAKING: Bakes = Bakes::at_most(2);

/// A count of the bakes running, which [`Bakes::take`] waits on.
struct Bakes {
    most: usize,
    running: Mutex<usize>,
    freed: Condvar,
}

impl Bakes {
    const fn at_most(most: usize) -> Self {
        Self {
            most,
            running: Mutex::new(0),
            freed: Condvar::new(),
        }
    }

    /// A slot to bake in, once fewer than `most` are running; dropping it frees it.
    fn take(&'static self) -> BakeSlot {
        let running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        let mut running = self
            .freed
            .wait_while(running, |running| *running >= self.most)
            .unwrap_or_else(PoisonError::into_inner);
        *running += 1;
        BakeSlot(self)
    }
}

struct BakeSlot(&'static Bakes);

impl Drop for BakeSlot {
    fn drop(&mut self) {
        *self
            .0
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner) -= 1;
        self.0.freed.notify_one();
    }
}

impl Hash for ModelJob {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for layer in &self.layout.layers {
            layer.root.hash(state);
        }
        self.parts.hash(state);
        self.textures.hash(state);
        self.yaw.hash(state);
    }
}

impl fmt::Debug for ModelJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModelJob")
            .field("entity", &self.entity)
            .field("parts", &self.parts)
            .finish_non_exhaustive()
    }
}

impl ModelJob {
    pub(super) fn plan(
        layout: &Layout,
        assets: Arc<Assets>,
        cultures: &[String],
        entity: &str,
        yaw: u16,
        tilt: Option<u8>,
        px: Option<u32>,
    ) -> Result<Self, TextureError> {
        let missing = || TextureError::NoModel(entity.to_owned());
        let name = assets.entity_name(cultures, entity).ok_or_else(missing)?;
        let placed = assets.resolve(&name).ok_or_else(missing)?;
        if placed.is_empty() {
            return Err(TextureError::EmptyModel(entity.to_owned()));
        }
        let parts: Vec<Part> = placed
            .into_iter()
            .map(|placed| {
                let mesh_dir = folder(&placed.file);
                let named = placed
                    .settings
                    .iter()
                    .flat_map(|s| [&s.diffuse, &s.normal, &s.specular])
                    .flatten()
                    .map(|name| {
                        let path = assets.texture(layout, name, mesh_dir, &placed.asset_dir)?;
                        Input::at(path).ok()
                    })
                    .collect();
                Part {
                    input: Input::resolve(layout, &placed.file).ok(),
                    named,
                    placed,
                }
            })
            .collect();
        let mut job = Self {
            entity: entity.to_owned(),
            yaw,
            tilt,
            px,
            layout: layout.clone(),
            assets,
            parts,
            textures: Vec::new(),
        };
        job.textures = job.drawn_textures();
        Ok(job)
    }

    /// Every texture [`Self::looks`] finds for the parts whose mesh file reads.
    fn drawn_textures(&self) -> Vec<Input> {
        self.parts
            .iter()
            .filter_map(|part| {
                let file = &part.placed.file;
                let read = || read_mesh(&self.layout, file);
                Some((part, self.assets.materials(part.input.as_ref()?, read)?))
            })
            .flat_map(|(part, materials)| self.looks(&part.placed, &materials))
            .flat_map(|look| {
                let [diffuse, normal, specular] = look.material;
                [
                    look.diffuse,
                    look.normal,
                    look.specular,
                    diffuse,
                    normal,
                    specular,
                ]
            })
            .flatten()
            .filter_map(|path| Input::at(path).ok())
            .collect()
    }

    /// Each part whose mesh file reads and that draws something, placed. Each `.mesh` file is
    /// read once, however many parts draw it or are placed at its locators. A part that cannot
    /// be read or placed is left out; the model fails only when nothing is left, with the first
    /// file that could not be read, if any.
    fn load(&self) -> Result<Vec<Loaded>, TextureError> {
        let mut read: HashMap<String, Result<Arc<MeshFile>, String>> = HashMap::new();
        let mut mesh = |file: &str| -> Result<Arc<MeshFile>, String> {
            read.entry(file.to_owned())
                .or_insert_with(|| read_mesh(&self.layout, file))
                .clone()
        };
        let mut unread = None;
        let mut loaded = Vec::new();
        'parts: for part in self.parts.iter().filter(|p| p.input.is_some()) {
            let file = part.placed.file.as_str();
            let own = match mesh(file) {
                Ok(own) => own,
                Err(reason) => {
                    unread.get_or_insert(TextureError::Decode {
                        path: PathBuf::from(file),
                        reason,
                    });
                    continue;
                }
            };
            let mut transform = Affine::yaw(f32::from(self.yaw).to_radians());
            for step in &part.placed.steps {
                let at = match step {
                    Step::Fixed(at) => *at,
                    Step::Locator { file, name } => {
                        let found = mesh(file).ok().and_then(|m| assets::locate(&m, name));
                        match found {
                            Some(at) => at,
                            None if name == ROOT => Affine::IDENTITY,
                            None => continue 'parts,
                        }
                    }
                };
                transform = transform.then_before(at);
            }
            let looks = self.looks(&part.placed, &Materials::of(&own));
            if !looks.is_empty() {
                loaded.push(Loaded {
                    file: file.to_owned(),
                    transform,
                    mesh: own,
                    looks,
                });
            }
        }
        if loaded.is_empty() {
            return Err(unread.unwrap_or_else(|| TextureError::EmptyModel(self.entity.clone())));
        }
        Ok(loaded)
    }

    /// The meshes of `mesh` that are drawn, with the maps its settings or its material name.
    fn looks(&self, placed: &Placed, materials: &Materials) -> Vec<Look> {
        let mesh_dir = folder(&placed.file);
        let texture = |name: Option<String>| {
            self.assets
                .texture(&self.layout, &name?, mesh_dir, &placed.asset_dir)
        };
        let mut looks = Vec::new();
        for (s, (shape, meshes)) in materials.0.iter().enumerate() {
            for (m, (material, has_triangles)) in meshes.iter().enumerate() {
                let settings = placed.settings.iter().find(|ms| ms.matches(shape, m));
                let pick = |set: Option<&Option<String>>, own: &str| -> Option<String> {
                    set.cloned()
                        .flatten()
                        .or_else(|| (!own.is_empty()).then(|| own.to_owned()))
                };
                let shader = pick(settings.map(|ms| &ms.shader), &material.shader);
                let Some(drawn) = drawn_as(shader.as_deref().unwrap_or_default()) else {
                    continue;
                };
                if !has_triangles {
                    continue;
                }
                let diffuse = texture(pick(settings.map(|ms| &ms.diffuse), &material.diffuse));
                let normal = texture(pick(settings.map(|ms| &ms.normal), &material.normal));
                let specular = texture(pick(settings.map(|ms| &ms.specular), &material.specular));
                let own = [&material.diffuse, &material.normal, &material.specular]
                    .map(|name| texture(Some(name.clone())));
                let planet_textured = [&diffuse, &normal, &specular]
                    .into_iter()
                    .chain(&own)
                    .flatten()
                    .any(|path| self.is_planet_texture(path));
                looks.push(Look {
                    shape: s,
                    mesh: m,
                    diffuse,
                    normal,
                    specular,
                    material: own,
                    planet_textured,
                    shader: shader.clone().unwrap_or_default(),
                    drawn,
                });
            }
        }
        looks
    }

    /// Whether `path` is under [`PLANET_TEXTURES`] in one of the layers.
    fn is_planet_texture(&self, path: &Path) -> bool {
        self.layout.layers.iter().any(|layer| {
            path.strip_prefix(&layer.root).is_ok_and(|rel| {
                let rel = rel.to_string_lossy().replace('\\', "/");
                rel.to_ascii_lowercase().starts_with(PLANET_TEXTURES)
            })
        })
    }

    fn bounds(&self) -> Result<ModelBounds, TextureError> {
        let (mut min, mut max) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in self.load()?.iter().flat_map(Loaded::positions) {
            let p = space::to_save(p);
            for k in 0..3 {
                min[k] = min[k].min(f64::from(p[k]));
                max[k] = max[k].max(f64::from(p[k]));
            }
        }
        Ok(ModelBounds { min, max })
    }

    /// The sprite and where it goes. One with nothing in it, as a model that is all planet leaves,
    /// is a failed bake, so what asked for it draws something else.
    fn bake(&self) -> Result<(RgbaImage, ModelPlacement), TextureError> {
        let loaded = self.load()?;
        let natural = raster::long_side(loaded.iter().flat_map(Loaded::positions), self.tilt);
        let long_side = self.px.map_or(natural, |px| natural.min(px));
        let texture_width = long_side.clamp(MIN_TEXTURE_WIDTH, MAX_TEXTURE_WIDTH);
        let mut maps: HashMap<&PathBuf, Option<raster::Map>> = HashMap::new();
        for path in loaded
            .iter()
            .flat_map(|p| &p.looks)
            .flat_map(|l| [&l.diffuse, &l.normal, &l.specular].into_iter().flatten())
        {
            maps.entry(path).or_insert_with(|| {
                let image = Input::at(path.clone()).and_then(|i| i.decode_near(texture_width));
                image.ok().map(|i| raster::Map::new(&i))
            });
        }
        let map = |path: &Option<PathBuf>| path.as_ref().and_then(|p| maps.get(p)?.as_ref());
        let surfaces: Vec<raster::Surface<'_>> = loaded
            .iter()
            .flat_map(|part| {
                let mirrored = part.transform.mirrors();
                part.looks.iter().map(move |look| {
                    let mesh = &part.mesh.shapes[look.shape].meshes[look.mesh];
                    let along = |v: &Vec3| normalize_or_zero(part.transform.apply_vector(*v));
                    let positions: Vec<Vec3> = mesh
                        .positions
                        .iter()
                        .map(|p| part.transform.apply(*p))
                        .collect();
                    raster::Surface {
                        depth_only: look.planet_textured && is_planet(&positions),
                        normals: mesh.normals.iter().map(along).collect(),
                        tangents: mesh
                            .tangents
                            .iter()
                            .map(|t| {
                                let [x, y, z] = along(&[t[0], t[1], t[2]]);
                                [x, y, z, t[3]]
                            })
                            .collect(),
                        uvs: &mesh.uvs,
                        triangles: &mesh.triangles,
                        diffuse: map(&look.diffuse),
                        normal_map: map(&look.normal),
                        specular: map(&look.specular),
                        blend: look.drawn.blend,
                        double_sided: look.drawn.double_sided,
                        empire_mask: look.drawn.empire_mask,
                        mirrored,
                        positions,
                    }
                })
            })
            .collect();
        raster::render(&surfaces, long_side, self.tilt)
            .filter(|(image, _)| !is_clear(image))
            .ok_or_else(|| TextureError::EmptyModel(self.entity.clone()))
    }

    pub(super) fn render(&self) -> Result<RgbaImage, TextureError> {
        self.bake().map(|(image, _)| image)
    }

    /// The baked sprite as a PNG that holds its placement.
    pub(super) fn encode(&self) -> Result<Vec<u8>, TextureError> {
        let _slot = BAKING.take();
        let (image, placement) = self.bake()?;
        Ok(with_placement(encode_png(&image)?, &placement))
    }

    /// A job that draws nothing, for a test of cache names.
    #[cfg(test)]
    pub(super) fn empty() -> Self {
        Self {
            entity: String::new(),
            yaw: 0,
            tilt: None,
            px: None,
            layout: Layout::default(),
            assets: Arc::default(),
            parts: Vec::new(),
            textures: Vec::new(),
        }
    }
}

/// How meshes drawn with `shader` are drawn; `None` for a shader whose meshes are not drawn,
/// by the shader tables of [`crate::mod_compatibility`].
fn drawn_as(shader: &str) -> Option<Drawn> {
    if SKIPPED_SHADERS.iter().any(|k| shader.contains(k)) {
        return None;
    }
    let named = |table: fn(&Shaders) -> &'static [&'static str]| {
        SHADERS
            .iter()
            .flat_map(|shaders| table(shaders))
            .any(|k| k.eq_ignore_ascii_case(shader))
    };
    let blend = if named(|s| s.alpha_blended) {
        raster::Blend::Alpha
    } else if named(|s| s.added) {
        raster::Blend::Added
    } else if named(|s| s.alpha_tested) {
        raster::Blend::AlphaTested
    } else {
        raster::Blend::Opaque
    };
    Some(Drawn {
        blend,
        double_sided: named(|s| s.double_sided),
        empire_mask: !named(|s| s.unmasked),
    })
}

/// Whether one of the tables [`drawn_as`] reads names `shader`.
fn tabled(shader: &str) -> bool {
    SHADERS
        .iter()
        .flat_map(|s| {
            [
                s.alpha_blended,
                s.added,
                s.alpha_tested,
                s.unmasked,
                s.double_sided,
            ]
        })
        .flatten()
        .any(|k| k.eq_ignore_ascii_case(shader))
}

fn folder(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn read_mesh(layout: &Layout, file: &str) -> Result<Arc<MeshFile>, String> {
    let path = layout
        .resolve_file(file)
        .ok_or_else(|| "not in any layer".to_owned())?;
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    mesh::read(&bytes).map(Arc::new)
}

/// Whether `positions` make a sphere about the model's origin.
fn is_planet(positions: &[Vec3]) -> bool {
    if positions.is_empty() {
        return false;
    }
    let count = positions.len() as f32;
    let centre: Vec3 = std::array::from_fn(|k| positions.iter().map(|p| p[k]).sum::<f32>() / count);
    let distance = |a: Vec3, b: Vec3| {
        let d: Vec3 = std::array::from_fn(|k| a[k] - b[k]);
        space::dot(d, d).sqrt()
    };
    let (mut near, mut far) = (f32::MAX, 0.0f32);
    for p in positions {
        let r = distance(*p, centre);
        near = near.min(r);
        far = far.max(r);
    }
    near > 0.0
        && far <= near * SPHERE_SPREAD
        && distance(centre, [0.0; 3]) <= near * PLANET_OFF_CENTRE
}

/// Half of how far `positions` reach from side to side, which is a sphere's radius.
fn half_width(positions: &[Vec3]) -> f32 {
    let across = positions.iter().map(|p| p[0]);
    let (min, max) = across.fold((f32::MAX, f32::MIN), |(min, max), x| {
        (min.min(x), max.max(x))
    });
    (max - min) / 2.0
}

fn normalize_or_zero(v: Vec3) -> Vec3 {
    let len = space::dot(v, v).sqrt();
    if len > 1e-9 { v.map(|c| c / len) } else { v }
}

impl Loaded {
    fn positions(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.looks.iter().flat_map(move |look| {
            let mesh = &self.mesh.shapes[look.shape].meshes[look.mesh];
            mesh.positions.iter().map(|p| self.transform.apply(*p))
        })
    }
}

/// The keyword of the PNG text chunk a model sprite's placement is kept in.
const PLACEMENT_CHUNK: &[u8] = b"sgf-model-placement";
/// The PNG signature and its IHDR chunk, which every PNG opens with.
const PNG_HEAD: usize = 8 + 25;

/// `png` with `placement` in a text chunk after its header, so a cached sprite keeps it.
fn with_placement(png: Vec<u8>, placement: &ModelPlacement) -> Vec<u8> {
    let ModelPlacement {
        width,
        height,
        anchor_x,
        anchor_y,
    } = placement;
    let mut body = b"tEXt".to_vec();
    body.extend(PLACEMENT_CHUNK);
    body.push(0);
    body.extend(format!("{width} {height} {anchor_x} {anchor_y}").bytes());
    let mut out = png[..PNG_HEAD.min(png.len())].to_vec();
    out.extend(u32::try_from(body.len() - 4).unwrap_or(0).to_be_bytes());
    out.extend(&body);
    out.extend(crc32(&body).to_be_bytes());
    out.extend(png.get(PNG_HEAD..).unwrap_or_default());
    out
}

/// The placement a model sprite's PNG holds; `None` for any other PNG.
pub(super) fn placement(png: &[u8]) -> Option<ModelPlacement> {
    let mut at = 8;
    while let Some(len) = png.get(at..at + 4) {
        let len = u32::from_be_bytes(len.try_into().ok()?) as usize;
        let kind = png.get(at + 4..at + 8)?;
        let data = png.get(at + 8..(at + 8).checked_add(len)?)?;
        if kind == b"IDAT" {
            return None;
        }
        let text = data
            .strip_prefix(PLACEMENT_CHUNK)
            .and_then(|d| d.strip_prefix(b"\0"));
        if let (b"tEXt", Some(text)) = (kind, text) {
            let numbers: Vec<f64> = std::str::from_utf8(text)
                .ok()?
                .split(' ')
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?;
            let [width, height, anchor_x, anchor_y] = numbers[..] else {
                return None;
            };
            return Some(ModelPlacement {
                width,
                height,
                anchor_x,
                anchor_y,
            });
        }
        at += 12 + len;
    }
    None
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

impl GameData {
    /// The extent of the model a `model:` texture key names, in save units; it reads the
    /// model's `.mesh` files but bakes nothing.
    pub fn model_bounds(&self, key: &str) -> Result<ModelBounds, TextureError> {
        let ModelBounds { min, max } = self.model_job(key)?.bounds()?;
        let scale = |p: [f64; 3]| p.map(|c| c * self.drawing.border.body_scale);
        Ok(ModelBounds {
            min: scale(min),
            max: scale(max),
        })
    }

    /// How many times as large as the sphere the game's planets and stars share the model `name`
    /// draws its own sphere, its scale with it: a black hole's. `None` for a model with the shared
    /// sphere, or with none.
    pub(crate) fn own_sphere_scale(&self, name: &str) -> Option<f64> {
        let key = super::TextureKey::bare_model(name)?.to_string();
        let loaded = self.model_job(&key).ok()?.load().ok()?;
        let shared = |part: &Loaded, look: &Look| part.mesh.shapes[look.shape].name == SURFACE_MESH;
        if loaded.iter().any(|p| p.looks.iter().any(|l| shared(p, l))) {
            return None;
        }
        let spheres = loaded.iter().flat_map(|part| {
            part.looks.iter().filter_map(|look| {
                let mesh = &part.mesh.shapes[look.shape].meshes[look.mesh];
                let positions = mesh.positions.iter().map(|p| part.transform.apply(*p));
                let positions: Vec<Vec3> = positions.collect();
                is_planet(&positions).then(|| half_width(&positions))
            })
        });
        let radius = spheres.max_by(f32::total_cmp)?;
        Some(f64::from(radius) / SHARED_SPHERE)
    }

    /// The shaders the drawn meshes of the model a `model:` texture key names are drawn with
    /// that no table of [`drawn_as`] names, so they are drawn opaque. It reads the model's
    /// `.mesh` files but bakes nothing.
    pub(crate) fn untabled_shaders(&self, key: &str) -> Result<BTreeSet<String>, TextureError> {
        let loaded = self.model_job(key)?.load()?;
        Ok(loaded
            .iter()
            .flat_map(|part| &part.looks)
            .map(|look| look.shader.clone())
            .filter(|shader| !shader.is_empty() && !tabled(shader))
            .collect())
    }

    /// The `model:` key of `entity` drawn bare, as no empire owns it, when its meshes read and
    /// hold something to draw; `None` otherwise. It reads the `.mesh` files but bakes nothing.
    pub(crate) fn bare_model_key(&self, entity: &str) -> Option<String> {
        let key = super::TextureKey::bare_model(entity)?.to_string();
        self.model_bounds(&key).is_ok().then_some(key)
    }

    fn model_job(&self, key: &str) -> Result<ModelJob, TextureError> {
        let super::TextureKey::Model {
            culture,
            entity,
            yaw,
            tilt,
            px,
        } = key.parse()?
        else {
            return Err(TextureError::BadKey(key.to_owned()));
        };
        ModelJob::plan(
            &self.layout,
            Arc::clone(&self.drawing.models),
            &self.structures.graphical_cultures.chain(&culture),
            &entity,
            yaw,
            tilt,
            px,
        )
    }
}
