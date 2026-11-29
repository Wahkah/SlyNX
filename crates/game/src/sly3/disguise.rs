//! m1_disguise's gates (job 2352; specs/sly3/missions.md 4.1a; m1_heist's too): the job's module pairs each gate guard with a task
//! and makes that task current on task event 80 from the guard's current instance.
//!
//! - **Stand-in [I]** (open: what raises task event 80, a state of the task / job base routine, and how the disguise
//!   works, methods 2707 / 2708): while a disguise job runs ([`JOBS`]: m1_disguise 2352 and m1_heist 2419, whose
//!   2426 its own module makes current on event 80 from 140132's instance) and the player is Sly, each time Sly comes
//!   within [`REACH`] of a guard ([`GUARD_CLASSES`]: 58, the gate guards among them, and 62, m1_heist's boss copy
//!   140133 at the double door [I]), task event 80 is raised once with that
//!   guard; it is raised again only after Sly has left the guard's reach. Sly counts as in disguise throughout the
//!   job (the disguise itself is not modelled).
//! - Gate 3 (missions.md 4.1b): 2385's own module starts 2387 on an event 80 from a guard other than 139879 once
//!   2385 has been current; 2387's second run requests 2385 → 2, which opens 2388. So the disguise is accepted twice by
//!   another guard before 139879 lets Sly through.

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

/// The jobs event 80 is raised in (working choice [I]: the two jobs with disguise gates; other jobs' modules are
/// left without it).
pub const JOBS: [i32; 2] = [2352, 2419];
/// The guards' class.
pub const GUARD_CLASS: i16 = 58;
/// The classes the stand-in raises event 80 for: the guards and the lion boss's class (m1_heist's 140133, who walks
/// Sly through the double door; working choice [I]).
pub const GUARD_CLASSES: [i16; 2] = [GUARD_CLASS, 62];

/// The gates' stand-in state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gates {
    /// The guards Sly stood within reach of last frame, by slot.
    pub near: BTreeSet<u32>,
    /// How many times event 80 was raised.
    pub raised: u32,
}

/// The gate guard's current instance: the object it placed when the ID names a placement, else the object.
pub fn instance(world: &World, gate: i32) -> Option<Handle> {
    let h = world.find_sly3_id(gate, None)?;
    if world.class(h) == Some(formats_sly3::stream::PLACEMENT) { world.children(h).next().or(Some(h)) } else { Some(h) }
}

impl Gates {
    /// One frame.
    pub fn update(&mut self, world: &World, jobs: &mut Jobs) {
        let in_job = jobs.job.is_some_and(|k| JOBS.contains(&jobs.graph.jobs[k].id));
        let sly = world.player.filter(|&p| world.class(p).and_then(Member::from_class) == Some(Member::Sly));
        let Some(at) = sly.filter(|_| in_job).and_then(|p| world.position(p)) else {
            self.near.clear();
            return;
        };
        let near: BTreeSet<u32> = world
            .handles()
            .filter(|&h| world.class(h).is_some_and(|c| GUARD_CLASSES.contains(&c)) && world.in_world(h))
            .filter(|&h| world.position(h).is_some_and(|g| within_reach(at, g)))
            .filter_map(|h| world.slot(h))
            .collect();
        for &k in near.difference(&self.near) {
            if let Some(h) = world.handle(k) {
                self.raised += 1;
                jobs.task_event(ACCEPT_EVENT, Some(h));
            }
        }
        self.near = near;
    }
}

/// Whether Sly at `at` stands within [`REACH`] of the gate guard at `guard`.
pub fn within_reach(at: [f32; 3], guard: [f32; 3]) -> bool {
    let d = [guard[0] - at[0], guard[1] - at[1], guard[2] - at[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= REACH * REACH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_80_reach_is_a_sphere_of_400_units() {
        let g = [1000.0, -200.0, 50.0];
        assert!(within_reach(g, g));
        assert!(within_reach([g[0] + REACH, g[1], g[2]], g));
        assert!(!within_reach([g[0] + REACH + 1.0, g[1], g[2]], g));
        // Height counts too: standing on a roof above the guard is out of reach.
        assert!(!within_reach([g[0], g[1], g[2] + REACH + 1.0], g));
        let k = REACH / 2.0;
        assert!(within_reach([g[0] + k, g[1] + k, g[2] + k], g));
    }

    #[test]
    fn gate_pairs_follow_the_job_module() {
        // Gate 3's guard serves both its first try and its final pass.
        assert_eq!(GATES.iter().filter(|g| g.0 == 139879).map(|g| g.1).collect::<alloc::vec::Vec<_>>(), [2385, 2388]);
    }
}
