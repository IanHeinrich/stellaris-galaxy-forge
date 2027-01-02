//! What the install's ring worlds leave beside their planets and rows, whatever stage their
//! quadrants are at: what a kept system has of its ring.

use sgf_core::ops::{NewRingWorld, RingMarks, RingQuadrant};

use super::ring_world::{RingStage, chains, quadrants, ring_world, section_prefix};
use crate::GameData;
use crate::install::walk::once;

impl GameData {
    /// What each ring world chain of the install leaves at any stage, worked out once for these
    /// registries.
    pub fn ring_marks(&self) -> &RingMarks {
        self.structures
            .ring_marks
            .get_or_init(|| lay_out_stages(self))
    }
}

/// Each chain's ring from none of its quadrants finished to all of them, as its build goes, then
/// restored, ruined and damaged: alone in its system, and beside the rings nearer the star, which
/// take the first of the flags that count sections.
fn lay_out_stages(gd: &GameData) -> RingMarks {
    let mut marks = RingMarks::default();
    let mut held: Vec<String> = Vec::new();
    for (_, key) in chains(gd) {
        let count = quadrants(gd, key).unwrap_or(4);
        let built = (0..=count).map(|done| {
            let mut stages = vec![RingStage::Finished; done];
            stages.resize(count, RingStage::Frame);
            stages
        });
        let whole = [RingStage::Restored, RingStage::Ruined, RingStage::Damaged];
        for stages in built.chain(whole.map(|stage| vec![stage; count])) {
            for held in [&[][..], &held] {
                if let Ok(ring) = ring_world(gd, key, &stages, None, held) {
                    add(&mut marks, ring);
                }
            }
        }
        let counted = marks.system_flags.iter();
        for flag in counted.filter(|flag| section_prefix(flag).is_some()) {
            once(&mut held, flag.clone());
        }
    }
    marks
}

fn add(marks: &mut RingMarks, ring: NewRingWorld) {
    for flag in ring.system_flags {
        once(&mut marks.system_flags, flag);
    }
    for variable in ring.system_variables {
        once(&mut marks.system_variables, variable.name);
    }
    for flag in ring.star_flags {
        once(&mut marks.star_flags, flag);
    }
    let segments = ring
        .quadrants
        .into_iter()
        .flat_map(|quadrant| match quadrant {
            RingQuadrant::Finished { segments }
            | RingQuadrant::Restored { segments }
            | RingQuadrant::Damaged { segments } => segments,
            RingQuadrant::Frame { .. } | RingQuadrant::Ruined { .. } => Vec::new(),
        });
    for flag in segments.flat_map(|segment| segment.planet.flags) {
        once(&mut marks.section_flags, flag);
    }
}
