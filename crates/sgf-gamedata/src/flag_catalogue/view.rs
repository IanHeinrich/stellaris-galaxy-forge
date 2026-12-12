//! What the app is sent of the flag catalogue, the labels read from the localisation.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::scripts::ScriptRef;

use super::{Flag, FlagAction, FlagCatalogue, FlagGroup, FlagLevel, FlagTemplate, ScriptObject};

/// One flag as a picker row lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlagRow {
    pub level: FlagLevel,
    pub name: String,
    /// A precursor's name for its region flag, else the localised name of the first object
    /// that sets it, else the name.
    pub label: String,
    /// Whether anything in the playset sets it.
    pub set: bool,
    pub template: Option<FlagTemplate>,
    /// `"vanilla"` and the mods whose files use it, in load order.
    pub sources: Vec<String>,
}

/// One flag with everywhere the playset uses it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlagView {
    pub level: FlagLevel,
    pub name: String,
    /// As [`FlagRow::label`].
    pub label: String,
    /// The localisation of the name itself, when a key of the same name has one.
    pub hint: Option<String>,
    pub set: bool,
    pub template: Option<FlagTemplate>,
    /// The `$parameter$` templates set at this level that can make the name.
    pub templates: Vec<String>,
    pub sites: Vec<FlagSiteView>,
}

/// One script that sets, tests or removes a flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlagSiteView {
    pub action: FlagAction,
    pub at: ScriptRef,
    pub object: FlagObject,
    /// The localised text of the event option the site sits in, or its key when it has none.
    pub option: Option<String>,
    /// The `@variable` the name was written as.
    pub variable: Option<String>,
}

/// The object a flag is used in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlagObject {
    /// The folder it is defined in: `events`, `common/anomalies`, `common/decisions`.
    pub kind: String,
    /// An event's id, else the object's key; an inline script's name.
    pub key: String,
    /// Its localised title or name.
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlagGroupCount {
    pub group: FlagGroup,
    pub count: u32,
}

impl GameData {
    /// The flag `name` of `level`, with every site that uses it.
    pub fn flag(&self, level: FlagLevel, name: &str) -> Option<FlagView> {
        let catalogue = &self.flag_catalogue;
        let flag = catalogue.get(level, name)?;
        Some(FlagView {
            level,
            name: name.to_owned(),
            label: self.flag_label(name, flag),
            hint: self.loc.name(name),
            set: flag.is_set(),
            template: FlagTemplate::of(name),
            templates: flag.templates.clone(),
            sites: flag
                .sites
                .iter()
                .map(|site| {
                    let object = &catalogue.objects[site.object];
                    let file = &catalogue.files[object.file];
                    FlagSiteView {
                        action: site.action.clone(),
                        at: ScriptRef {
                            file: Some(file.path.display().to_string()),
                            display: format!("{}:{}", file.rel, site.line),
                            line: site.line,
                            layer: catalogue.layers[file.layer].clone(),
                        },
                        object: FlagObject {
                            kind: file.folder().to_owned(),
                            key: object
                                .key
                                .clone()
                                .unwrap_or_else(|| file.script_name().to_owned()),
                            label: self.object_label(object),
                        },
                        option: site
                            .option
                            .as_ref()
                            .map(|key| self.loc.name(key).unwrap_or_else(|| key.clone())),
                        variable: site.variable.clone(),
                    }
                })
                .collect(),
        })
    }

    /// The picker's groups for `level` that hold a flag, as [`FlagCatalogue::groups`].
    pub fn flag_groups(&self, level: FlagLevel) -> Vec<FlagGroupCount> {
        self.flag_catalogue
            .groups(level)
            .into_iter()
            .map(|(group, count)| FlagGroupCount {
                group,
                count: u32::try_from(count).unwrap_or(u32::MAX),
            })
            .collect()
    }

    /// The flags of `level` in `group`, in name order.
    pub fn flags_in(&self, level: FlagLevel, group: &FlagGroup) -> Vec<FlagRow> {
        let names = self.flag_catalogue.names_in(level, group);
        self.flag_rows(level, &names)
    }

    /// The flags of `level` whose name or label holds `text`, case aside: those where either
    /// starts with it first, then the rest, each in name order.
    pub fn search_flags(&self, level: FlagLevel, text: &str) -> Vec<FlagRow> {
        let text = text.to_lowercase();
        let mut found: Vec<(bool, FlagRow)> = self
            .flag_catalogue
            .at(level)
            .filter_map(|(name, flag)| {
                let row = self.flag_row(level, name, flag);
                let (name, label) = (row.name.to_lowercase(), row.label.to_lowercase());
                let prefix = name.starts_with(&text) || label.starts_with(&text);
                (prefix || name.contains(&text) || label.contains(&text)).then_some((!prefix, row))
            })
            .collect();
        found.sort_by_key(|(later, _)| *later);
        found.into_iter().map(|(_, row)| row).collect()
    }

    fn flag_rows(&self, level: FlagLevel, names: &[&str]) -> Vec<FlagRow> {
        let catalogue = &self.flag_catalogue;
        names
            .iter()
            .filter_map(|name| Some(self.flag_row(level, name, catalogue.get(level, name)?)))
            .collect()
    }

    fn flag_row(&self, level: FlagLevel, name: &str, flag: &Flag) -> FlagRow {
        FlagRow {
            level,
            name: name.to_owned(),
            label: self.flag_label(name, flag),
            set: flag.is_set(),
            template: FlagTemplate::of(name),
            sources: self.flag_catalogue.sources(flag),
        }
    }

    fn flag_label(&self, name: &str, flag: &Flag) -> String {
        if flag.precursor {
            return self.loc.name_or_readable(name);
        }
        let catalogue = &self.flag_catalogue;
        flag.sites
            .iter()
            .filter(|site| site.sets())
            .find_map(|site| self.object_label(&catalogue.objects[site.object]))
            .unwrap_or_else(|| name.to_owned())
    }

    fn object_label(&self, object: &ScriptObject) -> Option<String> {
        object
            .labels
            .iter()
            .chain(&object.key)
            .find_map(|key| self.loc.name(key))
    }
}

impl FlagCatalogue {
    /// The layers whose files use `flag`, in load order.
    fn sources(&self, flag: &Flag) -> Vec<String> {
        let mut layers: Vec<usize> = flag
            .sites
            .iter()
            .map(|site| self.files[self.objects[site.object].file].layer)
            .collect();
        layers.sort_unstable();
        layers.dedup();
        layers
            .into_iter()
            .map(|layer| self.layers[layer].clone())
            .collect()
    }
}
