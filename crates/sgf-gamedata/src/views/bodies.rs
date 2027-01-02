use serde::{Deserialize, Serialize};
use sgf_core::ops::{ClassChange, PlanetClassRule};
use ts_rs::TS;

use super::hex;
use crate::generate::multi_star::fileable;
use crate::registries::deposits::DepositDef;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::star_classes::StarClass;
use crate::textures::TextureKey;
use crate::textures::planet_disc;
use crate::{GameData, Localisation};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StarClassView {
    pub key: String,
    /// `star_class:<icon>`, the map's texture key.
    pub texture_key: String,
    pub icon_scale: f64,
    /// The planet class of each star body, in the order the install's definition lists
    /// its `planet` entries.
    pub planet_keys: Vec<String>,
    /// The class the game swaps this one for during a crisis, when it has one.
    pub crisis_star_class: Option<String>,
    /// The weight a fresh galaxy draws this class with; `0` marks one the game only sets by
    /// script.
    pub spawn_odds: f64,
    /// Whether the localisation names the class itself.
    pub localised: bool,
    /// `Some(true)` for a class defined only so its key is valid, never offered; `None`
    /// otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub placeholder: Option<bool>,
    /// `Some(true)` for a class whose `planet_keys` are the stars a system of it may have,
    /// more than any class the base game has; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub alternatives: Option<bool>,
    /// Each modifier its `modifier` block puts on a system of it, with the game's name for
    /// it; `None` for a class with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub modifiers: Option<Vec<StarClassModifier>>,
    /// `Some(true)` for a class a system can be filed under, which a built system's class
    /// list offers; `None` for a placeholder, a list of alternatives or a class with no star.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fileable: Option<bool>,
    /// `Some(true)` for a [`StarClass::regular`] one, which a short list of stars offers; `None`
    /// otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub regular: Option<bool>,
}

/// A modifier a star class puts on its systems: `ship_shield_reduction`, named as the game
/// names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StarClassModifier {
    pub key: String,
    pub name: String,
}

impl StarClassView {
    pub fn new(sc: &StarClass, loc: &Localisation) -> Self {
        Self {
            key: sc.key.clone(),
            texture_key: TextureKey::StarClass {
                icon: sc.texture_icon().to_owned(),
            }
            .to_string(),
            icon_scale: sc.icon_scale,
            planet_keys: sc.planet_keys().map(str::to_owned).collect(),
            crisis_star_class: sc.crisis_star_class.clone(),
            spawn_odds: sc.spawn_odds,
            localised: loc.raw(&sc.key).is_some(),
            placeholder: marker(sc.placeholder),
            alternatives: marker(sc.alternatives),
            fileable: marker(fileable(sc)),
            regular: marker(sc.regular()),
            modifiers: sc.effects().then(|| {
                sc.modifiers
                    .iter()
                    .map(|key| StarClassModifier {
                        key: key.clone(),
                        name: loc.modifier_name(key),
                    })
                    .collect()
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepositView {
    pub key: String,
    pub icon: Option<String>,
    pub category: Option<String>,
    pub produces: Vec<(String, f64)>,
    pub is_for_colonizable: bool,
    pub station: Option<String>,
}

impl From<&DepositDef> for DepositView {
    fn from(d: &DepositDef) -> Self {
        Self {
            key: d.key.clone(),
            icon: d.icon.clone(),
            category: d.category.clone(),
            produces: d.produces.clone(),
            is_for_colonizable: d.is_for_colonizable,
            station: d.station.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResourceIcon {
    pub resource: String,
    /// `GFX_` sprite name, for the `sprite:` texture key.
    pub sprite: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanetClassView {
    pub key: String,
    pub icon_sprite: Option<String>,
    /// The 76×76 sprite for a body drawn large.
    pub icon_large_sprite: Option<String>,
    /// `"#rrggbb"`; `None` for a class that draws no atmosphere rim.
    pub atmosphere_color: Option<String>,
    pub atmosphere_intensity: Option<f64>,
    pub atmosphere_width: Option<f64>,
    pub habitable: bool,
    pub star: bool,
    /// The modifier whose presence lets a planet of this class be terraformed, from the
    /// install's terraform links.
    pub terraform_candidate: Option<String>,
    /// `Some(true)` for an asteroid, drawn larger against its belt; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub asteroid: Option<bool>,
    /// `Some(true)` for a ring world segment (`ringworld = yes`); `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ringworld: Option<bool>,
    /// `Some(true)` for a star class drawn as a planet is, with neither the star shader nor a
    /// drawing of its own (vanilla: `pc_t_star` and `pc_protostar`); `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub draws_as_planet: Option<bool>,
    /// `Some(true)` for a star class drawn as an astral rift's crystals, with no star's surface
    /// (`astral_rift_gfx = yes`, vanilla: `pc_rift_star`); `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub astral_rift: Option<bool>,
    /// `Some(true)` for a planet class with no surface map to bake into a disc, drawn from
    /// its icon alone (vanilla: habitats, ring world segments and broken worlds); `None`
    /// otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub flat_art: Option<bool>,
    /// `Some(true)` for a planet class whose model is a planet in pieces, drawn as the disc of
    /// `planet_disc_shattered:<class>:<planet id>` (vanilla: the shattered worlds and the
    /// cracked egg); `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub shattered: Option<bool>,
    /// `Some(true)` for a class a moon may not have (`can_be_moon = no`); `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub moonless: Option<bool>,
    /// `Some(true)` for a class mods only give a planet as its look, never offered as a
    /// class; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub look_only: Option<bool>,
    /// `Some(true)` for a class whose model draws nothing, never offered as a class and
    /// drawn from its icon; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hidden_model: Option<bool>,
    /// Which save planets may be changed to or from it.
    pub change: ClassChange,
    /// For a built world, the other built worlds of its shape that have a name, by key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub becomes: Vec<String>,
    /// How many models the install numbers for it, `<model>_01_entity` on; 0 when it names
    /// none.
    pub models: u32,
    /// Save units of disc radius per `planet_size` point, as the game draws it; `None` for a
    /// class the game's size rule is not known to fit, which the app sizes by its own rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub disc_scale: Option<f64>,
    /// The model a body of this class is drawn from in place of a disc, `<entity>_01_entity`
    /// without a culture prefix: a habitat's, a ring world segment's and that of another built
    /// class with the same entity as one of them, unless its model draws nothing. `None` for any
    /// other class, and for one that names no entity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub body_model: Option<String>,
    /// The model of a star class that adds light or a hole to the star's own surface, and so shows
    /// on a star of another class given it (vanilla: a black hole's, a neutron star's, a pulsar's
    /// and a toxoid star's). `None` for any other class.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub star_model: Option<String>,
}

/// A modifier that makes a planet a terraforming candidate, from the install's
/// `is_terraforming_candidate` rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TerraformCandidateView {
    pub modifier: String,
    /// What most terraform links checking the modifier ask for, by name: techs, then
    /// ascension perks, then each `OR` of them as one entry joined with "or", ending in
    /// "another condition" when the `OR` also allows something else.
    pub requires: Vec<String>,
}

/// Save units of disc radius per `planet_size` point for each unit of `entity_scale` times the
/// model's `scale`, fitted to planets and stars measured in game at vanilla's space scale.
const DISC_PER_ENTITY_SCALE: f64 = 0.0163;

/// `true` as `Some(true)`, the shape of a flag this view sends only when it matters.
fn marker(flag: bool) -> Option<bool> {
    flag.then_some(true)
}

impl GameData {
    /// Every planet class, each with the terraform candidate modifier the install's
    /// terraform links give it, if any.
    pub fn planet_class_views(&self) -> Vec<PlanetClassView> {
        self.bodies
            .planet_classes
            .iter()
            .map(|pc| PlanetClassView {
                key: pc.key.clone(),
                icon_sprite: pc.icon.clone(),
                icon_large_sprite: pc.icon_large.clone(),
                atmosphere_color: pc.atmosphere.map(|a| hex(a.colour)),
                atmosphere_intensity: pc.atmosphere.map(|a| a.intensity),
                atmosphere_width: pc.atmosphere.map(|a| a.width),
                habitable: pc.colonizable,
                star: pc.star,
                terraform_candidate: self
                    .bodies
                    .terraform_links
                    .candidate(&pc.key, &self.bodies.static_modifiers),
                asteroid: marker(pc.asteroid),
                ringworld: marker(pc.ringworld),
                draws_as_planet: marker(pc.draws_as_planet()),
                astral_rift: marker(pc.star && pc.astral_rift_gfx),
                flat_art: marker(self.flat_art(&pc.key)),
                shattered: marker(self.shattered(&pc.key)),
                moonless: marker(!pc.can_be_moon),
                look_only: marker(pc.look_only),
                hidden_model: marker(pc.hidden_model),
                change: self.bodies.planet_classes.change(pc),
                becomes: self.structure_shapes(pc),
                models: self.class_models(&pc.key),
                disc_scale: self.disc_scale(pc),
                body_model: self.body_model(pc),
                star_model: self.star_model(pc),
            })
            .collect()
    }

    fn body_model(&self, class: &PlanetClassDef) -> Option<String> {
        let entity = class.entity.as_deref()?;
        let modelled = |class: &PlanetClassDef| class.habitat || class.ringworld;
        let shared = || {
            let mut others = self.bodies.planet_classes.iter();
            others.any(|other| modelled(other) && other.entity.as_deref() == Some(entity))
        };
        let built = class.artificial && !class.hidden_model;
        (modelled(class) || (built && shared())).then(|| format!("{entity}_01_entity"))
    }

    /// How large the game draws a body of `class` per `planet_size` point, from its
    /// `entity_scale` and its model's `scale`, or for a star whose model has a sphere of its own, as
    /// a black hole's, from how large that is. `None` where the model is not a planet or star
    /// sphere (an asteroid, a habitat, a ring world segment, a class drawn from its icon or in
    /// pieces), for a class drawn at a fixed scale, and for one that names no `entity_scale` or
    /// no model the install defines.
    pub(crate) fn disc_scale(&self, class: &PlanetClassDef) -> Option<f64> {
        let not_a_sphere = class.asteroid
            || class.habitat
            || class.ringworld
            || self.flat_art(&class.key)
            || self.shattered(&class.key);
        if not_a_sphere || class.fixed_entity_scale {
            return None;
        }
        let asset_scale = planet_disc::asset_scale(self.models(), class.entity.as_deref()?)?;
        let own_sphere = self.star_model(class);
        let own_sphere = own_sphere.and_then(|model| self.own_sphere_scale(&model));
        Some(
            DISC_PER_ENTITY_SCALE
                * class.entity_scale?
                * own_sphere.unwrap_or(asset_scale)
                * self.drawing.border.body_scale,
        )
    }

    /// The other built worlds a planet of `class` is offered, by key: those of its shape, as
    /// [`sgf_core::ops::StructureWorld::same_shape`] judges it, but for one the localisation gives
    /// no name, since a player can't tell what it is. Empty for any other class.
    pub fn structure_shapes(&self, class: &PlanetClassDef) -> Vec<String> {
        let ClassChange::Structure(shape) = self.bodies.planet_classes.change(class) else {
            return Vec::new();
        };
        self.bodies
            .planet_classes
            .iter()
            .filter(|other| other.key != class.key && self.loc.raw(&other.key).is_some())
            .filter(|other| {
                let change = self.bodies.planet_classes.change(other);
                matches!(change, ClassChange::Structure(o) if o.same_shape(&shape))
            })
            .map(|other| other.key.clone())
            .collect()
    }

    /// What changing a save planet's class needs to know of `class`; `None` when the install
    /// has no such class.
    pub fn planet_class_rule(&self, class: &str) -> Option<PlanetClassRule> {
        let def = self.bodies.planet_classes.get(class)?;
        Some(PlanetClassRule {
            class: def.key.clone(),
            change: self.bodies.planet_classes.change(def),
            models: self.class_models(class),
        })
    }

    /// Every terraforming candidate modifier, in the install's rule order.
    pub fn terraform_candidate_views(&self) -> Vec<TerraformCandidateView> {
        self.bodies
            .terraform_links
            .candidates(&self.bodies.static_modifiers)
            .map(|(modifier, requires)| TerraformCandidateView {
                modifier: modifier.to_owned(),
                requires: requires
                    .iter()
                    .map(|requirement| {
                        let mut names: Vec<String> = requirement
                            .any_of
                            .iter()
                            .map(|key| self.loc.name_or_readable(key))
                            .collect();
                        if requirement.or_else {
                            names.push("another condition".to_owned());
                        }
                        names.join(" or ")
                    })
                    .collect(),
            })
            .collect()
    }
}
