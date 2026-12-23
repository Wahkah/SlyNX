//! Sly 1: methods of placed objects, animation segments and state machines, and the playbacks and machine runs the
//! scripts hold (scripts.md 9 and 11, item 17).
//!
//! A segment's method 185 starts it on a root object and gives back the **playback** (class 146); a machine's method
//! 514 gives back its **run** (class 147). Neither is a world object: their script IDs lie above every slot
//! ([`RUN_BASE`], [`PLAYBACK_BASE`]). A machine has one run here, so a run is named by its machine's slot.

use script::{ObjectId, Value};

use super::WorldHost;
use crate::behavior::Behavior;
use crate::behavior::sly1::rhythm;
use crate::object::{Arg, Handle, OptionValue, WORLD_SCRIPT_ID};
use crate::world::{AnimCommand, World};

/// Script IDs of machine runs: this plus the machine's slot.
pub const RUN_BASE: u32 = 0x8_0000;
/// Script IDs of playbacks: this plus the playback's number (which wraps).
pub const PLAYBACK_BASE: u32 = 0xC_0000;
const PLAYBACK_MASK: u32 = 0x3_FFFF;
const INDEX_BITS: u32 = 20;
/// Classes of the two.
pub const PLAYBACK_CLASS: i16 = 146;
/// See [`PLAYBACK_CLASS`].
pub const RUN_CLASS: i16 = 147;

/// Stream options that are methods (or run-time values) of these objects.
mod opt {
    pub const IS_CLASS: u16 = 1;
    pub const ADD: u16 = 4;
    pub const ATTACH: u16 = 9;
    pub const IS_BELOW: u16 = 13;
    pub const FADE_IN: u16 = 117;
    pub const FADE_OUT: u16 = 118;
    pub const MACHINE_RUN: u16 = 120;
    pub const PLAYBACK_OF: u16 = 121;
    pub const PLAYBACK: u16 = 122;
    pub const CONTAINS: u16 = 147;
    pub const START: u16 = 185;
    pub const START_2: u16 = 186;
    pub const PLAYBACK_ROOT: u16 = 191;
    pub const PLAYBACK_TIME: u16 = 192;
    pub const PLAYBACK_SPEED: u16 = 193;
    pub const SEEK: u16 = 197;
    pub const STOP: u16 = 198;
    pub const START_MACHINE: u16 = 514;
    pub const RUN_MACHINE: u16 = 515;
    pub const RUN_GOAL: u16 = 516;
    pub const RUN_STATE: u16 = 517;
    pub const RUN_SPEED: u16 = 519;
    pub const RUN_SEND: u16 = 521;
    pub const RUN_STOP: u16 = 522;
    pub const VOLUME_CONTAINS: u16 = 1103;
}

/// A playback as the scripts see it, kept up to date by the segment player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaybackInfo {
    /// The segment object.
    pub segment: Option<Handle>,
    /// The root it plays on.
    pub root: Option<Handle>,
    /// Seconds into it.
    pub time: f32,
    /// Its speed.
    pub speed: f32,
}

/// Which of the two an ID names.
enum Extra {
    Run(Handle),
    Playback(u32),
}

/// The script object of a machine's run.
pub fn run_object(machine: Handle) -> ObjectId {
    ObjectId(((machine.generation() & 0xFFF) << INDEX_BITS) | (RUN_BASE + machine.index()))
}

/// The script object of playback `n`.
pub fn playback_object(n: u32) -> ObjectId {
    ObjectId(PLAYBACK_BASE + (n & PLAYBACK_MASK))
}

fn extra(world: &World, id: ObjectId) -> Option<Extra> {
    if id == WORLD_SCRIPT_ID || !world.sly1_meanings() {
        return None;
    }
    let index = id.0 & ((1 << INDEX_BITS) - 1);
    if index >= PLAYBACK_BASE {
        Some(Extra::Playback(index - PLAYBACK_BASE))
    } else if index >= RUN_BASE {
        world.handle(index - RUN_BASE).map(Extra::Run)
    } else {
        None
    }
}

/// Starts the run of machine `m` (in its first state, or in `state`) unless it runs, and sends it to `goal`.
pub fn start_run(world: &mut World, m: Handle, state: Option<i16>, goal: Option<i16>) {
    let Some(s) = world.slot(m) else { return };
    let mut b = world.take_behavior(s);
    if let Behavior::Machine(mc) = &mut b
        && !mc.run.running
    {
        if let Some(st) = state.filter(|&st| mc.machine.state(st).is_some()) {
            mc.run.state = st;
            if mc.run.goal.is_none() {
                mc.run.goal = mc.machine.state(st).and_then(|x| x.next);
            }
        }
        mc.start(world, m);
        world.mark_ticking_dirty();
    }
    world.put_behavior(s, b);
    if let Some(g) = goal {
        world.set_option(m, opt::RUN_GOAL, OptionValue::Short(g));
    }
}

/// Whether a point is inside the convex volume an object's record holds (classes 123 to 125).
fn volume_contains(world: &World, h: Handle, p: [f32; 3]) -> Option<bool> {
    let rec = world.record(h)?;
    let v = world.level.stream.volumes.iter().find(|v| v.record == rec)?;
    let v = formats::collision::ConvexVolume::parse(&world.level.bytes, v.offset).ok()?;
    Some(crate::world::volume::PlacedVolume::new(v, &world.world_transform(h)?).contains(p))
}

/// Whether the class is `base` or one of the classes the scripts' test for it covers (they test for placed 2,
/// solid 3, character 5 and breakable 32).
fn is_class(class: i16, base: i16) -> bool {
    if class == base {
        return true;
    }
    match base {
        0 | 1 => true,
        2 => crate::object::class_info(class).is_some_and(|c| c.has_transform()),
        3 => (3..=76).contains(&class),
        5 => (5..=29).contains(&class),
        8 => (8..=19).contains(&class),
        32 => (32..=38).contains(&class),
        _ => false,
    }
}

impl WorldHost<'_> {
    /// The class of a playback or run.
    pub(super) fn sly1_class_of(&self, object: ObjectId) -> Option<i16> {
        Some(match extra(self.world, object)? {
            Extra::Run(_) => RUN_CLASS,
            Extra::Playback(_) => PLAYBACK_CLASS,
        })
    }

    /// Reads an option of a playback or run (`None`: the object is neither).
    pub(super) fn sly1_extra_get(&mut self, object: ObjectId, option: u16) -> Option<Value> {
        let object_of = |h: Option<Handle>| Value::Object(h.map(Handle::to_script));
        Some(match extra(self.world, object)? {
            Extra::Run(m) => {
                let state = match self.world.behavior(m) {
                    Some(Behavior::Machine(mc)) => Some((mc.run.state, mc.run.goal, mc.speed)),
                    _ => None,
                };
                match (option, state) {
                    (opt::RUN_MACHINE, _) => object_of(Some(m)),
                    (opt::RUN_STATE, Some(s)) => Value::Int(i32::from(s.0)),
                    (opt::RUN_GOAL, Some(s)) => Value::Int(i32::from(s.1.unwrap_or(-1))),
                    (opt::RUN_SPEED, Some(s)) => Value::Float(s.2),
                    _ => self.world.level.table.get(option as i16).map_or(Value::Nil, super::zero_value),
                }
            }
            Extra::Playback(n) => match (option, self.world.shared.playbacks.get(&n)) {
                (opt::PLAYBACK_ROOT, p) => object_of(p.and_then(|p| p.root)),
                (opt::PLAYBACK_TIME, p) => Value::Float(p.map_or(0.0, |p| p.time)),
                (opt::PLAYBACK_SPEED, p) => Value::Float(p.map_or(0.0, |p| p.speed)),
                _ => self.world.level.table.get(option as i16).map_or(Value::Nil, super::zero_value),
            },
        })
    }

    /// Writes an option of a playback or run; false when the object is neither.
    pub(super) fn sly1_extra_set(&mut self, object: ObjectId, option: u16, value: &Value) -> bool {
        let Some(e) = extra(self.world, object) else { return false };
        match e {
            Extra::Run(m) => {
                let oid = super::num(value).map(|v| v as i16);
                match option {
                    opt::RUN_GOAL | opt::RUN_SEND => start_run(self.world, m, None, oid),
                    opt::RUN_SPEED => {
                        if let Some(v) = super::num(value) {
                            self.world.set_option(m, option, OptionValue::Float(v));
                        }
                    }
                    _ => {}
                }
            }
            Extra::Playback(n) => {
                if option == opt::PLAYBACK_SPEED
                    && let Some(speed) = super::num(value)
                {
                    self.world.anim.push(AnimCommand::Seek { playback: n, to: None, speed: Some(speed) });
                } else if option == opt::PLAYBACK_TIME
                    && let Some(t) = super::num(value)
                {
                    self.world.anim.push(AnimCommand::Seek { playback: n, to: Some((0, t)), speed: None });
                }
            }
        }
        true
    }

    /// Reads what the rhythm duel's boss and figure keep as objects (minigames.md 8).
    pub(super) fn sly1_duel_get(&self, h: Handle, option: u16) -> Option<Value> {
        let object_of = |h: Option<Handle>| Value::Object(h.map(Handle::to_script));
        let r = &self.world.shared.rhythm;
        Some(match (self.world.class(h)?, option) {
            (rhythm::BOSS, rhythm::opt::RUN) => {
                Value::Object(self.world.find_nearest(rhythm::MACHINE, None).map(run_object))
            }
            (rhythm::BOSS, rhythm::opt::BOSS_MARKER) => object_of(r.boss_marker),
            (rhythm::FIGURE, rhythm::opt::FIGURE_MARKER) => object_of(r.figure_marker),
            (rhythm::FIGURE, rhythm::opt::GUIDE) => object_of(r.guide),
            _ => return None,
        })
    }

    /// Writes the same; false when the option is none of them. They are kept as objects because the platforms'
    /// markers share their OIDs.
    pub(super) fn sly1_duel_set(&mut self, h: Handle, option: u16, value: &Value) -> bool {
        let object = match value {
            Value::Object(Some(o)) => self.obj(*o),
            _ => None,
        };
        let class = self.world.class(h);
        let r = &mut self.world.shared.rhythm;
        match (class, option) {
            (Some(rhythm::BOSS), rhythm::opt::BOSS_MARKER) => r.boss_marker = object,
            (Some(rhythm::FIGURE), rhythm::opt::FIGURE_MARKER) => r.figure_marker = object,
            (Some(rhythm::FIGURE), rhythm::opt::GUIDE) => r.guide = object,
            _ => return false,
        }
        true
    }

    /// Runs a method of a playback or run, or a Sly 1 method whose result is not void; `None` when it is none of
    /// these.
    pub(super) fn sly1_method(&mut self, object: ObjectId, option: u16, args: &[Value]) -> Option<Value> {
        let float = |i: usize| args.get(i).and_then(super::num);
        let int = |i: usize| float(i).map(|v| v as i16);
        if let Some(e) = extra(self.world, object) {
            match (e, option) {
                (Extra::Run(m), opt::RUN_STOP) => {
                    if let Some(s) = self.world.slot(m) {
                        let mut b = self.world.take_behavior(s);
                        if let Behavior::Machine(mc) = &mut b
                            && mc.run.running
                        {
                            mc.stop(self.world, m);
                        }
                        self.world.put_behavior(s, b);
                    }
                }
                (Extra::Playback(n), opt::SEEK) => {
                    // From where (0 the start, 1 the current time, 2 the end), the offset, the speed.
                    let to = Some((int(0).unwrap_or(0).clamp(0, 2) as u8, float(1).unwrap_or(0.0)));
                    self.world.anim.push(AnimCommand::Seek { playback: n, to, speed: float(2) });
                }
                (Extra::Playback(n), opt::STOP) => self.world.anim.push(AnimCommand::StopPlayback(n)),
                _ => return None,
            }
            return Some(Value::Void);
        }
        let h = self.obj(object)?;
        let class = self.world.class(h)?;
        if class == rhythm::BOSS {
            match (option, args.first()) {
                (rhythm::opt::START, Some(Value::Object(Some(o)))) => {
                    if let Some(s) = self.obj(*o) {
                        rhythm::start_sequence(self.world, s);
                    }
                }
                (rhythm::opt::STOP, _) => rhythm::stop_sequence(self.world),
                (rhythm::opt::ON_THE_BEAT, Some(Value::Object(Some(o)))) => {
                    if let Some(Extra::Playback(n)) = extra(self.world, *o) {
                        rhythm::play_on_the_beat(self.world, n, float(1).unwrap_or(rhythm::MEASURE));
                    }
                }
                (rhythm::opt::START | rhythm::opt::ON_THE_BEAT, _) => {}
                _ => return None,
            }
            return Some(Value::Void);
        }
        let arg_object = |s: &Self, i: usize| match args.get(i) {
            Some(Value::Object(Some(o))) => s.obj(*o),
            _ => None,
        };
        Some(match option {
            opt::IS_CLASS => Value::Bool(int(0).is_some_and(|c| is_class(class, c))),
            opt::ADD => {
                self.world.set_in_world(h, true);
                Value::Void
            }
            opt::ATTACH => {
                let parent = arg_object(self, 0);
                self.world.reparent(h, parent, true);
                Value::Void
            }
            // Stand-in [I]: below (or itself) the object with this OID, from the scripts that sort guards by the
            // volume or group they belong to.
            opt::IS_BELOW => Value::Bool(
                int(0).is_some_and(|o| self.world.oid(h) == Some(o) || self.world.find_ancestor(h, o).is_some()),
            ),
            // Fading is a look; the object joins the world at once, and leaves it when the fade is over.
            opt::FADE_IN => {
                self.world.shared.fade_outs.retain(|f| f.0 != h);
                self.world.set_in_world(h, true);
                Value::Void
            }
            opt::FADE_OUT => {
                let seconds = float(0).unwrap_or(0.0).max(0.0);
                self.world.shared.fade_outs.retain(|f| f.0 != h);
                self.world.shared.fade_outs.push((h, seconds));
                Value::Void
            }
            opt::MACHINE_RUN => {
                let m = int(0).and_then(|o| self.world.find_nearest(o, Some(h)));
                match m.filter(|&m| self.world.class(m) == Some(crate::object::class::id::STATE_MACHINE)) {
                    Some(m) => Value::Object(Some(run_object(m))),
                    None => Value::Object(None),
                }
            }
            opt::PLAYBACK_OF | opt::PLAYBACK => {
                let want = int(0);
                let found = self.world.shared.playbacks.iter().rev().find(|(_, p)| {
                    p.root == Some(h) && (option == opt::PLAYBACK || p.segment.and_then(|s| self.world.oid(s)) == want)
                });
                Value::Object(found.map(|(&n, _)| playback_object(n)))
            }
            opt::CONTAINS | opt::VOLUME_CONTAINS => {
                let Some(Value::Vector(p)) = args.first() else { return Some(Value::Bool(false)) };
                let inside = self.collision.point_in_solid(self.world, h, *p);
                Value::Bool(inside.or_else(|| volume_contains(self.world, h, *p)).unwrap_or(false))
            }
            opt::START | opt::START_2 if class == crate::object::class::id::SEGMENT => {
                let n = self.world.shared.next_playback & PLAYBACK_MASK;
                self.world.shared.next_playback = n + 1;
                let root = arg_object(self, 0);
                let (time, speed) = (float(1).unwrap_or(0.0), float(2).unwrap_or(1.0));
                self.world.shared.playbacks.insert(n, PlaybackInfo { segment: Some(h), root, time, speed });
                self.world.anim.push(AnimCommand::PlayOn { segment: h, root, time, speed, playback: n });
                Value::Object(Some(playback_object(n)))
            }
            opt::START_MACHINE => {
                let state = int(1).filter(|&s| s > 0);
                start_run(self.world, h, state, None);
                Value::Object(Some(run_object(h)))
            }
            _ => return None,
        })
    }
}

/// The custom properties the world's records set on their objects: options 14 to 20, a property ID and a value (a
/// boolean, a whole number, a number, a direction, a range, an OID, a vector).
pub fn record_properties(world: &World) -> alloc::vec::Vec<(Handle, u32, Value)> {
    let mut out = alloc::vec::Vec::new();
    for h in world.handles() {
        let Some(o) = world.options(h) else { continue };
        for (id, v) in o.entries() {
            let (14..=20, OptionValue::Args(a)) = (*id, v) else { continue };
            let (Some(&Arg::Short(_, property)), Some(value)) = (a.first(), a.get(1)) else { continue };
            let value = match *value {
                Arg::Bool(b) => Value::Bool(b),
                Arg::Int(i) => Value::Int(i),
                Arg::Float(f) => Value::Float(f),
                Arg::Short(_, s) => Value::Int(i32::from(s)),
                Arg::Vector(_, v) => Value::Vector(v),
                Arg::Range(r) => super::to_value(&OptionValue::Pair(r)),
                Arg::Quad(..) | Arg::Color(_) => continue,
            };
            out.push((h, u32::from(property as u16), value));
        }
    }
    out
}

/// Counts the fades out and takes away the objects whose fade is over.
pub fn step_fades(world: &mut World, dt: f32) {
    if world.shared.fade_outs.is_empty() {
        return;
    }
    let mut done = alloc::vec::Vec::new();
    world.shared.fade_outs.retain_mut(|f| {
        f.1 -= dt;
        if f.1 <= 0.0 {
            done.push(f.0);
        }
        f.1 > 0.0
    });
    for h in done {
        world.set_in_world(h, false);
    }
}
