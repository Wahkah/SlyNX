//! Sly in the world: `engine::player` behind the game loop's [`PlayerSystem`].
//!
//! At load the player object (class 7, OID 5) becomes `World::player`; its context features are gathered from the
//! world (pipes 112, rails 113, perch points 129, handle markers 118 as hooks, hiding baskets 58, water 31), the
//! ledges from the collision world, and its animations (the segments below its proxy) go to a `PlayerAnimator` on a
//! rig of its subtree. Each game frame the controller reads the input (camera-relative), moves through the
//! collision world, and the bridge places the object, writes the rig's local transforms into the player's bones,
//! hands damage from the world to the controller, turns attacks into notices on what they reach, and reports the
//! controller's events (`World::shared.player_events`) for the game to apply to the progress.

use alloc::vec::Vec;

use formats::anim::Segment;
use formats::geometry::Affine;
use platform_api::Buttons;

use super::systems::{CollisionQueries, FrameInput, PlayerSystem, StepInfo};
use crate::anim::rig::Rig;
use crate::collision::world::Body;
use crate::collision::{Ledge, QueryFilter};
use crate::math::{add, length, scale, sub};
use crate::object::Handle;
use crate::object::class::id;
use crate::player::controller::{AttackKind, Player, PlayerEvent};
use crate::player::status::{DamageKind, Hiding as PHiding};
use crate::player::{
    Button, Feature, FeatureKind, PlayerAnimator, PlayerConstants, PlayerInput, PlayerWorld, place_ledge, world_ledges,
};
use crate::world::shared::Hiding;
use crate::world::{Notice, World};

/// The player's OID in every world (guards.md, object-stream.md 7.1).
pub const PLAYER_OID: i16 = 5;
/// An attack's effect object (player-moves.md 6, "Reach"): where it is placed in the player's frame and its shape's
/// box in its own space. The sweep's object follows the cane bone through the swing; it is taken at its placed
/// position here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectShape {
    /// Placed at, in the player's frame.
    pub at: [f32; 3],
    /// Box minimum and maximum around `at`.
    pub min: [f32; 3],
    /// See [`EffectShape::min`].
    pub max: [f32; 3],
}

/// The four effect shapes: sweep (OID 126), smash (127), rush (128), dive (441).
pub const SWEEP_SHAPE: EffectShape =
    EffectShape { at: [0.0, 0.0, -55.4], min: [-83.9, -201.2, -60.0], max: [28.8, -27.6, 40.0] };
/// See [`SWEEP_SHAPE`].
pub const SMASH_SHAPE: EffectShape =
    EffectShape { at: [4.8, 0.0, 29.8], min: [-50.0, -50.0, -1.4], max: [50.0, 50.0, 148.6] };
/// See [`SWEEP_SHAPE`].
pub const RUSH_SHAPE: EffectShape =
    EffectShape { at: [75.8, 0.0, 18.6], min: [-25.0, -87.5, -87.5], max: [25.0, 87.5, 87.5] };
/// See [`SWEEP_SHAPE`].
pub const DIVE_SHAPE: EffectShape =
    EffectShape { at: [-6.9, 0.0, -40.0], min: [-54.9, -53.6, -42.1], max: [54.9, 53.6, 42.1] };
/// How far from the player's capsule a solid still counts as touched. Stand-in [I]: the controller keeps the capsule
/// a skin away from what it stands on or runs into.
pub const CONTACT_MARGIN: f32 = 4.0;
/// Radius of a target marker (player-moves.md 6, "Aiming").
pub const TARGET_RADIUS: f32 = 25.0;

/// The effect shape and natural hit point (player's frame) and how far ahead the aim predicts, for an attack.
pub fn attack_shape(k: AttackKind) -> (EffectShape, [f32; 3], f32) {
    match k {
        AttackKind::SweepMoving | AttackKind::SweepStanding => (SWEEP_SHAPE, [175.0, 0.0, 0.0], 0.15),
        AttackKind::Rush => (RUSH_SHAPE, [250.0, 0.0, 125.0], 0.25),
        AttackKind::Smash => (SMASH_SHAPE, [125.0, 0.0, 0.0], 0.25),
        AttackKind::Dive => (DIVE_SHAPE, [0.0, 0.0, 0.0], 0.25),
    }
}

/// Whether a point (with a radius) is inside an effect shape placed by the player's frame (`pos`, `yaw`).
pub fn in_shape(s: &EffectShape, pos: [f32; 3], yaw: f32, p: [f32; 3], radius: f32) -> bool {
    let (sn, cs) = (crate::math::sin(yaw), crate::math::cos(yaw));
    let d = sub(p, pos);
    let local = [d[0] * cs + d[1] * sn - s.at[0], -d[0] * sn + d[1] * cs - s.at[1], d[2] - s.at[2]];
    (0..3).all(|k| local[k] >= s.min[k] - radius && local[k] <= s.max[k] + radius)
}

/// Options scripts set on the player (options-by-class.md 2.2).
mod opt {
    /// Translation: 1 locked.
    pub const LOCK_MOVE: u16 = 131;
    /// Touches nothing.
    pub const NO_CONTACTS: u16 = 139;
}

/// The sweep's shape follows the cane through the swing (player-moves.md 6): seen from the player, the ring its long
/// side (27.6 to 201.2 from the hand) passes through ahead. Stand-in [I]: the swing covers 100 degrees to each side,
/// and the cane is held at the height of the natural hit point.
const SWEEP_ARC: [f32; 5] = [-1.5, -0.75, 0.0, 0.75, 1.5];
const SWEEP_HALF_ANGLE: f32 = 1.75;
/// The ring's middle and half its width.
const SWEEP_RING: f32 = 114.4;
const SWEEP_RADIUS: f32 = 86.8;
/// The hand leads the cane outward through the middle of the swing: the shape of OID 126, followed through segment 251,
/// reaches 277 ahead of the player, from 15 to 115 above his feet, over these angles [D].
const SWEEP_FAR_ARC: [f32; 5] = [-0.4, -0.1, 0.2, 0.5, 0.8];
const SWEEP_FAR: f32 = 277.0;
/// The middle height of that part and half its height.
const SWEEP_FAR_HEIGHT: f32 = 65.0;
const SWEEP_FAR_RADIUS: f32 = 50.0;

/// Whether a point is in the way of a sweep.
pub fn in_sweep(pos: [f32; 3], yaw: f32, p: [f32; 3]) -> bool {
    let d = sub(p, pos);
    let away = length([d[0], d[1], 0.0]);
    let (sn, cs) = (crate::math::sin(yaw), crate::math::cos(yaw));
    let at = crate::math::atan2(d[1] * cs - d[0] * sn, d[0] * cs + d[1] * sn);
    if away <= SWEEP_FAR + TARGET_RADIUS
        && (SWEEP_FAR_ARC[0]..=SWEEP_FAR_ARC[4]).contains(&at)
        && (d[2] - SWEEP_FAR_HEIGHT).abs() <= SWEEP_FAR_RADIUS + TARGET_RADIUS
    {
        return true;
    }
    if away > SWEEP_RING + SWEEP_RADIUS + TARGET_RADIUS || d[2].abs() > SWEEP_RADIUS + TARGET_RADIUS {
        return false;
    }
    let ahead = d[0] * crate::math::cos(yaw) + d[1] * crate::math::sin(yaw);
    away <= SWEEP_RING - SWEEP_RADIUS + TARGET_RADIUS || ahead >= away * crate::math::cos(SWEEP_HALF_ANGLE)
}

/// Controller buttons (Switch layout; the bottom face button jumps like the original's Cross).
pub fn player_input(i: &FrameInput, camera_yaw: f32) -> PlayerInput {
    let b = |bits: Buttons| Button { held: i.buttons & bits.0 != 0, pressed: i.pressed & bits.0 != 0 };
    PlayerInput {
        stick: i.left,
        camera_yaw,
        jump: b(Buttons::B),
        attack: b(Buttons::Y),
        action: b(Buttons::A),
        duck: b(Buttons::ZL),
        rush: b(Buttons::ZR),
        power: b(Buttons::X),
    }
}

/// The player system.
#[derive(Default)]
pub struct SlyPlayer {
    /// The controller, once a player object exists.
    pub player: Option<Player>,
    animator: Option<PlayerAnimator>,
    rig: Rig,
    nodes: Vec<(u32, u32)>,
    root_node: Option<u32>,
    features: Vec<Feature>,
    ledges: Vec<Ledge>,
    consts: Option<PlayerConstants>,
    /// Sly 1: the solids the player touched last frame.
    touching: Vec<Handle>,
    /// What the smash under way has hit.
    smashed: Vec<Handle>,
    /// A script had him in hand last frame.
    puppet: bool,
    /// Sly 1: where the objects behind the features were when those were last gathered, and whether they were there.
    sources: Vec<(Handle, Affine, bool)>,
    /// Sly 1: the bodies behind the ledges.
    ledge_bodies: Vec<LedgeBody>,
    /// Sly 1: what the player stands on.
    ride: Option<Ride>,
}

/// A collision body's ledges.
struct LedgeBody {
    /// In its own space.
    own: Vec<Ledge>,
    /// Where it was, and whether it was there, when its ledges were last placed in the world.
    was: Affine,
    there: bool,
    /// Its first ledge in the world's list.
    first: usize,
}

/// What carries the player: an object, its transform a frame ago and the player's position then.
#[derive(Clone, Copy, Debug)]
struct Ride {
    on: Handle,
    was: Affine,
    at: [f32; 3],
}

/// How far below the player's feet the solid that carries them may be. Stand-in [I].
const RIDE_REACH: f32 = 15.0;
/// A platform that jumps further than this in a frame (a machine put into another state) leaves the player behind.
/// Stand-in [I].
const RIDE_STEP: f32 = 300.0;
/// The classes of [`SlyPlayer::feature_of`].
const FEATURE_CLASSES: [i16; 5] = [58, 112, 113, 118, 129];

impl SlyPlayer {
    /// A player system; `consts` from `PlayerConstants::from_executable` (else the spec's values).
    pub fn new(consts: Option<PlayerConstants>) -> SlyPlayer {
        SlyPlayer { consts, ..Default::default() }
    }

    /// The feature an object is for the player, where it is now.
    fn feature_of(world: &World, h: Handle) -> Option<Feature> {
        let kind = match world.class(h)? {
            112 => {
                let pts = crate::behavior::sensor::curve_points(world, h);
                match (pts.first(), pts.last()) {
                    (Some(&a), Some(&b)) if pts.len() >= 2 => {
                        let (bottom, top) = if a[2] <= b[2] { (a, b) } else { (b, a) };
                        FeatureKind::Pipe { bottom, top }
                    }
                    _ => return None,
                }
            }
            113 => {
                let points = crate::behavior::sensor::curve_points(world, h);
                if points.len() < 2 {
                    return None;
                }
                FeatureKind::Rail { points }
            }
            129 => FeatureKind::Perch { position: world.position(h).unwrap_or([0.0; 3]) },
            118 => FeatureKind::Hook { position: world.position(h).unwrap_or([0.0; 3]) },
            58 => FeatureKind::HidingPlace { position: world.position(h).unwrap_or([0.0; 3]) },
            _ => return None,
        };
        Some(Feature { id: h.index(), kind })
    }

    fn gather_features(world: &World) -> Vec<Feature> {
        world.handles().filter(|&h| world.is_active(h)).filter_map(|h| Self::feature_of(world, h)).collect()
    }

    /// Sly 1: many perches, pipes, hooks and ledges are on parts that move, or that appear later (a boss' door, what a
    /// button starts), so they are brought up to date each frame, and what the player stands on or hangs from takes
    /// them along.
    fn follow_world(&mut self, world: &World, collision: &dyn CollisionQueries) {
        let mut n = 0;
        for class in FEATURE_CLASSES {
            for &s in world.slots_of_class(class) {
                let Some(h) = world.handle(s) else { continue };
                let now = (h, world.world_transform(h).unwrap_or(Affine::IDENTITY), world.is_active(h));
                if self.sources.get(n) != Some(&now) {
                    self.features.retain(|f| f.id != h.index());
                    if now.2 {
                        self.features.extend(Self::feature_of(world, h));
                    }
                    if n < self.sources.len() {
                        self.sources[n] = now;
                    } else {
                        self.sources.push(now);
                    }
                }
                n += 1;
            }
        }
        self.sources.truncate(n);
        let Some(p) = self.player.as_mut() else { return };
        if let Some(cw) = collision.collision_world() {
            if self.ledge_bodies.len() != cw.bodies().len() {
                // Nothing to hold on to on a character: standing next to a boss that jumps would take the player along.
                // Stand-in [I].
                let character = |b: &Body| {
                    let up = core::iter::successors(world.handle(b.user), |&h| world.parent(h));
                    up.filter_map(|h| world.class(h)).any(|c| (5..=29).contains(&c))
                };
                let own = |b: &Body| {
                    if character(b) { Vec::new() } else { cw.shapes[b.shape.0 as usize].main.ledges() }
                };
                let body = |b| LedgeBody { own: own(b), was: Affine::IDENTITY, there: false, first: 0 };
                self.ledge_bodies = cw.bodies().iter().map(body).collect();
            }
            // The ledge the player hangs from: its body, and its place among the body's.
            let hanging = match p.state {
                crate::player::State::LedgeHang { ledge } => self.ledges.iter().position(|l| *l == ledge),
                _ => None,
            };
            let hanging = hanging.and_then(|i| {
                let k =
                    self.ledge_bodies.iter().position(|k| k.there && (k.first..k.first + k.own.len()).contains(&i))?;
                Some((k, i - self.ledge_bodies[k].first))
            });
            if cw.bodies().iter().zip(&self.ledge_bodies).any(|(b, k)| b.enabled != k.there) {
                self.ledges.clear();
                for (b, k) in cw.bodies().iter().zip(&mut self.ledge_bodies) {
                    (k.was, k.there, k.first) = (b.transform, b.enabled, self.ledges.len());
                    if b.enabled {
                        self.ledges.extend(k.own.iter().map(|l| place_ledge(l, &b.transform)));
                    }
                }
            } else {
                for (b, k) in cw.bodies().iter().zip(&mut self.ledge_bodies) {
                    if b.enabled && b.transform != k.was {
                        k.was = b.transform;
                        for (l, out) in k.own.iter().zip(&mut self.ledges[k.first..]) {
                            *out = place_ledge(l, &b.transform);
                        }
                    }
                }
            }
            if let (Some((k, i)), crate::player::State::LedgeHang { ledge }) = (hanging, &mut p.state) {
                let k = &self.ledge_bodies[k];
                if k.there {
                    let now = self.ledges[k.first + i];
                    p.position = add(p.position, crate::math::sub(now.ends[0], ledge.ends[0]));
                    *ledge = now;
                }
            }
        }
        if let Some(r) = self.ride.take()
            && !p.airborne()
            && let Some(now) = world.world_transform(r.on)
            && now != r.was
            && p.position == r.at
            && let Some(inv) = crate::math::affine_inverse(&r.was)
        {
            let by = crate::math::sub(now.transform_point(inv.transform_point(r.at)), r.at);
            if length(by) < RIDE_STEP {
                p.position = add(p.position, by);
                let turned = now.mul(&inv).cols[0];
                p.yaw += crate::math::atan2(turned[1], turned[0]);
            }
        }
    }

    /// Remembers what the player stands on after their step.
    fn mount(&mut self, world: &World, collision: &dyn CollisionQueries) {
        let Some(p) = self.player.as_ref().filter(|p| !p.airborne()) else { return };
        let from = [p.position[0], p.position[1], p.position[2] + RIDE_REACH];
        let filter = QueryFilter { player: true, ..QueryFilter::default() };
        self.ride = collision.collision_world().and_then(|cw| {
            let hit = cw.ray_cast(from, [0.0, 0.0, -1.0], 2.0 * RIDE_REACH, &filter)?;
            let on = collision.object_of_body(world, hit.body)?;
            Some(Ride { on, was: world.world_transform(on)?, at: p.position })
        });
    }

    fn add_water(&mut self, world: &World, collision: &dyn CollisionQueries) {
        // Sly 1: water is a closed shape, often a ring round an island, so its bounds say nothing: touching it counts
        // (`report_contacts`, `hazard::Water`).
        if world.sly1_meanings() {
            return;
        }
        let Some(cw) = collision.collision_world() else { return };
        for b in cw.bodies() {
            let Some(h) = world.handle(b.user) else { continue };
            if world.class(h) != Some(31) || !b.enabled {
                continue;
            }
            let bb = b.bounds();
            self.features.push(Feature {
                id: h.index(),
                kind: FeatureKind::Water {
                    surface: bb.max[2],
                    min: [bb.min[0], bb.min[1]],
                    max: [bb.max[0], bb.max[1]],
                },
            });
        }
    }

    /// Writes the rig's local transforms into the player's bones.
    fn write_rig(&self, world: &mut World) {
        for &(node, slot) in &self.nodes {
            if Some(node) == self.root_node {
                continue;
            }
            if let (Some(h), Some(l)) = (world.handle(slot), self.rig.local.get(node as usize)) {
                world.set_local(h, l.to_affine());
            }
        }
    }

    /// Sly 1: the solids the player's body touches learn of it (contact buttons, solid hazards, conveyors, barriers:
    /// interactables.md 1.1, 7, 8, 9), and touch events 6 and 7 mark the changes. The body is the capsule grown by
    /// [`CONTACT_MARGIN`].
    fn report_contacts(&mut self, world: &mut World, player: Handle, collision: &dyn CollisionQueries) {
        if !world.sly1_meanings() {
            return;
        }
        let Some(p) = self.player.as_ref() else { return };
        let (radius, height) = match p.state {
            crate::player::State::Ball => (p.consts.ball_radius, p.consts.ball_radius * 2.0),
            _ => (p.tun.radius, p.tun.height),
        };
        let mut found = Vec::new();
        let top = (height - radius).max(radius);
        for z in [radius, (radius + top) * 0.5, top] {
            let c = [p.position[0], p.position[1], p.position[2] + z];
            collision.overlap_sphere(world, c, radius + CONTACT_MARGIN, &mut found);
        }
        found.retain(|&h| h != player);
        for &h in &found {
            world.notify(h, Notice::Touched(player));
        }
        // A hang button learns of who hangs from the hook below it (interactables.md 1.1, kind 4).
        if let crate::player::State::Swing { id, .. } = p.state
            && let Some(button) = world.handle(id).and_then(|h| world.parent(h))
        {
            world.notify(button, Notice::Hang(player));
        }
        for (new, old, event) in
            [(&found, &self.touching, script::event::TOUCH_BEGIN), (&self.touching, &found, script::event::TOUCH_END)]
        {
            for &h in new.iter().filter(|h| !old.contains(h)) {
                world.raise(h, event, alloc::vec![script::Value::Object(Some(player.to_script()))]);
                world.raise(player, event, alloc::vec![script::Value::Object(Some(h.to_script()))]);
            }
        }
        self.touching = found;
    }

    /// Hits what an attack's effect shape holds (targets' positions, with the target-marker radius).
    fn attack_shape_hits(
        world: &mut World,
        player: Handle,
        k: AttackKind,
        pos: [f32; 3],
        yaw: f32,
        collision: &dyn CollisionQueries,
        told: &mut Vec<Handle>,
    ) {
        let (shape, _, _) = attack_shape(k);
        let reach =
            [shape.min, shape.max].iter().map(|c| length(add(*c, shape.at))).fold(0.0, f32::max) + TARGET_RADIUS;
        let reach = if world.sly1_meanings() { reach.max(SWEEP_FAR + TARGET_RADIUS) } else { reach };
        let mut near = Vec::new();
        if !collision.overlap_sphere(world, pos, reach, &mut near) {
            near = world
                .handles()
                .filter(|&h| world.position(h).is_some_and(|p| crate::behavior::dist_sq(p, pos) <= reach * reach))
                .collect();
        }
        // Sly 1: the solids the cane passes through, besides the objects whose own position it passes.
        let sly1 = world.sly1_meanings();
        let sweep = sly1 && matches!(k, AttackKind::SweepMoving | AttackKind::SweepStanding);
        let mut swept = Vec::new();
        let mut part = Vec::new();
        let mut through = |at: [f32; 3], radius: f32| {
            part.clear();
            if collision.overlap_sphere(world, at, radius, &mut part) {
                swept.extend_from_slice(&part);
            }
        };
        if sweep {
            for a in SWEEP_ARC {
                let (sn, cs) = (crate::math::sin(yaw + a), crate::math::cos(yaw + a));
                through(add(pos, [SWEEP_RING * cs, SWEEP_RING * sn, 0.0]), SWEEP_RADIUS);
            }
            for a in SWEEP_FAR_ARC {
                let (sn, cs) = (crate::math::sin(yaw + a), crate::math::cos(yaw + a));
                let out = SWEEP_FAR - SWEEP_FAR_RADIUS;
                through(add(pos, [out * cs, out * sn, SWEEP_FAR_HEIGHT]), SWEEP_FAR_RADIUS);
            }
        } else if sly1 && k == AttackKind::Smash {
            for z in [shape.min[2] + shape.max[0], shape.max[2] - shape.max[0]] {
                through(add(pos, add(shape.at, [0.0, 0.0, z])), shape.max[0]);
            }
        }
        for t in near {
            if t == player || world.parent(t) == Some(player) {
                continue;
            }
            let hit = world.position(t).is_some_and(|p| {
                if sweep { in_sweep(pos, yaw, p) } else { in_shape(&shape, pos, yaw, p, TARGET_RADIUS) }
            });
            if !hit && !swept.contains(&t) {
                continue;
            }
            // A guard is hit through its body's solids.
            let guard = core::iter::successors(sly1.then_some(t), |&h| world.parent(h))
                .find(|&h| matches!(world.behavior(h), Some(crate::behavior::Behavior::Guard(_))));
            for h in [Some(t), guard].into_iter().flatten() {
                if !told.contains(&h) {
                    told.push(h);
                    world.notify(h, Notice::Attack { by: player, kind: k as u32 });
                }
            }
        }
    }

    /// The heading to the best attack target (player-moves.md 6, "Aiming"): target markers (class 117) and characters
    /// (guards; 550 reach with a 250 bonus) within 300 of the attack's natural hit point predicted ahead, within the
    /// attack's heading range (±1.6 rad for a moving sweep, ±1 for the rush, any for a standing sweep or a smash),
    /// the closest to that point.
    fn aim(world: &World, player: Handle, k: AttackKind, pos: [f32; 3], yaw: f32, vel: [f32; 3]) -> Option<f32> {
        let (_, natural, ahead) = attack_shape(k);
        let (sn, cs) = (crate::math::sin(yaw), crate::math::cos(yaw));
        let base = add(pos, scale(vel, ahead));
        let hit = [
            base[0] + natural[0] * cs - natural[1] * sn,
            base[1] + natural[0] * sn + natural[1] * cs,
            base[2] + natural[2],
        ];
        let limit = match k {
            AttackKind::SweepMoving => Some(1.6),
            AttackKind::Rush => Some(1.0),
            _ => None,
        };
        let mut best: Option<(f32, f32)> = None;
        for h in world.handles() {
            if h == player || !world.in_world(h) {
                continue;
            }
            let character = match world.class(h) {
                Some(117) => false,
                Some(c) if crate::behavior::guard::is_guard_class(c) => true,
                _ => continue,
            };
            let Some(p) = world.position(h) else { continue };
            let d = length(sub(p, hit));
            let (reach, bonus) = if character { (550.0, 250.0) } else { (300.0, 0.0) };
            if d > reach {
                continue;
            }
            let heading = crate::math::atan2(p[1] - pos[1], p[0] - pos[0]);
            let mut off = heading - yaw;
            while off > core::f32::consts::PI {
                off -= 2.0 * core::f32::consts::PI;
            }
            while off < -core::f32::consts::PI {
                off += 2.0 * core::f32::consts::PI;
            }
            if limit.is_some_and(|l| off.abs() > l) {
                continue;
            }
            let score = d - bonus;
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, heading));
            }
        }
        best.map(|b| b.1)
    }

    fn attack(
        world: &mut World,
        player: Handle,
        at: [f32; 3],
        radius: f32,
        kind: u32,
        collision: &dyn CollisionQueries,
    ) {
        let mut hit = Vec::new();
        if !collision.overlap_sphere(world, at, radius, &mut hit) {
            let r2 = radius * radius;
            hit = world
                .handles()
                .filter(|&h| world.position(h).is_some_and(|p| crate::behavior::dist_sq(p, at) <= r2))
                .collect();
        }
        for h in hit {
            if h != player && world.parent(h) != Some(player) {
                world.notify(h, Notice::Attack { by: player, kind });
            }
        }
    }
}

impl PlayerSystem for SlyPlayer {
    fn load(&mut self, world: &mut World, collision: &dyn CollisionQueries) {
        let Some(&slot) = world.slots_of_class(id::PLAYER).iter().find(|&&s| world.oid_of_slot(s) == PLAYER_OID) else {
            return;
        };
        let Some(h) = world.handle(slot) else { return };
        world.player = Some(h);
        let w = world.world_transform(h).unwrap_or(Affine::IDENTITY);
        let yaw = crate::math::atan2(w.cols[0][1], w.cols[0][0]);
        let mut p = Player::new(w.t, yaw);
        if let Some(c) = self.consts {
            p.consts = c;
        }
        self.player = Some(p);

        // The rig: the player's proxy and everything below it.
        let rec = world.record(h).unwrap_or(0);
        let stream = &world.level.stream;
        let root = stream.records[rec as usize].parent.unwrap_or(rec);
        let range = root..stream.records[root as usize].subtree_end;
        self.rig = Rig::from_stream(stream, &world.level.bytes, root);
        self.root_node = self.rig.node_of_record(rec);
        self.nodes = world
            .handles()
            .filter(|&o| world.persist_key(o).is_some_and(|k| k >> 32 == 0))
            .filter_map(|o| {
                let r = world.record(o)?;
                if !range.contains(&r) {
                    return None;
                }
                Some((self.rig.node_of_record(r)?, o.index()))
            })
            .collect();
        let segments: Vec<(i16, Segment)> = range
            .clone()
            .filter(|&k| stream.records[k as usize].class == id::SEGMENT)
            .filter_map(|k| {
                let r = &stream.records[k as usize];
                Some((r.oid, Segment::parse(&world.level.bytes, r.offset + 6, &world.level.table).ok()?))
            })
            .collect();
        let rig = &self.rig;
        self.animator = Some(PlayerAnimator::new(segments, |oid| rig.find_oid(oid)));
        self.features = Self::gather_features(world);
        self.add_water(world, collision);
        if let Some(cw) = collision.collision_world() {
            self.ledges = world_ledges(cw);
        }
    }

    fn decide(&mut self, world: &mut World, input: &FrameInput, step: &StepInfo, collision: &dyn CollisionQueries) {
        let Some(h) = world.player.filter(|_| self.player.is_some()) else { return };
        if !world.contains(h) {
            return;
        }
        if world.sly1_meanings() {
            self.follow_world(world, collision);
        }
        let Some(p) = self.player.as_mut() else { return };
        let Some(cw) = collision.collision_world() else { return };
        let (charms, lives) = world.shared.vitals;
        p.vitals.charms = charms.clamp(0, 2) as u8;
        p.vitals.lives = lives;
        p.reward_mask = world.shared.player.rewards;
        let mut events: Vec<PlayerEvent> = Vec::new();

        // Damage dealt to the player since last frame.
        let damage = world.take_damage_events();
        let mut keep = Vec::new();
        // Sly 1: a script that locks the player in place (131) or takes his contacts away (139) has him in hand, for
        // an arrival or a dialogue: nothing hurts him meanwhile (player-moves.md 7) and he stays where he was put.
        let o = world.options(h).filter(|_| world.sly1_meanings());
        let locked = o.is_some_and(|o| o.i16(opt::LOCK_MOVE) == Some(1));
        // "Hands off": nothing hurts him while a jump guide, a clip, a script or a confrontation has his controls
        // (player-moves.md 7), nor while he plays a machine or figure instead of himself, which has its own damage.
        let hands_off = world.sly1_meanings() && {
            let s = &world.shared;
            s.player.hands_off.is_some_and(crate::behavior::sly1::jump_guide::JumpGuide::protects)
                || s.player.script_hands_off
                || (s.player.controls_locked && s.dialogue.is_some())
                || s.driving.is_some()
        };
        let puppet = locked || hands_off || o.is_some_and(|o| o.bool_or(opt::NO_CONTACTS, false));
        // What was raised while he was still held came from where he was held.
        let puppet = core::mem::replace(&mut self.puppet, puppet) || puppet;
        for d in damage {
            if puppet && (d.target.is_none() || d.target == Some(h)) {
                continue;
            }
            if d.target.is_none() || d.target == Some(h) {
                let mut out = Default::default();
                let r = p.damage(DamageKind::from_code(d.kind as i16), &mut out);
                // A guard's attack effect throws the player (guards.md 6.2).
                if let Some(v) = d.throw
                    && r == crate::player::status::DamageOutcome::CharmLost
                {
                    p.velocity = v;
                }
                let crate::player::controller::PlayerOutput { events: ev, .. } = out;
                events.extend(ev);
                if let Some(r) = d.recover_to {
                    p.position = r;
                }
            } else {
                keep.push(d);
            }
        }
        world.shared.damage = keep;

        // A script that writes the player's position or rotation moves the controller with it.
        if let Some(at) = world.shared.player.moved_to.take() {
            p.position = at;
            p.velocity = [0.0; 3];
            // Whatever held it (a pipe, a rail, a perch it was jumping at) is no longer there.
            if !matches!(p.state, crate::player::State::Hurt { .. } | crate::player::State::Dead { .. }) {
                // Put on a perch point, or a standing height above it as the guide to the roof of world 20 does, it
                // comes down on it.
                let perch = |f: &&Feature| match f.kind {
                    FeatureKind::Perch { position: p } => {
                        (p[0] - at[0]).abs() + (p[1] - at[1]).abs() < 1.0 && (0.0..80.0).contains(&(at[2] - p[2]))
                    }
                    _ => false,
                };
                let target = self.features.iter().filter(|_| world.sly1_meanings()).find(perch).map(|f| f.id);
                p.state = crate::player::State::Air { target };
            }
        }
        p.position = crate::math::add(p.position, core::mem::take(&mut world.shared.player.carried));
        if let Some(yaw) = world.shared.player.turned_to.take() {
            p.yaw = yaw;
        }
        // The pad belongs to the dials, a confrontation or the machine the player drives while one of them has it.
        let held = locked
            || world.shared.player.controls_locked
            || world.shared.player.hands_off.is_some()
            || world.shared.player.script_hands_off
            || world.shared.driving.is_some();
        let idle = FrameInput::default();
        let pin = player_input(if held { &idle } else { input }, world.shared.camera_yaw);
        let pw = PlayerWorld {
            cw,
            filter: QueryFilter { player: true, ..QueryFilter::default() },
            features: &self.features,
            ledges: &self.ledges,
            in_shadow: false,
            in_cover: false,
        };
        let place = (p.position, p.yaw);
        let out = p.update(step.game_dt, &pin, &pw);
        if locked {
            (p.position, p.yaw) = place;
            p.velocity = [0.0; 3];
        }
        events.extend(out.events.iter().copied());

        // Place the object and animate.
        let rot = crate::math::axis_angle([0.0, 0.0, p.yaw]);
        let base = Affine { cols: rot, t: p.position };
        world.set_world_transform(h, base);
        if let (Some(anim), Some(req)) = (self.animator.as_mut(), out.anim) {
            anim.update(&req, out.restart_anim, step.game_dt, &mut self.rig);
            self.rig.update_world(&base);
        }

        // What other objects need to know.
        let hiding = match p.hiding(false) {
            PHiding::None => Hiding::None,
            PHiding::Flattened { detectable, .. } => Hiding::Wall { detectable },
            PHiding::Ducking { detectable, .. } => Hiding::Cover { detectable },
            PHiding::InHidingPlace { still } => {
                if still {
                    Hiding::Basket
                } else {
                    Hiding::None
                }
            }
            PHiding::Fourth => Hiding::Casual,
        };
        let s = &mut world.shared.player;
        s.hiding = hiding;
        s.airborne = p.airborne();
        s.dead = matches!(p.state, crate::player::State::Dead { .. });
        s.velocity = p.velocity;
        s.base = Some(p.position);
        s.invulnerable = p.flash > 0.0;
        world.shared.time_scale = out.time_scale;
        let yaw = p.yaw;
        let pos = p.position;
        let vel = p.velocity;
        let smashing = p.state == crate::player::State::Smash;
        self.report_contacts(world, h, collision);
        if world.sly1_meanings() {
            self.mount(world, collision);
        }
        // Sly 1: a smash's effect object is out from its start, so it also hits what the player falls past
        // (player-moves.md 6), each once.
        if world.sly1_meanings() && smashing {
            let mut told = core::mem::take(&mut self.smashed);
            Self::attack_shape_hits(world, h, AttackKind::Smash, pos, yaw, collision, &mut told);
            self.smashed = told;
        } else if !events.iter().any(|e| matches!(e, PlayerEvent::SmashLanded { .. })) {
            self.smashed.clear();
        }
        for e in &events {
            match *e {
                PlayerEvent::Attack(k @ (AttackKind::SweepMoving | AttackKind::SweepStanding | AttackKind::Rush)) => {
                    // Aiming: turn toward the best target first, then hit what the effect shape holds.
                    let yaw = Self::aim(world, h, k, pos, yaw, vel).unwrap_or(yaw);
                    if let Some(p) = self.player.as_mut() {
                        p.yaw = yaw;
                    }
                    Self::attack_shape_hits(world, h, k, pos, yaw, collision, &mut Vec::new());
                }
                PlayerEvent::SmashLanded { position, .. } => {
                    let mut told = core::mem::take(&mut self.smashed);
                    Self::attack_shape_hits(world, h, AttackKind::Smash, position, yaw, collision, &mut told);
                }
                PlayerEvent::DiveLanded { position, affect_radius, .. } => {
                    Self::attack(world, h, position, affect_radius, AttackKind::Dive as u32, collision)
                }
                PlayerEvent::HidingEntered(id) => world.shared.basket = world.handle(id),
                PlayerEvent::HidingLeft(_) => world.shared.basket = None,
                _ => {}
            }
        }
        world.shared.player_events.extend(events);
    }

    fn place(&mut self, world: &mut World, transform: Affine) {
        if let (Some(p), Some(h)) = (self.player.as_mut(), world.player) {
            p.respawn(transform.t, crate::math::atan2(transform.cols[0][1], transform.cols[0][0]));
            world.set_world_transform(h, transform);
        }
    }

    fn after_physics(&mut self, world: &mut World, _step: &StepInfo, _collision: &dyn CollisionQueries) {
        self.write_rig(world);
    }
}
