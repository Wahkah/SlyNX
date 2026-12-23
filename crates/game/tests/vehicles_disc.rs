//! Driven machines on the player's own discs (`SLYNX_DISC_SLY2`, `SLYNX_DISC_SLY3`; each part skips without its
//! disc): every machine type spawns in its world, takes the pad through the session's `drive`, moves (or turns),
//! and does so deterministically (engine `behavior::vehicles`).

use engine::behavior::Behavior;
use engine::game::systems::FrameInput;
use formats::geometry::Affine;
use game::sly2::Sly2Session;
use game::sly3::Sly3Session;
use harness::golden::{Game, require_disc};
use platform_api::Buttons;
use render::NullBackend;

/// Frame `f` of the drive pattern: stick forward and to the right, the right stick up, Cross and L2 held, Cross
/// pressed every quarter second and R1 every half second.
fn input(f: u32) -> FrameInput {
    let mut i =
        FrameInput { left: [0.6, 1.0], right: [0.0, 0.8], buttons: Buttons::B.0 | Buttons::ZL.0, ..Default::default() };
    if f.is_multiple_of(15) {
        i.pressed |= Buttons::B.0;
    }
    if f.is_multiple_of(30) {
        i.pressed |= Buttons::ZR.0;
        i.buttons |= Buttons::ZR.0;
    }
    i
}

/// How far the machine moved and turned over the run, and the state hashes.
struct Run {
    /// Whether the driven machine is active (its group in the world: a job's machine is held out of it until the job
    /// starts, and does not run).
    live: bool,
    moved: f32,
    turned: f32,
    hashes: Vec<u64>,
}

fn delta(a: &Affine, b: &Affine) -> (f32, f32) {
    let d = |x: [f32; 3], y: [f32; 3]| ((x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2) + (x[2] - y[2]).powi(2)).sqrt();
    (d(a.t, b.t), (0..3).map(|c| d(a.cols[c], b.cols[c])).sum())
}

fn sly2_run(path: &std::path::Path, row: usize, class: i16) -> Option<Run> {
    let disc = formats_sly2::Disc::open_path(path).map_err(|e| e.to_string());
    let mut s = Sly2Session::new(NullBackend::new(640, 360), disc, 7);
    s.load_row(row).unwrap_or_else(|e| panic!("row {row}: {e}"));
    // One frame first: objects removed at start (a job's machines, held until the job) leave the world in it.
    s.update(&FrameInput::default(), 1.0 / 60.0);
    if !s.drive(Some(class)) {
        return None;
    }
    let m = s.game.as_ref()?.world.shared.driving?;
    let live = s.game.as_ref()?.world.is_active(m);
    let start = s.game.as_ref()?.world.world_transform(m)?;
    let mut hashes = Vec::new();
    for f in 0..120 {
        s.update(&input(f), 1.0 / 60.0);
        hashes.push(s.state_hash());
    }
    let end = s.game.as_ref()?.world.world_transform(m)?;
    let (moved, turned) = delta(&start, &end);
    Some(Run { live, moved, turned, hashes })
}

fn sly3_run(path: &std::path::Path, slot: usize, class: i16) -> Option<Run> {
    let disc = formats_sly3::Disc::open_path(path).map_err(|e| e.to_string());
    let mut s = Sly3Session::new(NullBackend::new(640, 360), disc, 7);
    s.load_slot(slot).unwrap_or_else(|e| panic!("slot {slot}: {e}"));
    s.update(&FrameInput::default(), 1.0 / 60.0);
    if !s.drive(Some(class)) {
        return None;
    }
    let m = s.game.as_ref()?.world.shared.driving?;
    let live = s.game.as_ref()?.world.is_active(m);
    let start = s.game.as_ref()?.world.world_transform(m)?;
    let mut hashes = Vec::new();
    for f in 0..120 {
        s.update(&input(f), 1.0 / 60.0);
        hashes.push(s.state_hash());
    }
    let end = s.game.as_ref()?.world.world_transform(m)?;
    let (moved, turned) = delta(&start, &end);
    Some(Run { live, moved, turned, hashes })
}

fn check(name: &str, a: Option<Run>, b: Option<Run>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        eprintln!("{name}: no machine of the class in the loaded world");
        return false;
    };
    eprintln!("{name}: active {}, moved {:.1}, turned {:.3}", a.live, a.moved, a.turned);
    if a.live {
        assert!(a.moved > 1.0 || a.turned > 0.01, "{name}: the machine did not move");
    }
    assert_eq!(a.hashes, b.hashes, "{name}: not deterministic");
    true
}

#[test]
fn sly2_machines_take_input_and_move() {
    let Some(path) = require_disc(Game::Sly2, "sly2_machines_take_input_and_move") else { return };
    // (row, class, name, must be present)
    let cases =
        [(33, 77, "combat car (row 33)", true), (14, 72, "hack ship (row 14)", true), (8, 69, "turret (row 8)", false)];
    for (row, class, name, required) in cases {
        let found = check(name, sly2_run(&path, row, class), sly2_run(&path, row, class));
        assert!(found || !required, "{name}: expected in the loaded world");
    }
}

#[test]
fn sly3_machines_take_input_and_move() {
    let Some(path) = require_disc(Game::Sly3, "sly3_machines_take_input_and_move") else { return };
    let cases = [
        (9, 81, "truck (o_quarry)", true),
        (23, 85, "remote car (c_ext)", true),
        (23, 68, "turret (c_ext)", false),
        (21, 82, "biplane (h_dogfight)", true),
        (20, 83, "raft (h_sewer)", true),
        (31, 84, "jolly boat (p_ext)", true),
        (33, 87, "swimmer (p_dive)", true),
        (32, 88, "ship (p_at_sea)", false),
        (15, 74, "hack ship (h_ext)", false),
    ];
    for (slot, class, name, required) in cases {
        let found = check(name, sly3_run(&path, slot, class), sly3_run(&path, slot, class));
        assert!(found || !required, "{name}: expected in the loaded world");
    }
}

/// Starting a Sly 2 job's machine task brings its machine in and hands it to the player (the vehicles' job hook).
fn sly2_job_run(path: &std::path::Path, row: usize, task: &str, class: i16) -> (bool, Run, usize) {
    let disc = formats_sly2::Disc::open_path(path).map_err(|e| e.to_string());
    let mut s = Sly2Session::new(NullBackend::new(640, 360), disc, 7);
    s.load_row(row).unwrap_or_else(|e| panic!("row {row}: {e}"));
    s.update(&FrameInput::default(), 1.0 / 60.0);
    assert!(s.start_task(task), "{task}");
    let handed = |s: &Sly2Session<NullBackend, std::fs::File>| {
        let w = &s.game.as_ref().unwrap().world;
        w.shared.driving.filter(|&m| w.class(m) == Some(class) && w.is_active(m))
    };
    // Up to 20 s: a job's sequence may play its clips before the machine comes (the hack ship waits for Bentley's
    // clip 7629 in sequence 2410, missions.md 4.1).
    for _ in 0..20 * 60 {
        if handed(&s).is_some() {
            break;
        }
        s.update(&FrameInput::default(), 1.0 / 60.0);
    }
    let Some(m) = handed(&s) else {
        return (false, Run { live: false, moved: 0.0, turned: 0.0, hashes: Vec::new() }, 0);
    };
    let start = s.game.as_ref().unwrap().world.world_transform(m).unwrap();
    let mut hashes = Vec::new();
    let mut fired = 0;
    for f in 0..120 {
        let mut i = input(f);
        if class == 69 {
            // The turret's script fires while R1 is held (vehicles-and-minigames.md 3.3).
            i.buttons |= Buttons::ZR.0;
        }
        s.update(&i, 1.0 / 60.0);
        hashes.push(s.state_hash());
        let w = &s.game.as_ref().unwrap().world;
        fired += w.shared.vehicles.shots.len();
        // The turret's shots are objects its script leases and its launcher sends.
        fired += w
            .handles()
            .filter(|&h| w.in_world(h) && matches!(w.behavior(h), Some(Behavior::Sly2Thrown(t)) if t.thrower.is_some()))
            .count();
    }
    let w = &s.game.as_ref().unwrap().world;
    let end = w.world_transform(m).unwrap();
    let (moved, turned) = delta(&start, &end);
    (true, Run { live: true, moved, turned, hashes }, fired)
}

#[test]
fn sly2_jobs_hand_their_machines_to_the_player() {
    let Some(path) = require_disc(Game::Sly2, "sly2_jobs_hand_their_machines_to_the_player") else { return };
    for (row, task, class, name) in [
        (33, "t7_robot_war", 77, "combat car"),
        (14, "t4_hack_station1", 72, "hack ship"),
        (8, "t2_turret_attack_chopper", 69, "turret"),
    ] {
        let (handed, a, fired) = sly2_job_run(&path, row, task, class);
        assert!(handed, "{name}: the job did not hand its machine over");
        let (_, b, _) = sly2_job_run(&path, row, task, class);
        eprintln!("{name}: moved {:.1}, turned {:.3}, projectiles seen {fired}", a.moved, a.turned);
        assert!(a.moved > 1.0 || a.turned > 0.01, "{name}: did not move under the pad");
        assert_eq!(a.hashes, b.hashes, "{name}: not deterministic");
        if class == 69 {
            assert!(fired > 0, "the turret's fire sends projectiles");
        }
    }
}

/// The dance is played, not passed (vehicles-and-minigames.md 5.1): with no presses, sequence 1947 holds on its beats
/// and music waits, the missed beats pull the director's mean below −0.75, and the job takes its fail path (sequence
/// 1948) instead of the win (2059 → 2 at 1947's end).
#[test]
fn sly2_dance_without_presses_fails() {
    let Some(path) = require_disc(Game::Sly2, "sly2_dance_without_presses_fails") else { return };
    let disc = formats_sly2::Disc::open_path(&path).map_err(|e| e.to_string());
    let mut s = Sly2Session::new(NullBackend::new(640, 360), disc, 7);
    s.load_row(11).unwrap_or_else(|e| panic!("row 11: {e}"));
    s.update(&FrameInput::default(), 1.0 / 60.0);
    assert!(s.start_task("t2_dance_audition"), "t2_dance_audition");
    let running = |s: &Sly2Session<NullBackend, std::fs::File>, id: i32| {
        let w = &s.game.as_ref().unwrap().world;
        s.running.iter().any(|&h| w.sly2_id(h) == Some(id))
    };
    let state = |s: &Sly2Session<NullBackend, std::fs::File>| {
        let j = s.game.as_ref()?.world.sly2.as_deref()?.jobs.as_deref()?;
        let t = j.graph.tasks.iter().position(|t| t.id == 2059)?;
        Some(j.states[t])
    };
    let (mut danced, mut failed) = (0u32, false);
    // Up to the music's 134 s and some.
    for _ in 0..150 * 60 {
        s.update(&FrameInput::default(), 1.0 / 60.0);
        if running(&s, 1947) {
            danced += 1;
        }
        if running(&s, 1948) {
            failed = true;
            break;
        }
    }
    eprintln!("1947 ran {:.1} s, fail path {failed}, 2059 state {:?}", danced as f32 / 60.0, state(&s));
    assert!(danced > 60, "1947 holds on its beats (ran {danced} frames)");
    assert!(failed, "no presses: the fail path 1948 starts");
    assert_ne!(state(&s), Some(engine::game::sly2_jobs::state::DONE), "2059 is not won without play");
}
