//! How a texture key's names are looked up in the install: sprites, flag colours and planet
//! classes.

use std::collections::{BTreeSet, HashSet};

use std::sync::Arc;

use super::{
    Assets, StarAtmosphere, TextureError, TextureView, Textures, Worlds, planet_disc, star_disc,
};
use crate::GameData;
use crate::Portraits;
use crate::registries::gfx::Sprites;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::traits::IconLayer;

/// A flag colour by its `flags/colors.txt` name.
pub(crate) type ColourLookup<'a> = &'a dyn Fn(&str) -> Option<[u8; 3]>;

/// The surface map, relative to a layer root, of a planet class that is drawn as a disc:
/// neither a star nor an asteroid. With a number, that of its model of that number.
pub(crate) type SurfaceLookup<'a> = &'a dyn Fn(&str, Option<u16>) -> Option<String>;

/// A planet class's atmosphere.
pub(crate) type HazeLookup<'a> = &'a dyn Fn(&str) -> Option<StarAtmosphere>;

/// What a star planet class's disc is baked from.
#[derive(Debug, Clone, PartialEq)]
pub struct StarBody {
    /// Its entity's own surface map, relative to a layer root.
    pub surface: Option<String>,
    /// The `class` its star class lights it as, which names its `gfx/worldgfx` settings.
    pub lighting: Option<String>,
    pub atmosphere: Option<StarAtmosphere>,
}

/// The map of the pieces, relative to a layer root, of a planet class whose model is a planet
/// broken into pieces.
pub(crate) type PiecesLookup<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The surface map, relative to a layer root, of a planet model by its entity name.
pub(crate) type ModelLookup<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The star planet classes by key.
pub(crate) type StarLookup<'a> = &'a dyn Fn(&str) -> Option<StarBody>;

/// A graphical culture, then the cultures its models fall back to, in order.
pub(crate) type CultureLookup<'a> = &'a dyn Fn(&str) -> Vec<String>;

/// The install's `gfx/worldgfx` settings, read the first time a star disc asks for them.
pub(crate) type WorldsLookup<'a> = &'a dyn Fn() -> &'a Worlds;

/// The layers of a leader's or a species' trait's icon, by the trait's key.
pub(crate) type TraitLookup<'a> = &'a dyn Fn(&str) -> Option<&'a [IconLayer]>;

/// How a key's names are looked up in the install.
pub(crate) struct Lookups<'a> {
    pub sprites: &'a Sprites,
    pub colour: ColourLookup<'a>,
    pub planet_surface: SurfaceLookup<'a>,
    pub planet_haze: HazeLookup<'a>,
    pub planet_pieces: PiecesLookup<'a>,
    pub model_surface: ModelLookup<'a>,
    pub star_body: StarLookup<'a>,
    pub cultures: CultureLookup<'a>,
    pub models: &'a Arc<Assets>,
    pub worlds: WorldsLookup<'a>,
    pub leader_trait: TraitLookup<'a>,
    pub portraits: &'a Portraits,
}

impl GameData {
    /// `key` decoded through this install's sprites, flag colours and planet classes, a model
    /// sprite placed at this install's size.
    pub fn texture(&self, textures: &Textures, key: &str) -> TextureView {
        let mut view = self.with_lookups(|lookups| textures.load(&self.layout, lookups, key));
        view.model = view.model.map(|m| m.scaled(self.drawing.border.body_scale));
        view
    }

    /// Each of `keys` as [`Self::texture`] makes it, in order, the keys shared among the cores.
    pub fn textures(&self, textures: &Textures, keys: &[String]) -> Vec<TextureView> {
        crate::report::on_every_core(keys, |key| self.texture(textures, key))
    }

    pub fn texture_png(&self, textures: &Textures, key: &str) -> Result<Vec<u8>, TextureError> {
        self.with_lookups(|lookups| textures.png(&self.layout, lookups, key))
    }

    /// This install's own lookups, built once and handed to `use_lookups`.
    fn with_lookups<T>(&self, use_lookups: impl FnOnce(&Lookups<'_>) -> T) -> T {
        let colour = |name: &str| self.empires.colors.entries.get(name).map(|c| c.flag);
        let surface = |class: &str, model| self.planet_surface(class, model);
        let haze = |class: &str| {
            self.bodies
                .planet_classes
                .get(class)?
                .atmosphere
                .map(Into::into)
        };
        let pieces = |class: &str| self.planet_pieces(class);
        let model = |entity: &str| self.entity_surface(entity);
        let star = |class: &str| self.star_disc_inputs(class);
        let cultures = |culture: &str| self.structures.graphical_cultures.chain(culture);
        use_lookups(&Lookups {
            sprites: &self.drawing.sprites,
            colour: &colour,
            planet_surface: &surface,
            planet_haze: &haze,
            planet_pieces: &pieces,
            model_surface: &model,
            star_body: &star,
            cultures: &cultures,
            models: &self.drawing.models,
            worlds: &|| self.worlds(),
            leader_trait: &|key| {
                let leaders = self
                    .leaders
                    .leader_traits
                    .get(key)
                    .map(|def| def.icon.as_slice());
                leaders.or_else(|| Some(self.empires.species_traits.get(key)?.icon.as_slice()))
            },
            portraits: &self.empires.portraits,
        })
    }

    /// The install's `gfx/worldgfx` settings, read once for these registries.
    pub(crate) fn worlds(&self) -> &Worlds {
        self.drawing
            .worlds
            .get_or_init(|| star_disc::worlds(&self.layout))
    }

    fn star_disc_inputs(&self, class: &str) -> Option<StarBody> {
        let def = self.bodies.planet_classes.get(class).filter(|c| c.star)?;
        Some(StarBody {
            surface: def.entity.as_deref().and_then(|e| self.entity_surface(e)),
            lighting: self.star_lighting(class),
            atmosphere: def.atmosphere.map(Into::into),
        })
    }

    /// The class a star body of `class` is lit as: as the single star of its own star class,
    /// else as a member of the first system that names it.
    fn star_lighting(&self, class: &str) -> Option<String> {
        let lit_as = |sc: &crate::StarClass| {
            sc.planets
                .iter()
                .find(|p| p.key == class)
                .map(|p| p.lighting.clone())
        };
        let classes = || self.bodies.star_classes.iter();
        classes()
            .filter(|sc| sc.planets.len() == 1)
            .find_map(lit_as)
            .or_else(|| classes().find_map(lit_as))
    }

    fn planet_surface(&self, class: &str, model: Option<u16>) -> Option<String> {
        let entity = self.planet_entity(class)?;
        let Some(n) = model else {
            return self.entity_surface(entity);
        };
        planet_disc::numbered_diffuse(&self.layout, &self.drawing.models, entity, n.into())
    }

    fn planet_pieces(&self, class: &str) -> Option<String> {
        let entity = self.planet_entity(class)?;
        match planet_disc::surface(&self.layout, &self.drawing.models, entity) {
            planet_disc::Surface::Pieces(rel) => Some(rel),
            _ => None,
        }
    }

    /// The model family of `class`, when it is neither a star nor an asteroid.
    fn planet_entity(&self, class: &str) -> Option<&str> {
        self.bodies
            .planet_classes
            .get(class)
            .filter(|c| !c.star && !c.asteroid)?
            .entity
            .as_deref()
    }

    pub(crate) fn models(&self) -> &Assets {
        &self.drawing.models
    }

    /// How many models the install numbers for a planet of `class`; 0 when it names none.
    pub(crate) fn class_models(&self, class: &str) -> u32 {
        self.bodies
            .planet_classes
            .get(class)
            .and_then(|c| c.entity.as_deref())
            .map_or(0, |entity| {
                planet_disc::model_count(&self.drawing.models, entity)
            })
    }

    /// The model a star of `class` is drawn from, where it adds other things to the star's own
    /// surface, as a black hole's, a pulsar's and a neutron star's do. Those show on a star of
    /// another class given the model. `None` for any other class.
    pub(crate) fn star_model(&self, class: &PlanetClassDef) -> Option<String> {
        let entity = class
            .entity
            .as_deref()
            .filter(|_| class.star && class.star_gfx)?;
        let models = planet_disc::numbered_models(&self.drawing.models, entity);
        models
            .into_iter()
            .find(|model| self.drawing.models.attaches(model))
    }

    /// The models a star not drawn as a planet doesn't show: those the install gives planets, and
    /// those of a star drawn from a surface map as a planet is.
    pub(crate) fn models_hiding_stars(&self) -> HashSet<String> {
        let offered = self.planet_model_choices().into_iter();
        let mut hiding: HashSet<String> = offered
            .filter(|choice| choice.star.is_none())
            .map(|choice| choice.entity)
            .collect();
        for class in self.bodies.planet_classes.iter() {
            let Some(entity) = class.entity.as_deref() else {
                continue;
            };
            let planet = match class.star {
                true => class.draws_as_planet() && self.entity_surface(entity).is_some(),
                false => !(class.asteroid || class.artificial || class.hidden_model),
            };
            if planet {
                hiding.extend(planet_disc::numbered_models(&self.drawing.models, entity));
            }
        }
        hiding
    }

    fn entity_surface(&self, entity: &str) -> Option<String> {
        planet_disc::diffuse(&self.layout, &self.drawing.models, entity)
    }

    /// Whether a planet of `class` is drawn from its icon alone: neither a star nor an
    /// asteroid, and its entity's model read and found to have no planet surface, as a
    /// habitat's or a ring world's.
    pub(crate) fn flat_art(&self, class: &str) -> bool {
        self.drawing
            .flat_art
            .get_or_init(|| self.classes_whose_surface(|s| *s == planet_disc::Surface::Flat))
            .contains(class)
    }

    /// Whether a planet of `class` is drawn broken apart: its entity's model is a planet in
    /// pieces, as the shattered world's.
    pub(crate) fn shattered(&self, class: &str) -> bool {
        self.drawing
            .shattered
            .get_or_init(|| {
                self.classes_whose_surface(|s| matches!(s, planet_disc::Surface::Pieces(_)))
            })
            .contains(class)
    }

    /// The planet classes, neither stars nor asteroids, whose entity's model has a surface
    /// `wanted` accepts.
    fn classes_whose_surface(
        &self,
        wanted: impl Fn(&planet_disc::Surface) -> bool,
    ) -> BTreeSet<String> {
        self.bodies
            .planet_classes
            .iter()
            .filter(|c| !c.star && !c.asteroid)
            .filter(|c| {
                c.entity.as_deref().is_some_and(|e| {
                    wanted(&planet_disc::surface(&self.layout, &self.drawing.models, e))
                })
            })
            .map(|c| c.key.clone())
            .collect()
    }
}
