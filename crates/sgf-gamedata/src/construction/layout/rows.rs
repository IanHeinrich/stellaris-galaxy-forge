//! The rows a layout's run spawns, and what it says of one.

use sgf_core::cst::Node;

use super::effects::Walk;
use super::run::{Row, Scope, State};
use super::{Around, LaidName, LaidRow, Orbit};

/// The keys of `spawn_megastructure` the walk reads.
const ROW_KEYS: [&str; 9] = [
    "type",
    "orbit_angle",
    "orbit_distance",
    "name",
    "owner",
    "graphical_culture",
    "planet",
    "coords_from",
    "init_effect",
];

impl<'w, 's> Walk<'w, 's> {
    pub(super) fn spawn_row(&self, st: &mut State<'_>, node: &Node) {
        self.unread(st, "spawn_megastructure", node, &ROW_KEYS);
        let Some(kind) = self.field(node, "type") else {
            return self.note(st, "spawn_megastructure with no type");
        };
        let spawn = format!("spawn_megastructure of {kind}");
        let [angle, distance] = match self.numbers(node, ["orbit_angle", "orbit_distance"]) {
            Ok(numbers) => numbers,
            Err(written) => return self.note(st, &format!("{spawn} with {written}")),
        };
        let at = match self.field(node, "coords_from") {
            Some(from) => {
                if angle.is_some() || distance.is_some() {
                    self.note(st, &format!("{spawn}: an orbit beside coords_from"));
                }
                match self.scope_of(st, &from).and_then(|s| st.position(s)) {
                    Some(at) => at,
                    None => return self.note(st, &format!("{spawn} at {from}")),
                }
            }
            None => Orbit::new(
                Around::Centre,
                angle.unwrap_or(0.0),
                distance.unwrap_or(0.0),
            ),
        };
        // `planet = star` links nothing: every row the game spawns with it holds no planet in
        // the save.
        let on_host = match self.written(node, "planet") {
            Some(planet) if planet == "star" => false,
            Some(planet) if self.scope_of(st, &planet) == Some(Scope::Host) => true,
            Some(planet) => {
                self.note(st, &format!("{spawn} with planet = {planet}"));
                false
            }
            None => false,
        };
        let owned = self.resolved(st, node, "owner", &spawn) == Some(Scope::Owner);
        let (cultured, culture) = self.row_culture(st, node, &spawn);
        let row = st.rows.len();
        st.rows.push(Row {
            laid: LaidRow {
                kind,
                at,
                name: self.field(node, "name"),
                system_name: None,
                owned,
                cultured,
                culture,
                on_host,
            },
            standing: true,
        });
        st.sections.push((row, at));
        if let Some(init) = node.find("init_effect", self.src()) {
            let at = self.within(Scope::Row(row));
            self.on(&at).block(st, init);
        }
    }

    /// Whether a spawned row takes the structure's culture, and a culture of its own: what its
    /// `graphical_culture` names, a scope or a culture written out, such as the
    /// `mammalian_01` Gigastructural Engineering spawns its larger rings' frames in.
    fn row_culture(&self, st: &mut State<'_>, node: &Node, spawn: &str) -> (bool, Option<String>) {
        let Some(written) = self.written(node, "graphical_culture") else {
            return (false, None);
        };
        if let Some(scope) = self.scope_of(st, &written) {
            return st.culture_of(scope);
        }
        let value = node.find("graphical_culture", self.src());
        if value.is_some_and(|value| self.is_culture(st, &written, value)) {
            return (false, Some(written));
        }
        self.note(st, &format!("{spawn} with graphical_culture = {written}"));
        (false, None)
    }

    /// `add_modifier` on a spawned planet: its modifier and its days, `-1` when it gives none.
    pub(super) fn modifier(&self, st: &mut State<'_>, value: Option<String>, node: &Node) {
        let Scope::Planet(planet) = self.this() else {
            return;
        };
        let read = match value {
            Some(modifier) => Some((modifier, -1)),
            None => self.field(node, "modifier").and_then(|modifier| {
                match self.numbers(node, ["days"]) {
                    Ok([None]) => Some((modifier, -1)),
                    Ok([Some(days)])
                        if days.fract() == 0.0 && days.abs() <= f64::from(i32::MAX) =>
                    {
                        Some((modifier, days as i32))
                    }
                    _ => None,
                }
            }),
        };
        match read {
            Some(item) => st.planets[planet].modifiers.push(item),
            None => self.note(st, "add_modifier with no modifier or days"),
        }
    }

    pub(super) fn name(&self, st: &mut State<'_>, node: &Node) {
        let name = match node.scalar_str(self.src()) {
            Some(key) => Some(LaidName {
                key: self.put(key),
                variables: Vec::new(),
            }),
            None => self.field(node, "key").map(|key| LaidName {
                key,
                variables: self
                    .field(node, "variable_string")
                    .map(|text| bracketed(&text))
                    .unwrap_or_default(),
            }),
        };
        let Some(name) = name else {
            return self.note(st, "set_name with no key");
        };
        match self.this() {
            Scope::Planet(planet) => st.planets[planet].name = Some(name),
            Scope::Row(row) => {
                let system_name = match &name.variables[..] {
                    [] => None,
                    [variable] if self.names_system(st, variable) => Some(variable.clone()),
                    _ => {
                        let variables = name.variables.join(", ");
                        return self.note(st, &format!("set_name on a row with {variables}"));
                    }
                };
                let laid = &mut st.rows[row].laid;
                laid.name = Some(name.key);
                laid.system_name = system_name;
            }
            _ => self.note(st, &format!("set_name on {}", self.scope_name())),
        }
    }

    /// Whether name variable `variable`, such as `prevprev.GetName`, is the name of the
    /// system.
    fn names_system(&self, st: &State<'_>, variable: &str) -> bool {
        variable
            .strip_suffix(".GetName")
            .and_then(|scope| self.scope_of(st, scope))
            == Some(Scope::System)
    }
}

/// The names a `variable_string` fills in: what stands between each `[` and its `]`.
fn bracketed(text: &str) -> Vec<String> {
    text.split('[')
        .skip(1)
        .filter_map(|part| part.split_once(']').map(|(name, _)| name.to_owned()))
        .collect()
}
