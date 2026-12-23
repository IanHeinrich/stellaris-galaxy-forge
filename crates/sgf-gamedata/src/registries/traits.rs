//! `common/traits`: the traits of leaders and of species, and the layers each one's icon is
//! stacked from.

use std::sync::Arc;

use crate::Diagnostic;
use crate::condition::{Condition, Subject};
use crate::install::inline_script::ScriptFiles;
use crate::install::layers::Layout;
use crate::install::script::{Def, ParsedDir, Variables};
use crate::registries::leader_traits::{self, LeaderTraits, TraitClasses};
use crate::registries::named_colors::NamedColors;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::species_traits::{self, SpeciesTraits};

pub(crate) const DIR: &str = "common/traits";

/// One texture of a stacked icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconLayer {
    /// A `GFX_` sprite, or a texture's path relative to a layer root.
    pub texture: String,
    /// What each channel is multiplied by, 255 leaving it as it is.
    pub tint: Option<[u8; 4]>,
}

pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    triggers: &ScriptedTriggers,
    colours: &NamedColors,
    diagnostics: &mut Vec<Diagnostic>,
) -> (LeaderTraits, SpeciesTraits) {
    let mut dir = ParsedDir::load(layout, DIR, diagnostics);
    dir.expand(&ScriptFiles::new(layout));
    let mut leaders = Vec::new();
    let mut species = Vec::new();
    for (key, def) in dir.into_defs_in_order(globals, diagnostics) {
        match TraitClasses::read(&def) {
            Some(classes) => {
                let read = leader_traits::read(key.clone(), classes, def, triggers, colours);
                leaders.push((key, read));
            }
            // A call no script file answers defines nothing.
            None if key == "inline_script" => {}
            None => {
                let read = species_traits::read(key.clone(), def, triggers, colours);
                species.push((key, read));
            }
        }
    }
    (leaders.into_iter().collect(), species.into_iter().collect())
}

/// The layers of `icon = { layer = { … } … }` that show on a leader [`AtRest`]. When none
/// surely does, the middle one of those that might: a subclass has one for each size, small to
/// large, and the medium one is as large as a trait's ground. `icon = texture` is one layer, and
/// so is an `icon` straight inside the block, as vanilla marks tiers 2 and 3.
pub(super) fn layers(
    def: &Def,
    triggers: &ScriptedTriggers,
    colours: &NamedColors,
) -> Vec<IconLayer> {
    let texture = |text: &str| text.replace('\\', "/");
    let Some(icon) = def.node.find("icon", &def.src) else {
        return Vec::new();
    };
    if let Some(whole) = icon.scalar_str(&def.src) {
        return vec![IconLayer {
            texture: texture(whole),
            tint: None,
        }];
    }
    let mut unsettled = Vec::new();
    let mut shown = Vec::new();
    for layer in icon.children() {
        let scalar = |key: &str| layer.find(key, &def.src)?.scalar_str(&def.src);
        let name = match layer.key_str(&def.src) {
            Some("layer") => scalar("icon"),
            Some("icon") => layer.scalar_str(&def.src),
            _ => None,
        };
        let Some(name) = name else {
            continue;
        };
        let read = IconLayer {
            texture: texture(name),
            tint: scalar("color")
                .and_then(|colour| colours.get(colour))
                .map(|colour| colour.rgba),
        };
        let visible = layer.find("visible", &def.src).map_or(Some(true), |when| {
            Condition::of_def(when, def).evaluate(&AtRest(triggers))
        });
        match visible {
            Some(true) => shown.push(read),
            Some(false) => {}
            None => unsettled.push(read),
        }
    }
    if shown.is_empty() && !unsettled.is_empty() {
        shown.push(unsettled.swap_remove(unsettled.len() / 2));
    }
    shown
}

/// A leader waiting to be hired, who has every DLC and no post, so nothing of an icon is
/// greyed out.
struct AtRest<'a>(&'a ScriptedTriggers);

impl Subject for AtRest<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::HostDlc(_) => Some(true),
            Condition::Call(name, want) => match name.as_str() {
                "is_pool_leader" => Some(*want),
                "is_ruler" | "is_councilor" => Some(!want),
                _ => None,
            },
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.0)
    }
}
