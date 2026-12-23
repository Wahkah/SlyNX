//! Sly 2 pads, control, velocities and launchers (specs/sly2/scripts.md 5; vehicles-and-minigames.md 2 and 3.3).
//!
//! - **Pad objects** (class 137, a player object's script ID 810): made for an object the first time a script reads
//!   it, filled once a frame ([`step`]) while the object is the current player and zero otherwise.
//! - **Control** ([`set_control`], script ID 806): 1 on a machine (class 50 or 69) makes it the player, 1 on a
//!   character gives control back to it, 0 on the driven machine lets go.
//! - **Velocities** ([`velocity`], script IDs 63 in the world and 187 in the object's own frame): kept for the
//!   classes that fly on their own here, the machines of class 50 and the thrown objects (79 and derived).
//! - **Launchers** (class 112, [`launch`], script method 508).

use alloc::vec::Vec;

use super::Pad;
use crate::behavior::{Behavior, ClassBehavior, Cx};
use crate::math::{Vec3, add, atan2, cos, length, madd, normalize, scale, sin, sqrt, sub};
use crate::object::{Handle, OptionValue};
use crate::world::{NONE, Notice, World};

/// Class of a pad object.
pub const PAD_CLASS: i16 = 137;
/// Class of a launcher.
pub const LAUNCHER_CLASS: i16 = 112;
/// Class of the scripted machines (vehicles-and-minigames.md 2).
pub const MACHINE_CLASS: i16 = 50;
/// Class of the turrets.
pub const TURRET_CLASS: i16 = 69;

/// Stream option IDs (scripts.md 5; the script IDs are in the comments).
pub mod opt {
    /// A player object's control (806), pad object (810) and forced buttons (811).
    pub const CONTROL: u16 = 884;
    /// See [`CONTROL`].
    pub const PAD: u16 = 888;
    /// See [`CONTROL`].
    pub const FORCED: u16 = 889;
    /// The pad's values, 900 to 907, and its methods, 908 (pressed) and 909 (held).
    pub const PAD_FIRST: u16 = 987;
    /// See [`PAD_FIRST`].
    pub const PAD_LAST: u16 = 994;
    /// See [`PAD_FIRST`].
    pub const PRESSED: u16 = 995;
    /// See [`PAD_FIRST`].
    pub const HELD: u16 = 996;
    /// The launcher: target (503), aim point (504), lead and its clamp (545, 546), displacement and its clamp
    /// (547, 548), pitch share (550), launch (508).
    pub const TARGET: u16 = 460;
    /// See [`TARGET`].
    pub const AIM: u16 = 461;
    /// See [`TARGET`].
    pub const LEAD: u16 = 462;
    /// See [`TARGET`].
    pub const LEAD_CLAMP: u16 = 463;
    /// See [`TARGET`].
    pub const SHIFT: u16 = 464;
    /// See [`TARGET`].
    pub const SHIFT_CLAMP: u16 = 465;
    /// See [`TARGET`].
    pub const PITCH: u16 = 467;
    /// See [`TARGET`].
    pub const LAUNCH: u16 = 468;
    /// A projectile's speed (509).
    pub const SPEED: u16 = 406;
    /// Velocity in the world (63) and in the object's frame (187).
    pub const VELOCITY: u16 = 29;
    /// See [`VELOCITY`].
    pub const OWN_VELOCITY: u16 = 75;
    /// The object a character stands on and moves with (710).
    pub const SUPPORT: u16 = 717;
    /// Linear constraint, and gravity.
    pub const CONSTRAINT: u16 = 33;
    /// See [`CONSTRAINT`].
    pub const GRAVITY: u16 = 35;
}

/// How much a released stick's deflection falls per frame (scripts.md 5).
pub const DEFLECTION_DECAY: f32 = 0.2;
/// The missile family's speed when none is set (scripts.md 5).
pub const MISSILE_SPEED: f32 = 800.0;

/// One object's pad (class 137).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState {
    /// The pad object's slot.
    pub object: u32,
    /// Left stick x, y, heading, deflection, then the right stick's four (script IDs 900 to 907).
    pub values: [f32; 8],
    pub held: u32,
    pub pressed: u32,
}

/// Whether `h` is the object the player controls.
pub fn is_current(world: &World, h: Handle) -> bool {
    match world.shared.driving {
        Some(d) => d == h,
        None => world.player == Some(h),
    }
}

/// The pad object of `owner`, made when it has none.
pub fn pad_object(world: &mut World, owner: Handle) -> Option<Handle> {
    let slot = world.slot(owner)?;
    if let Some(p) = world.sly2.as_deref()?.pads.get(&slot) {
        return world.handle(p.object);
    }
    let object = world.create(PAD_CLASS, -1, u32::MAX, -1, formats::geometry::Affine::IDENTITY, NONE, u64::MAX, 0);
    let mut p = PadState { object, ..Default::default() };
    fill(world, owner, &mut p);
    world.sly2.as_deref_mut()?.pads.insert(slot, p);
    world.handle(object)
}

/// The state of a pad object.
pub fn pad_mut(world: &mut World, pad: Handle) -> Option<&mut PadState> {
    let object = world.slot(pad)?;
    world.sly2.as_deref_mut()?.pads.values_mut().find(|p| p.object == object)
}

fn fill(world: &World, owner: Handle, p: &mut PadState) {
    if !is_current(world, owner) {
        *p = PadState { object: p.object, ..Default::default() };
        return;
    }
    let pad = Pad::from_frame(&world.shared.input);
    for (i, s) in [pad.stick, pad.right].into_iter().enumerate() {
        let v = &mut p.values[i * 4..i * 4 + 4];
        (v[0], v[1]) = (s[0], s[1]);
        let d = sqrt(s[0] * s[0] + s[1] * s[1]);
        if d > 0.0 {
            v[2] = super::wrap(atan2(s[1], s[0]) + world.shared.camera_yaw - core::f32::consts::FRAC_PI_2);
            v[3] = d.min(1.0);
        } else {
            v[3] = (v[3] - DEFLECTION_DECAY).max(0.0);
        }
    }
    let forced = world.options(owner).and_then(|o| o.i32(opt::FORCED)).unwrap_or(0) as u32;
    p.held = pad.held | forced;
    p.pressed = pad.pressed;
}

/// Fills the pads for the frame, and takes control from a scripted machine that has left the world.
pub fn step(world: &mut World) {
    if let Some(d) = world.shared.driving
        && matches!(world.class(d), None | Some(MACHINE_CLASS | TURRET_CLASS))
        && !world.in_world(d)
        && world.sly2.is_some()
    {
        release(world, d);
    }
    let Some(l) = world.sly2.as_deref_mut() else { return };
    let mut pads = core::mem::take(&mut l.pads);
    pads.retain(|&slot, p| match world.handle(slot) {
        Some(owner) => {
            fill(world, owner, p);
            true
        }
        None => false,
    });
    if let Some(l) = world.sly2.as_deref_mut() {
        l.pads = pads;
    }
}

fn release(world: &mut World, machine: Handle) {
    if world.shared.driving == Some(machine) {
        world.shared.driving = None;
    }
    if world.shared.camera_follow == Some(machine) {
        world.shared.camera_follow = None;
    }
}

/// A script sets a player object's control (script ID 806).
pub fn set_control(world: &mut World, h: Handle, on: bool) {
    match world.class(h) {
        Some(MACHINE_CLASS | TURRET_CLASS) if on => {
            world.shared.driving = Some(h);
            world.shared.camera_follow = Some(h);
        }
        Some(MACHINE_CLASS | TURRET_CLASS) => release(world, h),
        Some(53..=55) if on => {
            if let Some(d) = world.shared.driving
                && matches!(world.class(d), Some(MACHINE_CLASS | TURRET_CLASS))
            {
                release(world, d);
            }
            if let Some(l) = world.sly2.as_deref_mut() {
                l.play_as = Some(h);
            }
        }
        _ => {}
    }
}

/// Whether an object's velocity is kept here.
pub fn flies(world: &World, h: Handle) -> bool {
    matches!(world.class(h), Some(MACHINE_CLASS | 79..=82)) && world.sly2.is_some()
}

/// The world velocity of an object that [`flies`].
pub fn velocity(world: &World, h: Handle) -> Vec3 {
    let v = world.slot(h).and_then(|s| world.sly2.as_deref()?.velocities.get(&s).copied());
    v.unwrap_or([0.0; 3])
}

/// Sets it.
pub fn set_velocity(world: &mut World, h: Handle, v: Vec3) {
    if let (Some(s), Some(l)) = (world.slot(h), world.sly2.as_deref_mut()) {
        l.velocities.insert(s, v);
    }
}

/// A world vector in the object's frame.
pub fn to_own(world: &World, h: Handle, v: Vec3) -> Vec3 {
    let m = world.world_transform(h).unwrap_or_default().cols;
    m.map(|c| c[0] * v[0] + c[1] * v[1] + c[2] * v[2])
}

/// The placement whose copy `h` belongs to, also after a launch or a spawn detached the copy from it.
pub fn placement_of(world: &World, h: Handle) -> Option<Handle> {
    let mut at = h;
    loop {
        if world.class(at).is_some_and(|c| crate::world::sly2::is_a(c, 6)) && at != h {
            return Some(at);
        }
        match world.parent(at) {
            Some(p) => at = p,
            None => break,
        }
    }
    let root = world.slot(at)?;
    let l = world.sly2.as_deref()?;
    l.placed.iter().find(|(_, v)| v.0 == root).and_then(|(&p, _)| world.handle(p))
}

/// The machine or character an object belongs to: the nearest of it and its ancestors that takes hits.
pub fn receiver(world: &World, h: Handle) -> Option<Handle> {
    let mut at = Some(h);
    while let Some(o) = at {
        let takes = matches!(world.class(o), Some(MACHINE_CLASS | TURRET_CLASS))
            || matches!(world.behavior(o), Some(Behavior::Sly2Prop(_) | Behavior::Sly2Guard(_)));
        if takes {
            return Some(o);
        }
        at = world.parent(o);
    }
    None
}

fn clamped(p: Vec3, x: f32, clamp: Option<[f32; 2]>) -> f32 {
    let y = p[0] + p[1] * x + p[2] * x * x;
    clamp.map_or(y, |[a, b]| y.max(a).min(b))
}

/// The velocity of a ballistic throw from `from` to `to` under `gravity` (negative), its pitch `share` of the way
/// from the straight line's elevation to straight up. With no gravity or no lift it goes straight, at `speed`.
pub fn ballistic(from: Vec3, to: Vec3, gravity: f32, share: f32, speed: f32) -> Vec3 {
    let d = sub(to, from);
    let flat = sqrt(d[0] * d[0] + d[1] * d[1]);
    let line = atan2(d[2], flat);
    let pitch = line + (core::f32::consts::FRAC_PI_2 - line) * share.clamp(0.0, 0.99);
    let (s, c) = (sin(pitch), cos(pitch));
    let rise = flat * s / c.max(1e-4) - d[2];
    if gravity >= 0.0 || flat < 1.0 || rise < 1e-3 * flat {
        return scale(normalize(d), speed);
    }
    let v = sqrt(-gravity * flat * flat / (2.0 * c * c * rise));
    [d[0] / flat * c * v, d[1] / flat * c * v, s * v]
}

/// Launches `object` from `launcher` (script method 508, scripts.md 5). Not done: the random spin (549), and the
/// homing of class 82, whose rule is not traced.
pub fn launch(world: &mut World, launcher: Handle, object: Handle) {
    world.update_transforms();
    let Some(from) = world.position(object) else { return };
    let o = world.options(launcher).cloned().unwrap_or_default();
    let target = o.i32(opt::TARGET).filter(|&t| t >= 0).and_then(|t| world.find_sly2_id(t, Some(launcher)));
    let aim = o.vec3(opt::AIM).unwrap_or([0.0; 3]);
    let mut to = match target.and_then(|t| world.world_transform(t)) {
        Some(w) => w.transform_point(aim),
        None => aim,
    };
    let distance = length(sub(to, from));
    let lead = clamped(o.vec3(opt::LEAD).unwrap_or([0.0; 3]), distance, o.pair(opt::LEAD_CLAMP));
    if lead != 0.0
        && let Some(t) = target
    {
        to = madd(to, velocity(world, t), lead);
    }
    let shift = clamped(o.vec3(opt::SHIFT).unwrap_or([0.0; 3]), distance, o.pair(opt::SHIFT_CLAMP));
    to = madd(to, normalize(sub(to, from)), shift);
    world.set_in_world(object, true);
    world.reparent(object, None, true);
    world.set_option(object, opt::CONSTRAINT, OptionValue::Int(0));
    let p = world.options(object).cloned().unwrap_or_default();
    let class = world.class(object).unwrap_or(0);
    let speed = p.f32(opt::SPEED).filter(|&s| s > 0.0).unwrap_or(MISSILE_SPEED);
    let v = match class {
        82 => scale(world.world_transform(object).unwrap_or_default().cols[0], speed),
        81 => scale(normalize(sub(to, from)), speed),
        _ => ballistic(from, to, gravity(world, object), o.f32_or(opt::PITCH, 0.0), speed),
    };
    set_velocity(world, object, v);
    if let Some(Behavior::Sly2Thrown(t)) = world.behavior_mut(object) {
        t.thrower = Some(launcher);
    }
}

/// The vertical gravity a thrown object flies under: its own (option 35), else none for the missile family and
/// Sly 2's default for the rest.
pub fn gravity(world: &World, h: Handle) -> f32 {
    let own = world.options(h).and_then(|o| o.vec3(opt::GRAVITY)).map(|g| g[2]);
    own.unwrap_or_else(|| match world.class(h) {
        Some(80..=82) => 0.0,
        _ => crate::physics::body::SLY2_GRAVITY,
    })
}

/// Tells a machine's script about the frame's hits: script event 11 with what hit it and the contact kind.
pub fn raise_hits(cx: &mut Cx<'_>) {
    let hits: Vec<(Handle, u32)> = cx
        .world
        .notices(cx.me)
        .iter()
        .filter_map(|n| match *n {
            Notice::Attack { by, kind } => Some((by, kind)),
            Notice::Hit(by) => Some((by, super::shots::CONTACT_KIND)),
            _ => None,
        })
        .collect();
    for (by, kind) in hits {
        let args = alloc::vec![script::Value::Object(Some(by.to_script())), script::Value::Int(kind as i32)];
        cx.raise(11, args);
    }
}

/// A scripted machine (class 50): it moves at the velocity its script gives it and slides along what it meets.
/// Linear constraint 5 keeps its height [I: the RC chopper's; its script never sets a height].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Machine;

/// A machine's contact sphere. *Stand-in* [I]: its own collision parts are not used.
pub const MACHINE_RADIUS: f32 = 60.0;

impl ClassBehavior for Machine {
    fn ticks(&self) -> bool {
        true
    }

    fn update(&mut self, cx: &mut Cx<'_>) {
        raise_hits(cx);
        let mut v = velocity(cx.world, cx.me);
        if v == [0.0; 3] {
            return;
        }
        if !super::driven(cx.world, cx.me) {
            set_velocity(cx.world, cx.me, [0.0; 3]);
            return;
        }
        let constraint = cx.world.options(cx.me).and_then(|o| o.i32(opt::CONSTRAINT));
        // Fixed (the chopper's intro sets 1, and 5 when it ends).
        if constraint == Some(1) {
            set_velocity(cx.world, cx.me, [0.0; 3]);
            return;
        }
        let level = constraint == Some(5);
        if level {
            v[2] = 0.0;
        }
        let Some(mut w) = cx.world.world_transform(cx.me) else { return };
        for _ in 0..3 {
            let to = madd(w.t, v, cx.dt);
            let Some((t, mut n, _)) = sweep(cx, w.t, to, MACHINE_RADIUS, None) else {
                w.t = to;
                break;
            };
            // A machine that keeps its height is not lifted by a slope: it slides along the slope's foot.
            if level {
                n = normalize([n[0], n[1], 0.0]);
            }
            w.t = add(w.t, scale(sub(to, w.t), (t - 0.01).max(0.0)));
            let into = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
            v = madd(v, n, -into.min(0.0));
        }
        cx.world.set_world_transform(cx.me, w);
        set_velocity(cx.world, cx.me, v);
    }
}

/// The first surface a sphere meets from `from` to `to`, past the object's own parts and `skip`'s: (fraction,
/// normal, object).
pub fn sweep(cx: &Cx<'_>, from: Vec3, to: Vec3, radius: f32, skip: Option<Handle>) -> Option<(f32, Vec3, Handle)> {
    let own = |o: Handle| {
        let mut at = Some(o);
        while let Some(h) = at {
            if h == cx.me || Some(h) == skip {
                return true;
            }
            at = cx.world.parent(h);
        }
        false
    };
    let whole = length(sub(to, from));
    if whole <= 0.0 {
        return None;
    }
    let dir = scale(sub(to, from), 1.0 / whole);
    let mut done = 0.0;
    for _ in 0..8 {
        let hit = cx.collision.sweep_sphere(cx.world, madd(from, dir, done), to, radius, cx.me)?;
        let at = done + hit.t * (whole - done);
        if !own(hit.object) {
            return Some((at / whole, hit.normal, hit.object));
        }
        // Past our own surface: on from a little further.
        done = at + radius.max(10.0);
        if done >= whole {
            return None;
        }
    }
    None
}
