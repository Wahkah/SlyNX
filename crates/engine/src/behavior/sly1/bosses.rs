//! The bosses of worlds 11, 20 and 38 (guards.md 8): what sets each of them apart from a guard. `behavior::guard` runs
//! them and keeps a [`Boss`] for each.

use alloc::vec::Vec;

use super::super::Behavior;
use crate::behavior::Cx;
use crate::behavior::guard::{ground_below, muggshot_fight, opt, state};
use crate::math::{length, sub};
use crate::object::class::id;
use crate::object::{Handle, OptionValue};
use crate::world::shared::damage;
use crate::world::{AnimCommand, Notice, World};

/// Raleigh's stages: three stuns lead from one to the next, the fourth hit to the last.
pub const RALEIGH_STAGES: [i16; 4] = [728, 729, 730, 731];
/// His stage when he is beaten.
pub const RALEIGH_BEATEN: i16 = 733;
/// The machine that runs the clips between the stages.
const RALEIGH_MACHINE: i16 = 725;
/// The pads round him, and their goals: safe, electrified, struck (electrified for a moment).
const PADS: core::ops::RangeInclusive<i16> = 737..=742;
const PAD_SAFE: i16 = 734;
const PAD_LIVE: i16 = 735;
const PAD_STRUCK: i16 = 736;
/// Seconds a hop takes: the length of his chase clip.
const HOP: f32 = 1.67;
/// The longest hop, just over the way from pad to pad, and how high it goes. Stand-in [I].
const HOP_LENGTH: f32 = 1100.0;
const HOP_HEIGHT: f32 = 300.0;
/// Playback tag of the Panda King's hit clips: past the guards' states.
const HIT_CLIP_TAG: u32 = 110;
/// Muggshot's machine, and per call of his script's method the clip and the machine's goal after it.
const MUGGSHOT_MACHINE: i16 = 1079;
const MUGGSHOT_CALLS: [(i16, Option<i16>); 3] = [(1094, Some(1083)), (1095, Some(1085)), (1096, None)];

/// His shots, and the part of a crystal that they put out. The shot's OID is read off world 20's records [D]: the
/// class 61 missile inside him that his launcher 1089 names as its ammunition.
const MUGGSHOT_SHOT: i16 = 1715;
const CRYSTAL_OUT: i16 = 1483;
/// Frames 37 and 70 of his attack clip: the aim and the first shot. Read off the clip's record in world 20 (OID 1732)
/// [D]: script events 1037 at frame 37 and 1070 at frame 70, and at 70 also the first flash at a muzzle. That 37 is
/// where he takes aim is a guess [I].
const AIM_AT: f32 = 37.0 / 60.0;
const SHOOT_AT: f32 = 70.0 / 60.0;
/// How near the place he shot at something is hit. Stand-in [I].
const SHOT_REACH: f32 = 150.0;

/// Muggshot's seconds between two attacks: grow with the help in the first and third fights (guards.md 8.2).
pub fn muggshot_rest(world: &World) -> f32 {
    let h = world.shared.difficulty;
    match muggshot_fight(world) {
        Some(0) => 0.4 + 0.6 * (1.3 * h - 0.3).clamp(0.0, 1.0),
        Some(2) => 4.5 + 7.5 * h * h,
        // Stand-in [I]: the spec gives no time for the second fight.
        _ => 1.4,
    }
}

fn own_and_player(cx: &Cx<'_>) -> Vec<Handle> {
    core::iter::once(cx.me).chain(cx.world.player_target()).collect()
}

/// A state a script or a rule forces a guard into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Force {
    /// This state, with this clip in place of its own; the guard's own decisions stop.
    State(i16, Option<i16>),
    /// The guard decides for itself again.
    Release,
}

/// What a boss keeps besides a guard's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boss {
    /// Raleigh: hops left before he is out of breath. He detects the player while there are any.
    pub jumps: u32,
    /// Raleigh: stuns so far, an index into [`RALEIGH_STAGES`].
    pub stage: usize,
    /// Raleigh: the pad he struck last.
    pad: Option<Handle>,
    hop: f32,
    hop_from: [f32; 3],
    hop_to: [f32; 3],
    /// The Panda King: the clips of an absorbed hit (normal, backward sweep, smash); without them a hit counts.
    pub hit_clips: Vec<i16>,
    /// Forced states waiting for the next update.
    pub forced: Vec<Force>,
    /// A script holds the guard in a state.
    pub held: bool,
    /// Muggshot: his machine's goal when the stun ends.
    pub next_goal: Option<i16>,
    /// Muggshot: the fight he is in, and where he aims.
    fight: Option<usize>,
    aim: Option<[f32; 3]>,
}

fn run(world: &mut World, oid: i16, goal: i16) {
    if let Some(m) = world.find_nearest(oid, None).filter(|&m| world.class(m) == Some(id::STATE_MACHINE)) {
        crate::game::script_host::sly1::start_run(world, m, None, Some(goal));
    }
}

fn pads(world: &World) -> Vec<Handle> {
    PADS.filter_map(|p| world.find_nearest(p, None)).collect()
}

/// The pads of Raleigh's arena, and whether each is safe to stand on and stays so.
pub fn raleigh_pads(world: &World) -> Vec<([f32; 3], bool)> {
    let safe = |p: Handle| {
        world.children_of_class(p, id::STATE_MACHINE).into_iter().all(|m| match world.behavior(m) {
            Some(Behavior::Machine(mc)) => ![PAD_LIVE, PAD_STRUCK].contains(&mc.run.goal.unwrap_or(mc.run.state)),
            _ => true,
        })
    };
    pads(world).into_iter().filter_map(|p| Some((world.position(p)?, safe(p)))).collect()
}

fn pad_goal(world: &mut World, pad: Handle, goal: i16) {
    for m in world.children_of_class(pad, id::STATE_MACHINE) {
        crate::game::script_host::sly1::start_run(world, m, None, Some(goal));
    }
}

fn nearest(world: &World, pads: &[Handle], to: [f32; 3]) -> Option<Handle> {
    let flat = |h: Handle| {
        world.position(h).map_or(f32::MAX, |p| {
            let d = sub(p, to);
            d[0] * d[0] + d[1] * d[1]
        })
    };
    pads.iter().copied().min_by(|&a, &b| flat(a).total_cmp(&flat(b)))
}

impl Boss {
    /// Raleigh enters a state (guards.md 8.1): patrol fills his jump counter and sets the pads, a taunt or an attack
    /// empties it. `start`: where he began.
    pub fn raleigh_enters(&mut self, cx: &mut Cx<'_>, s: u8, start: [f32; 3]) {
        match s {
            state::PATROL => {
                let d = sub(cx.my_position(), start);
                self.jumps = if self.stage != 2 && length([d[0], d[1], 0.0]) < 300.0 { 8 } else { 5 };
                self.pad = None;
                let all = pads(cx.world);
                let safe = cx.player_position().and_then(|p| nearest(cx.world, &all, p));
                for &p in &all {
                    let live = self.stage % 2 == 1 && Some(p) != safe;
                    pad_goal(cx.world, p, if live { PAD_LIVE } else { PAD_SAFE });
                }
            }
            state::TAUNT | state::ATTACK => self.jumps = 0,
            state::CHASE => self.hop = 0.0,
            _ => {}
        }
    }

    /// Raleigh's hops while he chases: each takes one off the counter; in the third stage only a landing on another
    /// pad does, and strikes it.
    pub fn raleigh_hops(&mut self, cx: &mut Cx<'_>) {
        let started = self.hop == 0.0;
        self.hop += cx.dt;
        if started {
            self.hop_from = cx.my_position();
            self.hop_to = self.next_place(cx);
        }
        let landed = self.hop >= HOP;
        if landed {
            self.hop = 0.0;
        }
        if self.stage != 2 {
            self.jumps = self.jumps.saturating_sub(u32::from(started));
        } else if landed {
            let at = cx.my_position();
            let near = nearest(cx.world, &pads(cx.world), at);
            if near.is_some() && near != self.pad {
                self.jumps = self.jumps.saturating_sub(1);
                if let Some(p) = near.filter(|_| self.jumps > 0) {
                    self.pad = Some(p);
                    pad_goal(cx.world, p, PAD_STRUCK);
                }
            }
        }
    }

    /// Where the next hop leads: from pad to pad toward the player, and once on the pad next to them, onto them.
    /// Stand-in [I]: the original's way of choosing is not in the specs.
    fn next_place(&self, cx: &Cx<'_>) -> [f32; 3] {
        let at = cx.my_position();
        let Some(p) = cx.player_position() else { return at };
        let flat = |a: [f32; 3], b: [f32; 3]| length([a[0] - b[0], a[1] - b[1], 0.0]);
        if flat(at, p) <= 0.6 * HOP_LENGTH {
            return p;
        }
        let near = |h: &Handle| cx.world.position(*h).is_some_and(|q| flat(at, q) <= HOP_LENGTH && flat(at, q) > 150.0);
        let reach: Vec<Handle> = pads(cx.world).into_iter().filter(near).collect();
        nearest(cx.world, &reach, p).and_then(|h| cx.world.position(h)).unwrap_or(at)
    }

    /// Moves Raleigh along his hop, facing where it leads.
    pub fn raleigh_flies(&mut self, cx: &mut Cx<'_>, lift: Option<f32>) {
        let Some(mut w) = cx.world.world_transform(cx.me) else { return };
        let (a, b) = (self.hop_from, self.hop_to);
        let f = if self.hop == 0.0 { 1.0 } else { (self.hop / HOP).min(1.0) };
        let d = sub(b, a);
        let (x, y) = (a[0] + d[0] * f, a[1] + d[1] * f);
        // The ground where it ends, from above; without any he stays level.
        let ground = ground_below(cx, [b[0], b[1], b[2].max(-190.0) + 400.0], 1200.0);
        let end = ground.map_or(a[2], |g| g.0[2] + lift.unwrap_or(0.0));
        w.t = [x, y, a[2] + (end - a[2]) * f + 4.0 * HOP_HEIGHT * f * (1.0 - f)];
        if length([d[0], d[1], 0.0]) > 1.0 {
            w.cols = crate::world::rotation_from_vector([0.0, 0.0, crate::math::atan2(d[1], d[0])]);
        }
        cx.world.set_world_transform(cx.me, w);
    }

    /// Where Raleigh is about to come down, while he is in the air.
    pub fn landing(&self) -> Option<[f32; 3]> {
        (self.hop > 0.0).then_some(self.hop_to)
    }

    /// Whether Raleigh may attack: in his last stage, after the first hop.
    pub fn raleigh_attacks(&self) -> bool {
        self.stage == 3 && self.jumps != 5 && self.jumps != 0
    }

    /// A hit on Raleigh that counts: one off his health, and on to the next stage or, `last`, the end.
    pub fn raleigh_hit(&mut self, cx: &mut Cx<'_>, last: bool) {
        cx.world.shared.story.hit_boss(1);
        if last {
            // The machine's last clip starts the dialogue that ends the level.
            cx.world.shared.story.scripted_end = true;
            for p in pads(cx.world) {
                pad_goal(cx.world, p, PAD_SAFE);
            }
            run(cx.world, RALEIGH_MACHINE, RALEIGH_BEATEN);
        } else {
            self.stage = (self.stage + 1).min(3);
            run(cx.world, RALEIGH_MACHINE, RALEIGH_STAGES[self.stage]);
        }
    }

    /// The Panda King absorbs a hit while his hit clips are set (guards.md 8.3): one off his health, a clip over
    /// whatever he does. False: the hit counts, as a guard's.
    pub fn panda_absorbs(&mut self, cx: &mut Cx<'_>, smash: bool) -> bool {
        // Which way a sweep goes is not known here: it plays the first clip. [I]
        let Some(&clip) = self.hit_clips.get(if smash { 2 } else { 0 }).or(self.hit_clips.first()) else {
            return false;
        };
        let hits = cx.world.options(cx.me).and_then(|o| o.i32(opt::PHASE_HITS)).unwrap_or(0);
        cx.world.set_option(cx.me, opt::PHASE_HITS, OptionValue::Int(hits + 1));
        cx.world.shared.story.lose_health(1);
        if let Some(segment) = cx.world.find_nearest(clip, Some(cx.me)) {
            cx.world.anim.push(AnimCommand::Stop { owner: cx.me, tag: HIT_CLIP_TAG });
            let play = AnimCommand::Play { segment, owner: cx.me, time: 0.0, speed: 1.0, tag: HIT_CLIP_TAG };
            cx.world.anim.push(play);
        }
        true
    }

    /// Muggshot: whether nothing is between him and `p`; on the roof he does not look. Simplified: a line, where the
    /// original clears a cylinder of radius 150, and if that is blocked tests again to where the player will be in
    /// 0.25 s (guards.md 8.2).
    pub fn muggshot_attacks(&self, cx: &Cx<'_>, p: [f32; 3]) -> bool {
        let clear = || cx.collision.line_clear(cx.world, cx.my_position(), p, &own_and_player(cx)).unwrap_or(true);
        self.fight == Some(2) || clear()
    }

    /// Muggshot: whether another fight has begun since the last call.
    pub fn muggshot_begins(&mut self, world: &World) -> bool {
        let now = muggshot_fight(world);
        let begins = now.is_some() && now != self.fight;
        self.fight = now;
        begins
    }

    /// Muggshot's attack, `t` seconds in: he takes aim and shoots where the player was then. Stand-in [I]: his gun is
    /// a launcher (class 140), which the engine does not run yet, so the first of the four shots counts for all and
    /// is there at once. On the roof it puts out the crystals it hits.
    pub fn muggshot_shoots(&mut self, cx: &mut Cx<'_>, t: Option<f32>) {
        let Some(t) = t else {
            self.aim = None;
            return;
        };
        let was = t - cx.dt;
        if was < AIM_AT && t >= AIM_AT {
            self.aim = cx.player_position();
        }
        if !(was < SHOOT_AT && t >= SHOOT_AT) {
            return;
        }
        let Some(at) = self.aim.take() else { return };
        let ignore = own_and_player(cx);
        if cx.collision.line_clear(cx.world, cx.my_position(), at, &ignore) == Some(false) {
            return;
        }
        if cx.player_position().is_some_and(|p| length(sub(p, at)) < SHOT_REACH) {
            cx.world.hurt_player(cx.me, damage::BLUNT, None);
        }
        let Some(shot) = cx.world.find_nearest(MUGGSHOT_SHOT, None) else { return };
        let hit = |&h: &Handle| cx.world.position(h).is_some_and(|p| length(sub(p, at)) < SHOT_REACH);
        let all: Vec<Handle> = cx.world.slots_of_class(id::BUTTON).iter().filter_map(|&s| cx.world.handle(s)).collect();
        let hit: Vec<Handle> = all.into_iter().filter(|&h| cx.world.oid(h) == Some(CRYSTAL_OUT)).filter(hit).collect();
        for h in hit {
            cx.world.notify(h, Notice::Touched(shot));
        }
    }

    /// Muggshot's script has every lamp of a floor lit (guards.md 8.2).
    pub fn muggshot_call(&mut self, world: &mut World) {
        let Some(b) = world.shared.story.boss else { return };
        let Some(&(clip, goal)) = MUGGSHOT_CALLS.get(b.taken as usize) else { return };
        let last = goal.is_none();
        world.shared.story.hit_boss(1);
        self.next_goal = goal;
        self.forced.push(Force::State(i16::from(if last { state::DYING } else { state::STUNNED }), Some(clip)));
        self.forced.push(Force::Release);
    }

    /// The end of Muggshot's stun: his machine goes on to the way to the next floor.
    pub fn muggshot_goes_on(&mut self, world: &mut World) {
        if let Some(g) = self.next_goal.take() {
            run(world, MUGGSHOT_MACHINE, g);
        }
    }
}

/// Raleigh's boss state in a world, for tests and tools.
pub fn of(world: &World, h: Handle) -> Option<&Boss> {
    match world.behavior(h) {
        Some(Behavior::Guard(g)) => Some(&g.boss),
        _ => None,
    }
}
