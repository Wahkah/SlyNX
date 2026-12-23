//! The animation system over `engine::anim`: plays segments on world objects with an [`Animator`], resolves channel
//! targets with the world's lookups (animation.md 4.3), writes the values into local transforms, turns events into
//! script events and requests (animation.md 5.3), and computes skinning matrices (animation.md 8).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use formats::anim::Segment;
use formats::stream::Context;
use script::Value;

use super::render_scene::SkinFrame;
use super::systems::{AnimationSystem, StepInfo};
use crate::anim::playback::PlaybackId;
use crate::anim::playback::rotation_matrix;
use crate::anim::{AnimTarget, Animator, Binding, Skin};
use crate::math::{Mat3, Vec3, scale_columns};
use crate::object::Handle;
use crate::object::class::id;
use crate::world::{AnimCommand, Request, World};

/// Event types acted on here (animation.md 5.3).
mod kind {
    pub const SOUND: i8 = 0;
    pub const SHOW: i8 = 9;
    pub const HIDE: i8 = 10;
    pub const HANDS_OFF: i8 = 14;
    pub const HANDS_ON: i8 = 15;
    pub const START_SEGMENT: i8 = 28;
    pub const RUMBLE: i8 = 37;
    pub const WIPE: i8 = 25;
    pub const WIPE_WAIT: i8 = 26;
    pub const DEFAULT_EXIT: i8 = 27;
    pub const SCRIPT: i8 = 40;
    pub const MACHINE_GOAL: i8 = 46;
    pub const MACHINE_RETRACT: i8 = 47;
    pub const EXPLOSION: i8 = 48;
    pub const LETTERBOX_ON: i8 = 49;
    pub const LETTERBOX_OFF: i8 = 50;
    pub const MOVIE: i8 = 51;
    pub const DARKEN_NOW: i8 = 57;
    pub const DARKEN_TO: i8 = 58;
    pub const DIALOGUE: i8 = 6;
    pub const CAMERA_ON: i8 = 12;
    pub const CAMERA_OFF: i8 = 13;
}

struct Play {
    id: PlaybackId,
    owner: Handle,
    tag: u32,
    /// The segment object, for segments that are objects (script events 9 to 11 are raised on it).
    segment: Option<Handle>,
    root: Option<Handle>,
    /// Its number among the playbacks scripts can hold.
    number: u32,
}

/// Writes animated values into the world's local transforms.
struct WorldTarget<'a> {
    world: &'a mut World,
    rotation: &'a mut BTreeMap<u32, Mat3>,
    scale: &'a mut BTreeMap<u32, Vec3>,
}

impl WorldTarget<'_> {
    fn ext_rotations(&self, h: Handle) -> (Option<Mat3>, Option<Mat3>) {
        let Some(rec) = self.world.record(h) else { return (None, None) };
        let r = self.world.level.record(rec);
        match r.extension {
            Some(e) => (e.pre_rotation(&self.world.level.bytes), e.post_rotation(&self.world.level.bytes)),
            None => (None, None),
        }
    }
}

impl AnimTarget for WorldTarget<'_> {
    fn set_position(&mut self, node: u32, position: Vec3) {
        if let Some(h) = self.world.handle(node) {
            self.world.set_position(h, position);
        }
    }

    fn set_rotation(&mut self, node: u32, euler: Vec3) {
        let Some(h) = self.world.handle(node) else { return };
        let (pre, post) = self.ext_rotations(h);
        let r = rotation_matrix(euler, pre.as_ref(), post.as_ref());
        self.rotation.insert(node, r);
        let cols = match self.scale.get(&node) {
            Some(&s) => scale_columns(&r, s),
            None => r,
        };
        self.world.set_rotation(h, cols);
    }

    fn set_scale(&mut self, node: u32, scale: Vec3) {
        let Some(h) = self.world.handle(node) else { return };
        let base = match self.rotation.get(&node) {
            Some(r) => *r,
            None => {
                let r = self.world.local(h).map_or(crate::math::MAT3_IDENTITY, |l| l.cols);
                self.rotation.insert(node, r);
                r
            }
        };
        self.scale.insert(node, scale);
        self.world.set_rotation(h, scale_columns(&base, scale));
    }

    fn set_twist(&mut self, _node: u32, _twist: f32) {}

    fn set_pose_weight(&mut self, _node: u32, _pose: usize, _weight: f32) {}
}

/// Tag bit of a playback a script started (method 185), with its number below it.
const PLAYBACK_TAG: u32 = 0x2000_0000;
/// Tag bit of a playback another segment started (event 28), with the segment's slot below it.
const START_TAG: u32 = 0x4000_0000;

/// The segment player.
#[derive(Default)]
pub struct SegmentPlayer {
    animator: Animator,
    lib: Vec<Segment>,
    lib_index: BTreeMap<usize, u32>,
    plays: Vec<Play>,
    /// Sly 1: playbacks removed since their events were last carried out.
    gone: Vec<Play>,
    events: Vec<crate::anim::playback::AnimatorEvent>,
    rotation: BTreeMap<u32, Mat3>,
    scale: BTreeMap<u32, Vec3>,
    skins: Vec<(u32, Skin)>,
    finished_now: Vec<(Handle, u32)>,
    plays_segment: BTreeMap<u32, u32>,
}

impl SegmentPlayer {
    /// An empty player.
    pub fn new() -> SegmentPlayer {
        SegmentPlayer::default()
    }

    /// Number of playing segments.
    pub fn playing(&self) -> usize {
        self.animator.len()
    }

    /// The library index of the segment body at `offset`, parsing it on first use.
    fn segment_at(&mut self, world: &World, offset: usize) -> Option<u32> {
        if let Some(&i) = self.lib_index.get(&offset) {
            return Some(i);
        }
        let seg = Segment::parse(&world.level.bytes, offset, &world.level.table).ok()?;
        let i = self.lib.len() as u32;
        self.lib.push(seg);
        self.lib_index.insert(offset, i);
        Some(i)
    }

    /// The body offset of an owned animation: the `index`-th of a warp or exit, or the `index`-th animated
    /// transition of a state machine.
    fn owned_offset(world: &World, owner: Handle, index: u32) -> Option<usize> {
        let rec = world.record(owner)?;
        let stream = &world.level.stream;
        if world.class(owner)? == id::STATE_MACHINE {
            let end = stream.records[rec as usize].subtree_end;
            return (rec + 1..end)
                .filter(|&r| {
                    let x = &stream.records[r as usize];
                    x.context == Context::StateMachine && x.parent == Some(rec)
                })
                .nth(index as usize)
                .map(|r| stream.records[r as usize].offset + 6);
        }
        stream.owned_animations.iter().filter(|a| a.owner == rec).nth(index as usize).map(|a| a.body)
    }

    /// Resolves a segment's root and channel targets (animation.md 4.3): the root is the object with the segment's
    /// root OID nearest to `context`; each channel's target is the object with its OID nearest to the root (or to
    /// `context` without a root).
    fn bind(world: &World, seg: &Segment, context: Handle) -> (Option<Handle>, Binding) {
        let root = if seg.root > 0 { world.find_nearest(seg.root, Some(context)) } else { None };
        let anchor = root.unwrap_or(context);
        let binding = Binding::resolve(seg, |oid| world.find_nearest(oid, Some(anchor)).map(|h| h.index()));
        (root, binding)
    }

    #[allow(clippy::too_many_arguments)]
    fn start(
        &mut self,
        world: &mut World,
        offset: usize,
        owner: Handle,
        segment: Option<Handle>,
        on: Option<(Option<Handle>, u32)>,
        tag: u32,
        speed: f32,
        time: Option<f32>,
        reverse: bool,
    ) {
        let Some(seg) = self.segment_at(world, offset) else {
            // Nothing to play: report it finished so the owner goes on.
            self.finished_now.push((owner, tag));
            return;
        };
        let number = match on {
            Some((_, n)) => n,
            None => {
                let n = world.shared.next_playback & 0x3_FFFF;
                world.shared.next_playback = n + 1;
                n
            }
        };
        // A script names the object to play on; its record's root counts when that has the root's OID below it.
        let (root, binding) = match on.and_then(|(r, _)| r) {
            Some(r) => {
                let seg = &self.lib[seg as usize];
                let root = if seg.root > 0 { world.find_nearest(seg.root, Some(r)).or(Some(r)) } else { Some(r) };
                let anchor = root.unwrap_or(r);
                let b = Binding::resolve(seg, |oid| world.find_nearest(oid, Some(anchor)).map(|h| h.index()));
                (Some(r), b)
            }
            None => Self::bind(world, &self.lib[seg as usize], segment.unwrap_or(owner)),
        };
        // Sly 1: a guard's own channel is how its state animations move it, never where it stands (guards.md 6); the
        // guard reads it as root motion.
        let mut binding = binding;
        if world.sly1_meanings() && world.class(owner).is_some_and(crate::behavior::guard::is_guard_class) {
            for t in &mut binding.targets {
                if *t == Some(owner.index()) {
                    *t = None;
                }
            }
        }
        let speed = if reverse { -speed.abs() } else { speed };
        let id = self.animator.play(&self.lib, seg, binding, speed, &mut self.events);
        self.plays_segment.insert(id.0, seg);
        if let Some(p) = self.animator.get_mut(id) {
            if reverse {
                let d = p.duration();
                p.seek(d);
            } else if let Some(t) = time {
                p.seek(t);
            }
        }
        if let Some(s) = segment {
            let playback = super::script_host::sly1::playback_object(number);
            world.raise(s, script::event::SEGMENT_APPLIED, alloc::vec![Value::Object(Some(playback))]);
        }
        let info = super::script_host::sly1::PlaybackInfo { segment, root, time: time.unwrap_or(0.0), speed };
        world.shared.playbacks.insert(number, info);
        self.plays.push(Play { id, owner, tag, segment, root, number });
    }

    fn handle_events(&mut self, world: &mut World) {
        for e in core::mem::take(&mut self.events) {
            let playing = self.plays.iter().chain(&self.gone).find(|p| p.id == e.playback);
            let Some(play) = playing else { continue };
            let Some(ev) = e.event.get(&self.lib[e.segment as usize]) else { continue };
            let anchor = play.root.unwrap_or(play.owner);
            match ev.kind {
                kind::SCRIPT => {
                    if let Some(s) = play.segment {
                        let v = ev.u16_at(0).unwrap_or(0) as i32;
                        world.raise(
                            s,
                            script::event::SEGMENT_MARKER,
                            alloc::vec![
                                Value::Object(Some(super::script_host::sly1::playback_object(play.number))),
                                Value::Int(v)
                            ],
                        );
                    }
                }
                kind::SHOW | kind::HIDE => {
                    // The object joins or leaves the world. Stand-in [I]: at once, not faded over the event's time.
                    if let Some(h) = ev.i16_at(0).and_then(|oid| world.find_nearest(oid, Some(anchor))) {
                        world.set_in_world(h, ev.kind == kind::SHOW);
                    }
                }
                kind::HANDS_OFF => world.shared.player.hands_off = Some(e.playback.0),
                kind::HANDS_ON => world.shared.player.hands_off = None,
                kind::START_SEGMENT => {
                    // Segment OID, root OID (-1: its own), start time, speed.
                    if let Some(segment) = ev.i16_at(0).and_then(|oid| world.find_nearest(oid, Some(anchor))) {
                        let speed = ev.f32_at(8).filter(|&s| s != 0.0).unwrap_or(1.0);
                        let time = ev.f32_at(4).unwrap_or(0.0).max(0.0);
                        let tag = START_TAG | segment.index();
                        world.anim.push(AnimCommand::Play { segment, owner: play.owner, time, speed, tag });
                    }
                }
                kind::RUMBLE => {
                    if let (Some(k), Some(_)) = (ev.i16_at(0), ev.i16_at(2)) {
                        // The second value is a duration in frames; the strength goes with the kind.
                        world.request(Request::Rumble { kind: i32::from(k), strength: 1.0 });
                    }
                }
                kind::DEFAULT_EXIT => world.request(Request::DefaultExit),
                kind::WIPE | kind::WIPE_WAIT => {
                    // animation.md 5.3: the wipe kind, the arrival warp's OID, then the destination's 32-byte file
                    // descriptor (disc.md 4.1), as in an exit's record. An empty descriptor means this world.
                    let wipe = ev.i16_at(0).unwrap_or(0).clamp(0, 3) as u8;
                    let warp = ev.i16_at(2).filter(|&w| w > 0);
                    if let Some(Ok(d)) = ev.payload.get(4..36).map(formats::disc::Descriptor::decode) {
                        let identity = d.map_or(world.info.identity, |d| d.identity);
                        let request = Request::LoadWorld { identity, warp, wipe };
                        if ev.kind == kind::WIPE_WAIT {
                            world.shared.wipe_on_button = Some(request);
                        } else {
                            world.request(request);
                        }
                    }
                }
                kind::DARKEN_NOW => {
                    if let Some(v) = ev.f32_at(0) {
                        world.shared.screen.darkening = v;
                        world.shared.screen.darkening_target = v;
                    }
                }
                kind::DARKEN_TO => {
                    if let Some(v) = ev.f32_at(0) {
                        world.shared.screen.darkening_target = v;
                    }
                }
                kind::LETTERBOX_ON => world.shared.screen.letterbox = true,
                kind::LETTERBOX_OFF => world.shared.screen.letterbox = false,
                kind::MOVIE => {
                    if let Some(raw) = ev.payload.get(0..32)
                        && let Ok(Some(d)) = formats::disc::Descriptor::decode(raw)
                    {
                        world.request(Request::Movie(d.identity));
                    }
                }
                kind::CAMERA_ON => {
                    world.shared.camera_placement = ev.i16_at(0).and_then(|oid| world.find_nearest(oid, Some(anchor)));
                }
                kind::CAMERA_OFF => {
                    let off = ev.i16_at(0).and_then(|oid| world.find_nearest(oid, Some(anchor)));
                    if off.is_none() || off == world.shared.camera_placement {
                        world.shared.camera_placement = None;
                    }
                }
                kind::DIALOGUE => {
                    if let Some(oid) = ev.i16_at(0) {
                        world.request(Request::Dialogue(oid));
                    }
                }
                kind::MACHINE_GOAL => {
                    // animation.md 5.3: machine OID, root OID, state OID: start a run in that state if there is
                    // none, then set its goal to it.
                    if let (Some(m), Some(st)) = (ev.i16_at(0), ev.i16_at(4))
                        && let Some(m) = world.find_nearest(m, Some(anchor))
                        && let Some(s) = world.slot(m)
                    {
                        let mut b = world.take_behavior(s);
                        if let crate::behavior::Behavior::Machine(mc) = &mut b {
                            mc.start_in(world, m, st);
                        }
                        world.put_behavior(s, b);
                    }
                }
                kind::MACHINE_RETRACT => {
                    if let Some(m) = ev.i16_at(0).and_then(|m| world.find_nearest(m, Some(anchor))) {
                        let s = world.slot(m);
                        if let Some(s) = s {
                            let mut b = world.take_behavior(s);
                            if let crate::behavior::Behavior::Machine(mc) = &mut b {
                                mc.stop(world, m);
                            }
                            world.put_behavior(s, b);
                        }
                    }
                }
                kind::EXPLOSION => {
                    if let Some(e) = ev.i16_at(0).and_then(|e| world.find_nearest(e, Some(anchor))) {
                        let at = world.position(e).unwrap_or([0.0; 3]);
                        crate::behavior::effects::set_off(world, e, at);
                    }
                }
                kind::SOUND => {
                    if let Some(sound) = ev.i16_at(0) {
                        let emitter = ev.i16_at(2).and_then(|oid| world.find_nearest(oid, Some(anchor)));
                        world.play_sound(sound as i32, emitter);
                    }
                }
                _ => {}
            }
        }
        self.gone.clear();
    }

    fn remove(&mut self, world: &mut World, i: usize) {
        let p = self.plays.remove(i);
        self.animator.remove(&self.lib, p.id, &mut self.events);
        self.removed(world, p);
    }

    /// What follows a playback's removal, whoever removed it.
    fn removed(&mut self, world: &mut World, p: Play) {
        world.shared.playbacks.remove(&p.number);
        // A segment that took the player's hands off gives them back when it goes, if nothing did before.
        if world.shared.player.hands_off == Some(p.id.0) {
            world.shared.player.hands_off = None;
        }
        if let Some(s) = p.segment {
            let root = p.root.map_or(Value::Object(None), |r| Value::Object(Some(r.to_script())));
            world.raise(s, script::event::SEGMENT_REMOVED, alloc::vec![root]);
        }
        // Its retract events still need it (animation.md 5.3). Sly 1 only: they were never carried out before, and
        // the other games' routes stand on that.
        if world.sly1_meanings() {
            self.gone.push(p);
        }
    }
}

impl SegmentPlayer {
    fn command_inner(&mut self, world: &mut World, cmd: AnimCommand) {
        match cmd {
            AnimCommand::Play { segment, owner, time, speed, tag } => {
                // A segment already playing for this owner and tag continues unless a start time is given.
                if time < 0.0
                    && self.plays.iter().any(|p| p.owner == owner && p.tag == tag && p.segment == Some(segment))
                {
                    return;
                }
                let Some(rec) = world.record(segment) else { return };
                let offset = world.level.record(rec).offset + 6;
                self.start(world, offset, owner, Some(segment), None, tag, speed, (time >= 0.0).then_some(time), false);
            }
            AnimCommand::PlayOwned { owner, index, reverse, speed, tag } => {
                match Self::owned_offset(world, owner, index) {
                    Some(offset) => {
                        // Sly 1: a machine's scripted animation has an object (its events run the script).
                        let segment = world.children(owner).find(|&h| {
                            world.class(h) == Some(id::SEGMENT)
                                && world.record(h).is_some_and(|r| world.level.record(r).offset + 6 == offset)
                        });
                        self.start(world, offset, owner, segment, None, tag, speed, None, reverse);
                    }
                    None => self.finished_now.push((owner, tag)),
                }
            }
            AnimCommand::PlayOn { segment, root, time, speed, playback } => {
                let Some(rec) = world.record(segment) else { return };
                let offset = world.level.record(rec).offset + 6;
                let owner = root.unwrap_or(segment);
                let tag = PLAYBACK_TAG | playback;
                self.start(
                    world,
                    offset,
                    owner,
                    Some(segment),
                    Some((root, playback)),
                    tag,
                    speed,
                    (time > 0.0).then_some(time),
                    false,
                );
            }
            AnimCommand::Seek { playback, to, speed } => {
                let Some(id) = self.plays.iter().find(|p| p.number == playback).map(|p| p.id) else { return };
                if let Some(pb) = self.animator.get_mut(id) {
                    if let Some((from, offset)) = to {
                        let base = match from {
                            0 => 0.0,
                            1 => pb.time,
                            _ => pb.duration(),
                        };
                        pb.seek(base + offset);
                    }
                    if let Some(s) = speed {
                        pb.set_speed(s);
                    }
                }
            }
            AnimCommand::StopPlayback(playback) => {
                if let Some(i) = self.plays.iter().position(|p| p.number == playback) {
                    self.remove(world, i);
                    self.handle_events(world);
                }
            }
            AnimCommand::Stop { owner, tag } => {
                while let Some(i) = self.plays.iter().position(|p| p.owner == owner && p.tag == tag) {
                    self.remove(world, i);
                }
                self.handle_events(world);
            }
            AnimCommand::Finish { owner, tag } => {
                for p in self.plays.iter().filter(|p| p.owner == owner && p.tag == tag) {
                    if let Some(pb) = self.animator.get_mut(p.id) {
                        let d = pb.duration();
                        pb.seek(d);
                    }
                }
            }
        }
    }
}

impl AnimationSystem for SegmentPlayer {
    fn load(&mut self, world: &mut World) {
        // Auto-play segments (option 179) are applied once the world has loaded (animation.md 5.1).
        let segs: Vec<u32> = world.slots_of_class(id::SEGMENT).to_vec();
        for s in segs {
            let Some(h) = world.handle(s) else { continue };
            if world.options(h).is_some_and(|o| o.bool_or(179, false)) {
                world.anim.push(AnimCommand::Play { segment: h, owner: h, time: 0.0, speed: 1.0, tag: u32::MAX });
            }
        }
        // Skins: every drawable whose mesh set has bones (animation.md 8.1).
        self.skins.clear();
        world.update_transforms();
        for (d, dr) in world.drawables().iter().enumerate() {
            let set = world.level.record(dr.record).mesh_set.as_ref();
            let Some(set) = set.filter(|s| !s.bones.is_empty()) else { continue };
            let bones =
                set.bones.iter().map(|&oid| world.find_nearest(oid, Some(dr.object)).map(|h| h.index())).collect();
            let mut skin = Skin::new(dr.object.index(), bones);
            skin.capture_bind(world.world_transforms());
            self.skins.push((d as u32, skin));
        }
    }

    fn command(&mut self, world: &mut World, cmd: AnimCommand) {
        self.command_inner(world, cmd);
        self.handle_events(world);
    }

    fn advance(&mut self, world: &mut World, step: &StepInfo) {
        if self.animator.is_empty() {
            return;
        }
        let mut target = WorldTarget { world, rotation: &mut self.rotation, scale: &mut self.scale };
        self.animator.update(&self.lib, step.game_dt, step.real_dt, &mut target, &mut self.events);
        for p in &self.plays {
            if let (Some(pb), Some(info)) = (self.animator.get(p.id), world.shared.playbacks.get_mut(&p.number)) {
                info.time = pb.time;
                info.speed = pb.speed();
            }
        }
        // Playbacks the animator removed itself (event 8) are gone: report them.
        let mut i = 0;
        while i < self.plays.len() {
            if self.animator.get(self.plays[i].id).is_some() {
                i += 1;
                continue;
            }
            let p = self.plays.remove(i);
            self.finished_now.push((p.owner, p.tag));
            if world.sly1_meanings() {
                self.removed(world, p);
            }
        }
        self.handle_events(world);
    }

    fn retire(&mut self, world: &mut World) {
        let mut i = 0;
        while i < self.plays.len() {
            let stopped = self.animator.get(self.plays[i].id).is_none_or(|p| p.is_stopped());
            if stopped {
                let (owner, tag) = (self.plays[i].owner, self.plays[i].tag);
                self.remove(world, i);
                self.finished_now.push((owner, tag));
            } else {
                i += 1;
            }
        }
        self.handle_events(world);
        for (owner, tag) in core::mem::take(&mut self.finished_now) {
            world.animation_finished(owner, tag);
        }
    }

    fn root_motion(&self, owner: Handle) -> Option<[f32; 3]> {
        self.plays.iter().filter(|p| p.owner == owner).find_map(|p| {
            let pb = self.animator.get(p.id)?;
            let seg = self.plays_segment.get(&p.id.0).and_then(|&s| self.lib.get(s as usize))?;
            crate::anim::root_motion_velocity(seg, pb.time, pb.speed())
        })
    }

    fn is_playing(&self, owner: Handle, tag: u32) -> bool {
        self.plays
            .iter()
            .any(|p| p.owner == owner && p.tag == tag && self.animator.get(p.id).is_some_and(|b| !b.is_stopped()))
    }

    fn skin(&self, world: &World, out: &mut SkinFrame) {
        out.clear();
        let mut tmp = Vec::new();
        for (d, skin) in &self.skins {
            skin.matrices(world.world_transforms(), &mut tmp);
            let start = out.matrices.len() as u32;
            out.matrices.extend_from_slice(&tmp);
            out.skins.push((*d, start..out.matrices.len() as u32));
        }
    }
}
