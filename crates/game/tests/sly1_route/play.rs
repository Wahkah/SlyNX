//! How the route plays each minigame and boss: controller input from what the world holds.

use core::f32::consts::PI;
use engine::behavior::guard;
use engine::behavior::sly1::{bosses, rhythm};
use engine::game::progress::level_flag;
use engine::math::{length, sub};
use engine::object::Handle;
use engine::object::class::id;
use platform_api::Buttons;

use super::{FrameInput, Route, press};

/// Perch points.
const PERCH: i16 = 129;

impl Route {
    fn named(&self, oid: i16) -> Option<Handle> {
        self.world().find_nearest(oid, None)
    }

    /// Plays the level's own goal, where it is more than taking a key: what was done, or `None` when the level has
    /// no such goal.
    pub fn play_goal(&mut self) -> Option<String> {
        match self.index() {
            1 => self.paris(),
            11 => self.raleigh(1409, 1436),
            20 => self.muggshot(),
            29 => self.rhythm(),
            38 => self.duel(1607, 1381),
            _ => None,
        }
    }

    /// The big door of a hub opens for a player who walks up to it with every key, and its exit appears with it.
    pub fn boss_door(&mut self) {
        // What opens it: a volume before it, or the button on the platform that rises before it.
        let door = match self.index() {
            4 => 1836,
            22 => 1853,
            _ => return,
        };
        let every_key = self
            .active(93)
            .into_iter()
            .all(|h| matches!(self.world().behavior(h), Some(engine::behavior::Behavior::LockGroup(g)) if g.open));
        let Some(v) = self.named(door).filter(|_| every_key) else { return };
        for _ in 0..10 * super::FPS {
            if self.world().is_active(v) {
                break;
            }
            self.step(&Default::default());
        }
        let Some(p) = self.world().position(v) else { return };
        self.place(if door == 1836 { p } else { [p[0], p[1], p[2] + 60.0] });
        self.wait(12.0);
    }

    fn boss_down(&self) -> bool {
        self.has(level_flag::BOSS) || self.world().shared.story.boss.is_none_or(|b| b.beaten())
    }

    /// Sets the player down `away` from `h`, facing it, and swings the cane.
    pub(super) fn strike(&mut self, h: Handle, away: f32) {
        let Some(t) = self.world().position(h) else { return };
        let from = self.player_at().unwrap_or(t);
        let d = sub(from, t);
        let a = if d[0].abs() + d[1].abs() < 1.0 { 0.0 } else { d[1].atan2(d[0]) };
        // The nearest side with a floor to stand on. On the ground first: in the air the same button dives.
        let mut p = t;
        let mut stands = false;
        for turn in [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, PI] {
            let a = a + turn;
            let side = [t[0] + away * a.cos(), t[1] + away * a.sin(), t[2]];
            let Some(f) = self.floor_near(side, 60.0) else { continue };
            p = f;
            self.place([p[0], p[1], p[2] + 72.0]);
            self.wait(0.25);
            let Some(was) = self.player_at() else { return };
            self.wait(0.05);
            if self.player_at().is_some_and(|n| (n[2] - was[2]).abs() < 2.0 && length(sub(n, t)) < 1.6 * away) {
                stands = true;
                break;
            }
        }
        if !stands {
            // Nothing to stand on: down on it from above.
            self.place([t[0], t[1], t[2] + 300.0]);
            self.wait(0.4);
            self.step(&press(Buttons::Y));
            self.wait(0.6);
            return;
        }
        let now = self.player_at().unwrap_or(p);
        self.world_mut().shared.player.turned_to = Some((t[1] - now[1]).atan2(t[0] - now[0]));
        self.step(&Default::default());
        self.step(&press(Buttons::Y));
        self.wait(0.15);
        self.wait(0.45);
    }

    /// Sets the player down under a hook, catches it with the cane, hangs there a moment and jumps off.
    pub(super) fn hang(&mut self, hook: [f32; 3]) {
        self.place([hook[0], hook[1], hook[2] - 150.0]);
        self.step(&press(Buttons::A));
        self.wait(0.05);
        self.step(&press(Buttons::B));
    }

    /// Half a second out of the reach of `h`.
    fn keep_away(&mut self, h: Handle, away: f32) {
        let (Some(t), Some(me)) = (self.world().position(h), self.player_at()) else { return };
        if length(sub(me, t)) < 0.7 * away {
            let d = sub(me, t);
            let a = d[1].atan2(d[0]);
            for turn in [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, PI] {
                let (sn, cs) = (a + turn).sin_cos();
                let side = [t[0] + away * cs, t[1] + away * sn, t[2] - 50.0];
                let Some(f) = self.floor_near(side, 90.0).filter(|f| length(sub(*f, t)) > 0.7 * away) else { continue };
                self.place([f[0], f[1], f[2] + 72.0]);
                break;
            }
        }
        self.wait(0.5);
    }

    fn guard_state(&self, h: Handle) -> u8 {
        match self.world().behavior(h) {
            Some(engine::behavior::Behavior::Guard(g)) => g.state,
            _ => 0,
        }
    }

    /// To a place with a floor `away` from `at`, the one nearest the player.
    fn step_aside(&mut self, at: [f32; 3], away: f32) {
        let Some(me) = self.player_at() else { return };
        let mut spots: Vec<[f32; 3]> = (0..16)
            .filter_map(|k| {
                let (sn, cs) = (k as f32 * PI / 8.0).sin_cos();
                self.floor_near([at[0] + away * cs, at[1] + away * sn, me[2] - 72.0], 60.0)
            })
            .collect();
        spots.sort_by(|a, b| length(sub(*a, me)).total_cmp(&length(sub(*b, me))));
        if let Some(p) = spots.first() {
            self.place([p[0], p[1], p[2] + 72.0]);
        }
    }

    /// A boss that is hit with the cane: starts the fight at `trigger`, then stands next to the boss and swings.
    fn duel(&mut self, trigger: i16, boss: i16) -> Option<String> {
        let start = self.index();
        let at = self.world().position(self.named(trigger)?)?;
        self.place(at);
        self.wait(2.0);
        let boss = self.named(boss)?;
        let end = self.frames + 300 * 60;
        while self.frames < end {
            if self.boss_down() || self.index() != start {
                return Some("boss beaten with the cane".into());
            }
            // Option 110: whether the cane hurts him now. Until it does, out of his way.
            let open = self.world().options(boss).and_then(|o| o.i16(110)).is_none_or(|m| m & 32 != 0);
            let state = self.guard_state(boss);
            if self.world().shared.player.dead {
                self.wait(0.5);
                continue;
            }
            // While he attacks, or is about to come down here, somewhere else.
            let landing = bosses::of(self.world(), boss).and_then(|b| b.landing());
            if state == guard::state::ATTACK {
                let swings = match self.world().behavior(boss) {
                    Some(engine::behavior::Behavior::Guard(g)) => g.state_time,
                    _ => 0.0,
                };
                if !open {
                    self.keep_away(boss, 1600.0);
                    continue;
                }
                // The Panda King draws back first (his effects come after 2.3 s at the earliest): time for a blow.
                if !(0.1..1.4).contains(&swings) {
                    let at = self.world().position(boss).unwrap_or_default();
                    if self.player_at().is_some_and(|me| length(sub(me, at)) < 450.0) {
                        self.step_aside(at, 560.0);
                    }
                    self.wait(0.1);
                    continue;
                }
            }
            if let (Some(at), Some(me)) = (landing, self.player_at()) {
                if length([at[0] - me[0], at[1] - me[1], 0.0]) < 400.0 {
                    self.step_aside(at, 450.0);
                }
                self.wait(0.1);
                continue;
            }
            if open {
                self.strike(boss, 120.0);
            } else {
                self.keep_away(boss, 900.0);
            }
        }
        None
    }

    /// Raleigh: from pad to pad out of his way, never onto an electrified one; once he is out of breath, to the pad he
    /// is near and at him.
    fn raleigh(&mut self, trigger: i16, boss: i16) -> Option<String> {
        let start = self.index();
        let at = self.world().position(self.named(trigger)?)?;
        self.place(at);
        self.wait(2.0);
        let boss = self.named(boss)?;
        let flat = |a: [f32; 3], b: [f32; 3]| length([a[0] - b[0], a[1] - b[1], 0.0]);
        let end = self.frames + 300 * 60;
        while self.frames < end {
            if self.boss_down() || self.index() != start {
                return Some("boss beaten with the cane".into());
            }
            let (Some(me), Some(him)) = (self.player_at(), self.world().position(boss)) else { return None };
            if self.world().shared.player.dead {
                self.wait(0.5);
                continue;
            }
            let open = self.world().options(boss).and_then(|o| o.i16(110)).is_none_or(|m| m & 32 != 0);
            let safe: Vec<[f32; 3]> =
                bosses::raleigh_pads(self.world()).into_iter().filter(|p| p.1).map(|p| p.0).collect();
            // A blow only where he can be reached from a safe pad.
            if open && safe.iter().any(|&p| flat(p, him) < 270.0) {
                // At the edge of his body, on the side the player is, and a sweep.
                let a = (me[1] - him[1]).atan2(me[0] - him[0]);
                self.place([him[0] + 160.0 * a.cos(), him[1] + 160.0 * a.sin(), -62.0]);
                self.wait(0.1);
                let (Some(now), Some(him)) = (self.player_at(), self.world().position(boss)) else { return None };
                self.world_mut().shared.player.turned_to = Some((him[1] - now[1]).atan2(him[0] - now[0]));
                self.step(&Default::default());
                self.step(&press(Buttons::Y));
                self.wait(0.4);
                continue;
            }
            // Where he comes down, or is.
            let danger = bosses::of(self.world(), boss).and_then(|b| b.landing()).unwrap_or(him);
            let good = |q: [f32; 3]| flat(q, danger) >= 350.0 && safe.iter().any(|&p| flat(p, q) < 220.0);
            if !good(me) {
                let mut spots: Vec<[f32; 3]> = safe
                    .iter()
                    .flat_map(|&p| (0..9).map(move |k| (p, k)))
                    .filter_map(|(p, k)| {
                        let (sn, cs) = (k as f32 * PI / 4.0).sin_cos();
                        let r = if k == 8 { 0.0 } else { 190.0 };
                        self.floor_near([p[0] + r * cs, p[1] + r * sn, -134.0], 30.0)
                    })
                    .filter(|&q| q[2] > -150.0 && good(q))
                    .collect();
                spots.sort_by(|a, b| flat(*a, me).total_cmp(&flat(*b, me)));
                if let Some(p) = spots.first() {
                    self.place([p[0], p[1], p[2] + 72.0]);
                }
            }
            self.wait(0.1);
        }
        None
    }

    /// Muggshot: lights the eight, eight and six crystals of the three floors, each time one that is out and far from
    /// him. The lifts between the floors carry the player.
    fn muggshot(&mut self) -> Option<String> {
        let start = self.index();
        for trigger in [1398, 1399] {
            let at = self.world().position(self.named(trigger)?)?;
            self.place(at);
            self.wait(8.0);
        }
        let boss = self.named(1375)?;
        let mut last = u32::MAX;
        let end = self.frames + 300 * 60;
        while self.frames < end {
            if self.boss_down() || self.index() != start {
                return Some("boss beaten: every crystal lit".into());
            }
            let p = &self.world().shared.player;
            if p.dead || p.hands_off.is_some() || p.script_hands_off {
                self.wait(0.5);
                continue;
            }
            let phase = self.world().shared.story.boss.map_or(3, |b| b.phase());
            if phase != last {
                last = phase;
                let t = self.frames as f32 / 60.0;
                eprintln!("muggshot phase {phase} at {t:.0} s");
            }
            if phase == 2 {
                self.roof(boss);
                continue;
            }
            let floor = [62.0, 1840.0][phase.min(1) as usize];
            let him = self.world().position(boss)?;
            let w = self.world();
            let far = |h: Handle| w.position(h).map_or(0.0, |p| length(sub(p, him)));
            let next = self
                .active(id::BUTTON)
                .into_iter()
                .filter(|&h| w.oid(h) == Some(1480) && w.position(h).is_some_and(|p| (p[2] - floor).abs() < 40.0))
                .filter(|&h| !self.lit(h))
                .max_by(|&a, &b| far(a).total_cmp(&far(b)));
            // His shots go where the player was half a second before: be gone by then.
            let shoots = self.attacking(boss);
            if shoots < 1.2 {
                if shoots > 0.65 {
                    let me = self.player_at()?;
                    self.step_aside(me, 350.0);
                }
                self.wait(0.1);
                continue;
            }
            match next {
                Some(h) => self.strike(h, 120.0),
                None => self.wait(0.2),
            }
        }
        None
    }

    /// Whether a crystal's machine is in its lit state (1482), or on its way there.
    fn lit(&self, h: Handle) -> bool {
        let w = self.world();
        w.children_of_class(h, id::STATE_MACHINE).into_iter().any(|m| match w.behavior(m) {
            Some(engine::behavior::Behavior::Machine(mc)) => mc.run.goal.unwrap_or(mc.run.state) == 1482,
            _ => false,
        })
    }

    /// How long a guard has been attacking; long ago if it is not.
    fn attacking(&self, guard: Handle) -> f32 {
        match self.world().behavior(guard) {
            Some(engine::behavior::Behavior::Guard(g)) if g.state == guard::state::ATTACK => g.state_time,
            _ => 9.0,
        }
    }

    /// One move of the fight on the roof, by the controls alone: from perch to perch with aimed jumps, and a swing at
    /// each dark crystal from the perch beside it.
    fn roof(&mut self, boss: Handle) {
        let flat = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let Some(me) = self.player_at() else { return };
        let w = self.world();
        let perches: Vec<[f32; 3]> = self.active(PERCH).into_iter().filter_map(|h| w.position(h)).collect();
        let perches: Vec<[f32; 3]> = perches.into_iter().filter(|p| p[2] > 3000.0).collect();
        let Some(here) = perches.iter().position(|&p| length(sub(p, me)) < 5.0) else { return self.wait(0.05) };
        // The perch a jump with the stick from `a` toward `b` is aimed at: the nearest that way.
        let aimed = |a: usize, b: usize| {
            let way = |k: usize| {
                let d = flat(perches[k], perches[a]).max(1.0);
                [(perches[k][0] - perches[a][0]) / d, (perches[k][1] - perches[a][1]) / d]
            };
            let (dir, near) = (way(b), |k: &usize| flat(perches[*k], perches[a]));
            let ahead = |k: &usize| *k != a && near(k) < 700.0 && way(*k)[0] * dir[0] + way(*k)[1] * dir[1] >= 0.8;
            (0..perches.len()).filter(ahead).min_by(|x, y| near(x).total_cmp(&near(y)))
        };
        let next = |a: usize| (0..perches.len()).filter(move |&b| b != a && aimed(a, b) == Some(b));
        let dark: Vec<[f32; 3]> = self
            .active(id::BUTTON)
            .into_iter()
            .filter(|&h| w.oid(h) == Some(1480) && !self.lit(h))
            .filter_map(|h| w.position(h).filter(|p| p[2] > 3000.0))
            .collect();
        let crystal = |k: usize| dark.iter().copied().find(|&c| flat(c, perches[k]) < 260.0);
        // His shots go where the player was half a second before: off this perch by then.
        let shot_at = (0.65..1.2).contains(&self.attacking(boss));
        if !shot_at && crystal(here).is_some() {
            self.step(&press(Buttons::Y));
            return self.wait(0.7);
        }
        // The way to the nearest perch beside a dark crystal.
        let mut first = vec![None; perches.len()];
        let mut queue = std::collections::VecDeque::from([here]);
        let mut to = None;
        while let Some(a) = queue.pop_front() {
            if a != here && crystal(a).is_some() {
                to = first[a];
                break;
            }
            for b in next(a) {
                if b != here && first[b].is_none() {
                    first[b] = first[a].or(Some(b));
                    queue.push_back(b);
                }
            }
        }
        let Some(to) = to.or_else(|| next(here).next().filter(|_| shot_at)) else { return self.wait(0.05) };
        let (p, yaw) = (perches[to], self.world().shared.camera_yaw);
        let d = [(p[0] - me[0]) / flat(p, me), (p[1] - me[1]) / flat(p, me)];
        let (s, c) = yaw.sin_cos();
        let left = [d[0] * s - d[1] * c, d[0] * c + d[1] * s];
        self.step(&FrameInput { left, ..press(Buttons::B) });
        for _ in 0..90 {
            self.step(&Default::default());
            if self.player_at().is_none_or(|m| flat(m, p) < 5.0 && (m[2] - me[2]).abs() < 150.0) {
                break;
            }
        }
        self.wait(0.05);
    }

    /// The rhythm duel: one cane hit in each of the four fights, and every note of the three turns between them pressed
    /// when it is due.
    fn rhythm(&mut self) -> Option<String> {
        let start = self.index();
        if self.world().shared.story.boss.is_none_or(|b| b.taken == 0) {
            let at = self.world().position(self.named(1836)?)?;
            self.place(at);
        }
        let boss = self.active(rhythm::BOSS).first().copied()?;
        let (mut answered, mut turns, mut turn) = (0, 0, false);
        let mut fights = 0;
        let end = self.frames + 600 * 60;
        while self.frames < end {
            if self.index() != start {
                return Some(format!("boss beaten: {fights} hits, {answered} notes in {turns} turns"));
            }
            let r = &self.world().shared.rhythm;
            turns += u32::from(r.control && !turn);
            turn = r.control;
            let note = r.notes.front().filter(|n| r.control && r.input && r.beats >= n.due - 0.05).copied();
            let taken = self.world().shared.story.boss.map_or(0, |b| b.taken);
            if let Some(n) = note {
                self.step(&press(rhythm::BUTTONS[n.button as usize]));
                answered += u32::from(self.world().shared.rhythm.notes.front() != Some(&n));
            } else if rhythm::fight(self.world()).is_some_and(|k| k as u32 == taken) && !turn {
                self.strike(boss, 120.0);
                fights += u32::from(self.world().shared.story.boss.is_none_or(|b| b.taken > taken));
            } else {
                self.step(&Default::default());
            }
        }
        None
    }

    /// Loses the first turn of the duel by pressing nothing: a charm takes the first miss and covers the rest of the
    /// phrase, the next one costs a life, and the duel goes on from the first turn with one hit on the boss.
    pub fn lose_a_turn(&mut self) {
        self.s.load_world(29, None, 0).expect("the world loads");
        self.wait_for_controls();
        let at = self.world().position(self.named(1836).expect("the arena")).expect("its place");
        self.place(at);
        let boss = self.active(rhythm::BOSS)[0];
        while !self.world().shared.rhythm.control {
            assert!(self.frames < 120 * 60, "no turn");
            match rhythm::fight(self.world()) {
                Some(_) => self.strike(boss, 120.0),
                None => self.step(&Default::default()),
            }
        }
        self.s.game.as_mut().expect("a world runs").progress.charms = 1;
        let lives = self.progress().lives;
        let (mut protected, mut shown) = (false, 0.0f32);
        let limit = self.frames + 60 * 60;
        while !self.world().shared.player.dead {
            assert!(self.frames < limit, "no miss killed the player");
            self.step(&Default::default());
            let w = self.world();
            shown = shown.max(w.shared.rhythm.notes_shown() as f32);
            if w.shared.rhythm.protected {
                assert_eq!(self.progress().charms, 0, "the charm is used");
                protected = true;
            }
        }
        assert!(protected, "the first miss used the charm");
        assert!(shown > 0.0, "the notes are shown");
        // The world comes back, and the turn starts again.
        let limit = self.frames + 30 * 60;
        while self.world().shared.player.dead || !self.world().shared.rhythm.control {
            assert!(self.frames < limit, "the turn does not start again");
            self.step(&Default::default());
        }
        assert_eq!((self.index(), self.progress().lives), (29, lives - 1));
        assert_eq!(self.world().shared.story.boss.map(|b| b.taken), Some(1), "the first fight stays won");
        let played = self.rhythm().expect("the duel is won after a restart");
        assert!(played.contains("3 hits"), "{played}");
        assert!(self.progress().has_flag(0x308, level_flag::BOSS));
    }

    /// Paris ends at the van: walking into the volume at its door (OID 1900) plays the ride home.
    fn paris(&mut self) -> Option<String> {
        let v = self.named(1900)?;
        let p = self.world().position(v)?;
        self.place(p);
        Some("back to the van".into())
    }
}
