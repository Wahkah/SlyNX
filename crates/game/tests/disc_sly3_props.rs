//! Sly 3's reactive props (class 111, `behavior::sly3::stages`; specs/sly3/interactables.md 2.1) on the player's own
//! Sly 3 disc (`SLYNX_DISC_SLY3`; skipped without it): which of them take Sly's cane, and a prop's own event-19
//! handler and option-53 calls.

use std::collections::BTreeMap;

use engine::behavior::sly2_props::contact;
use engine::behavior::sly3::stages::{CLASSES, CONTACT, HIT_BIT, HIT_CLASS, Stages};
use engine::behavior::sly3::{class, prop};
use engine::game::systems::FrameInput;
use engine::object::Handle;
use engine::world::sly3::Sly3Options;
use engine::world::{Notice, World, WorldInfo};
use game::sly3::{Sly3Session, derived_classes};
use harness::golden::{Game, require_disc};
use render::NullBackend;

const SLY: i16 = 52;

/// Every prop of every world that takes a contact of kind `kind` from a Sly, and why the others don't.
#[test]
fn most_props_take_slys_cane() {
    let Some(path) = require_disc(Game::Sly3, "most_props_take_slys_cane") else { return };
    let mut d = formats_sly3::Disc::open_path(&path).unwrap();
    let derived: BTreeMap<i16, Vec<i16>> = (0..256).map(|c| (c, derived_classes(&d.classes, c))).collect();
    let (mut props, mut takes, mut plain) = (0, 0, 0);
    let mut refused: BTreeMap<&str, usize> = BTreeMap::new();
    for slot in d.world_slots().collect::<Vec<_>>() {
        let id = d.worlds[slot].world_id();
        let info = WorldInfo { index: slot as u32, id, task_mask: 0, identity: id };
        let opts =
            Sly3Options { slot: Some(slot as i16), info, multipliers: d.tangent_multipliers, ..Sly3Options::default() };
        let bytes = d.read_world(slot).unwrap();
        let mut w = World::load_sly3(bytes, &d.options, opts).unwrap();
        w.shared.sly3_derived = derived.clone();
        let all: Vec<Handle> = w.handles().filter(|&h| w.class(h) == Some(class::PROP)).collect();
        // One world with props has no Sly (five props, none with a class list, so any sender does for them).
        let sly = w.handles().find(|&h| w.class(h) == Some(SLY));
        for h in all {
            let s = Stages::new(&w, h, prop(&w, h));
            props += 1;
            let slot = w.slot(h).unwrap();
            let l = w.sly3.as_deref().unwrap();
            let has =
                |id: u16| w.options(h).is_some_and(|o| o.has(id)) || l.actions.iter().any(|a| a.0 == slot && a.1 == id);
            plain += usize::from(!has(CONTACT));
            let by = sly.unwrap_or_else(|| {
                assert!(s.classes.is_empty(), "slot {slot}: a class list and no Sly to try it with");
                h
            });
            if s.accepts(&w, h, by, contact::STRIKE) {
                takes += 1;
                continue;
            }
            let why = if s.prop.events.is_empty() {
                "no stages"
            } else if s.responses[1] & HIT_BIT == 0 {
                "option 53"
            } else {
                assert!(has(CLASSES));
                "option 1125"
            };
            *refused.entry(why).or_default() += 1;
        }
    }
    eprintln!(
        "class-111 props {props}, taking a strike from Sly {takes}, without option 53 {plain}; refused {refused:?}"
    );
    assert_eq!((props, plain), (5216, 1706), "class-111 props, and those with no option 53");
    assert_eq!(takes, 4732, "props a strike from Sly counts on");
    // `Stages::classify` tests class 59 itself: nothing derives from it.
    assert_eq!(derived[&59], [59]);
}

type Session = Sly3Session<NullBackend, std::fs::File>;

/// The class-111 prop below the object with ID `id` (a pipe's placement).
fn pipe(s: &Session, id: i32) -> Option<Handle> {
    let w = &s.game.as_ref()?.world;
    let mut stack = vec![w.find_sly3_id(id, None)?];
    while let Some(h) = stack.pop() {
        if w.class(h) == Some(class::PROP) {
            return Some(h);
        }
        stack.extend(w.children(h));
    }
    None
}

/// A thrown object's contact on `h` from player 0, and the frames its event-19 handler and the count take. Returns
/// script ID 1110 as the handler left it.
fn throw_at(s: &mut Session, h: Handle) -> Option<i32> {
    let w = &mut s.game.as_mut().unwrap().world;
    let by = w.player.unwrap();
    w.notify(h, Notice::Attack { by, kind: contact::THROWN });
    s.update(&FrameInput::default(), 1.0 / 60.0);
    let left = s.game.as_ref().unwrap().world.options(h).and_then(|o| o.i32(HIT_CLASS));
    for _ in 0..3 {
        s.update(&FrameInput::default(), 1.0 / 60.0);
    }
    left
}

#[test]
fn the_bomb_pipes_own_handler_drops_hits() {
    let Some(path) = require_disc(Game::Sly3, "the_bomb_pipes_own_handler_drops_hits") else { return };
    let disc = formats_sly3::Disc::open_path(&path).map_err(|e| e.to_string());
    let mut s: Session = Sly3Session::new(NullBackend::new(320, 180), disc, 7);
    let slot = s.find_world("v_gauntlet").unwrap();
    s.load_slot(slot).unwrap();
    s.update(&FrameInput::default(), 1.0 / 60.0);
    let h = pipe(&s, 140193).unwrap();
    let task = |s: &Session| s.jobs.as_ref().unwrap().task_state(2446);
    // While its bomb task isn't available, the pipe's handler makes 1110 odd: no hit counts.
    assert_eq!(task(&s), Some(0));
    for _ in 0..4 {
        assert_eq!(throw_at(&mut s, h), Some(1), "the handler's 1110");
    }
    // Available: the handler leaves the player's 14, and the third hit breaks the pipe (its event 5 does the task).
    let (j, g) = (s.jobs.as_mut().unwrap(), s.game.as_mut().unwrap());
    let t = j.graph.task_ids[&2446];
    assert!(j.request(t, 1, true));
    game::sly3::jobs::set_task(j, &mut g.world, 2446, 1);
    for hit in 1..=3 {
        assert_eq!(task(&s), Some(1), "before hit {hit}");
        assert_eq!(throw_at(&mut s, h), Some(14));
    }
    assert_eq!(task(&s), Some(2), "broken by the third counted hit");
}

/// Scripts change a prop's response bytes through option 53 (script ID 127).
#[test]
fn a_script_call_of_option_53_reaches_the_prop() {
    use script::{ScriptHost, Value};
    let Some(path) = require_disc(Game::Sly3, "a_script_call_of_option_53_reaches_the_prop") else { return };
    let disc = formats_sly3::Disc::open_path(&path).map_err(|e| e.to_string());
    let mut s: Session = Sly3Session::new(NullBackend::new(320, 180), disc, 7);
    let slot = s.find_world("v_gauntlet").unwrap();
    s.load_slot(slot).unwrap();
    // Script ID 127 of class 111 is stream option 53, and the interpreter reads it as a method (flag 0x1).
    let map = s.game.as_ref().unwrap().scripts().and_then(|i| i.option_map()).unwrap();
    assert_eq!(map.lookup(class::PROP, 127), Some(CONTACT));
    assert_ne!(s.disc().unwrap().options.get(CONTACT as i16).unwrap().flags & 1, 0);
    let h = pipe(&s, 140193).unwrap();
    let w = &mut s.game.as_mut().unwrap().world;
    let before = w.unhandled_actions.clone();
    let mut host = engine::game::script_host::WorldHost {
        world: w,
        rng: &mut engine::game::rng::Rng::new(7),
        time: 0.0,
        collision: &engine::game::systems::NoCollision,
        errors: 0,
        kinds: Vec::new(),
    };
    host.call_action(h.to_script(), CONTACT, &[Value::Int(0x3FF_FFFF), Value::Int(0)]);
    assert_eq!(host.errors, 0);
    assert_eq!(w.unhandled_actions, before, "the prop took the call");
    // Its thrown-object byte is cleared, so a thrown object no longer raises its event 19.
    assert_eq!(throw_at(&mut s, h), None);
}
