//! Jump guides (class 143): a list of moves a script starts on the player (method 1116) at the edge of a minigame,
//! an arena or a new part of a level. The moves are option calls run at load, in record order; the scripts hear the
//! start, the labels and the end (events 23 to 25), and what follows hangs on the end.
//!
//! Stand-in [I]: this code predates specs/sly1/scripts.md 13, which now describes these options, and has not
//! been brought in line with it. The meaning here is read from what each call's object is on the disc (transform
//! markers, points, perches, curves, segments, labels) and from the scripts' event handlers. The player is moved
//! straight along the ground or in an arc, without the moves' own animations.

use alloc::vec;
use alloc::vec::Vec;

use script::Value;

use super::super::{ClassBehavior, Cx};
use crate::math::{add, length, scale, sub};
use crate::object::{Arg, Handle};
use crate::world::{AnimCommand, World};

/// The option calls.
pub mod opt {
    /// Starts the guide on an object (the player).
    pub const START: u16 = 1116;
    /// Stops it.
    pub const STOP: u16 = 1117;
    /// Stands at a marker, facing as it does.
    pub const PLACE: u16 = 1119;
    /// Raises the label event with this label.
    pub const LABEL: u16 = 1121;
    /// Waits some seconds.
    pub const WAIT: u16 = 1123;
    /// Jumps to an object.
    pub const JUMP: u16 = 1124;
    /// Runs to an object.
    pub const RUN: u16 = 1125;
    /// Goes to a marker (kind unknown).
    pub const RUN_2: u16 = 1126;
    /// Plays a segment and waits for it.
    pub const SEGMENT: u16 = 1128;
    /// Whether nothing hurts the player meanwhile (on by default).
    pub const HANDS_OFF: u16 = 1130;
    /// The other calls at load, which are taken and have no effect here (1118 names a vehicle or prop, 1122 a
    /// camera placement, 1120, 1127, 1129 and 1131 are unknown).
    pub const OTHERS: [u16; 6] = [1118, 1120, 1122, 1127, 1129, 1131];
}

/// Speed of a run, units per second.
const RUN_SPEED: f32 = 500.0;
/// Jumps: horizontal speed, shortest and longest time, and the height of the arc.
const JUMP_SPEED: f32 = 900.0;
const JUMP_TIME: (f32, f32) = (0.4, 1.2);
const JUMP_HEIGHT: f32 = 150.0;
/// The player's position is this far above the ground they stand on (player-moves.md).
const STAND: f32 = 70.0;
/// A wait longer than this has no end of its own (one on the disc is 10,000 s; the script stops the guide).
const LAST_WAIT: f32 = 60.0;

/// One move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// Stand at an object.
    Place(i16),
    /// Raise a label.
    Label(i16),
    /// Wait.
    Wait(f32),
    /// Jump to an object.
    Jump(i16),
    /// Run to an object.
    Run(i16),
    /// Play a segment.
    Segment(i16),
}

/// A move under way.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    from: [f32; 3],
    to: [f32; 3],
    time: f32,
    length: f32,
    arc: f32,
}

/// A jump guide.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JumpGuide {
    /// Its moves in order.
    pub moves: Vec<Move>,
    who: Option<Handle>,
    next: usize,
    leg: Option<Leg>,
    playing: bool,
    started: bool,
}

/// Where a leg is `t` seconds in.
fn along(l: &Leg, t: f32) -> [f32; 3] {
    let f = if l.length <= 0.0 { 1.0 } else { (t / l.length).clamp(0.0, 1.0) };
    let mut p = add(l.from, scale(sub(l.to, l.from), f));
    p[2] += l.arc * 4.0 * f * (1.0 - f);
    p
}

/// Tells the guides from the playbacks in `hands_off`.
const GUIDE: u32 = 0x8000_0000;
/// A guide that does not protect the player.
const UNSAFE: u32 = 0x4000_0000;

impl JumpGuide {
    fn oid(args: &[Arg]) -> Option<i16> {
        args.iter().find_map(|a| match *a {
            Arg::Short(_, v) => Some(v),
            Arg::Int(v) => Some(v as i16),
            _ => None,
        })
    }

    fn hold(world: &World, me: Handle) -> u32 {
        let safe = world.options(me).is_none_or(|o| o.bool_or(opt::HANDS_OFF, true));
        GUIDE | me.index() | if safe { 0 } else { UNSAFE }
    }

    /// Whether the player cannot be hurt while `hands_off` has their controls: always, but for a guide with option 1130
    /// off (player-moves.md 7).
    pub fn protects(hands_off: u32) -> bool {
        hands_off & (GUIDE | UNSAFE) != (GUIDE | UNSAFE)
    }

    /// Lets the player go.
    fn finish(&mut self, world: &mut World, me: Handle) {
        if world.shared.player.hands_off == Some(Self::hold(world, me)) {
            world.shared.player.hands_off = None;
        }
        self.who = None;
        self.leg = None;
        self.playing = false;
    }

    fn leg_to(&self, cx: &Cx<'_>, oid: i16, jump: bool) -> Option<Leg> {
        let who = self.who?;
        let from = cx.world.position(who)?;
        let target = cx.world.find_nearest(oid, Some(cx.me))?;
        let mut to = cx.world.position(target)?;
        // Markers may stand on the floor or at the player's own height; never end inside the floor.
        if let Some((g, _, _)) = cx.collision.ground(cx.world, add(to, [0.0, 0.0, STAND]), 2.0 * STAND) {
            to[2] = to[2].max(g[2] + STAND);
        }
        let d = length(sub(to, from));
        let (length, arc) =
            if jump { ((d / JUMP_SPEED).clamp(JUMP_TIME.0, JUMP_TIME.1), JUMP_HEIGHT) } else { (d / RUN_SPEED, 0.0) };
        Some(Leg { from, to, time: 0.0, length, arc })
    }

    fn put(world: &mut World, who: Handle, at: [f32; 3]) {
        if world.player == Some(who) {
            world.shared.player.moved_to = Some(at);
        }
        if let Some(mut w) = world.world_transform(who) {
            w.t = at;
            world.set_world_transform(who, w);
        }
    }
}

impl ClassBehavior for JumpGuide {
    fn ticks(&self) -> bool {
        true
    }

    fn action(&mut self, world: &mut World, me: Handle, id: u16, args: &[Arg]) -> bool {
        let seconds = args.iter().find_map(|a| if let Arg::Float(v) = *a { Some(v) } else { None });
        let m = match (id, Self::oid(args)) {
            (opt::START, _) => {
                // Every script on the disc passes the player.
                self.finish(world, me);
                self.who = world.player;
                self.next = 0;
                self.started = false;
                return true;
            }
            (opt::STOP, _) => {
                self.finish(world, me);
                return true;
            }
            (opt::PLACE, Some(o)) => Move::Place(o),
            (opt::LABEL, Some(o)) => Move::Label(o),
            (opt::WAIT, _) => Move::Wait(seconds.unwrap_or(0.0)),
            (opt::JUMP, Some(o)) => Move::Jump(o),
            (opt::RUN | opt::RUN_2, Some(o)) => Move::Run(o),
            (opt::SEGMENT, Some(o)) => Move::Segment(o),
            _ => return opt::OTHERS.contains(&id),
        };
        self.moves.push(m);
        true
    }

    fn update(&mut self, cx: &mut Cx<'_>) {
        let Some(who) = self.who else { return };
        let is_player = cx.world.player == Some(who);
        if !cx.world.contains(who) || (is_player && cx.world.shared.player.dead) {
            self.finish(cx.world, cx.me);
            return;
        }
        if !self.started {
            self.started = true;
            cx.raise(script::event::JUMP_START, vec![]);
        }
        if is_player {
            cx.world.shared.player.hands_off = Some(Self::hold(cx.world, cx.me));
        }
        if self.playing {
            return;
        }
        let mut left = cx.dt;
        // Moves that take no time follow each other in one frame.
        loop {
            if let Some(l) = &mut self.leg {
                l.time += left;
                Self::put(cx.world, who, along(l, l.time));
                if l.time < l.length {
                    return;
                }
                left = 0.0;
                self.leg = None;
            }
            let Some(m) = self.moves.get(self.next).copied() else { break };
            self.next += 1;
            match m {
                Move::Place(o) => {
                    if let Some(l) = self.leg_to(cx, o, false) {
                        Self::put(cx.world, who, l.to);
                    }
                    if is_player
                        && let Some(w) = cx.world.find_nearest(o, Some(cx.me)).and_then(|h| cx.world.world_transform(h))
                    {
                        cx.world.shared.player.turned_to = Some(crate::math::atan2(w.cols[0][1], w.cols[0][0]));
                    }
                }
                Move::Label(o) => cx.raise(script::event::JUMP_LABEL, vec![Value::Int(i32::from(o))]),
                Move::Wait(s) => {
                    let at = cx.world.position(who).unwrap_or([0.0; 3]);
                    // A wait holds nothing: the player stands (or falls) where they are.
                    self.leg = (s <= LAST_WAIT).then_some(Leg { from: at, to: at, time: 0.0, length: s, arc: 0.0 });
                }
                Move::Jump(o) => self.leg = self.leg_to(cx, o, true),
                Move::Run(o) => self.leg = self.leg_to(cx, o, false),
                Move::Segment(o) => {
                    if let Some(segment) = cx.world.find_nearest(o, Some(cx.me)) {
                        self.playing = true;
                        let (owner, tag) = (cx.me, self.next as u32);
                        cx.world.anim.push(AnimCommand::Play { segment, owner, time: 0.0, speed: 1.0, tag });
                        return;
                    }
                }
            }
        }
        self.finish(cx.world, cx.me);
        cx.raise(script::event::JUMP_END, vec![]);
    }

    fn animation_finished(&mut self, _world: &mut World, _me: Handle, tag: u32) {
        if tag == self.next as u32 {
            self.playing = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jump_goes_over_and_lands() {
        let l = Leg { from: [0.0; 3], to: [900.0, 0.0, 100.0], time: 0.0, length: 1.0, arc: 150.0 };
        assert_eq!(along(&l, 0.0), [0.0; 3]);
        assert_eq!(along(&l, 0.5), [450.0, 0.0, 200.0]);
        assert_eq!(along(&l, 2.0), [900.0, 0.0, 100.0]);
    }
}
