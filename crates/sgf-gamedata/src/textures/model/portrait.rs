//! `portrait:<name>[:tex<i>][:clothes<i>][:attach<i>][:px<pixels>]`: a portrait's entity
//! drawn as the game's portrait shaders draw it, its flat cards front on, unlit and blended
//! farthest first, each card's texture chosen by its shader's name. A group's first portrait
//! is drawn, and each selector's own `default` unless the key picks another of its textures.
//! Skipped: animation (the bind pose is drawn), the selectors' triggers, hue shifts,
//! evolution decals, the animated cards [`super::SKIPPED_SHADERS`] leaves out, and the game's
//! portrait frame: the image is cropped to the cards.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use image::RgbaImage;

use super::{Assets, Look, ModelJob, NO_CULTURE, raster};
use crate::install::layers::Layout;
use crate::textures::portraits;
use crate::textures::{Input, TextureError};

/// A portrait's longer side in pixels when its key sets none, and the most a key may set.
const PORTRAIT_PX: u32 = 512;
const MAX_PORTRAIT_PX: u32 = 2048;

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
#[derive(Debug, Hash)]
pub(in crate::textures) struct PortraitJob {
    model: ModelJob,
    character: Option<Input>,
    clothes: Option<Input>,
    attachment: Option<Input>,
    px: u32,
}

impl PortraitJob {
    pub(in crate::textures) fn plan(
        layout: &Layout,
        assets: Arc<Assets>,
        name: &str,
        [texture, clothes, attachment]: [u16; 3],
        px: Option<u32>,
    ) -> Result<Self, TextureError> {
        let missing = || TextureError::NoPortrait(name.to_owned());
        let (drawn, portrait) = portraits::find(layout, name).ok_or_else(missing)?;
        let entity = portrait.entity.as_deref().ok_or_else(missing)?;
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
            selector
                .as_deref()
                .map(|s| portraits::selector_options(layout, s))
                .unwrap_or_default()
        };
        let pick = |what: &'static str, options: &[String], index: u16| {
            chosen(layout, &drawn, what, options, index)
        };
        Ok(Self {
            model,
            character: pick("character texture", &portrait.character_textures, texture)?,
            clothes: pick(
                "clothes texture",
                &selected(&portrait.clothes_selector),
                clothes,
            )?,
            attachment: pick(
                "attachment texture",
                &selected(&portrait.attachment_selector),
                attachment,
            )?,
            px: px.unwrap_or(PORTRAIT_PX).min(MAX_PORTRAIT_PX),
        })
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
                part.looks.iter().map(move |look| {
                    let mesh = &part.mesh.shapes[look.shape].meshes[look.mesh];
                    let texture = match slot(&look.shader) {
                        Slot::Character => character.or_else(|| own_map(look)),
                        Slot::Clothes => clothes,
                        Slot::Attachment => attachment,
                        Slot::Own => own_map(look),
                    };
                    raster::Card {
                        positions: mesh
                            .positions
                            .iter()
                            .map(|p| part.transform.apply(*p))
                            .collect(),
                        uvs: &mesh.uvs,
                        triangles: &mesh.triangles,
                        texture,
                    }
                })
            })
            .collect();
        raster::render_portrait(&cards, self.px)
            .ok_or_else(|| TextureError::EmptyModel(self.model.entity.clone()))
    }

    /// A job that draws nothing, for a test of cache names.
    #[cfg(test)]
    pub(in crate::textures) fn empty() -> Self {
        Self {
            model: ModelJob::empty(),
            character: None,
            clothes: None,
            attachment: None,
            px: PORTRAIT_PX,
        }
    }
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
