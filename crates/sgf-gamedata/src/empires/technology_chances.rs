//! How likely the game is to deal each technology it can offer an empire: the weights it draws
//! them by, as far as the save settles them, and the chance those give each of being drawn.

use std::collections::HashSet;

use sgf_core::archive;
use sgf_core::date::GameDate;
use sgf_core::entity;
use sgf_core::session::Session;

use crate::condition::{OWNED_PLANETS, YEARS_PASSED};
use crate::empires::technology_offers::Researcher;
use crate::registries::technologies::{Counted, Technologies, TechnologyDef, TierWeight};

/// What the weights of the technologies ask beside what an empire is and has researched; `None`
/// for what the save does not say.
#[derive(Debug, Default)]
pub struct Circumstances {
    years_passed: Option<f64>,
    planets: Option<f64>,
    pub(crate) council_traits: Option<HashSet<String>>,
}

impl Circumstances {
    pub fn read(session: &Session, country: u32) -> Self {
        let (doc, graph) = (session.doc(), session.graph());
        let today = (archive::parse_meta(doc.meta()).ok())
            .and_then(|meta| meta.date.parse::<GameDate>().ok());
        let leaders = entity::get_leaders(doc, graph, country).ok();
        Self {
            years_passed: today.map(|today| today.years_since(GameDate::START) as f64),
            planets: (graph.countries.iter())
                .find(|each| each.id == country)
                .map(|each| f64::from(each.colony_count)),
            council_traits: leaders.map(|leaders| {
                (leaders.into_iter())
                    .filter(|leader| leader.ruler || leader.council_seat.is_some())
                    .flat_map(|leader| leader.traits)
                    .collect()
            }),
        }
    }

    pub(crate) fn count(&self, key: &str) -> Option<f64> {
        match key {
            YEARS_PASSED => self.years_passed,
            OWNED_PLANETS => self.planets,
            _ => None,
        }
    }
}

/// What `tier` makes the weight of its technologies times for the empire.
pub fn tier_factor(tier: &TierWeight, defs: &Technologies, empire: &Researcher<'_>) -> f64 {
    let held = |counts: &dyn Fn(&TechnologyDef) -> bool| {
        (defs
            .iter()
            .filter(|def| counts(def) && empire.holds(&def.key)))
        .count() as f64
    };
    let added = tier.each.iter().map(|(counted, each)| {
        each * match counted {
            Counted::OfTier(tier) => held(&|def| def.tier == *tier),
            Counted::Repeatable => held(&|def| def.repeats.is_some()),
        }
    });
    tier.base + added.sum::<f64>()
}

/// A technology in the running for the next options: the least and the most it could weigh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entrant {
    pub least: f64,
    pub most: f64,
}

/// The chance an [`Entrant`] is among the options drawn, at its least weight and at its most. The
/// others count at their least weight, the reading that came closest to what the game dealt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Odds {
    pub least: f64,
    pub most: f64,
}

/// The odds each of `entrants` has when the game draws `options` of them, one after another by
/// weight.
pub fn odds(entrants: &[Entrant], options: usize) -> Vec<Odds> {
    let least: Vec<f64> = entrants.iter().map(|each| each.least).collect();
    let own = entrants.iter().map(|each| [each.least, each.most]);
    (drawn(&least, options, &own.collect::<Vec<_>>()).into_iter())
        .map(|[least, most]| Odds { least, most })
        .collect()
}

/// How far apart, in the logarithm of time, [`drawn`] samples. The sum over them is exact to
/// more digits than a chance is shown with.
const STEP: f64 = 0.25;

/// The chance each of `weights` has of being among the `options` drawn one after another by
/// weight, would it weigh each of its `own` instead.
///
/// Drawing by weight is the same as letting each arrive after a random time, exponential in its
/// weight, and taking the first. So the chance is the sum, over the times one can arrive at, of
/// fewer than `options` of the others being there before it.
fn drawn(weights: &[f64], options: usize, own: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut chances = vec![[0.0; 2]; weights.len()];
    let all = || (weights.iter().chain(own.iter().flatten()).copied()).filter(|w| *w > 0.0);
    let (slowest, fastest) = (all().fold(f64::MAX, f64::min), all().fold(0.0, f64::max));
    if options == 0 || fastest == 0.0 {
        return chances;
    }
    let (first, last) = ((1e-9 / fastest).ln(), (40.0 / slowest).ln());
    // How likely each number of the technologies before one is to have arrived, a row for each.
    let mut before = vec![0.0; (weights.len() + 1) * options];
    for step in 0..=((last - first) / STEP).ceil() as usize {
        let time = (first + step as f64 * STEP).exp();
        let arrived: Vec<f64> = weights.iter().map(|w| -(-w * time).exp_m1()).collect();
        before[..options].fill(0.0);
        before[0] = 1.0;
        for (at, chance) in arrived.iter().enumerate() {
            let (done, next) = before.split_at_mut((at + 1) * options);
            add(&done[at * options..], *chance, &mut next[..options]);
        }
        let mut after = vec![0.0; options];
        after[0] = 1.0;
        for at in (0..weights.len()).rev() {
            let mut so_far = 0.0;
            let mut in_time = 0.0;
            for (ahead, behind) in before[at * options..][..options].iter().rev().zip(&after) {
                so_far += behind;
                in_time += ahead * so_far;
            }
            for (chance, weight) in chances[at].iter_mut().zip(own[at]) {
                *chance += STEP * weight * time * (-weight * time).exp() * in_time;
            }
            let mut wider = vec![0.0; options];
            add(&after, arrived[at], &mut wider);
            after = wider;
        }
    }
    for chance in chances.iter_mut().flatten() {
        *chance = chance.min(1.0);
    }
    chances
}

/// The chances of each number of arrivals in `so_far`, with one more that has arrived with
/// `chance`, into `out`.
fn add(so_far: &[f64], chance: f64, out: &mut [f64]) {
    for (number, out) in out.iter_mut().enumerate() {
        let fewer = number.checked_sub(1).map_or(0.0, |fewer| so_far[fewer]);
        *out = so_far[number] * (1.0 - chance) + fewer * chance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same chances by going through every order of drawing.
    fn by_hand(weights: &[f64], options: usize) -> Vec<f64> {
        let mut chances = vec![0.0; weights.len()];
        let total: f64 = weights.iter().sum();
        if options == 0 || total == 0.0 {
            return chances;
        }
        for (at, weight) in weights.iter().enumerate() {
            let mut left = weights.to_vec();
            left[at] = 0.0;
            chances[at] += weight / total;
            for (chance, later) in chances.iter_mut().zip(by_hand(&left, options - 1)) {
                *chance += weight / total * later;
            }
        }
        chances
    }

    fn entrants(weights: &[f64]) -> Vec<Entrant> {
        let fixed = |&weight| Entrant {
            least: weight,
            most: weight,
        };
        weights.iter().map(fixed).collect()
    }

    fn settled(weights: &[f64], options: usize) -> Vec<f64> {
        let odds = odds(&entrants(weights), options);
        odds.iter().map(|each| each.least).collect()
    }

    #[test]
    fn the_chances_are_those_of_drawing_by_weight() {
        for weights in [
            &[1.0, 2.0, 3.0][..],
            &[95.0, 0.5, 40.0, 1200.0, 7.0, 7.0],
            &[10.0, 0.0, 10.0, 1.0],
        ] {
            for options in 1..=3 {
                for (found, exact) in settled(weights, options)
                    .iter()
                    .zip(by_hand(weights, options))
                {
                    assert!((found - exact).abs() < 1e-6, "{weights:?} {options}");
                }
            }
        }
    }

    #[test]
    fn the_chances_add_up_to_the_options_or_to_the_technologies_when_those_are_fewer() {
        let weights: Vec<f64> = (1..=300).map(|n| f64::from(n * n % 97 + 1) * 0.5).collect();
        for (many, options) in [(300, 5), (300, 12), (6, 5), (5, 5), (3, 5), (0, 5)] {
            let sum: f64 = settled(&weights[..many], options).iter().sum();
            assert!(
                (sum - options.min(many) as f64).abs() < 1e-5,
                "{many}: {sum}"
            );
        }
    }

    #[test]
    fn a_weight_that_is_not_settled_gives_a_range() {
        let mut entrants = entrants(&[10.0; 20]);
        entrants[0].most = 100.0;
        entrants[1].least = 0.0;
        let odds = odds(&entrants, 3);
        assert!(odds[0].least < 0.2 && odds[0].most > 0.6, "{:?}", odds[0]);
        assert_eq!(odds[1].least, 0.0);
        assert!((odds[2].most - odds[2].least).abs() < 1e-9);
    }
}
