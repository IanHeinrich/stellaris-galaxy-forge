//! Several systems' initializers, spawns or fallen empire zones as one undo step: a
//! `Batch` of the singular op per entry, named as the app names it.

use sgf_core::format::scenario::FeZone;
use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_core::projections::galaxy::SpawnScript;

fn batch<T>(entries: Vec<(u32, T)>, key: &'static str, op: impl Fn(u32, T) -> Op) -> Op {
    Op::Batch {
        description: Message::new(key).count(entries.len()),
        ops: entries
            .into_iter()
            .map(|(id, value)| op(id, value))
            .collect(),
    }
}

pub fn initializers(entries: Vec<(u32, Option<String>)>) -> Op {
    batch(entries, "ops.set_initializer_of", |system, initializer| {
        Op::SetInitializer {
            system,
            initializer,
        }
    })
}

pub fn spawn_weights(entries: Vec<(u32, Option<f64>)>) -> Op {
    batch(entries, "ops.set_spawn_weights", |system, base| {
        Op::SetSpawnWeight { system, base }
    })
}

pub fn spawn_scripts(entries: Vec<(u32, Option<SpawnScript>)>) -> Op {
    batch(entries, "ops.set_spawn_scripts", |system, script| {
        Op::SetSpawnScript { system, script }
    })
}

pub fn fe_zones(entries: Vec<(u32, Option<FeZone>)>) -> Op {
    batch(entries, "ops.recomputed_fe_zones", |system, zone| {
        Op::SetFeZone { system, zone }
    })
}
