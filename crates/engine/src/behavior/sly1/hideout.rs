//! The Hideout's episode selector (class 105) and progress boards (class 106) (level-flow.md 7).
//!
//! Left and right (or down and up, or the stick) pick an episode among the open ones; Cross goes there: straight to
//! its approach when it has been entered before, else through the selector's own segment for the episode, which plays
//! the introduction movie and wipes. Three state machines below the selector follow the choice: the camera (OID
//! 1273), the van's sign (1275) and the driver (1274).

use alloc::vec::Vec;

use platform_api::Buttons;

use super::super::{ClassBehavior, Cx};
use crate::game::progress::level_flag;
use crate::game::story::EPISODES;
use crate::object::{Handle, OptionValue};
use crate::world::{AnimCommand, Request, World};

/// The camera's state machine and its placement.
pub const CAMERA_MACHINE: i16 = 1273;
/// See [`CAMERA_MACHINE`].
pub const CAMERA_PLACEMENT: i16 = 1277;
/// The other machines that show the choice: the sign and the driver.
pub const SIGN_MACHINE: i16 = 1275;
/// See [`SIGN_MACHINE`].
pub const DRIVER_MACHINE: i16 = 1274;
/// Machine state with nothing picked; the camera's state for episode n is this plus n. Stand-in [I]: read from the
/// machines' own state lists (the sign has no state 1280 and shows its first state for episode 1).
pub const STATE_REST: i16 = 1279;
/// The driver's looping state once the van is ready.
pub const DRIVER_READY: i16 = 1285;
/// The segment that enters episode n for the first time is this plus n.
pub const ENTER_SEGMENT: i16 = 1290;
/// A progress board is this OID plus its episode; its nine lights are OIDs 1306 to 1314.
pub const BOARD: i16 = 1300;
/// See [`BOARD`].
pub const FIRST_LIGHT: i16 = 1306;
/// The stick counts as a direction past this, and is ready again below half of it.
const STICK: f32 = 0.5;

/// Moves a choice by `step`, stopping at the ends, or going round them when every episode is open.
pub fn moved(choice: u32, step: i32, highest: u32) -> u32 {
    let next = choice as i32 + step;
    if (1..=highest as i32).contains(&next) {
        next as u32
    } else if highest == EPISODES {
        if next < 1 { highest } else { 1 }
    } else {
        choice
    }
}

/// The episode selector.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selector {
    /// The episode picked.
    pub choice: u32,
    /// An episode has been chosen; the wipe is on its way.
    pub leaving: bool,
    stick_held: bool,
}

impl Selector {
    fn show(&self, world: &mut World, me: Handle) {
        let e = self.choice as i16;
        start_machine(world, me, CAMERA_MACHINE, STATE_REST + e);
        start_machine(world, me, SIGN_MACHINE, if e <= 1 { STATE_REST } else { STATE_REST + e });
    }
}

/// Starts the machine named `oid` near `me` (if it is not running) and gives it a goal.
pub fn start_machine(world: &mut World, me: Handle, oid: i16, goal: i16) {
    let Some(m) = world.find_nearest(oid, Some(me)) else { return };
    let Some(s) = world.slot(m) else { return };
    let mut b = world.take_behavior(s);
    if let super::super::Behavior::Machine(mc) = &mut b
        && !mc.run.running
    {
        mc.start(world, m);
    }
    world.put_behavior(s, b);
    world.set_option(m, 516, OptionValue::Short(goal));
    world.mark_ticking_dirty();
}

impl ClassBehavior for Selector {
    fn ticks(&self) -> bool {
        true
    }

    fn post_load(&mut self, cx: &mut Cx<'_>) {
        // The first open episode still to be finished is offered first.
        let s = &cx.world.shared.story;
        let highest = s.highest_episode();
        let mut first = (1..=highest).find(|&e| !s.complete(e)).unwrap_or(1);
        if first == EPISODES && !s.complete(EPISODES - 1) {
            first = EPISODES - 1;
        }
        self.choice = first;
        self.leaving = false;
        cx.world.shared.camera_placement = cx.world.find_nearest(CAMERA_PLACEMENT, Some(cx.me));
        start_machine(cx.world, cx.me, DRIVER_MACHINE, DRIVER_READY);
        self.show(cx.world, cx.me);
    }

    fn update(&mut self, cx: &mut Cx<'_>) {
        if self.leaving || cx.world.shared.dialogue.is_some_and(|d| cx.world.contains(d)) {
            return;
        }
        let i = cx.world.shared.input;
        let any = |b: Buttons| i.pressed & b.0 != 0;
        let mut step = 0;
        let x = if i.left[0].abs() >= i.left[1].abs() { i.left[0] } else { i.left[1] };
        if x.abs() < STICK * 0.5 {
            self.stick_held = false;
        } else if x.abs() >= STICK && !self.stick_held {
            self.stick_held = true;
            step = if x > 0.0 { 1 } else { -1 };
        }
        if any(Buttons::RIGHT) || any(Buttons::UP) {
            step = 1;
        } else if any(Buttons::LEFT) || any(Buttons::DOWN) {
            step = -1;
        }
        if step != 0 {
            let to = moved(self.choice, step, cx.world.shared.story.highest_episode());
            if to != self.choice {
                self.choice = to;
                self.show(cx.world, cx.me);
            }
        }
        if !cx.world.shared.confirm_pressed {
            return;
        }
        self.leaving = true;
        let segment = cx.world.find_nearest(ENTER_SEGMENT + self.choice as i16, Some(cx.me));
        match segment.filter(|_| !cx.world.shared.story.entered(self.choice)) {
            Some(segment) => {
                cx.world.anim.push(AnimCommand::Play { segment, owner: cx.me, time: 0.0, speed: 1.0, tag: 0 })
            }
            None => cx.world.request(Request::LoadLevel { id: self.choice << 8, warp: None, wipe: 0 }),
        }
    }
}

/// A progress board: its lights 0 to 7 are lit for the levels of its episode that have their key (visited, for a
/// level without a key task), light 8 when the episode is complete.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board;

impl ClassBehavior for Board {
    fn post_load(&mut self, cx: &mut Cx<'_>) {
        let Some(e) = cx.world.oid(cx.me).map(|o| o - BOARD).filter(|e| (1..=5).contains(e)) else { return };
        let e = e as u32;
        let lit: Vec<bool> = {
            let s = &cx.world.shared.story;
            let mut v: Vec<bool> = (0..8)
                .map(|slot| {
                    let id = (e << 8) | slot;
                    // Slots 0 and 1 of an episode with a hub, and episode 5's levels, have no key of their own unless
                    // the level gave one: a visit lights them.
                    let keyless = slot == 1 || e == 5;
                    s.has(id, if keyless { level_flag::VISITED } else { level_flag::KEY })
                })
                .collect();
            v.push(s.complete(e));
            v
        };
        for (k, on) in lit.into_iter().enumerate() {
            if let Some(h) = cx.world.find_nearest(FIRST_LIGHT + k as i16, Some(cx.me)) {
                cx.world.set_hidden(h, !on);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choice_stops_at_the_ends_until_all_are_open() {
        assert_eq!(moved(1, -1, 2), 1);
        assert_eq!(moved(1, 1, 2), 2);
        assert_eq!(moved(2, 1, 2), 2);
        assert_eq!(moved(5, 1, 5), 1);
        assert_eq!(moved(1, -1, 5), 5);
    }
}
