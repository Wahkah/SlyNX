//! Sly 1: what the level scripts and the Hideout read of the progress, the boss fights' health, and what beating a
//! boss does (level-flow.md 7 and 10; minigames.md 2; scripts.md 11, item 17).
//!
//! The scripts reach the progress through methods of the world object: 555 to 557 ask whether a level was visited,
//! its key taken or its vault opened, and 562 and 563 write and read the level's script values (a save slot keeps
//! four per level). The world holds a copy of what they need ([`Story`]); [`before_frame`] refreshes it from the
//! progress and [`after_frame`] writes the script values and a beaten boss back.

use alloc::collections::BTreeMap;

use super::progress::{Progress, level_flag};
use crate::world::{Request, World};

/// The Hideout's world id.
pub const HIDEOUT: u32 = 0x004;
/// The last boss' world id (world 45).
pub const FINAL_WORLD: u32 = 0x508;
/// Episodes with an approach and a boss.
pub const EPISODES: u32 = 5;
/// The ending's movies (movies.md 1.2): Ten Seconds, The Thievius Raccoonus, Credits.
pub const MOVIE_TEN_SECONDS: u32 = 0x33A;
/// See [`MOVIE_TEN_SECONDS`].
pub const MOVIE_RACCOONUS: u32 = 0x33B;
/// See [`MOVIE_TEN_SECONDS`].
pub const MOVIE_CREDITS: u32 = 0x338;
/// Seconds between the last boss' defeat and the ending (minigames.md 11).
pub const ENDING_DELAY: f32 = 3.0;

/// Methods of the world object the scripts call.
pub mod method {
    /// (level): visited. Stand-in [I]: which of 555 to 557 asks which flag is read from the scripts that use them.
    pub const VISITED: u16 = 555;
    /// (level): its primary goal is done (the key, or the boss where there is no key).
    pub const PRIMARY: u16 = 556;
    /// (level): its vault is open [I], see [`VISITED`].
    pub const VAULT: u16 = 557;
    /// (level, key, value): keeps a script value.
    pub const SET_VALUE: u16 = 562;
    /// (): "hands off" on, until [`HANDS_ON`] (player-moves.md 7).
    pub const HANDS_OFF: u16 = 578;
    /// (): "hands off" off.
    pub const HANDS_ON: u16 = 579;
    /// (level, key): a script value, 0 when never set.
    pub const VALUE: u16 = 563;
}

/// A boss' health (minigames.md 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossHealth {
    /// Phases.
    pub phases: u32,
    /// Hits per phase.
    pub hits: u32,
    /// Hits taken so far in the fight.
    pub taken: u32,
    /// Beaten: with the last hit, or by one after it (world 38).
    pub down: bool,
}

impl BossHealth {
    /// The boss of a world, by world id: the level that ends each episode.
    pub fn of_world(id: u32) -> Option<BossHealth> {
        let (phases, hits) = match id {
            0x108 => (4, 1),
            0x208 => (3, 1),
            0x308 => (4, 1),
            0x408 => (5, 10),
            FINAL_WORLD => (4, 5),
            _ => return None,
        };
        Some(BossHealth { phases, hits, taken: 0, down: false })
    }

    /// All its hits.
    pub fn total(&self) -> u32 {
        self.phases * self.hits
    }

    /// The phase being fought, 0 first.
    pub fn phase(&self) -> u32 {
        (self.taken / self.hits.max(1)).min(self.phases)
    }

    /// Beaten.
    pub fn beaten(&self) -> bool {
        self.down
    }

    /// The bar, 0 to 1.
    pub fn bar(&self) -> f32 {
        self.total().saturating_sub(self.taken) as f32 / self.total().max(1) as f32
    }
}

/// What the world holds of the story.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Story {
    /// Level flags ([`level_flag`]) by world id.
    pub levels: BTreeMap<u32, u32>,
    /// Script values by (world id, key).
    pub values: BTreeMap<(u32, i32), i32>,
    /// Episodes completed (bit n: episode n).
    pub episodes: u32,
    /// Keys collected per episode.
    pub keys: BTreeMap<u32, u32>,
    /// The boss of this world, while its fight is on.
    pub boss: Option<BossHealth>,
    /// The boss' health ran out: what follows starts with the next frame's end.
    pub boss_beaten: bool,
    /// Sly 1's rhythm boss: her death clip starts the end dialogue (minigames.md 8.6), not the engine.
    pub scripted_end: bool,
    /// Seconds until the ending starts (the last boss beaten).
    pub ending: Option<f32>,
}

impl Story {
    /// Whether episode `e` has been entered (its approach visited).
    pub fn entered(&self, e: u32) -> bool {
        self.levels.iter().any(|(id, f)| id >> 8 == e && f & level_flag::VISITED != 0)
    }

    /// Whether episode `e` is complete.
    pub fn complete(&self, e: u32) -> bool {
        self.episodes & (1 << e) != 0
    }

    /// The highest episode the selector offers (level-flow.md 7): the largest n, from 5 down but at least 2, for
    /// which n − 2 is complete or n − 1 has been entered.
    pub fn highest_episode(&self) -> u32 {
        (3..=EPISODES).rev().find(|&n| self.complete(n - 2) || self.entered(n - 1)).unwrap_or(2)
    }

    /// Whether a level's primary goal is done: its key taken, or its boss beaten.
    pub fn primary_done(&self, level: u32) -> bool {
        self.levels.get(&level).is_some_and(|f| f & (level_flag::KEY | level_flag::BOSS) != 0)
    }

    /// Whether a level flag is set.
    pub fn has(&self, level: u32, flag: u32) -> bool {
        self.levels.get(&level).is_some_and(|f| f & flag != 0)
    }

    /// Takes `n` hits off the boss' health; returns true when that beats it (once).
    pub fn hit_boss(&mut self, n: u32) -> bool {
        let Some(b) = self.boss.as_mut().filter(|b| !b.beaten()) else { return false };
        b.taken = (b.taken + n).min(b.total());
        if b.taken == b.total() {
            b.down = true;
            self.boss_beaten = true;
        }
        b.down
    }

    /// The hit that beats the boss, whatever the bar shows.
    pub fn beat_boss(&mut self) {
        if let Some(b) = self.boss.as_mut().filter(|b| !b.down) {
            b.taken = b.total();
            b.down = true;
            self.boss_beaten = true;
        }
    }

    /// Takes `n` off the health bar without beating the boss (world 38: the bar is empty before the last hit).
    pub fn lose_health(&mut self, n: u32) {
        if let Some(b) = self.boss.as_mut().filter(|b| !b.down) {
            b.taken = (b.taken + n).min(b.total());
        }
    }
}

/// Refreshes the world's copy from the progress.
pub fn before_frame(world: &mut World, progress: &Progress) {
    let s = &mut world.shared.story;
    for (&id, l) in &progress.levels {
        s.levels.insert(id, l.flags);
    }
    s.episodes = progress.episodes;
    if s.keys != progress.keys {
        s.keys = progress.keys.clone();
    }
    world.shared.player.rewards = progress.rewards;
}

/// Fills the copy when a world is made: the flags, the script values, and the boss' health in a boss level.
pub fn on_load(world: &mut World, progress: &Progress) {
    before_frame(world, progress);
    let id = world.info.id;
    let s = &mut world.shared.story;
    s.values = progress.script_values.clone();
    s.boss = BossHealth::of_world(id);
}

/// Writes script values back, starts a waiting wipe on the button, and carries out a boss' defeat: the level's boss
/// flag, the episode complete, the boss' defeat dialogue (whose script plays the wipe to the Hideout with its movie),
/// or after the last boss the ending.
pub fn after_frame(world: &mut World, progress: &mut Progress, dt: f32) {
    if world.shared.story.values != progress.script_values {
        progress.script_values = world.shared.story.values.clone();
    }
    if world.shared.confirm_pressed
        && let Some(r) = world.shared.wipe_on_button.take()
    {
        world.request(r);
    }
    super::script_host::sly1::step_fades(world, dt);
    let id = world.info.id;
    if core::mem::take(&mut world.shared.story.boss_beaten) {
        progress.defeat_boss(id);
        world.request(Request::Autosave);
        if id == FINAL_WORLD {
            world.shared.story.ending = Some(ENDING_DELAY);
        } else if world.shared.story.scripted_end {
            // The boss' last clip leads there by itself.
        } else if let Some(d) = defeat_dialogue(id) {
            // The one with a script: in Last Call another dialogue has the same OID.
            let d = world
                .slots_with_oid(d)
                .iter()
                .filter_map(|&s| world.handle(s))
                .find(|&h| world.class(h) == Some(crate::object::class::id::DIALOGUE) && world.module(h) >= 0);
            if let Some(d) = d
                && let Some(crate::behavior::Behavior::Dialogue(b)) = world.behavior_mut(d)
            {
                b.trigger();
                world.mark_ticking_dirty();
            }
        } else {
            world.request(Request::LoadLevel { id: HIDEOUT, warp: None, wipe: 1 });
        }
    }
    if let Some(t) = world.shared.story.ending.as_mut() {
        *t -= dt;
        if *t <= 0.0 {
            world.shared.story.ending = None;
            // The vault movie replaces the short one when every vault is open; the credits follow, then the Hideout.
            let vaults: u32 = progress.vaults.range(1..=4).map(|(_, &n)| n).sum();
            let first = if vaults >= VAULTS { MOVIE_RACCOONUS } else { MOVIE_TEN_SECONDS };
            world.request(Request::Movie(first));
            world.request(Request::Movie(MOVIE_CREDITS));
            world.request(Request::LoadLevel { id: HIDEOUT, warp: None, wipe: 1 });
        }
    }
}

/// Vaults of episodes 1 to 4, without Paris (level-flow.md 10).
pub const VAULTS: u32 = 19;

/// The dialogue that ends a boss fight, by world id: its script call plays the segment with the wipe to the Hideout
/// and the boss' movie. Nothing on the disc starts it, so the engine does when the health runs out (read from the
/// four boss levels' records).
pub fn defeat_dialogue(id: u32) -> Option<i16> {
    Some(match id {
        0x108 => 1419,
        0x208 => 1709,
        0x308 => 2076,
        0x408 => 1378,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn episodes_open_in_order() {
        let mut s = Story::default();
        assert_eq!(s.highest_episode(), 2);
        s.levels.insert(0x200, level_flag::VISITED);
        assert_eq!(s.highest_episode(), 3);
        s.episodes = 1 << 2;
        assert_eq!(s.highest_episode(), 4);
        s.levels.insert(0x400, level_flag::VISITED);
        assert_eq!(s.highest_episode(), 5);
    }

    #[test]
    fn a_boss_is_beaten_once() {
        let mut s = Story { boss: BossHealth::of_world(0x408), ..Story::default() };
        assert!(!s.hit_boss(49));
        assert_eq!(s.boss.map(|b| b.phase()), Some(4));
        assert!(s.hit_boss(1));
        assert!(!s.hit_boss(1));
        assert!(s.boss_beaten);
    }

    #[test]
    fn the_vault_movie_needs_every_vault_but_the_paris_one() {
        use crate::world::WorldInfo;
        use crate::world::tests::fixture::Fixture;
        // The vaults of episodes 0 (Paris) to 4: one of the 19 still closed, then all of them open.
        for (vaults, movie) in [([1, 5, 5, 5, 3], MOVIE_TEN_SECONDS), ([1, 5, 5, 5, 4], MOVIE_RACCOONUS)] {
            let mut w = Fixture::new().world(WorldInfo::default());
            let mut p = Progress::new_game();
            p.vaults = (0..).zip(vaults).collect();
            w.shared.story.ending = Some(0.0);
            after_frame(&mut w, &mut p, 1.0 / 60.0);
            let first = w.requests.iter().find_map(|r| match r {
                Request::Movie(m) => Some(*m),
                _ => None,
            });
            assert_eq!(first, Some(movie), "vaults by episode {vaults:?}");
        }
    }
}
