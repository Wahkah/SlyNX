//! Projectiles of the turrets, biplanes and combat cars, and the job hook that hands a job's machine to the player.
//!
//! **Projectiles.** A machine that fires adds a [`Projectile`] to `World::shared.vehicles`; [`step`] (once per game
//! step, a marked hook in the game loop) moves each under its gravity and tests it against what lies within its blast
//! radius ([`BLAST_RADIUS`], 200; specs/sly2/vehicles-and-minigames.md 10.4), in this order: guards (class 58), which
//! get `Notice::Hit` from the shooter; other machines, which get `Notice::Hit`; in Sly 2 reactive props, which get
//! an attack of kind `0x100` (3.3); and the gang's characters (not the shooter's driver), which take the contact
//! (kind `0x100`, 10) through `World::shared.gang_hits`. A shot ends at
//! its first hit or when its life runs out. The projectiles' own objects (pool templates, option 1701's templates)
//! are not spawned; the sessions draw a streak for each (`game::shot_marks`). A Sly 2 turret's shots are not among them:
//! its script launches real objects (`flight`, `behavior::sly2_world::Thrown`). Speeds: Sly 3 turret the missiles'
//! default, 800, combat car solved for its target, biplane (Sly 3) option
//! 1703.
//!
//! **Jobs** ([`follow_job`], called with the current job after the job system's step: Sly 2 in the game loop, Sly 3
//! in its session, each a marked hook): when a job begins, the machines already active are noted; while it runs, the
//! first machine of a driveable class that becomes active (a task's switches or script brought it in) is driven
//! (`World::shared.driving`, and the camera follows it); when the job ends the player gets the characters back. A Sly 2
//! machine whose option 884 a script sets is driven while that is true, and never by the guess while it is false. In
//! a Sly 2 hacking job the ship comes by script: the station task's event-19 handler starts sequence 2410, whose
//! command 670 adds the ship's placement (vehicles-and-minigames.md 10.3).

use alloc::string::String;
use alloc::vec::Vec;

use crate::behavior::sly2_sensors::{GangHit, characters};
use crate::math::{Vec3, length, madd, sub};
use crate::object::Handle;
use crate::world::{Notice, World};

/// A flying shot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub position: Vec3,
    pub velocity: Vec3,
    /// Seconds left.
    pub life: f32,
    /// The machine that fired it.
    pub owner: Handle,
    /// Damage to a character, in health units.
    pub damage: f32,
    /// Downward acceleration (0 for straight shots).
    pub gravity: f32,
}

/// Machines and minigames' shared state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shared {
    pub shots: Vec<Projectile>,
    /// The job being followed: its ID, the machines active when it began, and the machine it handed to the player.
    pub job: Option<(i32, Vec<Handle>, Option<Handle>)>,
    /// The machines active at the last look; `None` before the first in this world.
    pub active: Option<Vec<Handle>>,
    /// Hits counted (guards, characters, machines).
    pub hits: [u32; 3],
    /// The objects the machines look for every frame (guards, machines, biplanes), so they need not scan the whole
    /// world: see [`candidates`].
    pub index: Index,
}

/// A cached list of the world's guards and machines, rebuilt when the object count changes and every
/// [`Index::REFRESH`] uses (objects spawned into a freed slot are picked up within that many).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Index {
    key: (usize, usize),
    uses: u32,
    built: bool,
    handles: Vec<Handle>,
}

impl Index {
    pub const REFRESH: u32 = 240;

    #[cfg(test)]
    pub(crate) fn handles_for_test(&self) -> &[Handle] {
        &self.handles
    }
}

/// The world's guards (class 58), machines and Sly 3 biplanes (82), from the cached [`Index`]; handles that no
/// longer exist are left out.
pub fn candidates(world: &mut World) -> Vec<Handle> {
    let key = (world.slot_count(), world.len());
    let ix = &world.shared.vehicles.index;
    if !ix.built || ix.key != key || ix.uses >= Index::REFRESH {
        let handles: Vec<Handle> = world
            .handles()
            .filter(|&h| world.class(h).is_some_and(|c| c == 58 || c == 82 || is_machine(world, c)))
            .collect();
        world.shared.vehicles.index = Index { key, uses: 0, built: true, handles };
    }
    let ix = &mut world.shared.vehicles.index;
    ix.uses += 1;
    let list = ix.handles.clone();
    list.into_iter().filter(|&h| world.contains(h)).collect()
}

/// A projectile's blast radius (its owner's radius setting, both defaulting to 200) and its contact: kind 0x100,
/// value −10 (10.4; that −10 is the damage is the spec's inference).
pub const BLAST_RADIUS: f32 = 200.0;
pub const CONTACT_KIND: u32 = 0x100;
pub const DAMAGE: f32 = 10.0;

/// Classes the player can drive, per game.
pub fn driveable(world: &World, class: i16) -> bool {
    if world.sly2.is_some() {
        // The turrets (69) and scripted machines (50) take control by script (ID 806, `flight::set_control`).
        matches!(class, 72 | 77)
    } else {
        world.sly3.is_some() && matches!(class, 68 | 74 | 81..=85 | 87 | 88)
    }
}

/// Classes whose objects a shot hits as machines.
fn is_machine(world: &World, class: i16) -> bool {
    driveable(world, class)
        || (world.sly2.is_some() && matches!(class, 50 | 69 | 73))
        || (world.sly3.is_some() && class == 75)
}

/// A solid's frame and the box of its collision points in it.
type SolidBox = (formats::geometry::Affine, Vec3, Vec3);

/// The distance from `at` to a solid's box, or to `origin` without one.
fn to_body(at: Vec3, origin: Vec3, body: &Option<SolidBox>) -> f32 {
    let Some((m, lo, hi)) = body else { return length(sub(origin, at)) };
    let d = sub(at, m.t);
    length(core::array::from_fn(|i| {
        let c = m.cols[i];
        let l = length(c).max(1e-6);
        let p = crate::math::dot(d, c) / l;
        (lo[i] * l - p).max(p - hi[i] * l).max(0.0)
    }))
}

/// Fires a projectile from `owner`.
pub fn fire(world: &mut World, p: Projectile) {
    world.shared.vehicles.shots.push(p);
}

/// One step of every projectile.
pub fn step(world: &mut World, dt: f32) {
    if world.shared.vehicles.shots.is_empty() {
        return;
    }
    let targets: Vec<(Handle, i16, Vec3)> = candidates(world)
        .into_iter()
        .filter(|&h| world.is_active(h))
        .filter_map(|h| {
            let c = world.class(h)?;
            (c == 58 || is_machine(world, c)).then(|| world.position(h).map(|p| (h, c, p))).flatten()
        })
        .collect();
    let gang = characters(world);
    // Sly 2: reactive props take a shot as a fired object, contact kind 0x100 (vehicles-and-minigames.md 3.3: the
    // chopper 106716's root 118349 accepts only that kind).
    // A prop is hit on its body (the dam 97628 stands at the world's origin), one without collision points at its
    // position.
    let props: Vec<(Handle, Vec3, Option<SolidBox>)> = if world.sly2.is_some() {
        world
            .handles()
            .filter(|&h| {
                world.is_active(h) && matches!(world.behavior(h), Some(crate::behavior::Behavior::Sly2Prop(_)))
            })
            .filter_map(|h| Some((h, world.position(h)?, crate::behavior::sly2_world::solid_box(world, h))))
            .collect()
    } else {
        Vec::new()
    };
    let driver_free = world.shared.driving;
    let mut shots = core::mem::take(&mut world.shared.vehicles.shots);
    shots.retain_mut(|s| {
        s.velocity[2] -= s.gravity * dt;
        s.position = madd(s.position, s.velocity, dt);
        s.life -= dt;
        for &(h, c, p) in &targets {
            if h == s.owner {
                continue;
            }
            if length(sub(p, s.position)) <= BLAST_RADIUS {
                world.notify(h, Notice::Hit(s.owner));
                world.shared.vehicles.hits[if c == 58 { 0 } else { 2 }] += 1;
                return false;
            }
        }
        // Not the props at the shooter itself (within twice the blast radius of it) [I].
        let from = world.position(s.owner);
        for &(h, p, ref body) in &props {
            if from.is_some_and(|o| length(sub(p, o)) <= 2.0 * BLAST_RADIUS) {
                continue;
            }
            if to_body(s.position, p, body) <= BLAST_RADIUS {
                world.notify(h, Notice::Attack { by: s.owner, kind: CONTACT_KIND });
                world.shared.vehicles.hits[2] += 1;
                return false;
            }
        }
        // The characters, unless the shot is the player's own machine's.
        if Some(s.owner) != driver_free {
            for &(h, p) in &gang {
                if length(sub(p, s.position)) <= BLAST_RADIUS {
                    world.shared.gang_hits.push(GangHit {
                        target: h,
                        amount: s.damage,
                        kind: CONTACT_KIND,
                        source: s.position,
                    });
                    world.shared.vehicles.hits[1] += 1;
                    return false;
                }
            }
        }
        s.life > 0.0
    });
    world.shared.vehicles.shots = shots;
}

/// The active machines the player could drive.
fn active_machines(world: &mut World) -> Vec<Handle> {
    candidates(world)
        .into_iter()
        .filter(|&h| world.is_active(h) && world.class(h).is_some_and(|c| driveable(world, c)))
        .collect()
}

/// Sly 2's option for "the player plays this one" (script ID 806 on characters and machines), as scripts set it.
const PLAYED: u16 = 884;

/// Whether scripts have made `h` the player (`Some(true)`), or not (`Some(false)`); `None` when nothing says.
fn played(world: &World, h: Handle) -> Option<bool> {
    if world.sly3.is_some() {
        return None;
    }
    let v = world.options(h)?.get(PLAYED)?;
    v.as_bool().or_else(|| v.as_i32().map(|i| i != 0))
}

/// Follows the current job (`job` its object ID, `task` the current task's internal name) in Sly 2 and Sly 3: see the
/// module.
pub fn follow_job(world: &mut World, job: Option<i32>, _task: Option<&str>) {
    let st = world.shared.vehicles.job.clone();
    // A job's own events can bring its machine into the world in the frame it begins, before this look.
    let now = active_machines(world);
    let before = world.shared.vehicles.active.replace(now.clone()).unwrap_or_else(|| now.clone());
    match (job, st) {
        (None, None) => {}
        (None, Some((_, _, handed))) => {
            if handed.is_some() && world.shared.driving == handed {
                world.shared.driving = None;
                world.shared.camera_follow = None;
            }
            world.shared.vehicles.job = None;
        }
        (Some(j), st) => {
            let (baseline, handed) = match st {
                Some((id, b, h)) if id == j => (b, h),
                old => {
                    if let Some((_, _, Some(h))) = old
                        && world.shared.driving == Some(h)
                    {
                        world.shared.driving = None;
                        world.shared.camera_follow = None;
                    }
                    (before, None)
                }
            };
            let mut handed = handed;
            // The machine a script made the player (m3_turret: 97626's 1294 sets it on turret 28548), until a script
            // takes that back.
            let told = now.iter().copied().find(|&h| played(world, h) == Some(true));
            if let Some(m) = told {
                if world.shared.driving != Some(m) {
                    world.shared.driving = Some(m);
                    world.shared.camera_follow = Some(m);
                }
                handed = Some(m);
            } else if let Some(m) = world.shared.driving
                && handed == Some(m)
                && played(world, m) == Some(false)
            {
                world.shared.driving = None;
                world.shared.camera_follow = None;
            }
            if world.shared.driving.is_none() && handed.is_none() {
                let new = now.into_iter().find(|h| !baseline.contains(h) && played(world, *h) != Some(false));
                if let Some(m) = new {
                    world.shared.driving = Some(m);
                    world.shared.camera_follow = Some(m);
                    handed = Some(m);
                }
            }
            world.shared.vehicles.job = Some((j, baseline, handed));
        }
    }
}

/// The current job's ID and task name of a job system, for [`follow_job`].
pub fn job_of(jobs: &crate::game::sly2_jobs::Jobs) -> (Option<i32>, Option<String>) {
    let job = jobs.job.map(|j| jobs.graph.jobs[j].id);
    let task = jobs.current.map(|t| jobs.graph.tasks[t].name.clone());
    (job, task)
}
