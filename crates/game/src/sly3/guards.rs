//! Guard command lists (specs/sly3/guards.md 4a): command `0x62` sends a guard a list, a class-134 object whose
//! typed options each append one command, run in order. Sly 3 hook: the guard AI job itself (kind 200) is not
//! modelled; the session runs the commands this module knows directly on the guard.
//!
//! | Option | Command | Here |
//! |---:|---|---|
//! | 735 | follow a path (path, forwards, …) | walked point to point ([`SPEED`], [`ARRIVE`]: Sly 2's behaviour, working values) |
//! | 743 | play an animation and wait for its end | waits [`CLIP_TIME`] (no Sly 3 guard clips yet; working value) |
//! | 746 | set a numbered alarm on a script (script, alarm) | sets the alarm for the command scripts |
//! | 740 | use an object (object, …) | walked to, then waits [`CLIP_TIME`] for the use (jumps and rails: the m1_run boss) |
//! | 733 | send a message (value) | script event 4 on the list's own object with the value (missions.md 4.1a: the lion boss's route list 2218 sets the chase director's alarms) |
//! | 736 | go to an object (object, speed, …) | walked to ([`SPEED`]; the speed argument is not read [I]) |
//! | 729 to 732, 734, 737 to 739, 741, 742, 744, 745 | context, ranges, look at, wait, clip, label, jump, lock, unlock, unknown | skipped, counted |
//!
//! A list given to a guard raises script event 2 on the list's object (with the guard), and one taken from it (stopped,
//! or run to its end) event 3 (missions.md 4.1a: 2218's module adds and removes objects on them); one replaced by
//! another list raises none [I].
//!
//! The guard object is the guard's placement when it is one (its copy follows), else the object itself.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use engine::math::sqrt;
use engine::object::{Arg, Handle};
use engine::world::World;

/// A guard command list's class.
pub const LIST_CLASS: i16 = 134;
/// Commands.
pub mod cmd {
    pub const PATH: u16 = 735;
    pub const ANIMATE: u16 = 743;
    pub const ALARM: u16 = 746;
    /// Send a message (Sly 2's kind 4): script event 4 on the list's object.
    pub const MESSAGE: u16 = 733;
    /// Go to an object at a speed.
    pub const GO_TO: u16 = 736;
    /// Use an object: go to it, use it, hold the list until the use ends (Sly 2's kind 13).
    pub const USE: u16 = 740;
}
/// Working values (module documentation): walking speed, units per second.
pub const SPEED: f32 = 400.0;
/// See [`SPEED`]: a path point is reached within this distance.
pub const ARRIVE: f32 = 25.0;
/// See [`SPEED`]: how long an animation command waits, seconds.
pub const CLIP_TIME: f32 = 1.0;

fn int(a: &Arg) -> Option<i32> {
    engine::behavior::sly3::interactables::arg_i32(a)
}

/// A guard running a command list.
#[derive(Clone, Debug, PartialEq)]
pub struct GuardRun {
    /// The moved object.
    pub guard: Handle,
    /// The list's object ID, and the list object.
    pub list: i32,
    pub list_object: Handle,
    /// The commands: (option, arguments).
    commands: Vec<(u16, Vec<Arg>)>,
    /// The next command.
    pub pc: usize,
    /// The command in progress: the points left to walk, or the time left waiting.
    walk: Vec<[f32; 3]>,
    wait: f32,
    /// Commands skipped, by option.
    pub skipped: BTreeMap<u16, usize>,
}

impl GuardRun {
    /// Guard `guard` (an object ID) given list `list` (an object ID): None when either is missing.
    pub fn new(world: &World, guard: i32, list: i32) -> Option<GuardRun> {
        let g = world.find_sly3_id(guard, None)?;
        let l = world.find_sly3_id(list, None)?;
        GuardRun::with(world, g, l)
    }

    /// Guard object `g` given list object `l` (a script's 461, `World::shared.sly3_guard_commands`): None when `l` is
    /// not a command list.
    pub fn with(world: &World, g: Handle, l: Handle) -> Option<GuardRun> {
        let list = world.sly3_id(l).filter(|_| world.class(l) == Some(LIST_CLASS))?;
        let slot = world.slot(l)?;
        let level = world.sly3.as_deref()?;
        let commands = level.actions.iter().filter(|a| a.0 == slot).map(|a| (a.1, a.2.to_vec())).collect();
        Some(GuardRun {
            guard: g,
            list,
            list_object: l,
            commands,
            pc: 0,
            walk: Vec::new(),
            wait: 0.0,
            skipped: BTreeMap::new(),
        })
    }

    /// Gives `run` to its guard in `runs`: the guard's earlier list is dropped (without event 3: working choice
    /// [I], m1_follow's lion's idle list 2235 answers 3 by being given again, which would undo every walk), and the new
    /// one given (event 2 on the list's object, with the guard).
    pub fn give(runs: &mut Vec<GuardRun>, world: &mut World, run: GuardRun) {
        runs.retain(|r| r.guard != run.guard);
        world.raise(run.list_object, 2, alloc::vec![script::Value::Object(Some(run.guard.to_script()))]);
        runs.push(run);
    }

    /// Takes guard `guard`'s list in `runs`, if any (event 3 on the list's object).
    pub fn take(runs: &mut Vec<GuardRun>, world: &mut World, guard: Handle) {
        for r in runs.iter().filter(|r| r.guard == guard) {
            world.raise(r.list_object, 3, alloc::vec![script::Value::Object(Some(guard.to_script()))]);
        }
        runs.retain(|r| r.guard != guard);
    }

    /// The runs that are done are taken (event 3).
    pub fn retire(runs: &mut Vec<GuardRun>, world: &mut World) {
        for r in runs.iter().filter(|r| r.done()) {
            world.raise(r.list_object, 3, alloc::vec![script::Value::Object(Some(r.guard.to_script()))]);
        }
        runs.retain(|r| !r.done());
    }

    /// Whether the list has run to its end.
    pub fn done(&self) -> bool {
        self.pc >= self.commands.len() && self.walk.is_empty() && self.wait <= 0.0
    }

    /// The path's points in world space, in the order walked.
    fn path(world: &World, id: i32, forwards: bool) -> Vec<[f32; 3]> {
        let Some(h) = world.find_sly3_id(id, None) else { return Vec::new() };
        let (Some(r), Some(t)) = (world.sly3_record(h), world.world_transform(h)) else { return Vec::new() };
        let mut p: Vec<[f32; 3]> = formats_sly3::stream::path_points(&world.level.bytes, r.body_offset)
            .unwrap_or_default()
            .into_iter()
            .map(|q| t.transform_point(q))
            .collect();
        if !forwards {
            p.reverse();
        }
        p
    }

    /// One frame. `alarms` are the command scripts' alarms. The walk is in world space ([`put`]).
    pub fn update(&mut self, dt: f32, world: &mut World, alarms: &mut alloc::collections::BTreeSet<i32>) {
        // A knocked-out guard (the object, or its placement's copy) stops where it lies (guards.md 7: Sly 2's rule).
        let out =
            |h: Handle| matches!(world.behavior(h), Some(engine::behavior::Behavior::Sly2Guard(g)) if g.knocked_out());
        if out(self.guard) || world.children(self.guard).any(out) {
            return;
        }
        let mut budget = dt;
        loop {
            // The walk first, then the wait (a use walks to its object, then waits for the use).
            if let Some(&to) = self.walk.first() {
                let m = self.guard;
                let Some(at) = world.position(m) else { return };
                let d = [to[0] - at[0], to[1] - at[1], to[2] - at[2]];
                let len = sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
                let step = SPEED * budget;
                if len <= ARRIVE || step >= len {
                    put(world, m, to);
                    self.walk.remove(0);
                    budget -= if SPEED > 0.0 { len / SPEED } else { 0.0 };
                    if budget <= 0.0 {
                        return;
                    }
                    continue;
                }
                let k = step / len;
                put(world, m, [at[0] + d[0] * k, at[1] + d[1] * k, at[2] + d[2] * k]);
                return;
            }
            if self.wait > 0.0 {
                let t = self.wait.min(budget);
                self.wait -= t;
                budget -= t;
                if self.wait > 0.0 {
                    return;
                }
            }
            let Some((id, args)) = self.commands.get(self.pc).cloned() else { return };
            self.pc += 1;
            match id {
                cmd::PATH => {
                    let forwards = !matches!(args.get(1), Some(Arg::Bool(false)));
                    if let Some(p) = args.first().and_then(int) {
                        self.walk = GuardRun::path(world, p, forwards);
                    }
                }
                cmd::ANIMATE => self.wait = CLIP_TIME,
                cmd::USE => {
                    // Walked straight to the object; the use itself waits as an animation does (working value).
                    if let Some(at) = args
                        .first()
                        .and_then(int)
                        .and_then(|id| world.find_sly3_id(id, None))
                        .and_then(|h| world.position(h))
                    {
                        self.walk = alloc::vec![at];
                    }
                    self.wait = CLIP_TIME;
                }
                cmd::MESSAGE => {
                    if let Some(v) = args.first().and_then(int) {
                        world.raise(self.list_object, 4, alloc::vec![script::Value::Int(v)]);
                    }
                }
                cmd::GO_TO => {
                    if let Some(at) = args
                        .first()
                        .and_then(int)
                        .and_then(|id| world.find_sly3_id(id, None))
                        .and_then(|h| world.position(h))
                    {
                        self.walk = alloc::vec![at];
                    }
                }
                cmd::ALARM => {
                    if let Some(a) = args.get(1).and_then(int) {
                        alarms.insert(a);
                    }
                }
                other => *self.skipped.entry(other).or_default() += 1,
            }
        }
    }
}

/// Puts `h` at world position `at`. A guard of another class than 58 under a placement (m1_run's boss, class 62, under
/// 139446, whose transform turns it) goes through the placement's transform; the class-58 guards keep the local rule
/// (working choice [I]: the turf-war enemies' walks were made with it, and stall in battle 2 with the world rule).
fn put(world: &mut World, h: Handle, at: [f32; 3]) {
    let placed = world.class(h) != Some(GUARD_CLASS)
        && world.parent(h).is_some_and(|p| world.class(p) == Some(formats_sly3::stream::PLACEMENT));
    match world.world_transform(h) {
        Some(mut w) if placed => {
            w.t = at;
            world.set_world_transform(h, w);
        }
        _ => world.set_position(h, at),
    }
}

/// The turf-war enemies' guard class.
const GUARD_CLASS: i16 = 58;
