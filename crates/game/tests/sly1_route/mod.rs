//! The long Sly 1 route: the whole game in story order in one session, from Paris to the ending, one row per world.
//!
//! What it checks in every world: it loads; its goal (key, boss, minigame) can be completed; its clue bottles and
//! vault work; its exit leads where the game says; and the progress survives a save and a reload.
//!
//! What counts as what:
//! - **played**: the game's own rules did it from controller input alone, from where the player already was.
//! - **placed**: the route set the player down next to a target (a key, a bottle, a vault, an exit), because it cannot
//!   climb through a level by itself; the pickup, the dials and the exit then worked by the game's rules. A placed
//!   step says nothing about whether the way there can be walked.
//! - **forced**: play could not complete it, so the route wrote the result into the progress, or loaded the next
//!   world itself, or the level is a minigame it cannot play and it went past it. Every forced step is a place where a player would be stuck.

use std::cell::RefCell;
use std::rc::Rc;

use engine::behavior::Behavior;
use engine::game::progress::level_flag;
use engine::game::systems::FrameInput;
use engine::object::Handle;
use engine::object::class::id;
use engine::world::World;
use game::pc::open_disc;
use game::saving::SlotFiles;
use game::session::{Session, SessionOptions};
use platform_api::{Buttons, FsError};
use render::NullBackend;
use save::{LoadError, Loaded, PortSettings, Slot, SlotState};

mod play;

/// The worlds that are a minigame (minigames.md 1), by index; the bosses are counted by their health.
const MINIGAMES: [usize; 13] = [9, 15, 16, 25, 27, 28, 34, 35, 37, 39, 40, 42, 43];

pub const FPS: u32 = 60;

/// One world's result.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub world: usize,
    pub name: String,
    pub id: u32,
    /// How the route got in: "exit", "selector", "movie wipe", or "forced".
    pub entered: String,
    /// What the goal was and how it was reached.
    pub goal: String,
    /// Bottles collected and in the level.
    pub bottles: (u32, u32),
    /// The vault: "-", "opened", "forced".
    pub vault: String,
    /// Where leaving led.
    pub exit: String,
    /// The goal flags survived a save and a reload.
    pub saved: bool,
    pub placed: u32,
    pub forced: u32,
    pub deaths: u32,
    pub notes: Vec<String>,
}

/// Slot files in memory; a stored state goes through the slot format, as it would on disk.
#[derive(Default)]
struct Mem(RefCell<[Option<Vec<u8>>; 3]>);

struct MemFiles(Rc<Mem>);

impl SlotFiles for MemFiles {
    fn load(&self, slot: Slot) -> Result<Loaded, LoadError> {
        let b = self.0.0.borrow();
        let data = b[slot.index() as usize].as_ref().ok_or(LoadError::Empty)?;
        let state = save::slotfile::decode(data).expect("the slot decodes").state;
        Ok(Loaded { state, version: 1, from_backup: false })
    }
    fn save(&self, slot: Slot, state: &SlotState) -> Result<(), FsError> {
        self.0.0.borrow_mut()[slot.index() as usize] = Some(save::slotfile::encode(state));
        Ok(())
    }
    fn erase(&self, slot: Slot) -> Result<(), FsError> {
        self.0.0.borrow_mut()[slot.index() as usize] = None;
        Ok(())
    }
    fn load_settings(&self) -> PortSettings {
        PortSettings::default()
    }
    fn save_settings(&self, _: &PortSettings) -> Result<(), FsError> {
        Ok(())
    }
}

type S = Session<NullBackend, std::fs::File>;

/// The route's state.
pub struct Route {
    s: S,
    files: Rc<Mem>,
    pub rows: Vec<Row>,
    row: Row,
    /// State hashes, one a second, for the determinism check.
    pub hashes: Vec<u64>,
    frames: u64,
    lives: i32,
}

pub fn press(b: Buttons) -> FrameInput {
    FrameInput { buttons: b.0, pressed: b.0, ..Default::default() }
}

impl Route {
    pub fn new(disc: &std::path::Path) -> Route {
        let disc = open_disc(disc.to_str().expect("disc path"));
        let options =
            SessionOptions { frontend: false, camera_triggers: false, camera_collects: false, ..Default::default() };
        let mut s = Session::new(NullBackend::new(1280, 720), disc, options);
        let files = Rc::new(Mem::default());
        s.set_saves(Box::new(MemFiles(files.clone())));
        if let Some(sv) = s.saves.as_mut() {
            sv.new_game(Slot::new(0));
        }
        Route { s, files, rows: Vec::new(), row: Row::default(), hashes: Vec::new(), frames: 0, lives: 5 }
    }

    pub fn world(&self) -> &World {
        &self.s.game.as_ref().expect("a world runs").world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.s.game.as_mut().expect("a world runs").world
    }

    fn progress(&self) -> &engine::game::progress::Progress {
        &self.s.game.as_ref().expect("a world runs").progress
    }

    pub fn index(&self) -> usize {
        self.s.current().map_or(usize::MAX, |c| c.index)
    }

    fn id(&self) -> u32 {
        self.world().info.id
    }

    pub fn note(&mut self, n: impl Into<String>) {
        let n = n.into();
        if self.row.notes.len() < 12 && !self.row.notes.contains(&n) {
            self.row.notes.push(n);
        }
    }

    /// One frame. Dialogue lines that wait for a button get one.
    pub fn step(&mut self, input: &FrameInput) {
        let mut i = *input;
        if self.frames % 30 == 0 && self.world().shared.subtitle.as_ref().is_some_and(|s| s.button.is_some()) {
            i.pressed |= Buttons::B.0;
            i.buttons |= Buttons::B.0;
        }
        self.s.update(&i, 1.0 / FPS as f32).expect("update");
        self.frames += 1;
        if self.frames % 60 == 0 {
            self.hashes.push(self.s.state_hash());
        }
        let lives = self.progress().lives;
        if lives < self.lives {
            self.row.deaths += 1;
        }
        self.lives = lives;
    }

    pub fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds * FPS as f32) as u32 {
            self.step(&FrameInput::default());
        }
    }

    /// Waits until the world changes from `from` and the wipe is over; whether it did.
    fn wait_world(&mut self, from: usize, seconds: f32) -> bool {
        for _ in 0..(seconds * FPS as f32) as u32 {
            self.step(&FrameInput::default());
            if self.index() != from && !self.s.wiping() {
                return true;
            }
        }
        false
    }

    pub fn player_at(&self) -> Option<[f32; 3]> {
        self.world().player.and_then(|p| self.world().position(p))
    }

    /// Sets the player down at `p` (counted).
    pub fn place(&mut self, p: [f32; 3]) {
        self.row.placed += 1;
        self.wait_for_controls();
        self.put(p);
    }

    /// Lets a cutscene or an arrival that has the player's controls, or a death, end first, as a player would have to.
    fn wait_for_controls(&mut self) {
        for _ in 0..90 * FPS {
            let p = &self.world().shared.player;
            if p.hands_off.is_none() && !p.script_hands_off && !p.controls_locked && !p.dead {
                return;
            }
            self.step(&FrameInput::default());
        }
        self.note("the controls did not come back in 90 s");
    }

    fn put(&mut self, p: [f32; 3]) {
        let w = self.world_mut();
        if let Some(h) = w.player {
            w.set_position(h, p);
            w.shared.player.moved_to = Some(p);
        }
        self.step(&FrameInput::default());
    }

    pub fn active(&self, class: i16) -> Vec<Handle> {
        let w = self.world();
        w.slots_of_class(class).iter().filter_map(|&s| w.handle(s)).filter(|&h| w.is_active(h)).collect()
    }

    pub fn has(&self, flag: u32) -> bool {
        let id = self.id();
        self.progress().has_flag(id, flag)
    }

    /// A point inside an exit's volume, nearest its own position.
    fn inside(&self, h: Handle) -> Option<[f32; 3]> {
        let w = self.world();
        let Some(Behavior::Exit(e)) = w.behavior(h) else { return None };
        let c = w.position(h)?;
        let step = 60.0;
        for r in 0i32..18 {
            for x in -r..=r {
                for y in -r..=r {
                    for z in -r.min(6)..=r.min(6) {
                        if x.abs().max(y.abs()).max(z.abs()) < r.min(6) && r > 0 {
                            continue;
                        }
                        let p = [c[0] + x as f32 * step, c[1] + y as f32 * step, c[2] + z as f32 * step];
                        if e.volume.contains(p) {
                            return Some(p);
                        }
                    }
                }
            }
        }
        None
    }

    /// The floor point nearest `at`, within `reach` of it to the side and 150 below or above.
    pub fn floor_near(&self, at: [f32; 3], reach: f32) -> Option<[f32; 3]> {
        let g = self.s.game.as_ref()?;
        let q = g.systems.collision();
        let mut best: Option<(f32, [f32; 3])> = None;
        let n = (reach / 30.0) as i32;
        for (x, y) in (-n..=n).flat_map(|x| (-n..=n).map(move |y| (x, y))) {
            let from = [at[0] + x as f32 * 30.0, at[1] + y as f32 * 30.0, at[2] + 150.0];
            let Some((p, ..)) = q.ground(&g.world, from, 300.0) else { continue };
            let d = engine::math::length(engine::math::sub(p, at));
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, p));
            }
        }
        best.map(|b| b.1)
    }

    /// Finds the active exits, (handle, destination identity, key exit, default).
    fn exits(&self) -> Vec<(Handle, Option<u32>, bool, bool)> {
        use engine::behavior::exit::opt;
        let w = self.world();
        self.active(id::EXIT)
            .into_iter()
            .filter_map(|h| {
                let Some(Behavior::Exit(e)) = w.behavior(h) else { return None };
                let o = w.options(h)?;
                Some((h, e.destination, o.bool_or(opt::KEY_EXIT, false), o.bool_or(opt::DEFAULT, false)))
            })
            .collect()
    }

    /// Waits for a guide that has the player to end.
    fn wait_for_guide(&mut self) {
        for _ in 0..40 {
            if self.world().shared.player.hands_off.is_none() {
                break;
            }
            self.wait(0.5);
        }
    }

    /// Leaves through an exit; whether the world changed.
    fn take_exit(&mut self, h: Handle) -> bool {
        let from = self.index();
        let Some(p) = self.inside(h) else {
            self.note("exit volume not found");
            return false;
        };
        let away = self.player_at();
        for _ in 0..4 {
            // A death on the way: the player comes back first and walks again.
            for _ in 0..20 {
                if !self.world().shared.player.dead {
                    break;
                }
                self.wait(0.5);
            }
            // A guide that brings him in first ends; then out of an exit that he arrived in.
            self.wait_for_guide();
            let blocked = matches!(self.world().behavior(h), Some(Behavior::Exit(e)) if e.blocked);
            if let (true, Some(a)) = (blocked, away) {
                self.put([a[0], a[1], a[2] + 2000.0]);
                self.wait(0.1);
            }
            self.place(p);
            if self.wait_world(from, 10.0) {
                return true;
            }
            // An exit that ended a sprint, or that the player arrived in, works once the player has left it.
            if let Some(a) = away {
                self.put([a[0], a[1], a[2] + 2000.0]);
                self.wait(0.1);
            }
        }
        let w = self.world();
        if let Some(Behavior::Exit(e)) = w.behavior(h) {
            let n = format!("exit {:?} did not lead away ({:?}, blocked {})", w.oid(h), e.state, e.blocked);
            self.note(n);
        }
        false
    }

    fn index_of(&self, id: u32) -> Option<usize> {
        self.s.world_of_id(id)
    }

    fn name_of(&self, i: usize) -> String {
        self.s.world_names().get(i).cloned().unwrap_or_default()
    }

    fn begin_row(&mut self, entered: &str) {
        let i = self.index();
        self.row =
            Row { world: i, name: self.name_of(i), id: self.id(), entered: entered.into(), ..Default::default() };
    }

    /// What the scripts asked for in this world that nothing answers yet, for the log.
    fn log_gaps(&self) {
        let g = self.s.game.as_ref().expect("a world runs");
        if !g.world.unhandled_actions.is_empty() || !g.script_error_kinds.is_empty() {
            let actions = &g.world.unhandled_actions;
            eprintln!("gaps {}: actions {actions:?} errors {:?}", g.world.info.index, g.script_error_kinds);
        }
    }

    fn end_row(&mut self) {
        let r = core::mem::take(&mut self.row);
        eprintln!("{}", line(&r));
        self.rows.push(r);
    }

    fn force_world(&mut self, i: usize) {
        self.row.forced += 1;
        self.s.go_to(i, None, 0);
        let from = usize::MAX;
        let _ = self.wait_world(from, 0.2);
        for _ in 0..600 {
            self.step(&FrameInput::default());
            if self.index() == i && !self.s.wiping() {
                break;
            }
        }
    }

    /// Collects what a level holds: bottles and vault.
    fn bottles_and_vault(&mut self) {
        let (id, start) = (self.id(), self.index());
        let total = self.world().slots_of_class(id::CLUE).len() as u32;
        self.row.vault = "-".into();
        self.row.bottles.1 = total;
        if total == 0 {
            return;
        }
        // Again for what a death, a respawn or a cutscene took the player away from.
        for _ in 0..4 {
            self.let_bottles_out();
            for h in self.active(id::CLUE) {
                if self.index() != start {
                    return;
                }
                let before = self.progress().level_ref(id).map_or(0, |l| l.bottles.count_ones());
                let Some(p) = self.world().position(h) else { continue };
                self.place(p);
                for _ in 0..90 {
                    self.step(&FrameInput::default());
                    if self.progress().level_ref(id).map_or(0, |l| l.bottles.count_ones()) > before {
                        break;
                    }
                }
            }
            if self.progress().level_ref(id).is_some_and(|l| l.bottles.count_ones() >= total) {
                break;
            }
        }
        self.row.bottles.0 = self.progress().level_ref(id).map_or(0, |l| l.bottles.count_ones());
        let Some(v) = self.world().slots_of_class(23).first().and_then(|&s| self.world().handle(s)) else { return };
        let w = self.world();
        let at = w.find_nearest(892, Some(v)).or(Some(v)).and_then(|m| w.position(m)).unwrap_or_default();
        let combo = w.options(v).and_then(|o| o.i32(1046)).unwrap_or(0);
        // A respawn or a cutscene set off on the way may take the player elsewhere: then they walk back and go on.
        for _ in 0..3 {
            self.dial(v, at, engine::behavior::vault::Vault::combination(combo));
            if self.has(level_flag::VAULT) {
                break;
            }
            self.wait(3.0);
        }
        self.row.vault = if self.has(level_flag::VAULT) {
            "opened".into()
        } else {
            let state = match self.world().behavior(v) {
                Some(Behavior::Vault(x)) => format!("vault {:?} at {:?}", x.state, x.digits),
                _ => "no vault behaviour".into(),
            };
            let away = self.player_at().map(|p| engine::math::length(engine::math::sub(p, at)));
            self.note(format!("{state}, player {away:.0?} away"));
            self.row.forced += 1;
            self.world_mut().shared.player.controls_locked = false;
            let g = self.s.game.as_mut().expect("a world runs");
            g.progress.level(id).flags |= level_flag::VAULT;
            *g.progress.vaults.entry(id >> 8).or_insert(0) += 1;
            "FORCED".into()
        };
    }

    /// Bottles inside something come out when the player hits, or hangs from, the button on it.
    fn let_bottles_out(&mut self) {
        let w = self.world();
        let hidden = w.slots_of_class(id::CLUE).iter().filter_map(|&s| w.handle(s)).filter(|&h| !w.is_active(h));
        let at: Vec<[f32; 3]> = hidden.filter_map(|h| w.position(h)).collect();
        let near = |b: &Handle| {
            let p = w.position(*b).unwrap_or_default();
            at.iter().any(|a| engine::math::length(engine::math::sub(p, *a)) < 300.0)
        };
        let shut: Vec<Handle> = self.active(id::BUTTON).into_iter().filter(near).collect();
        let home = self.player_at();
        for b in shut {
            let hook = self.world().children_of_class(b, 118).first().copied();
            match hook.and_then(|h| self.world().position(h)) {
                Some(p) => self.hang(p),
                None => self.strike(b, 120.0),
            }
            // What comes out falls and settles; the guards there are not waited for.
            if let Some(p) = home {
                self.place(p);
            }
            self.wait(6.0);
        }
    }

    /// Walks up to the vault `v` with its marker `at` and turns its dials to `want`.
    fn dial(&mut self, v: Handle, at: [f32; 3], want: [u8; 3]) {
        for _ in 0..8 {
            let spot = self.floor_near(at, 150.0).unwrap_or(at);
            self.place([spot[0], spot[1], spot[2] + 5.0]);
            self.wait(0.5);
            let near = |p| engine::math::length(engine::math::sub(p, at)) < engine::behavior::vault::REACH;
            if self.player_at().is_some_and(near) {
                break;
            }
            self.wait(3.0);
        }
        self.step(&press(Buttons::A));
        for _ in 0..2 {
            self.step(&press(Buttons::LEFT));
        }
        let shown = match self.world().behavior(v) {
            Some(Behavior::Vault(x)) => x.digits,
            _ => return,
        };
        for (k, (d, s)) in want.into_iter().zip(shown).enumerate() {
            if k > 0 {
                self.step(&press(Buttons::RIGHT));
            }
            for _ in 0..(d + 10 - s) % 10 {
                self.step(&press(Buttons::UP));
                self.wait(0.1);
            }
        }
        self.wait(0.5);
    }

    /// Takes the level's key, when it lies in the level: whether it was taken.
    pub fn take_key(&mut self) -> bool {
        for h in self.active(id::KEY) {
            let Some(p) = self.world().position(h) else { continue };
            self.place(p);
            for _ in 0..180 {
                self.step(&FrameInput::default());
                if self.has(level_flag::KEY) {
                    return true;
                }
            }
        }
        self.has(level_flag::KEY)
    }

    /// Brings the level's goal about: the minigame's or boss' own play first, then the key.
    fn goal(&mut self) {
        let mask = self.world().info.task_mask;
        let id = self.id();
        let start = self.index();
        let boss = engine::game::story::BossHealth::of_world(id).is_some();
        let played = self.play_goal();
        if self.index() != start {
            self.row.goal = played.unwrap_or_else(|| "left by itself".into());
            return;
        }
        if boss {
            self.row.goal = if self.has(level_flag::BOSS) {
                played.unwrap_or_else(|| "boss beaten".into())
            } else {
                self.row.forced += 1;
                let left = self.world().shared.story.boss.map_or(0, |b| b.total() - b.taken);
                self.world_mut().shared.story.hit_boss(99);
                format!("boss FORCED ({left} hits left)")
            };
            return;
        }
        // A minigame the route cannot play yet is forced, even where its key lies in the level and can be taken.
        let skipped = MINIGAMES.contains(&start) && played.is_none();
        if mask & 2 == 0 {
            self.row.goal = played.unwrap_or_else(|| "reach the exit".into());
            if skipped {
                self.row.forced += 1;
                self.row.goal = "minigame FORCED (not played)".into();
            }
            return;
        }
        if self.has(level_flag::KEY) || self.take_key() {
            self.row.goal = match played {
                Some(p) => format!("key ({p})"),
                None if skipped => "minigame FORCED (not played), key taken".into(),
                None => "key".into(),
            };
            self.row.forced += u32::from(skipped);
            return;
        }
        self.row.forced += 1;
        let g = self.s.game.as_mut().expect("a world runs");
        g.progress.collect_key(id);
        for e in g.world.slots_of_class(id::EXIT).to_vec() {
            if let Some(h) = g.world.handle(e) {
                g.world.set_in_world(h, true);
            }
        }
        self.row.goal = format!("key FORCED{}", played.map_or(String::new(), |p| format!(" ({p})")));
    }

    /// Saves to the slot and compares what a reload would give with the running progress.
    fn check_save(&mut self) {
        let p = self.progress().clone();
        self.row.saved = self.s.saves.as_mut().is_some_and(|s| {
            let slot = Slot::new(0).expect("slot 0");
            s.save_to(slot);
            let b = self.files.0.borrow();
            let Some(data) = b[0].as_ref() else { return false };
            let Ok(d) = save::slotfile::decode(data) else { return false };
            let q = game::saving::restore(&d.state);
            p.levels.iter().all(|(id, l)| {
                let r = q.level_ref(*id).cloned().unwrap_or_default();
                r.flags == l.flags && r.bottles == l.bottles
            }) && p.keys == q.keys
                && p.vaults == q.vaults
                && p.episodes == q.episodes
                && p.script_values == q.script_values
        });
    }

    /// Plays the world the session is in and leaves it for `next` (a world id).
    fn world_row(&mut self, entered: &str, next: u32) {
        self.begin_row(entered);
        let start = self.index();
        self.wait(1.0);
        self.bottles_and_vault();
        if self.index() == start {
            self.goal();
        }
        self.leave(start, next);
        self.check_save();
        self.end_row();
    }

    /// Leaves `start` for the world `next` through the exit meant for it.
    fn leave(&mut self, start: usize, next: u32) {
        self.log_gaps();
        let want = self.index_of(next).unwrap_or(usize::MAX);
        if self.index() == start {
            // A wipe or movie may be on its way (a boss, a race, the prologue).
            let seconds = if self.world().shared.story.boss.is_some() { 60.0 } else { 12.0 };
            self.wait_world(start, seconds);
        }
        if self.index() == start {
            // The exit may come at the end of a ride (world 18's lift).
            self.wait_for_guide();
            let identity = self.identity_of(want);
            let exits = self.exits();
            let pick = exits
                .iter()
                .find(|e| e.2)
                .or_else(|| exits.iter().find(|e| e.1 == identity))
                .or_else(|| exits.iter().find(|e| e.3))
                .copied();
            match pick {
                Some((h, ..)) => {
                    self.take_exit(h);
                }
                None => self.note("no exit to take"),
            }
        }
        self.row.exit = if self.index() == want {
            format!("to {}", self.name_of(want))
        } else {
            let got = self.index();
            self.force_world(want);
            format!("FORCED to {} (was in {})", self.name_of(want), self.name_of(got))
        };
    }

    fn identity_of(&self, i: usize) -> Option<u32> {
        (0..200).find(|&k| self.s.world_of_identity(k) == Some(i))
    }

    /// One world by itself.
    pub fn one(&mut self, world: usize) {
        self.s.load_world(world, None, 0).expect("the world loads");
        self.world_row("alone", 4);
    }

    /// The whole game.
    pub fn run(&mut self, episodes: &[u32]) {
        self.s.load_world(self.index_of(3).expect("Paris"), None, 0).expect("Paris loads");
        self.world_row("new game", 4);
        for &e in episodes {
            self.enter_episode(e);
            let last =
                if e == 5 { (0..9).filter(|&s| self.index_of((e << 8) | s).is_some()).max().unwrap_or(0) } else { 8 };
            if e == 5 {
                // Episode 5 is a line of worlds.
                let ids: Vec<u32> = (0..=last).map(|s| (e << 8) | s).filter(|&i| self.index_of(i).is_some()).collect();
                for (k, _) in ids.iter().enumerate() {
                    let entered = if k == 0 { "selector" } else { "exit" };
                    self.world_row(entered, ids.get(k + 1).copied().unwrap_or(4));
                }
                continue;
            }
            self.world_row("selector", (e << 8) | 1);
            let hub = self.index();
            self.begin_row("exit");
            self.wait(1.0);
            self.bottles_and_vault();
            self.row.goal = "the doors".into();
            let mut hub_row = core::mem::take(&mut self.row);
            for slot in 2..=8 {
                let id = (e << 8) | slot;
                let Some(want) = self.index_of(id) else { continue };
                self.row = Row::default();
                self.open_doors();
                let identity = self.identity_of(want);
                let door = self.exits().into_iter().find(|x| x.1 == identity);
                let mut entered = "exit";
                let ok = door.is_some_and(|d| self.take_exit(d.0)) && self.index() == want;
                if !ok {
                    entered = "FORCED";
                    let shown: Vec<i16> = self.exits().iter().filter_map(|x| self.world().oid(x.0)).collect();
                    hub_row.notes.push(format!(
                        "no way into {} (in {}, exits {shown:?})",
                        self.name_of(want),
                        self.name_of(self.index())
                    ));
                    self.force_world(want);
                }
                hub_row.placed += self.row.placed;
                hub_row.forced += self.row.forced;
                hub_row.notes.append(&mut self.row.notes);
                let next = if slot == 8 { 4 } else { (e << 8) | 1 };
                self.world_row(entered, next);
            }
            hub_row.exit = if hub_row.forced == 0 { "to every job".into() } else { "doors FORCED".into() };
            hub_row.saved = true;
            let _ = hub;
            eprintln!("{}", line(&hub_row));
            self.rows.push(hub_row);
        }
        self.begin_row("ending");
        self.row.goal = format!("{} % complete", self.percent());
        self.row.exit = format!("last movie {:x?}", self.s.last_movie);
        self.check_save();
        self.end_row();
    }

    fn percent(&self) -> u32 {
        let worlds: Vec<(u32, u32)> = self.s.world_table();
        self.progress().percent_complete(&worlds)
    }

    /// Walks up to each lock group so it takes the keys collected so far.
    fn open_doors(&mut self) {
        let groups: Vec<Handle> = self.active(93);
        for h in groups {
            let open = |w: &World| matches!(w.behavior(h), Some(Behavior::LockGroup(g)) if g.open);
            if open(self.world()) {
                continue;
            }
            let Some(p) = self.world().position(h) else { continue };
            self.place([p[0], p[1], p[2] + 20.0]);
            self.wait(0.3);
        }
        self.boss_door();
    }

    /// Picks episode `e` in the Hideout and arrives at its approach.
    fn enter_episode(&mut self, e: u32) {
        self.begin_row("wipe");
        let from = self.index();
        self.wait(1.0);
        self.row.goal = format!("pick episode {e}");
        self.row.vault = "-".into();
        // The selector offers the first unfinished episode; step away and back.
        self.step(&press(Buttons::LEFT));
        self.wait(0.2);
        if e > 1 {
            self.step(&press(Buttons::RIGHT));
            self.wait(0.2);
        }
        self.step(&press(Buttons::B));
        self.wait_world(from, 10.0);
        let want = self.index_of(e << 8).expect("the approach");
        if self.index() != want {
            let got = self.index();
            self.note(format!("led to {}", self.name_of(got)));
            self.force_world(want);
            self.row.exit = "FORCED".into();
        } else {
            self.row.exit = format!("to {}", self.name_of(want));
        }
        self.check_save();
        self.end_row();
    }
}

/// A row as one line.
pub fn line(r: &Row) -> String {
    format!(
        "| {} | {} | {:03x} | {} | {} | {}/{} | {} | {} | {} | {} | {} | {} | {} |",
        r.world,
        r.name,
        r.id,
        r.entered,
        r.goal,
        r.bottles.0,
        r.bottles.1,
        r.vault,
        r.exit,
        if r.saved { "yes" } else { "NO" },
        r.placed,
        r.forced,
        r.deaths,
        r.notes.join("; ")
    )
}

pub const HEAD: &str =
    "| # | World | id | Entered by | Goal | Bottles | Vault | Leaves | Saved | Placed | Forced | Deaths | Notes |";
