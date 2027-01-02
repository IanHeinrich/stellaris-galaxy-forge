//! What is joined to what: neighbours, jumps, connected components and the systems cut off.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};

use super::{BypassLink, Galaxy, GalaxyGraph};

impl Galaxy {
    /// Each system's neighbours over hyperlanes, both ways round; a system with none maps to
    /// an empty list.
    pub fn lane_adjacency(&self) -> HashMap<u32, Vec<u32>> {
        let mut adjacent: HashMap<u32, Vec<u32>> = HashMap::with_capacity(self.systems.len());
        for system in self.systems.values() {
            adjacent.entry(system.id).or_default();
            for lane in &system.lanes {
                if self.systems.contains_key(&lane.to) {
                    adjacent.entry(system.id).or_default().push(lane.to);
                    adjacent.entry(lane.to).or_default().push(system.id);
                }
            }
        }
        adjacent
    }

    /// `from` and every system within `jumps` hyperlanes of it. A wormhole, a gateway or an
    /// L-Gate is not a jump.
    pub fn within_jumps(&self, from: &BTreeSet<u32>, jumps: usize) -> BTreeSet<u32> {
        self.jumps_up_to(from, Some(jumps)).into_keys().collect()
    }

    /// The hyperlane jumps from the nearest of `from` to each system a lane reaches, `from`
    /// itself at 0. A wormhole, a gateway or an L-Gate is not a jump.
    pub fn jumps_from(&self, from: &BTreeSet<u32>) -> HashMap<u32, usize> {
        self.jumps_up_to(from, None)
    }

    fn jumps_up_to(&self, from: &BTreeSet<u32>, limit: Option<usize>) -> HashMap<u32, usize> {
        let adjacent = self.lane_adjacency();
        let mut reached: HashMap<u32, usize> = from.iter().map(|&id| (id, 0)).collect();
        let mut frontier: Vec<u32> = from.iter().copied().collect();
        let mut step = 0;
        while !frontier.is_empty() && limit.is_none_or(|limit| step < limit) {
            step += 1;
            let mut next = Vec::new();
            for id in frontier {
                for &to in adjacent.get(&id).map(Vec::as_slice).unwrap_or_default() {
                    if let Entry::Vacant(slot) = reached.entry(to) {
                        slot.insert(step);
                        next.push(to);
                    }
                }
            }
            frontier = next;
        }
        reached
    }

    /// Connected components over lanes and wormholes (undirected); each sorted by id,
    /// largest first, and the one holding the lowest id first among equals.
    pub fn components(&self) -> Vec<Vec<u32>> {
        self.components_over(true)
    }

    /// [`Self::components`] over hyperlanes alone.
    pub fn lane_components(&self) -> Vec<Vec<u32>> {
        self.components_over(false)
    }

    fn components_over(&self, wormholes: bool) -> Vec<Vec<u32>> {
        let mut adjacent = self.lane_adjacency();
        // A wormhole names both its ends and works from the start; a gateway or an L-Gate
        // reaches anywhere only once it is open, so neither is an edge here.
        for link in &self.bypasses {
            if let BypassLink::Wormhole { a, b } = *link
                && wormholes
                && self.systems.contains_key(&a)
                && self.systems.contains_key(&b)
            {
                adjacent.entry(a).or_default().push(b);
                adjacent.entry(b).or_default().push(a);
            }
        }
        let mut seen = HashSet::with_capacity(self.systems.len());
        let mut components = Vec::new();
        let mut ids: Vec<u32> = self.systems.keys().copied().collect();
        ids.sort_unstable();
        for start in ids {
            if !seen.insert(start) {
                continue;
            }
            let mut component = vec![start];
            let mut stack = vec![start];
            while let Some(id) = stack.pop() {
                for &next in adjacent.get(&id).map(Vec::as_slice).unwrap_or(&[]) {
                    if seen.insert(next) {
                        component.push(next);
                        stack.push(next);
                    }
                }
            }
            component.sort_unstable();
            components.push(component);
        }
        components.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a[0].cmp(&b[0])));
        components
    }
}

impl GalaxyGraph {
    /// Systems no longer connected to the bulk of the component they were in at build:
    /// for each baseline component, the current component holding most of its members is
    /// its home; members anywhere else are separated, and so is a system added since build
    /// that stands in no home. Sorted by id. O(V+E).
    pub fn separated_systems(&self, components: &[Vec<u32>]) -> Vec<u32> {
        let current = membership(components);
        // Per baseline component, how many members each current component holds.
        let mut counts: HashMap<(usize, usize), usize> = HashMap::new();
        for (id, &baseline) in &self.baseline_component {
            if let Some(&now) = current.get(id) {
                *counts.entry((baseline, now)).or_default() += 1;
            }
        }
        // Home = the current component with the most members; ties go to the one that sorts
        // first in `components` (largest, then smallest id), which is deterministic.
        let mut home: HashMap<usize, (usize, usize)> = HashMap::new();
        let mut keys: Vec<_> = counts.keys().copied().collect();
        keys.sort_unstable();
        for (baseline, now) in keys {
            let n = counts[&(baseline, now)];
            let best = home.entry(baseline).or_insert((now, n));
            if n > best.1 {
                *best = (now, n);
            }
        }
        let mut separated: Vec<u32> = self
            .baseline_component
            .iter()
            .filter(|(id, baseline)| {
                current
                    .get(id)
                    .is_some_and(|now| home.get(baseline).is_some_and(|h| h.0 != *now))
            })
            .map(|(&id, _)| id)
            .collect();
        let homes: HashSet<usize> = home.values().map(|&(now, _)| now).collect();
        separated.extend(current.iter().filter_map(|(&id, now)| {
            (!self.baseline_component.contains_key(&id) && !homes.contains(now)).then_some(id)
        }));
        separated.sort_unstable();
        separated
    }
}

/// System id → index of its component in `components`.
pub(super) fn membership(components: &[Vec<u32>]) -> HashMap<u32, usize> {
    components
        .iter()
        .enumerate()
        .flat_map(|(i, c)| c.iter().map(move |&id| (id, i)))
        .collect()
}
