//! m1_disguise's gates (job 2352; specs/sly3/missions.md 4.1a): the job's module pairs each gate guard with a task
//! and makes that task current on task event 80 from the guard's current instance.
//!
//! - **Stand-in [I]** (open: what raises task event 80, a state of the task / job base routine, and how the disguise
//!   works, methods 2707 / 2708): while a gate's task is available (state 1) and the player is Sly, standing within
//!   [`REACH`] of the gate guard's current instance, the task event 80 is raised once with that instance. Sly counts
//!   as in disguise throughout the job (the disguise itself is not modelled).

use alloc::collections::BTreeSet;

use engine::game::sly2_jobs::Jobs;
use engine::gang::sly3::Member;
use engine::object::Handle;
use engine::world::World;

/// The job's (gate guard, task) pairs.
pub const GATES: [(i32, i32); 4] = [(139877, 2357), (139878, 2371), (139879, 2385), (139879, 2388)];
/// Task event 80: the gate guard accepts the disguise (interpretation).
pub const ACCEPT_EVENT: u32 = 80;
/// How near Sly must stand to the gate guard (working value).
pub const REACH: f32 = 400.0;

/// The gates' stand-in state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gates {
    /// The tasks event 80 was raised for.
    pub raised: BTreeSet<i32>,
}

/// The gate guard's current instance: the object it placed when the ID names a placement, else the object.
pub fn instance(world: &World, gate: i32) -> Option<Handle> {
    let h = world.find_sly3_id(gate, None)?;
    if world.class(h) == Some(formats_sly3::stream::PLACEMENT) { world.children(h).next().or(Some(h)) } else { Some(h) }
}

impl Gates {
    /// One frame.
    pub fn update(&mut self, world: &World, jobs: &mut Jobs) {
        let Some(player) = world.player else { return };
        if world.class(player).and_then(Member::from_class) != Some(Member::Sly) {
            return;
        }
        let Some(at) = world.position(player) else { return };
        for (gate, task) in GATES {
            if self.raised.contains(&task) || jobs.task_state(task) != Some(1) {
                continue;
            }
            let Some(guard) = instance(world, gate) else { continue };
            let Some(g) = world.position(guard) else { continue };
            let d = [g[0] - at[0], g[1] - at[1], g[2] - at[2]];
            if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= REACH * REACH {
                self.raised.insert(task);
                jobs.task_event(ACCEPT_EVENT, Some(guard));
            }
        }
    }
}
