//! `portrait:<name>[:tex<i>][:clothes<i>][:attach<i>][:px<pixels>]`: a portrait's entity
//! drawn as the game's portrait shaders draw it, its flat cards front on, unlit and blended
//! farthest first, each card's texture chosen by its shader's name, and framed as the game's
//! leader card frames it. A group's first portrait is drawn, and each selector's own `default`
//! unless the key picks another of its textures. It stands as its idle animation starts.
//! Skipped: hue shifts, evolution decals and the animated cards [`super::SKIPPED_SHADERS`] leaves out.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;

use image::RgbaImage;

use super::mesh::Mesh;
use super::pose::{Pose, posed};
use super::raster::Window;
use super::space::{Affine, Vec3};
use super::{Assets, Loaded, Look, ModelJob, NO_CULTURE, PORTRAITS_BAKING, mesh, raster};
use crate::Portraits;
use crate::install::layers::Layout;
use crate::registries::portraits::{CloseUp, Frame};
use crate::textures::{Input, TextureError, encode_png};

/// A portrait's longer side in pixels when its key sets none, twice what the leader page
/// shows it at, and the most a key may set.
const PORTRAIT_PX: u32 = 292;
const MAX_PORTRAIT_PX: u32 = 2048;
/// The mid close-up's scale over the frame's own.
const MID_CLOSE_UP: f32 = 1.0;
/// What the game's upright leader card (`paragon_portrait_container_vertical`) shows of the
/// frame, left, top, right and bottom as shares of its size.
const CARD: [f32; 4] = [0.25, 0.055, 0.75, 1.0];

/// The part of the portrait's plane the leader card shows, in the entity's units.
fn window(frame: &Frame, close_up: &CloseUp) -> Window {
    let [w, h] = frame.size;
    let scale = frame.scale * MID_CLOSE_UP * close_up.scale;
    let origin = [
        w / 2.0 + frame.position[0] + close_up.offset[0],
        h - frame.position[1] + close_up.offset[1],
    ];
    let [left, top, right, bottom] = CARD;
    Window {
        lo: [
            (left * w - origin[0]) / scale,
            (origin[1] - bottom * h) / scale,
        ],
        hi: [
            (right * w - origin[0]) / scale,
            (origin[1] - top * h) / scale,
        ],
    }
}

/// The texture a portrait card is drawn with.
enum Slot {
    /// The portrait's character texture, or the mesh's own when it lists none.
    Character,
    Clothes,
    Attachment,
    Own,
}

/// The texture slot the game's portrait shader `shader` samples.
fn slot(shader: &str) -> Slot {
    match shader.strip_prefix("PdxMeshPortrait") {
        Some(rest) if rest.starts_with("Clothes") => Slot::Clothes,
        Some(rest) if rest.starts_with("Hair") => Slot::Attachment,
        Some(rest) if rest.starts_with("CustomDiffuse") => Slot::Own,
        Some(_) => Slot::Character,
        None => Slot::Own,
    }
}

/// A portrait resolved to its entity and the textures its cards take: what its cache name
/// covers. A texture in no layer is `None`, and the cards that take it are not drawn.
#[derive(Debug)]
pub(in crate::textures) struct PortraitJob {
    model: ModelJob,
    /// The `.anim` file each `.mesh` file starts with. The cards of a mesh without one stay
    /// where it was made.
    idles: BTreeMap<String, Input>,
    character: Option<Input>,
    clothes: Option<Input>,
    attachment: Option<Input>,
    window: Window,
    px: u32,
}

impl Hash for PortraitJob {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.model.hash(state);
        self.idles.hash(state);
        [&self.character, &self.clothes, &self.attachment].hash(state);
        [self.window.lo, self.window.hi]
            .map(|corner| corner.map(f32::to_bits))
            .hash(state);
        self.px.hash(state);
    }
}

impl PortraitJob {
    pub(in crate::textures) fn plan(
        layout: &Layout,
        assets: Arc<Assets>,
        portraits: &Portraits,
        name: &str,
        [texture, clothes, attachment]: [u16; 3],
        px: Option<u32>,
    ) -> Result<Self, TextureError> {
        let missing = || TextureError::NoPortrait(name.to_owned());
        let (drawn, portrait) = portraits.drawn(name).ok_or_else(missing)?;
        let entity = portrait.entity.as_deref().ok_or_else(missing)?;
        let idles = assets
            .idles(entity)
            .into_iter()
            .filter_map(|(mesh, anim)| Some((mesh, Input::resolve(layout, &anim).ok()?)))
            .collect();
        let model = ModelJob::plan(
            layout,
            assets,
            &[NO_CULTURE.to_owned()],
            entity,
            0,
            None,
            None,
        )?;
        let selected = |selector: &Option<String>| {
            portraits
                .selector(selector.as_deref())
                .map_or(&[][..], |s| &s.textures)
        };
        let pick = |what: &'static str, options: &[String], index: u16| {
            chosen(layout, drawn, what, options, index)
        };
        Ok(Self {
            model,
            idles,
            character: pick("character texture", &portrait.character_textures, texture)?,
            clothes: pick(
                "clothes texture",
                selected(&portrait.clothes_selector),
                clothes,
            )?,
            attachment: pick(
                "attachment texture",
                selected(&portrait.attachment_selector),
                attachment,
            )?,
            window: window(&portraits.frame, &portrait.close_up),
            px: px.unwrap_or(PORTRAIT_PX).min(MAX_PORTRAIT_PX),
        })
    }

    /// The portrait as a PNG, baked in a slot no map model waits for.
    pub(in crate::textures) fn encode(&self) -> Result<Vec<u8>, TextureError> {
        let _slot = PORTRAITS_BAKING.take();
        encode_png(&self.render()?)
    }

    pub(in crate::textures) fn render(&self) -> Result<RgbaImage, TextureError> {
        let loaded = self.model.load()?;
        let decode = |input: &Option<Input>| {
            let image = input.as_ref()?.decode().ok()?;
            Some(raster::Map::new(&image))
        };
        let maps = [&self.character, &self.clothes, &self.attachment].map(decode);
        let [character, clothes, attachment] = maps.each_ref().map(Option::as_ref);
        let own_wanted = |look: &Look| match slot(&look.shader) {
            Slot::Own => true,
            Slot::Character => character.is_none(),
            Slot::Clothes | Slot::Attachment => false,
        };
        let mut own: HashMap<&PathBuf, Option<raster::Map>> = HashMap::new();
        for look in loaded
            .iter()
            .flat_map(|p| &p.looks)
            .filter(|l| own_wanted(l))
        {
            if let Some(path) = &look.diffuse {
                own.entry(path).or_insert_with(|| {
                    let image = Input::at(path.clone()).and_then(|i| i.decode()).ok()?;
                    Some(raster::Map::new(&image))
                });
            }
        }
        let own_map = |look: &Look| own.get(look.diffuse.as_ref()?)?.as_ref();
        let cards: Vec<raster::Card<'_>> = loaded
            .iter()
            .flat_map(|part| {
                let pose = self.idles.get(&part.file).and_then(read_pose);
                let moves: Vec<Vec<Affine>> = match pose {
                    Some(pose) => part.mesh.shapes.iter().map(|s| pose.moves(s)).collect(),
                    None => vec![Vec::new(); part.mesh.shapes.len()],
                };
                part.looks.iter().map(move |look| {
                    let mesh = &part.mesh.shapes[look.shape].meshes[look.mesh];
                    let texture = match slot(&look.shader) {
                        Slot::Character => character.or_else(|| own_map(look)),
                        Slot::Clothes => clothes,
                        Slot::Attachment => attachment,
                        Slot::Own => own_map(look),
                    };
                    raster::Card {
                        positions: self.placed(part, mesh, &moves[look.shape]),
                        uvs: &mesh.uvs,
                        triangles: &mesh.triangles,
                        texture,
                    }
                })
            })
            .collect();
        let image = raster::render_portrait(&cards, self.window, self.px);
        if image.pixels().all(|pixel| pixel.0[3] == 0) {
            return Err(TextureError::EmptyModel(self.model.entity.clone()));
        }
        Ok(image)
    }

    /// Where the vertices of `mesh` stand once its shape's joints made `moves`. Those of
    /// `necroid_11_portrait.mesh` are made in the frame but bound to joints far over it, so a
    /// mesh its pose would take out of the frame stays where it was made.
    fn placed(&self, part: &Loaded, mesh: &Mesh, moves: &[Affine]) -> Vec<Vec3> {
        let stand = |vertices: Vec<Vec3>| -> Vec<Vec3> {
            let placed = vertices.into_iter().map(|p| part.transform.apply(p));
            placed.collect()
        };
        let in_frame = |vertices: &[Vec3]| {
            let Window { lo, hi } = self.window;
            (0..2).all(|k| {
                let side = || vertices.iter().map(|p| p[k]);
                let (least, most) = (
                    side().fold(f32::MAX, f32::min),
                    side().fold(f32::MIN, f32::max),
                );
                least <= hi[k] && most >= lo[k]
            })
        };
        let moved = stand(posed(mesh, moves));
        if in_frame(&moved) {
            return moved;
        }
        let made = stand(mesh.positions.clone());
        if in_frame(&made) { made } else { moved }
    }

    /// A job that draws nothing, for a test of cache names.
    #[cfg(test)]
    pub(in crate::textures) fn empty() -> Self {
        Self {
            model: ModelJob::empty(),
            idles: BTreeMap::new(),
            character: None,
            clothes: None,
            attachment: None,
            window: window(&Frame::default(), &CloseUp::default()),
            px: PORTRAIT_PX,
        }
    }
}

fn read_pose(anim: &Input) -> Option<Pose> {
    mesh::read_pose(&fs::read(&anim.path).ok()?).ok()
}

/// The `index`-th of `options` as a file in a layer; `None` when there are no options and the
/// first is asked for, or when the file is in no layer.
fn chosen(
    layout: &Layout,
    portrait: &str,
    what: &'static str,
    options: &[String],
    index: u16,
) -> Result<Option<Input>, TextureError> {
    if options.is_empty() && index == 0 {
        return Ok(None);
    }
    let path = options
        .get(usize::from(index))
        .ok_or_else(|| TextureError::NoPortraitOption {
            portrait: portrait.to_owned(),
            what,
            index,
            count: options.len(),
        })?;
    Ok(Input::resolve(layout, path).ok())
}
