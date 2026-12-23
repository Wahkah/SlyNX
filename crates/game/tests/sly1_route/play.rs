//! How the route plays each minigame and boss: controller input from what the world holds.

use core::f32::consts::PI;
use engine::game::progress::level_flag;
use engine::math::{length, sub};
use engine::object::Handle;
use engine::object::class::id;
use platform_api::Buttons;

use super::{Route, press};

impl Route {
    fn named(&self, oid: i16) -> Option<Handle> {
        self.world().find_nearest(oid, None)
    }

    /// Plays the level's own goal, where it is more than taking a key: what was done, or `None` when the level has
    /// no such goal.
    pub fn play_goal(&mut self) -> Option<String> {
        match self.index() {
            1 => self.paris(),
            11 => self.duel(1409, 1436),
            20 => self.muggshot(),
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
            // Option 91: which attacks can hit him now. Until he is open, out of his way.
            let open = self.world().options(boss).and_then(|o| o.i16(91)).is_none_or(|m| m & 2 != 0);
            if open {
                self.strike(boss, 120.0);
            } else {
                self.keep_away(boss, 900.0);
            }
        }
        None
    }

    /// Muggshot: light the eight, eight and six crystals of the three rings.
    fn muggshot(&mut self) -> Option<String> {
        let start = self.index();
        for trigger in [1398, 1399] {
            let at = self.world().position(self.named(trigger)?)?;
            self.place(at);
            self.wait(8.0);
        }
        let mut last = u32::MAX;
        for _ in 0..40 {
            let phase = self.world().shared.story.boss.map_or(3, |b| b.phase());
            if phase != last {
                last = phase;
                let t = self.frames as f32 / 60.0;
                eprintln!("muggshot phase {phase} at {t:.0} s");
            }
            let ring = [62.0, 1840.0, 3090.0][phase.min(2) as usize];
            for h in self.active(id::BUTTON) {
                if self.boss_down() || self.index() != start {
                    return Some("boss beaten: every crystal lit".into());
                }
                let w = self.world();
                if w.oid(h) == Some(1480) && w.position(h).is_some_and(|p| (p[2] - ring).abs() < 40.0) {
                    self.strike(h, 120.0);
                }
            }
        }
        None
    }

    /// Paris ends at the van: walking into the volume at its door (OID 1900) plays the ride home.
    fn paris(&mut self) -> Option<String> {
        let v = self.named(1900)?;
        let p = self.world().position(v)?;
        self.place(p);
        Some("back to the van".into())
    }
}
