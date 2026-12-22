//! A modifier line as a tooltip shows it: `district_farming_max_add = 3` is
//! "+3 Max Agriculture Districts".

use sgf_core::projections::galaxy::display_name;

use crate::Localisation;
use crate::loc::localisation::{Scopes, markup, strip_markup};

/// The engine flags percentage modifiers in code, not in the script files; these are the
/// endings and beginnings of the ones it shows as a percentage.
const PERCENT_PREFIXES: [&str; 1] = ["habitability_"];
const PERCENT_SUFFIXES: [&str; 18] = [
    "_mult",
    "_perc",
    "_speed",
    "_happiness",
    "_tolerance",
    "_damage",
    "_exp_gain",
    "_reduction",
    "_uninhabitable",
    "_chance",
    "_chance_add",
    "_cooldown",
    "_hardening_add",
    "_attraction",
    "_political_power",
    "trust_growth",
    "army_health",
    "army_morale",
];

/// The entries the game keeps under a name that is not the modifier's.
const RENAMED: [(&str, &str); 4] = [
    ("species_leader_exp_gain", "MOD_LEADER_SPECIES_EXP_GAIN"),
    ("science_ship_survey_speed", "MOD_SHIP_SCIENCE_SURVEY_SPEED"),
    (
        "science_ship_survey_speed_uninhabitable",
        "MOD_SHIP_SCIENCE_SURVEY_SPEED_UNINHABITABLE",
    ),
    (
        "monthly_loyalty_from_subjects",
        "MOD_MONTHLY_LOYALTY_GAIN_FROM_SUBJECTS",
    ),
];

/// The names the engine writes by the empire that reads them, and the entry a usual empire gets.
const SPOKEN: [(&str, &str); 9] = [
    ("GetCrimeDeviancy", "PLANET_CRIME_TITLE"),
    ("GetCitizenOrCrew", "citizen_cap"),
    ("GetGalCommunityOrGalImperium", "GALACTIC_COMMUNITY"),
    ("GetCulturalEnvoyName", "cultural_envoy_default"),
    ("GetShipType", "default_ship"),
    ("GetResearcher", "job_researcher"),
    ("GetLeaderSoldierJobType", "job_soldier"),
    ("GetFactorySwapPluralWithIcon", "job_artisan_plural"),
    ("GetPopAssemblersPluralWithIcon", "job_roboticist_plural"),
];

/// One line of a tooltip, its icon and colour markup kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TooltipLine {
    /// How many spaces it stands in by.
    pub(crate) indent: usize,
    pub(crate) text: String,
}

impl TooltipLine {
    /// Its words without markup.
    pub(crate) fn plain(&self) -> String {
        plain(&self.text)
    }
}

impl Localisation {
    /// `key = value` as one tooltip line: the signed amount, then the modifier's name.
    pub fn modifier_line(&self, key: &str, value: f64) -> String {
        format!(
            "{} {}",
            modifier_amount(key, value),
            self.modifier_name(key)
        )
    }

    /// The `mod_<key>` (or `MOD_<KEY>`, or another of [`entries`]) entry with its references
    /// filled and markup removed. A leading resource icon becomes the resource's name when
    /// the text does not already start with it ("£exotic_gases£ Produced per 100" is
    /// "Exotic Gases Produced per 100"). Without an entry, the key in words.
    pub fn modifier_name(&self, key: &str) -> String {
        let Some(text) = self.modifier_text(key) else {
            return display_name(key);
        };
        let (icon, rest) = leading_icon(text.trim_start());
        let label = collapse(&strip_markup(rest, Scopes::Drop));
        let icon_name = icon
            .and_then(|icon| self.get(icon))
            .filter(|name| !name.is_empty() && !starts_with_ignoring_case(&label, name));
        match icon_name {
            Some(name) if label.is_empty() => name,
            Some(name) => format!("{name} {label}"),
            None => label,
        }
    }

    /// Whether the game's text for `key` says all of it, with nothing left for a running game to
    /// fill in.
    pub(crate) fn names_modifier(&self, key: &str) -> bool {
        self.modifier_text(key)
            .is_none_or(|text| !text.contains('['))
            && !self.modifier_name(key).is_empty()
    }

    fn modifier_text(&self, key: &str) -> Option<String> {
        let text = self
            .resolved(&format!("mod_{key}"))
            .or_else(|| entries(key).find_map(|entry| self.resolved(&entry)))?;
        Some(self.fill_concepts(&self.fill_job_names(&text)))
    }

    /// The lines of the text `key`, its markup and bullets removed. A line with a word or number
    /// left for a running game to fill in is left out, and so are the lines it heads.
    pub(crate) fn whole_lines(&self, key: &str) -> Vec<String> {
        let lines = self.resolved(key).map(|text| self.lines(&text));
        (lines.into_iter().flatten())
            .map(|line| line.plain())
            .collect()
    }

    /// [`Self::whole_lines`] with their markup, each `$name|format$` that `fill` answers put in
    /// first.
    pub(crate) fn tooltip(
        &self,
        key: &str,
        fill: &dyn Fn(&str, &str) -> Option<String>,
    ) -> Vec<TooltipLine> {
        let Some(raw) = self.raw(key) else {
            return Vec::new();
        };
        let text = self.resolve_text(&filled(raw, fill));
        self.lines(&filled(&text, fill))
    }

    fn lines(&self, text: &str) -> Vec<TooltipLine> {
        let text = self.fill_concepts(&self.fill_job_names(text));
        let mut out = Vec::new();
        let mut unread: Option<usize> = None;
        for line in text.split('\n') {
            let bare = strip_markup(line, Scopes::Drop);
            let indent = bare.len() - bare.trim_start().len();
            if unread.is_some_and(|heading| indent > heading) {
                continue;
            }
            unread = None;
            if line.contains(['$', '[']) {
                unread = bare.trim_end().ends_with(':').then_some(indent);
                continue;
            }
            let kept = collapse(&markup(line, Scopes::Drop, true));
            let kept = kept.trim_start_matches("- ").trim_start_matches('•');
            let line = TooltipLine {
                indent,
                text: kept.trim_start().to_owned(),
            };
            if !line.plain().is_empty() {
                out.push(line);
            }
        }
        out
    }

    /// `[GetFarmerSwapPluralWithIcon]` or `[farmer.GetNamePlural]` as the job's plural
    /// name, and those of [`SPOKEN`]. The engine fills these in per planet; an icon is
    /// dropped and other expressions are left for [`strip_markup`] to remove.
    fn fill_job_names(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find('[') {
            let Some(len) = rest[start..].find(']') else {
                break;
            };
            out.push_str(&rest[..start]);
            let expression = &rest[start + 1..start + len];
            match named_key(expression).and_then(|key| self.get(&key)) {
                Some(name) => out.push_str(&name),
                None if expression.ends_with(".GetIcon") => {}
                None => out.push_str(&rest[start..=start + len]),
            }
            rest = &rest[start + len + 1..];
        }
        out.push_str(rest);
        out
    }
}

/// Where else the game keeps the text of a modifier: `envoys_add` is under
/// `MOD_COUNTRY_ENVOYS_ADD`, `all_technology_research_speed` says `TECH`, and
/// `pop_ethics_shift_speed_mult` has no `_MULT`.
fn entries(key: &str) -> impl Iterator<Item = String> {
    let renamed = RENAMED.iter().find(|(name, _)| *name == key);
    let upper = key.to_uppercase();
    let short = upper.replace("_MULT", "");
    let short = (short != upper).then_some(short);
    let prefixed = [Some(upper), short].into_iter().flatten().flat_map(|key| {
        ["", "COUNTRY_", "FEDERATION_", "LEADER_"].map(|owner| {
            let key = match owner {
                "COUNTRY_" => key.replace("_TECHNOLOGY_", "_TECH_"),
                _ => key.clone(),
            };
            format!("MOD_{owner}{key}")
        })
    });
    let own = key.ends_with("_workforce_mult").then(|| key.to_owned());
    (renamed.map(|(_, entry)| (*entry).to_owned()).into_iter())
        .chain(prefixed)
        .chain(own)
}

/// `text` with each `$name$` and `$name|format$` that `fill` answers replaced.
pub(crate) fn filled(text: &str, fill: &dyn Fn(&str, &str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('$') {
        out.push_str(before);
        let Some((inner, after)) = after.split_once('$') else {
            rest = &rest[before.len()..];
            break;
        };
        let (name, format) = inner.split_once('|').unwrap_or((inner, ""));
        match fill(name, format) {
            Some(value) => out.push_str(&value),
            None => {
                out.push('$');
                out.push_str(inner);
                out.push('$');
            }
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// `value` as the format of a `$@variable|format$` prints it: `0%` a whole percentage, `1` one
/// decimal, `=+` signed. `None` for a format that is none of these.
pub(crate) fn formatted(value: f64, format: &str) -> Option<String> {
    let mut decimals = None;
    let mut percent = false;
    let mut signed = false;
    for c in format.chars() {
        match c {
            '0'..='9' => decimals = c.to_digit(10),
            '%' => percent = true,
            '+' => signed = true,
            '=' | 'A'..='Z' | 'a'..='z' => {}
            _ => return None,
        }
    }
    let shown = if percent { value * 100.0 } else { value };
    let digits = match decimals {
        Some(decimals) => format!("{shown:.*}", decimals as usize),
        None => trimmed(shown),
    };
    let sign = if signed && shown > 0.0 { "+" } else { "" };
    Some(format!("{sign}{digits}{}", if percent { "%" } else { "" }))
}

/// `value` with at most two decimals.
fn trimmed(value: f64) -> String {
    let digits = format!("{value:.2}");
    let digits = digits.trim_end_matches('0').trim_end_matches('.');
    digits.to_owned()
}

/// `text` without markup, each run of whitespace one space.
fn plain(text: &str) -> String {
    collapse(&strip_markup(text, Scopes::Drop))
}

/// The value as the game prints it: signed, a percentage for the modifiers it shows as
/// one, at most two decimals.
pub fn modifier_amount(key: &str, value: f64) -> String {
    let percent = PERCENT_SUFFIXES.iter().any(|suffix| key.ends_with(suffix))
        || PERCENT_PREFIXES
            .iter()
            .any(|prefix| key.starts_with(prefix));
    let shown = if percent { value * 100.0 } else { value };
    let rounded = (shown * 100.0).round() / 100.0;
    let digits = trimmed(rounded.abs());
    let sign = match rounded {
        r if r > 0.0 => "+",
        r if r < 0.0 => "-",
        _ => "",
    };
    format!("{sign}{digits}{}", if percent { "%" } else { "" })
}

/// The entry an expression of the engine's names: a job, a pop category or one of [`SPOKEN`].
fn named_key(expression: &str) -> Option<String> {
    let expression = (["Owner.", "Leader."].iter())
        .find_map(|scope| expression.strip_prefix(scope))
        .unwrap_or(expression);
    if let Some((_, key)) = SPOKEN.iter().find(|(name, _)| *name == expression) {
        return Some((*key).to_owned());
    }
    let owner = |name: &str| match name.starts_with("pop_cat_") {
        true => name.to_owned(),
        false => format!("job_{name}"),
    };
    if let Some(name) = expression.strip_suffix(".GetNamePlural") {
        return Some(format!("{}_plural", owner(name)));
    }
    if let Some(name) = expression.strip_suffix(".GetName") {
        return Some(owner(name));
    }
    let job = expression
        .strip_prefix("Get")?
        .strip_suffix("PluralWithIcon")?;
    let job = job.strip_suffix("Swap").unwrap_or(job);
    Some(format!("job_{}_plural", snake_case(job)))
}

fn snake_case(camel: &str) -> String {
    let mut out = String::with_capacity(camel.len() + 4);
    for (i, c) in camel.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// `£name£ rest` as `(Some(name), rest)`; a `|frame` after the name is dropped.
fn leading_icon(text: &str) -> (Option<&str>, &str) {
    let Some(after) = text.strip_prefix('£') else {
        return (None, text);
    };
    match after.find('£') {
        Some(end) => {
            let icon = &after[..end];
            let icon = icon.split('|').next().unwrap_or(icon);
            (Some(icon), &after[end + '£'.len_utf8()..])
        }
        None => (None, text),
    }
}

fn starts_with_ignoring_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
