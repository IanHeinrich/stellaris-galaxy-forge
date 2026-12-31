//! `common/planet_classes`: what a `planets.planet_class` (or one of a
//! `galactic_object.star_class`'s `planet_keys`) looks like, whether it
//! can be colonised, and where and how large a random draw spawns it.

use std::collections::HashSet;
use std::path::PathBuf;

use sgf_core::ops::{ClassChange, StructureWorld};

use crate::GameData;
use crate::install::layers::VANILLA;
use crate::install::script::{Def, Range};
use crate::registries::colors;
use crate::registries::planet_lists::PlanetLists;
use crate::registries::registry::{FromDef, Registry};
use crate::scripts::index::ClassUses;

pub type PlanetClasses = Registry<PlanetClassDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct PlanetClassDef {
    pub key: String,
    /// The file the winning definition was read from.
    pub source: PathBuf,
    pub icon: Option<String>,
    /// The 76×76 `GFX_` sprite, beside `icon`'s 38×38 one.
    pub icon_large: Option<String>,
    /// The model name in `gfx/models/planets/*.asset`, without its `_01_entity` suffix.
    pub entity: Option<String>,
    /// `picture`: the landscape a planet of it shows, when not the one of its own key.
    pub picture: Option<String>,
    /// `entity_scale`, which with its `planet_size` and its model's `scale` sets how large the
    /// game draws it.
    pub entity_scale: Option<f64>,
    /// `fixed_entity_scale = yes`, as a ring world segment or a habitat has.
    pub fixed_entity_scale: bool,
    /// `atmosphere_color`, `atmosphere_intensity` and `atmosphere_width`, written together or
    /// not at all.
    pub atmosphere: Option<Atmosphere>,
    pub colonizable: bool,
    /// `initial = yes`: an empire can start on it.
    pub initial: bool,
    pub star: bool,
    /// `asteroid = yes`: named outside the planet numbering and never given moons.
    pub asteroid: bool,
    /// `ringworld = yes`: a ring world segment.
    pub ringworld: bool,
    /// `habitat = yes`: an orbital habitat.
    pub habitat: bool,
    /// `is_artificial_planet = yes`: built rather than formed, as a habitat, a ring world,
    /// an ark or a cosmogenesis world is.
    pub artificial: bool,
    /// `astral_scar = yes`.
    pub astral_scar: bool,
    /// `district_set`, the districts a colony of it builds: `standard` for most.
    pub district_set: Option<String>,
    /// `star_gfx = no`: this class is not drawn with the star shader (vanilla: `pc_t_star`,
    /// `pc_rift_star`, `pc_protostar`). Meaningless off a star class.
    pub star_gfx: bool,
    /// `astral_rift_gfx = yes`: a star class with a drawing of its own in place of the star
    /// shader (vanilla: `pc_rift_star`).
    pub astral_rift_gfx: bool,
    /// Whether a random draw may make it a moon; `can_be_moon = no` says it may not.
    pub can_be_moon: bool,
    /// Whether the game draws a line along a body's orbit; `orbit_lines = no` says it does
    /// not, as for a habitat or a ring world segment. A star draws none whatever it says,
    /// which is why Stewart's Resolve gives its stars independent lines.
    pub orbit_lines: bool,
    pub climate: Option<String>,
    /// The weight a random planet draws this class with; `0` when the definition omits it.
    pub spawn_odds: f64,
    /// How far from the star a random draw may place it, `min_distance_from_sun` to
    /// `max_distance_from_sun`; `None` unless both are written.
    pub distance_from_sun: Option<Range>,
    pub planet_size: Option<Range>,
    pub moon_size: Option<Range>,
    /// The chance, 0 to 1, that a random draw gives it a ring.
    pub chance_of_ring: f64,
    pub extra_orbit_size: f64,
    pub extra_planet_count: f64,
    /// Only ever a planet's look: a random draw never rolls it, a `set_planet_entity`'s
    /// `picture` names it, and no script, initializer or planet list makes a planet one.
    pub look_only: bool,
    /// Its model draws nothing: its entity has no mesh, attachment or effect.
    pub hidden_model: bool,
}

/// `atmosphere_color`, `atmosphere_intensity` and `atmosphere_width`, written as a set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Atmosphere {
    pub colour: [u8; 3],
    pub intensity: f64,
    pub width: f64,
}

impl PlanetClassDef {
    /// Which planets may be given this class, or have it taken: none for a star, the astral
    /// scar, a look-only class, one whose model draws nothing and anything built that no colony
    /// settles; a built world of the same shape for a habitat, a ring world and anything else
    /// built that one does, by [`PlanetClasses::change`]; any for a class colonised with the
    /// standard district set; else only a planet with no colony.
    pub fn change(&self) -> ClassChange {
        let built = self.habitat || self.ringworld || self.artificial;
        let fixed = self.star || self.astral_scar || self.look_only || self.hidden_model;
        if built && self.colonizable && !fixed {
            ClassChange::Structure(StructureWorld {
                district_set: self.district_set.clone(),
                model: self.entity.clone(),
            })
        } else if fixed || built {
            ClassChange::Never
        } else if self.colonizable && self.district_set.as_deref() == Some("standard") {
            ClassChange::Any
        } else {
            ClassChange::Uncolonised
        }
    }

    /// Whether it is a star drawn as a planet is, as a brown dwarf is: neither with the star
    /// shader nor with a drawing of its own.
    pub fn draws_as_planet(&self) -> bool {
        self.star && !self.star_gfx && !self.astral_rift_gfx
    }

    /// Whether a random body can be drawn as this class: not a star, an asteroid, an
    /// artificial planet, a look-only class or one whose model draws nothing, and with a
    /// distance from the star it spawns at.
    pub fn can_be_drawn(&self) -> bool {
        !self.star
            && !self.asteroid
            && !self.artificial
            && !self.look_only
            && !self.hidden_model
            && self.distance_from_sun.is_some()
    }
}

impl PlanetClasses {
    /// [`PlanetClassDef::change`], but for the district set of a built world that ordinary
    /// planets build from too: that says nothing of its shape, so it is left out.
    pub fn change(&self, class: &PlanetClassDef) -> ClassChange {
        let mut change = class.change();
        if let ClassChange::Structure(world) = &mut change {
            let ordinary = |other: &PlanetClassDef| {
                other.district_set == world.district_set
                    && matches!(other.change(), ClassChange::Any | ClassChange::Uncolonised)
            };
            if self.iter().any(ordinary) {
                world.district_set = None;
            }
        }
        change
    }

    /// The classes a random body can be drawn as, colonisable or not when `colonizable` says.
    pub fn drawable(&self, colonizable: Option<bool>) -> impl Iterator<Item = &PlanetClassDef> {
        self.iter().filter(move |c| {
            c.can_be_drawn() && colonizable.is_none_or(|wanted| c.colonizable == wanted)
        })
    }

    /// These classes, each marked look-only from what `uses` says the scripts do with it and
    /// whether `lists` holds it, and hidden-model where `draws_nothing` says so of its entity.
    pub(crate) fn marked(
        &self,
        uses: &ClassUses,
        lists: &PlanetLists,
        draws_nothing: impl Fn(&str) -> bool,
    ) -> Self {
        let listed: HashSet<&str> = lists.values().flatten().map(String::as_str).collect();
        self.iter()
            .map(|class| {
                let key = class.key.as_str();
                let look_only = class.spawn_odds == 0.0
                    && uses.pictures.contains(key)
                    && !uses.places(key)
                    && !listed.contains(key);
                let hidden_model = class.entity.as_deref().is_some_and(&draws_nothing);
                let class = PlanetClassDef {
                    look_only,
                    hidden_model,
                    ..class.clone()
                };
                (class.key.clone(), class)
            })
            .collect()
    }
}

impl GameData {
    /// The mod planet class `class` comes from, by its name, when this install knows it;
    /// `None` for the base game.
    pub fn planet_class_source(&self, class: &str) -> Option<String> {
        let def = self.bodies.planet_classes.get(class)?;
        let (layer, _) = self.layout.layer_of(&def.source)?;
        (layer.name != VANILLA).then(|| layer.name.clone())
    }
}

impl FromDef for PlanetClassDef {
    const DIR: &'static str = "common/planet_classes";

    /// The planet lists beside the classes (`random_list = { name = rl_… planets = { … } }`).
    fn skip(def: &Def) -> bool {
        def.node.find("planets", &def.src).is_some()
    }

    fn read(key: String, def: &Def) -> Self {
        let distance = |key: &str| def.number(key);
        let atmosphere = colors::read_rgb(&def.node, "atmosphere_color", &def.src)
            .zip(def.number("atmosphere_intensity"))
            .zip(def.number("atmosphere_width"))
            .map(|((colour, intensity), width)| Atmosphere {
                colour,
                intensity,
                width,
            });
        Self {
            icon: def.scalar("icon").map(str::to_owned),
            icon_large: def.scalar("icon_large").map(str::to_owned),
            entity: def.scalar("entity").map(str::to_owned),
            picture: def.scalar("picture").map(str::to_owned),
            entity_scale: def.number("entity_scale"),
            fixed_entity_scale: def.flag("fixed_entity_scale"),
            atmosphere,
            colonizable: def.flag("colonizable"),
            initial: def.flag("initial"),
            star: def.flag("star"),
            asteroid: def.flag("asteroid"),
            ringworld: def.flag("ringworld"),
            habitat: def.flag("habitat"),
            artificial: def.flag("is_artificial_planet"),
            astral_scar: def.flag("astral_scar"),
            district_set: def.scalar("district_set").map(str::to_owned),
            star_gfx: def.scalar("star_gfx") != Some("no"),
            astral_rift_gfx: def.flag("astral_rift_gfx"),
            can_be_moon: def.scalar("can_be_moon") != Some("no"),
            orbit_lines: !def.flag("star") && def.scalar("orbit_lines") != Some("no"),
            climate: def.scalar("climate").map(str::to_owned),
            spawn_odds: def.number("spawn_odds").unwrap_or(0.0),
            distance_from_sun: distance("min_distance_from_sun")
                .zip(distance("max_distance_from_sun"))
                .map(|(min, max)| Range { min, max }),
            planet_size: def.range("planet_size"),
            moon_size: def.range("moon_size"),
            chance_of_ring: def.number("chance_of_ring").unwrap_or(0.0),
            extra_orbit_size: def.number("extra_orbit_size").unwrap_or(0.0),
            extra_planet_count: def.number("extra_planet_count").unwrap_or(0.0),
            look_only: false,
            hidden_model: false,
            source: def.file.clone(),
            key,
        }
    }
}
