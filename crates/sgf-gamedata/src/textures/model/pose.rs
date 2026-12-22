//! A model's first pose: where an entity's idle animation puts the joints of its mesh when it
//! starts. Many portraits' meshes are made standing far above their origin, and only their
//! animation brings them down to it.

use std::collections::HashMap;

use super::mesh::{Mesh, Shape};
use super::space::{Affine, Vec3};

/// Where each joint is against its parent, by the joint's name: joints that share one are in
/// the order of the mesh's.
#[derive(Debug, Default)]
pub(super) struct Pose(pub(super) HashMap<String, Vec<Affine>>);

impl Pose {
    /// What each joint of `shape` does to a vertex bound to it, from where the mesh was made to
    /// where the pose has it. A joint the pose leaves out stays as it was made to its parent.
    pub(super) fn moves(&self, shape: &Shape) -> Vec<Affine> {
        let mut placed: Vec<Affine> = Vec::with_capacity(shape.joints.len());
        let mut met: HashMap<&str, usize> = HashMap::new();
        for joint in &shape.joints {
            let parent = joint
                .parent
                .and_then(|p| Some((shape.joints.get(p)?, *placed.get(p)?)));
            let made = || {
                let own = Affine::from_columns(&joint.inverse_bind).inverse();
                match parent {
                    Some((p, _)) => Affine::from_columns(&p.inverse_bind).then_before(own),
                    None => own,
                }
            };
            let nth = met.entry(&joint.name).or_default();
            let posed = self.0.get(&joint.name).and_then(|all| all.get(*nth));
            *nth += 1;
            let local = posed.copied().unwrap_or_else(made);
            placed.push(parent.map_or(local, |(_, at)| at.then_before(local)));
        }
        shape
            .joints
            .iter()
            .zip(placed)
            .map(|(joint, at)| at.then_before(Affine::from_columns(&joint.inverse_bind)))
            .collect()
    }
}

/// The vertices of `mesh`, each moved by the joints it is bound to; one bound to none stays.
pub(super) fn posed(mesh: &Mesh, moves: &[Affine]) -> Vec<Vec3> {
    mesh.positions
        .iter()
        .enumerate()
        .map(|(vertex, &made)| {
            let mut at = [0.0; 3];
            let mut bound = 0.0;
            for (joint, weight) in mesh.skin.of(vertex) {
                let Some(by) = moves.get(joint) else {
                    continue;
                };
                for (sum, moved) in at.iter_mut().zip(by.apply(made)) {
                    *sum += weight * moved;
                }
                bound += weight;
            }
            if bound > 1e-3 {
                at.map(|sum| sum / bound)
            } else {
                made
            }
        })
        .collect()
}
