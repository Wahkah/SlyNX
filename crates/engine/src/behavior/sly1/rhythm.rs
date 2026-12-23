//! The rhythm duel of world 29 (minigames.md 8): the beat clock, the sequences of notes the boss throws, and the
//! player's answers.
//!
//! Three classes take part. A sequence (class 144) is a list of commands at measures and beats. The boss (class 19,
//! otherwise a guard: `behavior::guard`) starts and stops the sequences and holds the tempo. The player's figure
//! (class 28) stands in for the on-foot player during a turn: it reads the pad and answers the notes. What they
//! share is [`Rhythm`], in `World::shared`; the figure, which is there for the whole level, runs the clock.

use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use platform_api::Buttons;
use script::Value;

use super::super::{ClassBehavior, Cx};
use crate::math::{Affine, add, scale, sub};
use crate::object::{Arg, Handle, OptionValue};
use crate::world::shared::damage;
use crate::world::{AnimCommand, World};

/// The boss' class.
pub const BOSS: i16 = 19;
/// The player's figure's class.
pub const FIGURE: i16 = 28;
/// A sequence's class.
pub const SEQUENCE: i16 = 144;

/// Options and methods of the three.
pub mod opt {
    /// Boss: beats per minute.
    pub const TEMPO: u16 = 1150;
    /// Boss: beats between a note's throw and its due time.
    pub const LEAD: u16 = 1151;
    /// Boss: starts a sequence.
    pub const START: u16 = 1152;
    /// Boss: stops it.
    pub const STOP: u16 = 1153;
    /// Boss: the run of the level's state machine.
    pub const RUN: u16 = 1154;
    /// Boss: the marker it stands at.
    pub const BOSS_MARKER: u16 = 1155;
    /// Boss: makes a playback last some beats.
    pub const ON_THE_BEAT: u16 = 1156;
    /// Boss: takes one hit without showing it (a restart after the first fight).
    pub const ONE_HIT: u16 = 1158;
    /// Figure: takes control.
    pub const TAKE_CONTROL: u16 = 282;
    /// Figure: the marker it stands at.
    pub const FIGURE_MARKER: u16 = 1159;
    /// Figure: the jump guide that follows the next cross note.
    pub const GUIDE: u16 = 1160;
    /// Sequence: a note.
    pub const NOTE: u16 = 1161;
    /// Sequence: calls the script's event 27 with a value.
    pub const LABEL: u16 = 1162;
    /// Sequence: input on.
    pub const INPUT_ON: u16 = 1163;
    /// Sequence: input off.
    pub const INPUT_OFF: u16 = 1164;
    /// Sequence: shows the boss' own effect.
    pub const SING: u16 = 1165;
    /// Sequence: hides it.
    pub const SING_END: u16 = 1166;
}

/// The level's state machine, and its states with a fight in them.
pub const MACHINE: i16 = 1259;
/// See [`MACHINE`].
pub const FIGHTS: [i16; 4] = [1262, 1265, 1268, 1271];
/// Beats in a measure.
pub const MEASURE: f32 = 4.0;
/// Tempo and lead without an option.
pub const TEMPO: f32 = 60.0;
/// See [`TEMPO`].
pub const LEAD: f32 = 8.0;
/// The input window's width in beats, without and with full difficulty help.
pub const WINDOW: (f32, f32) = (0.5, 0.8);
/// Notes waiting at once.
pub const MAX_NOTES: usize = 8;
/// Commands of one sequence.
pub const MAX_COMMANDS: usize = 192;
/// The buttons of the notes, in their order: square, triangle, circle, cross.
pub const BUTTONS: [Buttons; 4] = [Buttons::Y, Buttons::X, Buttons::A, Buttons::B];
/// The note that ends a stretch.
pub const CROSS: u8 = 3;
/// Sounds of a right answer, by button.
pub const HIT_SOUNDS: [i32; 4] = [574, 576, 575, 577];
/// Sound of a wrong button or a press at the wrong time.
pub const WRONG_SOUND: i32 = 123;
/// Sound of a missed note.
pub const MISS_SOUND: i32 = 81;
/// How the last missed note throws the player: back and up.
pub const THROW: (f32, f32) = (700.0, 650.0);
/// Per button: the boss' throwing clip, the marker on her the note leaves from, the note's own object and the marker on
/// the figure it flies to (read from the level's records; the clips' order is a stand-in [I]).
const CLIPS: [i16; 4] = [1247, 1248, 1249, 1250];
const FROM: [i16; 4] = [1251, 1252, 1253, 1254];
const NOTES: [i16; 4] = [1844, 1848, 1852, 1840];
const TO: [i16; 4] = [1232, 1233, 1234, 1235];
/// Playback tags of the throwing clips: past the guards' states.
const CLIP_TAG: u32 = 100;

/// What a command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Throws a note.
    Note(u8),
    /// Calls the script.
    Label(i16),
    /// Input on or off.
    Input(bool),
    /// She sings, or stops.
    Sing(bool),
}

/// A command at a beat of its sequence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Command {
    /// Beats from the start.
    pub at: f32,
    /// What it does.
    pub action: Action,
}

/// A note under way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// The button, an index into [`BUTTONS`].
    pub button: u8,
    /// When it was thrown, in beats.
    pub thrown: f32,
    /// When it is to be pressed, in beats.
    pub due: f32,
}

/// The duel's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rhythm {
    /// Beats per minute now (0 until the boss is ready).
    pub tempo: f32,
    /// The tempo from the next measure on.
    pub next_tempo: Option<f32>,
    /// Beats between throw and press.
    pub lead: f32,
    /// Beats since the clock last started.
    pub beats: f32,
    /// A beat fell in this frame.
    pub beat: bool,
    /// The sequence playing.
    pub sequence: Option<Handle>,
    /// Every sequence's commands, as the records give them.
    written: Vec<(Handle, Command)>,
    commands: Vec<Command>,
    next: usize,
    /// Presses count.
    pub input: bool,
    /// The boss sings.
    pub singing: bool,
    /// Notes waiting, the oldest first.
    pub notes: VecDeque<Note>,
    /// A charm took a miss: the player cannot be hurt until the next "input off".
    pub protected: bool,
    /// The figure has control.
    pub control: bool,
    /// Markers and the guide, as the scripts set them.
    pub boss_marker: Option<Handle>,
    /// See [`Rhythm::boss_marker`].
    pub figure_marker: Option<Handle>,
    /// See [`Rhythm::boss_marker`].
    pub guide: Option<Handle>,
    /// The difficulty help, read when the level loads.
    pub help: f32,
    /// The player missed without a charm: the boss taunts.
    pub taunt: bool,
    /// Beats that passed in this frame.
    last_step: f32,
    /// Playbacks that last a number of beats: number, seconds at speed 1, beats.
    on_the_beat: Vec<(u32, f32, f32)>,
    /// The objects that show the notes: object, button, due time.
    flying: Vec<(Handle, Note)>,
}

/// The answer to one press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The note is answered.
    Right(u8),
    /// The wrong button, or the wrong time.
    Wrong,
}

impl Rhythm {
    /// Half the input window, in beats.
    pub fn half_window(&self) -> f32 {
        0.5 * ((1.0 - self.help) * WINDOW.0 + self.help * WINDOW.1)
    }

    /// Notes on their way to the player.
    pub fn notes_shown(&self) -> usize {
        self.flying.len()
    }

    /// Seconds in `beats` beats at the tempo now.
    pub fn seconds(&self, beats: f32) -> f32 {
        beats * 60.0 / self.tempo.max(1.0)
    }

    /// Runs the clock; a new tempo starts with the next measure while a sequence plays.
    fn advance(&mut self, dt: f32) {
        let was = self.beats;
        let mut left = dt;
        while left > 0.0 {
            if let Some(t) = self.next_tempo.filter(|_| self.sequence.is_none()) {
                self.tempo = t;
                self.next_tempo = None;
            }
            let rate = self.tempo / 60.0;
            let to_measure = MEASURE - self.beats % MEASURE;
            if self.next_tempo.is_none() || rate * left < to_measure {
                self.beats += rate * left;
                break;
            }
            self.beats = (((self.beats / MEASURE) as u32 + 1) as f32) * MEASURE;
            left -= to_measure / rate.max(1e-3);
            self.tempo = self.next_tempo.take().unwrap_or(self.tempo);
        }
        self.beat = self.beats as u32 != was as u32;
    }

    /// Answers the oldest note with the buttons that went down this frame (the first in the notes' order wins).
    pub fn press(&mut self, pressed: u32) -> Option<Answer> {
        if !self.input {
            return None;
        }
        let b = BUTTONS.iter().position(|b| pressed & b.0 != 0)? as u8;
        match self.notes.front() {
            Some(n) if n.button == b && (self.beats - n.due).abs() < self.half_window() => {
                self.notes.pop_front();
                Some(Answer::Right(b))
            }
            _ => Some(Answer::Wrong),
        }
    }

    /// The oldest note, if its window has closed.
    fn missed(&mut self) -> Option<Note> {
        let n = *self.notes.front()?;
        if self.beats < n.due + self.half_window() {
            return None;
        }
        self.notes.pop_front()
    }
}

fn number(a: &Arg) -> Option<f32> {
    match *a {
        Arg::Int(v) => Some(v as f32),
        Arg::Float(v) => Some(v),
        Arg::Short(_, v) => Some(f32::from(v)),
        _ => None,
    }
}

/// A rhythm sequence (class 144).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sequence {
    count: usize,
}

impl ClassBehavior for Sequence {
    fn action(&mut self, world: &mut World, me: Handle, id: u16, args: &[Arg]) -> bool {
        let at = |i: usize| args.get(i).and_then(number);
        let action = match (id, args.get(2)) {
            (opt::NOTE, Some(b)) => Action::Note(number(b).unwrap_or(0.0).clamp(0.0, 3.0) as u8),
            (opt::LABEL, Some(&Arg::Short(_, v))) => Action::Label(v),
            (opt::LABEL, Some(v)) => Action::Label(number(v).unwrap_or(0.0) as i16),
            (opt::INPUT_ON | opt::INPUT_OFF, _) => Action::Input(id == opt::INPUT_ON),
            (opt::SING | opt::SING_END, _) => Action::Sing(id == opt::SING),
            _ => return false,
        };
        if self.count < MAX_COMMANDS {
            self.count += 1;
            let at = at(0).unwrap_or(0.0) * MEASURE + at(1).unwrap_or(0.0);
            world.shared.rhythm.written.push((me, Command { at, action }));
        }
        true
    }
}

/// Starts a sequence: the clock begins at measure 0. The original waits until the music has reached the stage's section;
/// the music does not report that here, so it starts at once. Stand-in [I].
pub fn start_sequence(world: &mut World, sequence: Handle) {
    stop_sequence(world);
    let r = &mut world.shared.rhythm;
    r.commands = r.written.iter().filter(|w| w.0 == sequence).map(|w| w.1).collect();
    r.commands.sort_by(|a, b| a.at.total_cmp(&b.at));
    r.next = 0;
    r.beats = 0.0;
    r.sequence = Some(sequence);
    if let Some(t) = r.next_tempo.take() {
        r.tempo = t;
    }
    world.raise(sequence, script::event::RHYTHM_START, Vec::new());
}

/// Stops the sequence that plays.
pub fn stop_sequence(world: &mut World) {
    let r = &mut world.shared.rhythm;
    let Some(s) = r.sequence.take() else { return };
    r.commands.clear();
    r.notes.clear();
    r.input = false;
    r.singing = false;
    r.protected = false;
    world.raise(s, script::event::RHYTHM_STOP, Vec::new());
}

/// Makes the playback `n` of a segment last `beats` beats, whatever the tempo.
pub fn play_on_the_beat(world: &mut World, n: u32, beats: f32) {
    let segment = world.shared.playbacks.get(&n).and_then(|p| p.segment);
    let Some(length) = segment.and_then(|s| segment_seconds(world, s)) else { return };
    let r = &mut world.shared.rhythm;
    r.on_the_beat.retain(|p| p.0 != n);
    r.on_the_beat.push((n, length, beats.max(0.25)));
    let speed = length / r.seconds(beats.max(0.25));
    world.anim.push(AnimCommand::Seek { playback: n, to: None, speed: Some(speed) });
}

/// A segment's length from its record.
pub fn segment_seconds(world: &World, segment: Handle) -> Option<f32> {
    let offset = world.level.record(world.record(segment)?).offset + 6;
    formats::anim::Segment::parse(&world.level.bytes, offset, &world.level.table).ok().map(|s| s.duration())
}

/// Whether the level's machine is in one of the four fights, and which (0 first).
pub fn fight(world: &World) -> Option<usize> {
    let m = world.find_nearest(MACHINE, None)?;
    let Some(super::super::Behavior::Machine(m)) = world.behavior(m) else { return None };
    FIGHTS.iter().position(|&s| s == m.run.state && m.run.goal.is_none_or(|g| g == s))
}

/// Sends the level's machine on after a fight.
pub fn next_stage(world: &mut World) {
    let (Some(k), Some(m)) = (fight(world), world.find_nearest(MACHINE, None)) else { return };
    crate::game::script_host::sly1::start_run(world, m, None, Some(FIGHTS[k] + 1));
}

/// The player's figure (class 28), which runs the duel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figure {
    /// Frames until the player, back on foot, is hurt by a note missed without a charm.
    hurt_in: u8,
}

impl Figure {
    /// Gives control to the figure (`on`) or back to the on-foot player, and shows the one that has it.
    fn control(world: &mut World, me: Handle, on: bool) {
        world.shared.rhythm.control = on;
        world.shared.driving = on.then_some(me);
        world.set_option(me, crate::world::opt::HIDDEN, OptionValue::Byte(u8::from(!on)));
        if let Some(p) = world.player {
            world.set_option(p, crate::world::opt::HIDDEN, OptionValue::Byte(u8::from(on)));
        }
    }

    /// The end of a stretch: on foot again, along the guide.
    fn leave_by_guide(world: &mut World, me: Handle) {
        Self::control(world, me, false);
        if let Some(g) = world.shared.rhythm.guide.take() {
            world.run_action(g, super::jump_guide::opt::START, &[]);
        }
    }

    fn run_commands(world: &mut World) {
        let slack = 1e-4;
        while let Some(c) = world.shared.rhythm.commands.get(world.shared.rhythm.next).copied() {
            let r = &mut world.shared.rhythm;
            let Some(sequence) = r.sequence.filter(|_| c.at <= r.beats + slack) else { return };
            r.next += 1;
            match c.action {
                Action::Note(button) => {
                    let n = Note { button, thrown: c.at, due: c.at + r.lead };
                    if r.notes.len() < MAX_NOTES {
                        r.notes.push_back(n);
                        throw(world, n);
                    }
                }
                Action::Label(v) => {
                    world.raise(sequence, script::event::RHYTHM_COMMAND, vec![Value::Int(i32::from(v))])
                }
                Action::Input(on) => {
                    r.input = on;
                    if !on {
                        r.protected = false;
                    }
                }
                Action::Sing(on) => r.singing = on,
            }
        }
    }

    fn miss(&mut self, cx: &mut Cx<'_>, n: Note) {
        cx.world.play_sound(MISS_SOUND, Some(cx.me));
        let safe = cx.world.shared.rhythm.protected
            || cx.world.shared.player.hands_off.is_some()
            || cx.world.shared.player.script_hands_off
            || cx.world.shared.player.invulnerable;
        if !safe && cx.progress.charms > 0 {
            cx.progress.charms -= 1;
            cx.world.shared.rhythm.protected = true;
        } else if !safe {
            Self::control(cx.world, cx.me, false);
            stop_sequence(cx.world);
            cx.world.shared.rhythm.taunt = true;
            // Not before the player controller has him back.
            self.hurt_in = 3;
            return;
        }
        if n.button == CROSS {
            Self::leave_by_guide(cx.world, cx.me);
        }
    }
}

/// The boss throws a note: her clip, and the note's object on its way.
fn throw(world: &mut World, n: Note) {
    let b = n.button as usize;
    let Some(boss) = world.slots_of_class(BOSS).first().and_then(|&s| world.handle(s)) else { return };
    if let Some(segment) = world.find_nearest(CLIPS[b], Some(boss)) {
        let tag = CLIP_TAG + u32::from(n.button);
        world.anim.push(AnimCommand::Stop { owner: boss, tag });
        world.anim.push(AnimCommand::Play { segment, owner: boss, time: 0.0, speed: 1.0, tag });
    }
    let model = world.find_nearest(NOTES[b], Some(boss));
    let from = world.find_nearest(FROM[b], Some(boss)).and_then(|m| world.position(m));
    if let (Some(model), Some(t)) = (model, from)
        && let Some(h) = world.clone_object(model, Affine { cols: crate::math::MAT3_IDENTITY, t })
    {
        world.set_in_world(h, true);
        world.shared.rhythm.flying.push((h, n));
    }
}

/// Moves the notes' objects toward the figure, there when their windows close; answered and missed ones go.
fn fly(world: &mut World, figure: Handle) {
    let r = &mut world.shared.rhythm;
    let (beats, half, passed) = (r.beats, r.half_window(), r.last_step);
    let mut flying = core::mem::take(&mut r.flying);
    let waiting = r.notes.clone();
    flying.retain(|(h, n)| {
        if waiting.contains(n) {
            return true;
        }
        world.destroy(*h);
        false
    });
    for (h, n) in &flying {
        let to = world.find_nearest(TO[n.button as usize], Some(figure)).and_then(|m| world.position(m));
        let (Some(to), Some(mut w)) = (to, world.world_transform(*h)) else { continue };
        let (now, end) = (beats, n.due + half);
        // The part of the way that is left, one frame at a time: it reaches the marker wherever that moves.
        let left = (end - now).max(0.02);
        let step = (passed / (left + passed)).clamp(0.0, 1.0);
        w.t = add(w.t, scale(sub(to, w.t), step));
        world.set_world_transform(*h, w);
    }
    world.shared.rhythm.flying = flying;
}

impl ClassBehavior for Figure {
    fn ticks(&self) -> bool {
        true
    }

    fn post_load(&mut self, cx: &mut Cx<'_>) {
        let boss = cx.world.slots_of_class(BOSS).first().and_then(|&s| cx.world.handle(s));
        let o = boss.and_then(|b| cx.world.options(b));
        let tempo = o.map_or(TEMPO, |o| o.f32_or(opt::TEMPO, o.i32(opt::TEMPO).map_or(TEMPO, |v| v as f32)));
        let lead = o.map_or(LEAD, |o| o.f32_or(opt::LEAD, LEAD));
        let r = &mut cx.world.shared.rhythm;
        // The scripts that ran at the load may have set them already.
        if r.tempo == 0.0 {
            r.tempo = r.next_tempo.take().unwrap_or(tempo);
        }
        if r.lead == 0.0 {
            r.lead = lead;
        }
        r.help = cx.world.shared.difficulty.clamp(0.0, 1.0);
        Self::control(cx.world, cx.me, false);
    }

    fn action(&mut self, world: &mut World, me: Handle, id: u16, _args: &[Arg]) -> bool {
        if id != opt::TAKE_CONTROL {
            return false;
        }
        Self::control(world, me, true);
        true
    }

    fn update(&mut self, cx: &mut Cx<'_>) {
        if self.hurt_in > 0 {
            self.hurt_in -= 1;
            if self.hurt_in == 0
                && let Some(w) = cx.world.player.and_then(|p| cx.world.world_transform(p))
            {
                let v = [-THROW.0 * w.cols[0][0], -THROW.0 * w.cols[0][1], THROW.1];
                let boss = cx.world.slots_of_class(BOSS).first().and_then(|&s| cx.world.handle(s));
                cx.world.hurt_player_thrown(boss.unwrap_or(cx.me), damage::BLUNT, v);
            }
        }
        if cx.world.shared.player.dead {
            stop_sequence(cx.world);
        }
        let r = &mut cx.world.shared.rhythm;
        let (tempo, was) = (r.tempo, r.beats);
        r.advance(cx.dt);
        r.last_step = (r.beats - was).max(0.0);
        if r.tempo != tempo {
            let live = &cx.world.shared.playbacks;
            r.on_the_beat.retain(|p| live.contains_key(&p.0));
            for &(n, length, beats) in &r.on_the_beat {
                let speed = length / r.seconds(beats);
                cx.world.anim.push(AnimCommand::Seek { playback: n, to: None, speed: Some(speed) });
            }
        }
        Self::run_commands(cx.world);
        // The answers, then what is left unanswered.
        if cx.world.shared.rhythm.control {
            // The on-foot player goes where the figure is.
            cx.world.shared.player.moved_to = Some(cx.my_position());
            match cx.world.shared.rhythm.press(cx.world.shared.input.pressed) {
                Some(Answer::Right(b)) => {
                    cx.world.play_sound(HIT_SOUNDS[b as usize], Some(cx.me));
                    if b == CROSS {
                        Self::leave_by_guide(cx.world, cx.me);
                    }
                }
                Some(Answer::Wrong) => cx.world.play_sound(WRONG_SOUND, Some(cx.me)),
                None => {}
            }
        }
        while let Some(n) = cx.world.shared.rhythm.missed() {
            self.miss(cx, n);
        }
        fly(cx.world, cx.me);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel() -> Rhythm {
        Rhythm { tempo: 120.0, lead: 4.0, ..Rhythm::default() }
    }

    #[test]
    fn the_window_is_in_beats() {
        let mut r = duel();
        assert_eq!(r.half_window(), 0.25);
        r.help = 1.0;
        assert_eq!(r.half_window(), 0.4);
        // minigames.md 12: the first note of sequence 1596 is due at beat 9, 4.5 s in.
        let mut r = duel();
        for _ in 0..270 {
            r.advance(1.0 / 60.0);
        }
        assert!((r.beats - 9.0).abs() < 1e-3);
    }

    #[test]
    fn a_wrong_press_costs_nothing_and_an_unanswered_note_is_missed() {
        let mut r = duel();
        r.input = true;
        r.notes.push_back(Note { button: 0, thrown: 5.0, due: 9.0 });
        r.beats = 8.7;
        assert_eq!(r.press(Buttons::Y.0), Some(Answer::Wrong), "too early");
        r.beats = 8.8;
        assert_eq!(r.press(Buttons::X.0), Some(Answer::Wrong), "the wrong button");
        assert_eq!(r.missed(), None);
        assert_eq!(r.press(Buttons::Y.0), Some(Answer::Right(0)));
        r.notes.push_back(Note { button: 1, thrown: 6.0, due: 10.0 });
        r.beats = 10.25;
        assert_eq!(r.missed().map(|n| n.button), Some(1));
        r.input = false;
        assert_eq!(r.press(Buttons::Y.0), None);
    }

    #[test]
    fn a_new_tempo_waits_for_the_measure() {
        let mut r = duel();
        r.sequence = Some(Handle::new(1, 1));
        r.beats = 3.0;
        r.next_tempo = Some(240.0);
        r.advance(0.25);
        assert_eq!((r.tempo, r.beats), (120.0, 3.5));
        r.advance(0.5);
        assert_eq!((r.tempo, r.beats), (240.0, 5.0));
        r.sequence = None;
        r.next_tempo = Some(60.0);
        r.advance(1.0);
        assert_eq!((r.tempo, r.beats), (60.0, 6.0));
    }
}
