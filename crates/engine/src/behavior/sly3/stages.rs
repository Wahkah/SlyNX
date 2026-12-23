//! Sly 3 reactive props (class 111; specs/sly3/interactables.md 2.1): a list of stages broken by accepted hits.
//!
//! - **Stages.** Each 1128 starts a stage; its hit count is 1 unless 1130 sets it; the options after it are its items.
//!   They map onto Sly 2's prop events (`behavior::sly2_props::Prop`, through `behavior::sly3::prop`), which keep the
//!   current stage, its counter and the items played.
//! - **Which hits count.** A hit (an attack notice: the sender and the contact kind) is accepted only when the prop is
//!   not broken, the OR of its response bytes for the kind's bits has bit value [`HIT_BIT`], and the 1125 class list is
//!   empty or holds a class whose range covers the sender's (0 covers every class; the sender not being the
//!   prop). The response bytes start at [`HIT_BIT`], those of [`UNHIT_KINDS`] at 0, and option 53 is applied on top, at
//!   load and when a script calls it (script ID 127).
//! - **Applying it.** Script ID 1110 (stream [`HIT_CLASS`]) is set to 14 for player 0's object, 8 for the kinds
//!   0x100, 0x10000 and 0x20000 or a class-59 sender, else 0, and script event 19 is raised. The handler runs with the
//!   frame's events; the next frame, an odd 1110 drops the hit, otherwise the stage counts it (and the items play).
//!   Moving past the last stage breaks the prop: script event 5 (the stage model's) and task event 13
//!   (`World::shared.sly3_task_events`).
//! - Working choice [I]: one hit is applied a frame (a hit arriving while one waits on its event-19 handler is
//!   dropped).
//! - *Not modelled*: 1125 also lets bodies of a listed class set the prop off by plain contact; script ID 248 (stream
//!   1146), the jump to a stage by its key; and 1110's third case of 8, a class-89 body fired by the player (its hits
//!   are classified 0 unless their kind or sender gives 8).

use alloc::vec::Vec;

use super::super::sly2_props::{CONTACT_KINDS, CONTACT_RESPONSE, Prop};
use crate::behavior::{ClassBehavior, Cx};
use crate::object::{Arg, Handle, OptionValue};
use crate::world::{Notice, World};

/// The contact response bytes: (kind mask, byte) entries, and the method (script ID 127) that sets them.
pub const CONTACT: u16 = CONTACT_RESPONSE;
/// The contact kinds (bits 0 and 19) whose response bytes start at 0; the others start at [`HIT_BIT`].
pub const UNHIT_KINDS: u32 = 0x80001;
/// The class list: (class, flag) entries.
pub const CLASSES: u16 = 1125;
/// Script ID 1110: the hit's classification, which the event-19 handler may make odd to drop the hit.
pub const HIT_CLASS: u16 = 1144;
/// The response bit value that makes a contact a hit.
pub const HIT_BIT: u8 = 2;
/// The script event raised for an accepted hit.
pub const HIT_EVENT: u32 = 19;
/// The task event broadcast when the prop breaks.
pub const BROKEN_TASK_EVENT: u32 = 13;
/// Contact kinds classified as 8 (thrown or fired objects and two others).
pub const KINDS_EIGHT: [u32; 3] = [0x100, 0x10000, 0x20000];

/// A Sly 3 reactive prop: its stages (as a Sly 2 prop's events) and the Sly 3 acceptance rules.
#[derive(Clone, Debug, PartialEq)]
pub struct Stages {
    /// The stages and their items.
    pub prop: Prop,
    /// The response byte of each contact-kind bit (option 53).
    pub responses: [u8; CONTACT_KINDS],
    /// The classes whose hits count, each with its whole range (option 1125); empty: any.
    pub classes: Vec<i16>,
    /// A hit waiting on its event-19 handler: the sender.
    pending: Option<Handle>,
}

impl Default for Stages {
    /// No stages and no option 53 or 1125: the class's own response bytes.
    fn default() -> Stages {
        Stages {
            prop: Prop::default(),
            responses: core::array::from_fn(|i| if UNHIT_KINDS & (1 << i) != 0 { 0 } else { HIT_BIT }),
            classes: Vec::new(),
            pending: None,
        }
    }
}

fn ints(v: &OptionValue) -> Vec<i32> {
    match v {
        OptionValue::Args(a) => a
            .iter()
            .filter_map(|x| match *x {
                Arg::Int(n) => Some(n),
                Arg::Short(_, n) => Some(i32::from(n)),
                Arg::Bool(b) => Some(i32::from(b)),
                _ => None,
            })
            .collect(),
        v => v.as_i32().into_iter().collect(),
    }
}

impl Stages {
    /// From prop `h`'s options and the loader's action entries.
    pub fn new(world: &World, h: Handle, prop: Prop) -> Stages {
        let mut list: Vec<(u16, OptionValue)> = world.options(h).map(|o| o.entries().to_vec()).unwrap_or_default();
        if let (Some(l), Some(slot)) = (world.sly3.as_deref(), world.slot(h)) {
            list.extend(l.actions.iter().filter(|a| a.0 == slot).map(|a| (a.1, OptionValue::Args(a.2.clone()))));
        }
        let mut s = Stages { prop, ..Stages::default() };
        for (id, v) in &list {
            let n = ints(v);
            match (*id, n.as_slice()) {
                (CONTACT, &[mask, byte, ..]) => s.set_response(mask as u32, byte as u8),
                (CLASSES, &[class, ..]) => s.classes.push(class as i16),
                _ => {}
            }
        }
        s
    }

    /// Sets the response byte of every kind bit in `mask` (option 53).
    pub fn set_response(&mut self, mask: u32, byte: u8) {
        for (i, b) in self.responses.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                *b = byte;
            }
        }
    }

    /// Whether a contact of `kind` from `by` counts as a hit on `me`.
    pub fn accepts(&self, world: &World, me: Handle, by: Handle, kind: u32) -> bool {
        if self.prop.done() {
            return false;
        }
        let flags =
            self.responses.iter().enumerate().filter(|&(i, _)| kind & (1 << i) != 0).fold(0u8, |a, (_, &b)| a | b);
        if flags & HIT_BIT == 0 {
            return false;
        }
        self.classes.is_empty()
            || (by != me
                && world
                    .class(by)
                    .is_some_and(|c| self.classes.iter().any(|&l| world.shared.sly3_in_class_range(c, l))))
    }

    /// Script ID 1110 for a hit of `kind` from `by`. (Class 59's range is itself, so its test is exact.)
    pub fn classify(world: &World, by: Handle, kind: u32) -> i32 {
        if Some(by) == world.player {
            14
        } else if KINDS_EIGHT.contains(&kind) || world.class(by) == Some(59) {
            8
        } else {
            0
        }
    }
}

impl ClassBehavior for Stages {
    fn ticks(&self) -> bool {
        true
    }

    fn post_load(&mut self, cx: &mut Cx<'_>) {
        self.prop.post_load(cx);
    }

    /// A script's call of option 53 (script ID 127, Sly 2's 125): sets the response bytes of a kind mask.
    fn action(&mut self, _: &mut World, _: Handle, id: u16, args: &[Arg]) -> bool {
        let (CONTACT, &[Arg::Int(mask), Arg::Int(byte)]) = (id, args) else { return false };
        self.set_response(mask as u32, byte as u8);
        true
    }

    fn update(&mut self, cx: &mut Cx<'_>) {
        // The hit raised last frame: its event-19 handler has run.
        if let Some(by) = self.pending.take() {
            let class = cx.world.options(cx.me).and_then(|o| o.i32(HIT_CLASS)).unwrap_or(0);
            if class % 2 == 0 {
                let was = self.prop.done();
                self.prop.hit_by(cx, Some(by));
                if !was && self.prop.done() {
                    cx.world.shared.sly3_task_events.push((BROKEN_TASK_EVENT, Some(cx.me)));
                }
            }
        }
        let notices: Vec<Notice> = cx.world.notices(cx.me).to_vec();
        for n in notices {
            if let Notice::Attack { by, kind } = n
                && self.pending.is_none()
                && self.accepts(cx.world, cx.me, by, kind)
            {
                let class = Self::classify(cx.world, by, kind);
                if let Some(o) = cx.world.options_mut(cx.me) {
                    o.set(HIT_CLASS, OptionValue::Int(class));
                }
                cx.raise(HIT_EVENT, Vec::new());
                self.pending = Some(by);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behavior::sly2_props::{PropEvent, contact};
    use crate::game::progress::Progress;
    use crate::game::rng::Rng;
    use crate::game::systems::{InstantAnimation, NoCollision};
    use crate::world::WorldInfo;
    use crate::world::tests::fixture::{Fixture, at};

    const GUARD: i16 = 58;
    const BOSS: i16 = 62;
    const SLY: i16 = 52;

    /// A world with a prop, Sly (the player), a guard and a lion boss (62, one of the guard classes, 58 to 67).
    fn world() -> (World, [Handle; 4]) {
        let mut f = Fixture::new();
        for (i, class) in [111, SLY, GUARD, BOSS].into_iter().enumerate() {
            f.top(class, 50 + i as i16, at(0.0, 0.0, 0.0));
        }
        let mut w = f.world(WorldInfo::default());
        w.shared.sly3_class_ranges.insert(GUARD, GUARD..BOSS + 1);
        let h: Vec<Handle> = w.handles().collect();
        w.player = Some(h[1]);
        (w, [h[0], h[1], h[2], h[3]])
    }

    /// `n` stages of one hit each, no option 53 and no 1125.
    fn stages(n: usize) -> Stages {
        let prop = Prop { events: alloc::vec![PropEvent { hits: 1, items: Vec::new() }; n], ..Prop::default() };
        Stages { prop, ..Stages::default() }
    }

    /// `v_tar_pipe`: three stages, option 53 = (0x3FFFFFF, 0), which clears the default bytes, then (256, 2).
    fn pipe() -> Stages {
        let mut s = stages(3);
        s.set_response(0x3FF_FFFF, 0);
        s.set_response(256, 2);
        s
    }

    /// One update of `s` as prop `me`; returns whether a hit then waits on its event-19 handler.
    fn update(s: &mut Stages, w: &mut World, me: Handle) -> bool {
        s.update(&mut Cx {
            world: w,
            me,
            dt: 1.0 / 60.0,
            time: 0.0,
            progress: &mut Progress::new_game(),
            collision: &NoCollision,
            rng: &mut Rng::new(7),
            anim: &InstantAnimation::default(),
        });
        s.pending.is_some()
    }

    #[test]
    fn without_option_53_every_kind_but_two_counts() {
        let (w, [prop, sly, ..]) = world();
        let s = stages(1);
        for bit in 0..CONTACT_KINDS {
            assert_eq!(s.accepts(&w, prop, sly, 1 << bit), bit != 0 && bit != 19, "kind bit {bit}");
        }
        assert!(!s.accepts(&w, prop, sly, UNHIT_KINDS));
        assert!(s.accepts(&w, prop, sly, UNHIT_KINDS | contact::STRIKE), "the bytes of all the kind's bits are ORed");
        assert!(!stages(0).accepts(&w, prop, sly, contact::STRIKE), "already past the last stage");
    }

    #[test]
    fn the_tar_pipe_takes_only_thrown_objects() {
        let (w, [prop, sly, ..]) = world();
        let s = pipe();
        for bit in 0..CONTACT_KINDS {
            assert_eq!(s.accepts(&w, prop, sly, 1 << bit), 1 << bit == contact::THROWN, "kind bit {bit}");
        }
    }

    #[test]
    fn the_class_list_takes_whole_ranges_and_zero_takes_all() {
        let (w, [prop, sly, guard, boss]) = world();
        let with = |classes: &[i16]| Stages { classes: classes.to_vec(), ..stages(1) };
        let takes = |s: &Stages, by| s.accepts(&w, prop, by, contact::STRIKE);
        let guards = with(&[GUARD]);
        assert!(takes(&guards, guard) && takes(&guards, boss), "listed, and in a listed class's range");
        assert!(!takes(&guards, sly), "unlisted");
        let bosses = with(&[BOSS]);
        assert!(takes(&bosses, boss) && !takes(&bosses, guard), "a range starts at its own class");
        let any = with(&[0]);
        assert!([sly, guard, boss].into_iter().all(|h| takes(&any, h)), "class 0 covers every class");
        assert!(!takes(&any, prop), "not the prop itself");
        assert!(takes(&stages(1), prop), "the sender is only checked against a list");
    }

    #[test]
    fn an_odd_1110_drops_the_hit_and_an_even_one_counts() {
        // The event-19 handler runs between two updates; here its write of 1110 is made directly
        // (the disc test `the_bomb_pipes_own_handler_drops_hits` runs the real one).
        for (handler, counts) in [(None, true), (Some(1), false), (Some(15), false), (Some(2), true)] {
            let (mut w, [prop, sly, ..]) = world();
            let mut s = pipe();
            w.notify(prop, Notice::Attack { by: sly, kind: contact::THROWN });
            assert!(update(&mut s, &mut w, prop), "accepted");
            assert_eq!(w.options(prop).and_then(|o| o.i32(HIT_CLASS)), Some(14), "player 0's hit");
            assert_eq!(s.prop.current, 0, "not counted before the handler has run");
            if let Some(v) = handler {
                w.options_mut(prop).unwrap().set(HIT_CLASS, OptionValue::Int(v));
            }
            w.begin_notice_frame();
            w.clear_inboxes();
            assert!(!update(&mut s, &mut w, prop));
            assert_eq!(s.prop.current, usize::from(counts), "1110 = {handler:?}");
        }
    }

    #[test]
    fn a_script_changes_the_response_bytes() {
        let (mut w, [prop, sly, ..]) = world();
        let mut s = pipe();
        assert!(s.action(&mut w, prop, CONTACT, &[Arg::Int(contact::STRIKE as i32), Arg::Int(2)]));
        assert!(s.accepts(&w, prop, sly, contact::STRIKE) && s.accepts(&w, prop, sly, contact::THROWN));
        assert!(s.action(&mut w, prop, CONTACT, &[Arg::Int(0x3FF_FFFF), Arg::Int(0)]));
        assert!(!s.accepts(&w, prop, sly, contact::THROWN));
        assert!(!s.action(&mut w, prop, 1146, &[Arg::Int(1754)]), "other methods are left alone");
    }
}
