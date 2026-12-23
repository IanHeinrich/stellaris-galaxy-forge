//! A modifier line as a tooltip shows it: `district_farming_max_add = 3` is
//! "+3 Max Agriculture Districts".

use sgf_core::projections::galaxy::display_name;

use crate::Localisation;
use crate::loc::localisation::{Scopes, markup, strip_markup};

/// The engine flags percentage modifiers in code, not in the script files; these are the
/// endings and beginnings of the ones it shows as a percentage.
const PERCENT_PREFIXES: [&str; 1] = ["habitability_"];
const PERCENT_SUFFIXES: [&str; 19] = [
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
    "_habitability",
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

/// The names a text calls that the install's `common/scripted_loc` gives no default for.
const SPOKEN: [(&str, &str); 2] = [
    ("GetShipType", "default_ship"),
    ("GetLeaderSoldierJobType", "job_soldier"),
];

/// Hundredths the game prints as whole numbers without a percent sign.
const HUNDREDTHS_SUFFIX: &str = "_regen_add_perc";

/// How deep a name a text calls may call another.
const MAX_NAME_DEPTH: usize = 4;

/// One line of a tooltip, its icon and colour markup kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TooltipLine {
    /// How many spaces it stands in by.
    pub(crate) indent: usize,
    pub(crate) text: String,
}

/// A text as lines.
pub(crate) struct Tooltip {
    pub(crate) lines: Vec<TooltipLine>,
    /// Whether no line of it was left out.
    pub(crate) whole: bool,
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
    /// "Exotic Gases Produced per 100"), and a modifier's icon that modifier's name. Without an
    /// entry, the key in words.
    pub fn modifier_name(&self, key: &str) -> String {
        let Some(text) = self.modifier_text(key) else {
            return display_name(key);
        };
        let (icon, rest) = leading_icon(text.trim_start());
        let label = collapse(&strip_markup(rest, Scopes::Drop));
        let icon_name = match icon.and_then(|icon| icon.strip_prefix("mod_")) {
            Some(own) if own == key => None,
            Some(other) => (self.modifier_text(other))
                .map(|_| self.modifier_name(other))
                .filter(|name| !label.to_lowercase().contains(&name.to_lowercase())),
            None => icon
                .and_then(|icon| self.get(icon))
                .filter(|name| !starts_with_ignoring_case(&label, name)),
        }
        .filter(|name| !name.is_empty());
        match icon_name {
            Some(name) if label.is_empty() => name,
            Some(name) => format!("{name} {label}"),
            None => label,
        }
    }

    /// Whether the game's text for `key` says all of it, with nothing left for a running game to
    /// fill in and no modifier named by an icon alone that has no name.
    pub(crate) fn names_modifier(&self, key: &str) -> bool {
        let Some(text) = self.modifier_text(key) else {
            return true;
        };
        let icon = leading_icon(text.trim_start()).0;
        let nameless = icon
            .and_then(|icon| icon.strip_prefix("mod_"))
            .is_some_and(|other| other != key && self.modifier_text(other).is_none());
        !text.contains('[') && !nameless && !self.modifier_name(key).is_empty()
    }

    fn modifier_text(&self, key: &str) -> Option<String> {
        let text = self
            .resolved(&format!("mod_{key}"))
            .or_else(|| entries(key).find_map(|entry| self.resolved(&entry)))?;
        // The game words the jobs a modifier adds by the empire; the modifier says which they are.
        let job = (key.strip_prefix("job_"))
            .and_then(|job| self.get(&format!("job_{}", job.strip_suffix("_add")?)));
        let text = match (job, text.strip_prefix('[').and_then(|t| t.split_once(']'))) {
            (Some(job), Some((_, rest))) => format!("{job}{rest}"),
            _ => text,
        };
        Some(self.fill_concepts(&self.fill_names(&text, 0)))
    }

    /// The lines of the text `key`, its markup and bullets removed. A line with a word or number
    /// left for a running game to fill in is left out, and so are the lines it heads.
    pub(crate) fn whole_lines(&self, key: &str) -> Vec<String> {
        let lines = self.resolved(key).map(|text| self.lines(&text));
        (lines.into_iter().flat_map(|text| text.lines))
            .map(|line| line.plain())
            .collect()
    }

    /// [`Self::whole_lines`] with their markup, each `$name|format$` that `fill` answers put in
    /// first.
    pub(crate) fn tooltip(
        &self,
        key: &str,
        fill: &dyn Fn(&str, &str) -> Option<String>,
    ) -> Tooltip {
        let Some(raw) = self.raw(key) else {
            return Tooltip {
                lines: Vec::new(),
                whole: false,
            };
        };
        let text = self.resolve_text(&filled(raw, fill));
        self.lines(&filled(&text, fill))
    }

    fn lines(&self, text: &str) -> Tooltip {
        let text = self.fill_concepts(&self.fill_names(text, 0));
        let mut lines: Vec<(usize, Option<TooltipLine>)> = Vec::new();
        let mut unread: Option<usize> = None;
        for line in text.split('\n') {
            let bare = strip_markup(line, Scopes::Drop);
            let indent = bare.len() - bare.trim_start().len();
            if unread.is_some_and(|heading| indent > heading) {
                continue;
            }
            unread = None;
            if line.contains(['$', '[']) {
                lines.push((indent, None));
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
                lines.push((indent, Some(line)));
            }
        }
        let whole = lines.iter().all(|(_, line)| line.is_some());
        for at in (0..lines.len()).rev() {
            if heads_nothing(&lines[at..]) {
                lines[at].1 = None;
            }
        }
        Tooltip {
            lines: lines.into_iter().filter_map(|(_, line)| line).collect(),
            whole,
        }
    }

    /// `text` with each name it calls put in: `[GetFarmerSwapPluralWithIcon]` as what it says by
    /// default, `[farmer.GetNamePlural]` as the job's plural name. The engine fills these in per
    /// planet; an icon is dropped and other expressions are left for [`strip_markup`] to remove.
    fn fill_names(&self, text: &str, depth: usize) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find('[') {
            let Some(len) = rest[start..].find(']') else {
                break;
            };
            out.push_str(&rest[..start]);
            let expression = &rest[start + 1..start + len];
            match self.called(expression, depth) {
                Some(name) => out.push_str(&name),
                None if expression.ends_with(".GetIcon") => {}
                None => out.push_str(&rest[start..=start + len]),
            }
            rest = &rest[start + len + 1..];
        }
        out.push_str(rest);
        out
    }

    /// What `expression` says, whatever scope it is called in.
    fn called(&self, expression: &str, depth: usize) -> Option<String> {
        let name = expression.rsplit('.').next().unwrap_or(expression);
        let spoken = || (SPOKEN.iter()).find_map(|(each, key)| (*each == name).then_some(*key));
        let default = (self.defaults.get(name).map(String::as_str))
            .or_else(spoken)
            .filter(|_| depth < MAX_NAME_DEPTH)
            .and_then(|key| self.resolved(key))
            .map(|text| self.fill_names(&text, depth + 1))
            .filter(|text| !text.contains(['[', '$']))
            .map(|text| strip_markup(&text, Scopes::Drop).trim().to_owned());
        default.or_else(|| self.get(&job_key(expression)?))
    }
}

/// Whether the first of `lines`, each with its indent, heads others that are all left out.
fn heads_nothing(lines: &[(usize, Option<TooltipLine>)]) -> bool {
    let Some(((indent, Some(line)), below)) = lines.split_first() else {
        return false;
    };
    let deeper = below.iter().take_while(|(each, _)| each > indent).count();
    let headed = &below[..if deeper == 0 { below.len() } else { deeper }];
    line.plain().ends_with(':')
        && !headed.is_empty()
        && headed.iter().all(|(_, line)| line.is_none())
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
/// decimal, `=+` signed. `*` shortens a number of a thousand or more in a way that is not known.
/// `None` for one of those, and for a format that is none of these.
pub(crate) fn formatted(value: f64, format: &str) -> Option<String> {
    let mut decimals = None;
    let mut percent = false;
    let mut signed = false;
    let mut shortened = false;
    for c in format.chars() {
        match c {
            '0'..='9' => decimals = c.to_digit(10),
            '%' => percent = true,
            '+' => signed = true,
            '*' => shortened = true,
            '=' | 'A'..='Z' | 'a'..='z' => {}
            _ => return None,
        }
    }
    let shown = if percent { value * 100.0 } else { value };
    if shortened && shown.abs() >= 1000.0 {
        return None;
    }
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
    let hundredths = key.ends_with(HUNDREDTHS_SUFFIX);
    let shown = if percent { value * 100.0 } else { value };
    let rounded = (shown * 100.0).round() / 100.0;
    let digits = trimmed(rounded.abs());
    let sign = match rounded {
        r if r > 0.0 => "+",
        r if r < 0.0 => "-",
        _ => "",
    };
    format!(
        "{sign}{digits}{}",
        if percent && !hundredths { "%" } else { "" }
    )
}

/// The entry of the job or pop category an expression names.
fn job_key(expression: &str) -> Option<String> {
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
