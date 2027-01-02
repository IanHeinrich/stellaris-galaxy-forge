//! The landscapes a save body's page offers: every one the install and its mods have art for,
//! and every one a `set_planet_entity` in the scripts gives a planet. The game finds the art
//! by the key: `<key>_sky.dds`, with the ground layers `<key>_l01.dds` to `_l04.dds` over it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::choices::planet_models::is_identifier;
use crate::loc::localisation::Localisation;
use crate::textures::LANDSCAPES_DIR;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanetLandscapeChoice {
    /// The key a save writes as `picture`.
    pub landscape: String,
    /// The name of the class it is keyed by, else a name made from the key; unique among the
    /// choices.
    pub label: String,
    /// The planet classes that show it when a body has no landscape of its own, by key, sorted.
    pub classes: Vec<String>,
}

impl GameData {
    /// Every landscape a body's page offers: those with art by label, then those only a script
    /// names.
    pub fn planet_landscape_choices(&self) -> Vec<PlanetLandscapeChoice> {
        let mut defaults: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for class in self.bodies.planet_classes.iter() {
            let shown = class.picture.as_deref().unwrap_or(&class.key);
            defaults.entry(shown).or_default().push(class.key.clone());
        }
        let art: BTreeSet<String> = self
            .layout
            .files_with_ext_in(LANDSCAPES_DIR, "dds")
            .into_iter()
            .filter_map(|(path, _)| {
                Some(path.file_stem()?.to_str()?.strip_suffix("_sky")?.to_owned())
            })
            .collect();
        let scripted = self
            .scripts
            .class_uses()
            .landscapes
            .iter()
            .filter(|key| is_identifier(key) && !art.contains(*key));
        let mut choices: Vec<(bool, PlanetLandscapeChoice)> = art
            .iter()
            .map(|key| (false, key))
            .chain(scripted.map(|key| (true, key)))
            .map(|(bare, key)| {
                let mut classes = defaults.remove(key.as_str()).unwrap_or_default();
                classes.sort();
                let choice = PlanetLandscapeChoice {
                    landscape: key.clone(),
                    label: self.landscape_label(key),
                    classes,
                };
                (bare, choice)
            })
            .collect();
        let mut counts: HashMap<String, usize> = HashMap::new();
        for (_, choice) in &choices {
            *counts.entry(choice.label.clone()).or_default() += 1;
        }
        for (_, choice) in &mut choices {
            if counts[&choice.label] > 1 {
                choice.label = format!("{} ({})", choice.label, choice.landscape);
            }
        }
        choices.sort_by(|(a_bare, a), (b_bare, b)| {
            (a_bare, &a.label, &a.landscape).cmp(&(b_bare, &b.label, &b.landscape))
        });
        choices.into_iter().map(|(_, choice)| choice).collect()
    }

    fn landscape_label(&self, key: &str) -> String {
        self.bodies
            .planet_classes
            .get(key)
            .and_then(|_| self.loc.name(key))
            .unwrap_or_else(|| Localisation::readable(key.strip_prefix("pc_").unwrap_or(key)))
    }
}
