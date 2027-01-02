//! What a trigger block's text says, as a [`Condition`].

use std::borrow::Cow;

use sgf_core::cst::Node;

use super::{COUNCIL_TRAIT, COUNTED, Comparison, Condition, IF, connective, is_leader_scope};
use crate::install::inline_script::key_at;
use crate::install::script::written;
use crate::install::walk::Script;
use crate::scripts::scope::{FlagVerb, planet_flag};

const LIMIT: &str = "limit";

/// The checks of a leader, its species and its empire that are read as a [`Condition::Is`]. A
/// subject answers those it knows by key, and leaves any other unknown.
const NAMED: [&str; 18] = [
    "gender",
    "leader_class",
    "has_leader_flag",
    "is_species_class",
    "has_government",
    "has_trait",
    "has_ethic",
    "has_authority",
    "has_origin",
    "has_civic",
    "has_valid_civic",
    "has_country_flag",
    "is_scope_type",
    "has_technology",
    "has_tradition",
    "has_active_tradition",
    "has_ascension_perk",
    "uses_ship_category",
];

pub(super) struct Compiler<'a> {
    pub(super) src: &'a [u8],
    pub(super) number: &'a dyn Fn(&str) -> Option<f64>,
    /// The walk an effect script's block is read in.
    pub(super) walk: Option<&'a Script<'a>>,
}

impl Compiler<'_> {
    fn put<'t>(&self, text: &'t str) -> Cow<'t, str> {
        match self.walk {
            Some(walk) => walk.put(text),
            None => Cow::Borrowed(text),
        }
    }

    /// A block's keyed children but those keyed `skip`, an implicit `AND`; bare items such as
    /// `optimize_memory` say nothing. A scalar where a block belongs is unknown.
    pub(super) fn block(&self, node: &Node, skip: &[&str]) -> Condition {
        if node.scalar_span().is_some() {
            return Condition::Unknown(node.key_str(self.src).unwrap_or_default().to_owned());
        }
        Condition::All(self.group(node, skip))
    }

    /// What a block's keyed children but those keyed `skip` ask, an `if` and the `else_if` and
    /// `else` right after it as one.
    fn group(&self, node: &Node, skip: &[&str]) -> Vec<Condition> {
        let items = node.children();
        let kept: Vec<(usize, usize)> = self
            .kept(node)
            .into_iter()
            .filter(|(at, _)| {
                (items[*at].key_str(self.src)).is_some_and(|key| !skip.contains(&key))
            })
            .collect();
        let mut out = Vec::new();
        let mut rest = kept.as_slice();
        while let [(at, closes), after @ ..] = rest {
            rest = after;
            out.push(if self.is_block(&items[*at], IF) {
                self.branches(items, *at, &mut rest)
            } else {
                self.condition(items, *at, *closes)
            });
        }
        out
    }

    /// The places of a block's children, each with how many brackets end its value; in a walk,
    /// of those its `[[PARAM] … ]` blocks keep.
    fn kept(&self, node: &Node) -> Vec<(usize, usize)> {
        let items = node.children();
        let Some(walk) = self.walk else {
            return (0..items.len()).map(|at| (at, 0)).collect();
        };
        let kept = walk.children(node);
        kept.iter()
            .filter_map(|kept| {
                let at = items
                    .iter()
                    .position(|item| std::ptr::eq(item, kept.node))?;
                Some((at, kept.closes))
            })
            .collect()
    }

    /// Whether `node` is a block keyed `key`, its case as the game ignores it.
    fn is_block(&self, node: &Node, key: &str) -> bool {
        node.scalar_span().is_none()
            && (node.key_str(self.src)).is_some_and(|written| written.eq_ignore_ascii_case(key))
    }

    /// The branch `items[at]` writes and those of `rest` that follow it, which are taken off.
    fn branches(&self, items: &[Node], at: usize, rest: &mut &[(usize, usize)]) -> Condition {
        let node = &items[at];
        let limit = node.find(LIMIT, self.src);
        let next = rest.split_first().filter(|((next, _), _)| {
            let is = |key| self.is_block(&items[*next], key);
            is("else_if") || is("else")
        });
        let other = match next {
            Some((&(next, _), after)) => {
                *rest = after;
                if self.is_block(&items[next], "else") {
                    self.block(&items[next], &[])
                } else {
                    self.branches(items, next, rest)
                }
            }
            None => Condition::All(Vec::new()),
        };
        Condition::If {
            limit: Box::new(limit.map_or_else(
                || Condition::All(Vec::new()),
                |limit| self.block(limit, &[]),
            )),
            then: Box::new(self.block(node, &[LIMIT])),
            other: Box::new(other),
        }
    }

    /// The condition `siblings[at]` writes, read with the statements that follow it when
    /// they are the rest of its inline maths, its value without the `closes` brackets that
    /// end conditional blocks.
    fn condition(&self, siblings: &[Node], at: usize, closes: usize) -> Condition {
        let node = &siblings[at];
        let key = self.put(key_at(siblings, at, self.src).unwrap_or_default());
        let key = key.as_ref();
        let value = node
            .scalar_str(self.src)
            .map(|v| self.put(&v[..v.len() - closes.min(v.len())]));
        let value = value.as_deref();
        let yes = match value {
            Some("yes") => Some(true),
            Some("no") => Some(false),
            _ => None,
        };
        let unknown = || Condition::Unknown(key.to_owned());
        let block = |make: fn(Vec<Condition>) -> Condition| match value {
            None => make(self.group(node, &[])),
            Some(_) => unknown(),
        };
        let flag = |make: fn(bool) -> Condition| yes.map_or_else(unknown, make);
        let named =
            |make: fn(String) -> Condition| value.map_or_else(unknown, |v| make(v.to_owned()));
        if let Some(make) = connective(key) {
            return block(make);
        }
        if self.walk.is_some() {
            match key {
                "is_megastructure_type" => return named(Condition::MegastructureType),
                "graphical_culture" => return named(Condition::GraphicalCulture),
                "check_variable" => return self.check_variable(node).unwrap_or_else(unknown),
                _ => {}
            }
        }
        match key {
            "always" => flag(Condition::Always),
            "host_has_dlc" => named(Condition::HostDlc),
            "has_star_flag" => named(Condition::StarFlag),
            "has_global_flag" => named(Condition::GlobalFlag),
            "is_country_type" => named(Condition::CountryType),
            "exists" => named(Condition::Exists),
            "is_inside_nebula" => flag(Condition::InsideNebula),
            "is_planet_class" => named(Condition::PlanetClass),
            "uses_district_set" => named(Condition::DistrictSet),
            "is_star_class" => named(Condition::StarClass),
            "has_climate" => named(Condition::Climate),
            "has_deposit" => named(Condition::HasDeposit),
            "has_modifier" => named(Condition::HasModifier),
            _ if planet_flag(key) == Some(FlagVerb::Has) => named(Condition::PlanetFlag),
            "has_deposit_for" => named(Condition::DepositFor),
            "is_star" => flag(Condition::Star),
            "is_primary_star" => flag(Condition::PrimaryStar),
            "is_moon" => flag(Condition::Moon),
            "is_asteroid" => flag(Condition::Asteroid),
            "is_colonizable" => flag(Condition::Colonizable),
            "planet_size" => self.size(siblings, at).unwrap_or_else(unknown),
            "num_modifiers" => self
                .comparison(siblings, at)
                .map(|(cmp, n)| Condition::Modifiers(cmp, n))
                .unwrap_or_else(unknown),
            _ if COUNTED.contains(&key) => self
                .comparison(siblings, at)
                .map(|(cmp, n)| Condition::Count(key.to_owned(), cmp, n))
                .unwrap_or_else(unknown),
            COUNCIL_TRAIT => (node.find("TRAIT", self.src))
                .and_then(|name| name.scalar_str(self.src))
                .map(|name| Condition::Is(key.to_owned(), self.put(name).into_owned()))
                .unwrap_or_else(unknown),
            _ => match (yes, value) {
                (Some(want), _) => Condition::Call(key.to_owned(), want),
                (None, Some(value)) if NAMED.contains(&key) => {
                    Condition::Is(key.to_owned(), value.to_owned())
                }
                (None, None) if self.reads_scope(key) => {
                    Condition::Scoped(key.to_owned(), Box::new(block(Condition::All)))
                }
                _ => unknown(),
            },
        }
    }

    /// Whether the block under `key`, no condition of its own, is kept as a
    /// [`Condition::Scoped`].
    fn reads_scope(&self, key: &str) -> bool {
        self.walk.is_some() || is_leader_scope(key)
    }

    /// `check_variable = { which = … value > … }`.
    fn check_variable(&self, node: &Node) -> Option<Condition> {
        let which = self.put(node.find("which", self.src)?.scalar_str(self.src)?);
        let items = node.children();
        let at = items
            .iter()
            .position(|item| item.key_str(self.src) == Some("value"))?;
        let (cmp, value) = self.comparison(items, at)?;
        Some(Condition::CheckVariable {
            which: which.into_owned(),
            cmp,
            value,
        })
    }

    /// `planet_size < 15`: the operator is whatever the file writes between key and value.
    fn size(&self, siblings: &[Node], at: usize) -> Option<Condition> {
        let (cmp, n) = self.comparison(siblings, at)?;
        Some(Condition::Size(cmp, n))
    }

    /// The operator and number of `key < n`.
    fn comparison(&self, siblings: &[Node], at: usize) -> Option<(Comparison, f64)> {
        let node = &siblings[at];
        let key = node.key?;
        let value = node.scalar_span()?;
        let op = std::str::from_utf8(self.src.get(key.end..value.start)?).ok()?;
        let cmp = Comparison::parse(op.trim())?;
        let n = (self.number)(&self.put(&written(siblings, at, self.src)?))?;
        Some((cmp, n))
    }
}
