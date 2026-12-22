//! A new leader for an empire, rolled as the game rolls one: their name, age, background and
//! first trait. What the game's modifiers add to a leader's age or level is not in the save.

use std::collections::BTreeMap;

use sgf_core::entity::{EntityError, get_new_leader_origin};
use sgf_core::projections::name::NameTemplate;
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{LeaderBackground, NewLeader, NewLeaderOrigin, OriginPops};
use sgf_core::views::leaders::LeaderView;

use crate::GameData;
use crate::install::script;
use crate::leader_offer::Candidate;
use crate::registries::background_weights::{self, BackgroundWeightsByKey};
use crate::registries::leader_traits;
use crate::registries::name_lists::{self, FEMALE, MALE, NameLists};
use crate::registries::species_classes::LeaderAges;
use crate::rng::Rng;

/// The traits a new leader has: `LEADER_TRAIT_SELECTION_LEVELS` counts level 1.
const FIRST_TRAITS: usize = 1;
/// What a stratum weighs that sets no weight for every leader, and what a job adds to its 1.
const STRATUM_WEIGHT: f64 = 1.0;
const JOB_WEIGHT: f64 = 0.0;

/// The definitions only a new leader needs.
#[derive(Debug)]
pub(crate) struct Recruits {
    name_lists: NameLists,
    jobs: BackgroundWeightsByKey,
    strata: BackgroundWeightsByKey,
    /// The ages the species traits that set any give a new leader, by trait.
    trait_ages: BTreeMap<String, LeaderAges>,
}

/// A leader of `class` for country `country` to add, the same each time for the same `seed`;
/// `None` for a class `gd` does not define, and for a country that takes no leaders.
pub fn roll_new_leader(
    gd: &GameData,
    session: &Session,
    country: u32,
    class: &str,
    seed: u64,
) -> Result<Option<NewLeader>, EntityError> {
    let origin = get_new_leader_origin(session.doc(), country)?;
    let (Some(origin), Some(def)) = (origin, gd.leader_classes.get(class)) else {
        return Ok(None);
    };
    let recruits = gd.recruits();
    let defaults = &origin.defaults;
    let mut rng = Rng::new(seed);
    let species_class = origin.species_class.as_ref();
    let genderless = species_class
        .and_then(|class| gd.species_classes.get(class))
        .is_some_and(|def| !def.gendered);
    let gender = match defaults.gender.as_deref() {
        _ if genderless => None,
        None | Some("not_set") => rng.pick(&[FEMALE, MALE]).copied().map(str::to_owned),
        Some("indeterminable") => None,
        one => one.map(str::to_owned),
    };
    let leader = LeaderView {
        class: class.to_owned(),
        level: 1,
        gender: gender.clone(),
        ..LeaderView::default()
    };
    let candidate = Candidate::of(gd, session, country, leader)?;
    let name = defaults
        .name_list
        .as_ref()
        .and_then(|list| {
            recruits
                .name_lists
                .get(list)?
                .draw(&mut rng, gender.as_deref())
        })
        .unwrap_or_else(|| NameTemplate::plain(class));
    let age = age(gd, &origin, &mut rng);
    let traits = match def.traited {
        true => candidate.draw_usual(&mut rng, FIRST_TRAITS),
        false => Vec::new(),
    };
    let from = Background::draw(gd, &candidate, class, &origin, &mut rng);
    Ok(Some(NewLeader {
        class: class.to_owned(),
        species: defaults.species,
        portrait: defaults.portrait.clone(),
        name,
        age,
        level: 1,
        gender,
        traits,
        ethic: from.ethic,
        job: from.job,
        background_stratum: from.stratum.filter(|_| defaults.stratum),
        background: from.colony.or(defaults.background),
        ..NewLeader::default()
    }))
}

/// An age in the range of the species' class, else of its first trait that sets one, else of the
/// defines. The game says it draws one on a bell curve and not which, so this one is a guess.
fn age(gd: &GameData, origin: &NewLeaderOrigin, rng: &mut Rng) -> u32 {
    let class = origin.species_class.as_ref();
    let mut traits = origin.species_traits.iter();
    let LeaderAges { min, max } = class
        .and_then(|class| gd.species_classes.get(class)?.leader_ages)
        .or_else(|| traits.find_map(|key| gd.recruits().trait_ages.get(key).copied()))
        .unwrap_or(gd.leader_ages);
    let mut one = || rng.int(min.into(), max.into());
    u32::try_from(i64::midpoint(one(), one())).unwrap_or(min)
}

/// What a leader was before.
#[derive(Default)]
struct Background {
    colony: Option<LeaderBackground>,
    ethic: Option<String>,
    stratum: Option<String>,
    job: Option<String>,
}

impl Background {
    /// Drawn from the pops of `origin`: a group of them, then one of its ethics and one of its
    /// jobs, with the colony the group is on. A leader from none of them has the ruler's ethic,
    /// and one of a gestalt no job.
    fn draw(
        gd: &GameData,
        candidate: &Candidate<'_>,
        class: &str,
        origin: &NewLeaderOrigin,
        rng: &mut Rng,
    ) -> Self {
        let Recruits { jobs, strata, .. } = gd.recruits();
        let held = &candidate.government.ethics;
        let ethics: Vec<&str> = held
            .iter()
            .map(|key| {
                let regular = gd.ethics.get(key).and_then(|def| def.regular.as_deref());
                regular.unwrap_or(key)
            })
            .collect();
        let weigh = |weights: &BackgroundWeightsByKey, key: &str, base| {
            let weights = weights.get(key);
            weights.map_or(base, |each| each.evaluate(candidate, class, &ethics, base))
        };
        let groups: Vec<(&OriginPops, f64)> = origin
            .pops
            .iter()
            .map(|pops| {
                let stratum = pops.stratum.as_ref();
                let weight =
                    stratum.map_or(STRATUM_WEIGHT, |key| weigh(strata, key, STRATUM_WEIGHT));
                (pops, pops.size * weight.max(0.0))
            })
            .collect();
        let group = rng.weighted(&groups).copied();
        let ethic = group
            .and_then(|pops| rng.weighted(&pops.ethics).cloned())
            .or_else(|| origin.defaults.ethic.clone());
        let colony = group.and_then(|pops| pops.background);
        let gestalt = (ethic.as_ref())
            .and_then(|ethic| gd.ethics.get(ethic))
            .is_some_and(|def| def.gestalt);
        let Some(pops) = group.filter(|_| !gestalt) else {
            return Self {
                colony,
                ethic,
                ..Self::default()
            };
        };
        let worked: Vec<(&String, f64)> = pops
            .jobs
            .iter()
            .map(|(job, at)| (job, at * (1.0 + weigh(jobs, job, JOB_WEIGHT))))
            .collect();
        // The game draws any job when none has a weight above zero.
        let job = match rng.weighted(&worked) {
            Some(job) => Some(*job),
            None => rng.pick(&worked).map(|(job, _)| *job),
        };
        Self {
            colony,
            ethic,
            stratum: pops.stratum.clone(),
            job: job.cloned(),
        }
    }
}

impl GameData {
    pub(crate) fn recruits(&self) -> &Recruits {
        self.recruits.get_or_init(|| {
            let (layout, vars) = (&self.layout, &self.variables);
            let mut unreported = Vec::new();
            let mut weights = |dir| background_weights::load(layout, dir, vars, &mut unreported);
            let jobs = weights(background_weights::JOBS_DIR);
            let strata = weights(background_weights::STRATA_DIR);
            let traits = script::parse_dir(layout, leader_traits::DIR, vars, &mut unreported);
            Recruits {
                name_lists: name_lists::load(layout, vars, &mut unreported),
                jobs,
                strata,
                trait_ages: traits
                    .into_iter()
                    .filter_map(|(key, def)| Some((key, LeaderAges::read(&def)?)))
                    .collect(),
            }
        })
    }
}
