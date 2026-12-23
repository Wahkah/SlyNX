//! The gang in a Sly 2 world: `engine::gang` (Sly, Murray and Bentley) behind the game loop's [`PlayerSystem`].
//!
//! - **Collision** ([`collision_from_world`]): every active solid's collision parts (`formats-sly2`'s
//!   `Solid::collision`: mesh and tree) as fixed bodies at the solid's world transform, the characters' own solids
//!   left out. A world without any falls back to its drawn geometry ([`collision_from_scene`]).
//! - **Characters.** The three character records (classes 53 Sly, 54 Murray, 55 Bentley) are world objects; the gang
//!   starts beside Sly's drawn position (Murray and Bentley are stored parked away from the play area), drops to the
//!   floor, and each frame writes every member's position and heading into its object. `World::player` is the
//!   current member's object, so the follow camera follows whoever is played.
//! - **Input**: the pad as the gang's buttons (B jump, A interact, Y attack, X triangle, ZR run, L / ZL / R the
//!   gadget slots, right stick click the binocucom), camera-relative.
//! - **Switching** (characters.md 8): the game offers it at the safe house and per job task, which do not exist
//!   here yet; until they do, the d-pad switches (left Sly, up Murray, right Bentley). Hand-offs inside the gang
//!   (Bentley landing after a toss) change the player as `Gang::update` decides.
//!
//! - **Guards** (`engine::behavior::sly2`): every guard within [`TARGET_RANGE`] that is not knocked out is a target
//!   for the gang (robbable when it has something in its pocket). The gang's attacks become `Notice::Attack` on the
//!   guards they reach (a punch or crossbow swing on its target; an air attack, a flop landing or a dart around the
//!   point), a pickpocket `Notice::Pickpocket`; the guards' attacks on the player (`World::hurt_player`) become hits
//!   on the played character (the guards' strikes come as `World::shared.gang_hits` with their contact kind and value,
//!   guards.md 6.3; other damage as [`GUARD_HIT`]).
//!
//! The characters are not drawn: the Sly 2 scene build leaves skinned meshes out.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use engine::behavior::{Behavior, sly2_treasure, sly2_world};
use engine::collision::world::{CollisionWorld, QueryFilter, Shape};
use engine::collision::{BodyId, TriMesh};
use engine::game::systems::{CollisionQueries, FrameInput, PlayerSystem, StepInfo};
use engine::gang::{
    Character, Entry, Gang, GangEvent, GangInput, GangWorld, Hit, Purse, Shared, Target, TargetKind, Who, button,
};
use engine::object::{Handle, OptionValue};
use engine::world::Notice;
use engine::world::World;
use formats::collision::{CollisionMesh, CollisionTree, CollisionTriangle};
use formats::geometry::Affine;
use formats::scene::Scene;
use platform_api::Buttons;

/// Classes of the three characters' records.
pub const CHARACTER_CLASSES: [(Who, i16); 3] = [(Who::Sly, 53), (Who::Murray, 54), (Who::Bentley, 55)];

/// Where Murray and Bentley start beside Sly (y offsets), and how high above the drawn position everyone drops from.
const START_OFFSETS: [f32; 3] = [0.0, 120.0, -120.0];
const DROP_HEIGHT: f32 = 50.0;

/// Guards farther than this from the played character are not offered to the gang as targets.
pub const TARGET_RANGE: f32 = 3000.0;
/// Reach around an air attack, a dart's end and a flop landing. *Placeholder*: characters.md gives no radii.
pub const AREA_REACH: f32 = 250.0;
/// How near a thrown Bentley passes a reactive prop to hit it. *Stand-in* for the collision of his body against the
/// prop's.
pub const TOSS_HIT_REACH: f32 = 200.0;
/// Reactive props (interactables.md 3).
const PROP_CLASS: i16 = 98;
/// A guard attack on the gang. *Placeholder*: guards.md 11 leaves the damage open.
pub const GUARD_HIT: f32 = 1.0;

/// How close the played character must come to spilled coins to collect them. *Placeholder* until the coins are
/// launched as pickups (`gang::pocket::give`).
pub const COLLECT_REACH: f32 = 150.0;

impl GangPlayer {
    /// The barrel the played character is in goes with him (interactables.md 5), and guards don't see him while he
    /// stands still in it. Circle again gets him out; so does the barrel being knocked over or taken away. *Stand-in*:
    /// he moves as he walks (the barrel's own movement and its jumps in and out are not played), and leaves it where
    /// he stands.
    fn step_barrel(&mut self, world: &mut World, me: Handle) {
        use engine::world::shared::Hiding;
        let Some((h, was)) = self.barrel else { return };
        let inside = matches!(world.behavior(h), Some(Behavior::Sly2Barrel(b)) if b.holder == Some(me));
        let Some(p) = world.position(me).filter(|_| inside && world.is_active(h)) else {
            self.barrel = None;
            world.shared.player.hiding = Hiding::None;
            return;
        };
        let mut to = world.world_transform(h).unwrap_or(Affine::IDENTITY);
        to.t = p;
        world.set_world_transform(h, to);
        let still = dist(p, was) < 1.0;
        world.shared.player.hiding = if still { Hiding::Basket } else { Hiding::None };
        self.barrel = Some((h, p));
    }
}

/// Crawl spaces (interactables.md 9), their script events (crawl started, ended) and task events (26, 27).
const CRAWL_CLASS: i16 = 27;
const CRAWL_START: u32 = 5;
const CRAWL_END: u32 = 6;
const CRAWL_START_TASK: u32 = 26;
const CRAWL_END_TASK: u32 = 27;
/// Where the cover test starts above the feet, and how far up a surface covers the crawler. *Placeholders*: the
/// crawl's clearance is not given.
const CRAWL_HEAD: f32 = 30.0;
const CRAWL_COVER: f32 = 150.0;

/// How long a character flashes after a hit, taking no further damage (characters.md 2).
const FLASH_TIME: f32 = 2.0;

/// Guards and creatures: class 56 and its derived classes (object-stream.md 3.1).
const ACTOR_CLASS: i32 = 56;

/// Interaction spots and the option naming the sequence they start (options-by-class.md 2.3).
pub const SPOT_CLASS: i16 = 35;
/// See [`SPOT_CLASS`].
pub const SPOT_SEQUENCE: u16 = 1070;

/// The pad as the gang's buttons.
pub fn gang_buttons(bits: u32) -> u32 {
    let map = [
        (Buttons::B, button::CROSS),
        (Buttons::A, button::CIRCLE),
        (Buttons::Y, button::SQUARE),
        (Buttons::X, button::TRIANGLE),
        (Buttons::ZR, button::R1),
        (Buttons::RSTICK, button::R3),
        (Buttons::L, button::L1),
        (Buttons::ZL, button::L2),
        (Buttons::R, button::R2),
    ];
    map.iter().filter(|(b, _)| bits & b.0 != 0).fold(0, |acc, (_, g)| acc | g)
}

/// The collision world of a Sly 2 world: each active solid's collision parts at its world transform, except the
/// characters' (classes 53 to 55 and what hangs below them). Returns `None` when the world has none.
pub fn collision_from_world(world: &World) -> Option<CollisionWorld> {
    collision_of(world, false)
}

/// [`collision_from_world`] for the physics system: the solids that are not in the world yet have their bodies too,
/// turned off until the object is added (the physics system turns bodies on and off with their objects).
pub fn physics_collision_from_world(world: &World) -> Option<CollisionWorld> {
    collision_of(world, true)
}

fn collision_of(world: &World, inactive: bool) -> Option<CollisionWorld> {
    let mut cw = CollisionWorld::new();
    let mut shapes = BTreeMap::new();
    let mut bodies = 0;
    for h in world.handles() {
        let active = world.flags(h) & engine::object::flags::ACTIVE != 0;
        if !active && !inactive {
            continue;
        }
        // Not the characters' bodies, nor the guards' and creatures' (class 56 and derived): they move, and fixed
        // bodies left where they were loaded are floors and walls that are not there (a rat's at its post).
        let mut a = Some(h);
        let mut held = false;
        while let Some(x) = a {
            held |= world.class(x).is_some_and(|c| {
                CHARACTER_CLASSES.iter().any(|k| k.1 == c) || engine::world::sly2::is_a(c, ACTOR_CLASS)
            });
            a = world.parent(x);
        }
        let Some(r) = world.sly2_record(h) else { continue };
        let formats_sly2::stream::Body::Solid(s) = &r.body else { continue };
        if held || s.collision.is_empty() {
            continue;
        }
        // Water's parts are sensors; barriers only stop what their lists say (interactables.md 6, 7).
        match world.class(h) {
            Some(89) => continue,
            Some(86) if !engine::behavior::sly2_world::barrier_blocks_characters(world, h) => continue,
            _ => {}
        }
        let Some(at) = world.world_transform(h) else { continue };
        for (k, part) in s.collision.iter().enumerate() {
            let shape = *shapes.entry((r.header_offset, k)).or_insert_with(|| {
                // Gang hook: each stored surface is a convex polygon, not only its three corners (the floor holes
                // a character fell through; formats_sly2::collision::with_polygons).
                let mesh = formats_sly2::collision::with_polygons(&part.mesh);
                cw.add_shape(Shape { main: TriMesh::new(&mesh, &part.tree), camera: None })
            });
            let b = cw.add_body(shape, at, 0, h.index(), true);
            if !active {
                cw.set_enabled(b, false);
            }
            bodies += 1;
        }
    }
    if bodies == 0 {
        return None;
    }
    cw.rebuild();
    Some(cw)
}

/// The world's drawn geometry as a collision world (the fallback for worlds without collision parts), leaving out the draws of
/// records inside `exclude` (byte ranges of the characters' records). Also returns where each excluded range was
/// first drawn.
pub fn collision_from_scene(scene: &Scene, exclude: &[(u32, u32)]) -> (CollisionWorld, Vec<(usize, [f32; 3])>) {
    let mut cw = CollisionWorld::new();
    let mut shapes = BTreeMap::new();
    let mut found: Vec<(usize, [f32; 3])> = Vec::new();
    for inst in &scene.instances {
        if let Some(k) = exclude.iter().position(|&(a, b)| inst.record >= a && inst.record < b) {
            if !found.iter().any(|f| f.0 == k) {
                found.push((k, inst.transform.t));
            }
            continue;
        }
        let shape = *shapes.entry(inst.mesh).or_insert_with(|| {
            let m = &scene.meshes[inst.mesh as usize];
            let mut positions: Vec<[f32; 3]> = Vec::new();
            let mut triangles = Vec::new();
            for sm in &scene.submeshes[m.submeshes.start as usize..m.submeshes.end as usize] {
                // Shadow hulls and projected volumes (shader kinds 2 and 3, rendering.md 3.4 and 3.5) are not solid.
                let kind = scene.materials.get(sm.material as usize).map(|m| m.kind);
                if positions.len() + sm.vertex_count as usize > 65_000 || matches!(kind, Some(2 | 3)) {
                    continue;
                }
                let base = positions.len() as u32;
                positions.extend(
                    scene.vertices[sm.base_vertex as usize..(sm.base_vertex + sm.vertex_count) as usize]
                        .iter()
                        .map(|v| v.position),
                );
                let idx = &scene.indices[sm.first_index as usize..(sm.first_index + sm.index_count) as usize];
                for tri in idx.as_chunks::<3>().0 {
                    let corners = tri.map(|c| (base + c as u32) as u16);
                    let p = corners.map(|c| positions[c as usize]);
                    let center = [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
                    let radius = p.iter().map(|q| dist(*q, center)).fold(0.0, f32::max);
                    triangles.push(CollisionTriangle { corners, radius, center, first_edge: 0, edge_count: 0 });
                }
            }
            if triangles.is_empty() {
                return None;
            }
            let radius = positions.iter().map(|p| dist(*p, [0.0; 3])).fold(0.0, f32::max);
            let mesh = CollisionMesh { radius, positions, triangles, edges: Vec::new() };
            Some(cw.add_shape(Shape { main: TriMesh::new(&mesh, &CollisionTree::default()), camera: None }))
        });
        if let Some(shape) = shape {
            cw.add_body(shape, inst.transform, 0, u32::MAX, true);
        }
    }
    cw.rebuild();
    (cw, found)
}

/// Contact kind `0x8000` (the pop-up cobra and tentacle, characters.md 2.2): knocked back exactly as `0x200`.
pub const KNOCK_POPUP: u32 = 0x8000;
/// Knock-back (`0x200`).
pub const KNOCK: u32 = 0x200;
/// The speed of a knock-back away from its sender. *Placeholder*: the game uses the sender's own motion, which the
/// guards (moved without their clips' root motion) do not have yet.
pub const KNOCK_SPEED: f32 = 600.0;
/// A walking sender's knock-back boost (characters.md 2.2): times 1 + 0.25, at most 1,200, at least 700 up.
pub const KNOCK_BOOST: (f32, f32, f32) = (1.25, 1200.0, 700.0);

/// The kind bits the gang's hit rules see: `0x8000` is a knock-back.
pub fn hit_kind(kind: u32) -> u32 {
    if kind & KNOCK_POPUP != 0 { kind | KNOCK } else { kind }
}

/// The knock-back vector of a hit from `from` on a character at `to` (characters.md 2.2): away from the sender,
/// boosted as a walking sender's; no vector for other kinds.
pub fn knock_vector(from: [f32; 3], to: [f32; 3], kind: u32) -> [f32; 3] {
    if kind & (KNOCK | KNOCK_POPUP) == 0 {
        return [0.0; 3];
    }
    let d = [to[0] - from[0], to[1] - from[1], 0.0];
    let l = engine::math::length(d);
    let away = if l > 1e-3 { [d[0] / l, d[1] / l, 0.0] } else { [1.0, 0.0, 0.0] };
    let (gain, max, up) = KNOCK_BOOST;
    let mut v = [away[0] * KNOCK_SPEED * gain, away[1] * KNOCK_SPEED * gain, 0.0];
    let s = engine::math::length(v);
    if s > max {
        v = [v[0] * max / s, v[1] * max / s, 0.0];
    }
    v[2] = v[2].max(up);
    v
}

/// Changes a guard's or creature's behaviour; false when `h` is none.
fn set_guard(world: &mut World, h: Handle, f: impl FnOnce(&mut engine::behavior::sly2::Sly2Guard)) -> bool {
    match world.behavior_mut(h) {
        Some(Behavior::Sly2Guard(g)) => {
            f(g);
            true
        }
        _ => false,
    }
}

/// How high above Murray's base a carried guard rides. *Placeholder*: the carry attaches it to his hands.
const CARRY_HEIGHT: f32 = 200.0;
/// A dropped load's velocity in Murray's frame, 400 backward and 600 up (characters.md 4.6).
const DROP_BACK: f32 = 400.0;
const DROP_UP: f32 = 600.0;

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    engine::math::length(d)
}

/// The gang as the world's player.
pub struct GangPlayer {
    /// The gang, once loaded.
    pub gang: Option<Gang>,
    shared: Option<Shared>,
    collision: CollisionWorld,
    /// Sly's drawn position.
    start: Option<[f32; 3]>,
    /// Each member's world object.
    handles: [Option<Handle>; 3],
    /// Coins and loot collected (pickpocketed entries, coins spilled by knocked-out guards).
    pub purse: Purse,
    /// The safe house was the current player last frame.
    in_safe_house: bool,
    /// Sly 2 pose hook: the characters' clips by state (`engine::anim::sly2_gang`).
    pub clips: engine::anim::sly2_gang::GangClips,
    /// The guard or creature Murray carries (characters.md 4.6).
    carried: Option<Handle>,
    /// The crawl space the played character crawls in, and whether it has been covered by it yet
    /// (interactables.md 9).
    crawl: Option<(Handle, bool)>,
    /// The hiding barrel the played character is in, and where he was a frame ago.
    barrel: Option<(Handle, [f32; 3])>,
    /// Seconds each member still flashes after a hit, taking no further damage (characters.md 2), by member.
    flashing: [f32; 3],
    /// The health last written to each member's option 727: another value there was set by a script.
    health_shown: [f32; 3],
    /// The props a thrown Bentley has hit in his current flight.
    toss_hits: Vec<Handle>,
    /// The object the played character rides (script ID 710), where it was last frame, and its collision bodies.
    ride: Option<Ride>,
}

/// How far above and below a rider's feet the ground is looked for. *Stand-in* [I]: the spec gives no distance.
const RIDE_PROBE: f32 = 40.0;

/// See [`GangPlayer::ride`].
struct Ride {
    support: Handle,
    last: Affine,
    bodies: Vec<(BodyId, Handle)>,
}

/// Puts the gang character of class `class` at `to`, at rest and facing its heading (a sequence's command 647; nothing
/// for other classes). Its object is written back by the gang's next update.
pub fn put_member(gang: &mut engine::gang::Gang, class: i16, to: Affine) {
    let Some(who) = CHARACTER_CLASSES.iter().find(|k| k.1 == class).map(|k| k.0) else { return };
    if who == Who::Bentley {
        gang.release_bentley();
    }
    if let Some(c) = gang.get_mut(who) {
        c.place_at(to.t, engine::math::atan2(to.cols[0][1], to.cols[0][0]));
    }
}

/// A character's most and current health (script IDs 380 and 381 on classes 52 to 54).
const MAX_HEALTH: u16 = 726;
const HEALTH: u16 = 727;

impl GangPlayer {
    /// The gang with the executable's shared values, moving through `collision`, starting near `start`.
    pub fn new(shared: Option<Shared>, collision: CollisionWorld, start: Option<[f32; 3]>) -> GangPlayer {
        GangPlayer {
            gang: None,
            shared,
            collision,
            start,
            handles: [None; 3],
            purse: Purse::default(),
            in_safe_house: false,
            clips: Default::default(), // Sly 2 pose hook
            carried: None,
            flashing: [0.0; 3],
            crawl: None,
            barrel: None,
            health_shown: [0.0; 3],
            toss_hits: Vec::new(),
            ride: None,
        }
    }

    /// Carries the played character along with the object its script gave it to stand on (script ID 710,
    /// vehicles-and-minigames.md 5.2: an elephant), and keeps that object's collision parts solid where they are now.
    /// The gang's other collision stays as it was loaded: standing on any other moving solid is not done.
    fn ride(&mut self, world: &mut World) {
        world.update_transforms();
        let who = self.gang.as_ref().map(|g| g.player);
        let me = who.and_then(|w| self.handles[w.index()]).and_then(|h| world.slot(h));
        let support = me
            .and_then(|slot| world.sly2.as_deref()?.supports.get(&slot).copied())
            .filter(|&s| world.contains(s) && world.in_world(s));
        if self.ride.as_ref().map(|r| r.support) != support {
            for (b, _) in self.ride.take().map(|r| r.bodies).unwrap_or_default() {
                self.collision.set_enabled(b, false);
            }
            if let Some(support) = support {
                let below = |mut h: Handle| loop {
                    if h == support {
                        return true;
                    }
                    match world.parent(h) {
                        Some(p) => h = p,
                        None => return false,
                    }
                };
                let bodies = self.collision.bodies().iter().enumerate().filter_map(|(i, b)| {
                    let h = world.handle(b.user)?;
                    below(h).then_some((BodyId(i as u32), h))
                });
                let bodies: Vec<_> = bodies.collect();
                let last = world.world_transform(support).unwrap_or_default();
                self.ride = Some(Ride { support, last, bodies });
            }
        }
        // Standing on anything else ends it, whether the script takes it back or not: an elephant's last jewel takes
        // its back, and the volume that would, out of the world (sequence 106776) [I].
        let c = who.and_then(|w| self.gang.as_ref()?.get(w));
        if let (Some(r), Some(c), Some(me)) = (self.ride.as_ref(), c, me)
            && c.grounded
        {
            let p = c.position;
            let from = [p[0], p[1], p[2] + RIDE_PROBE];
            let under = self.collision.ray_cast(from, [0.0, 0.0, -1.0], 2.0 * RIDE_PROBE, &QueryFilter::default());
            if under.is_some_and(|hit| !r.bodies.iter().any(|b| b.0 == hit.body)) {
                if let Some(l) = world.sly2.as_deref_mut() {
                    l.supports.remove(&me);
                }
                self.ride = None;
            }
        }
        let Some(r) = self.ride.as_mut() else { return };
        let now = world.world_transform(r.support).unwrap_or(r.last);
        if now != r.last
            && let Some(back) = engine::math::affine_inverse(&r.last)
            && let Some(c) = who.and_then(|w| self.gang.as_mut()?.get_mut(w))
        {
            let turn = now.mul(&back);
            c.position = turn.transform_point(c.position);
            c.yaw += engine::math::atan2(turn.cols[0][1], turn.cols[0][0]);
        }
        r.last = now;
        for &(b, h) in &r.bodies {
            self.collision.set_enabled(b, world.in_world(h));
            if let Some(t) = world.world_transform(h) {
                self.collision.set_transform_deferred(b, t);
            }
        }
        self.collision.refit();
    }

    /// The current member.
    pub fn current(&self) -> Option<Who> {
        self.gang.as_ref().map(|g| g.player)
    }

    /// Takes over the health scripts have set (option 727, script ID 381: jobs refill Bentley and Murray).
    fn read_health(&mut self, world: &World) {
        let Some(g) = self.gang.as_mut() else { return };
        for c in &mut g.members {
            let i = c.who.index();
            let set = self.handles[i].and_then(|h| world.options(h)).and_then(|o| o.f32(HEALTH));
            if let Some(v) = set.filter(|&v| v != self.health_shown[i]) {
                c.health.value = v.clamp(0.0, c.health.capacity);
            }
        }
    }

    fn write_back(&mut self, world: &mut World) {
        let Some(g) = self.gang.as_ref() else { return };
        for c in &g.members {
            let Some(h) = self.handles[c.who.index()] else { continue };
            let (s, co) = (engine::math::sin(c.yaw), engine::math::cos(c.yaw));
            let t = Affine { cols: [[co, s, 0.0], [-s, co, 0.0], [0.0, 0.0, 1.0]], t: c.position };
            world.set_world_transform(h, t);
            // The health scripts ask for (missions: "if he is alive").
            if let Some(o) = world.options_mut(h) {
                o.set(MAX_HEALTH, OptionValue::Float(c.health.capacity));
                o.set(HEALTH, OptionValue::Float(c.health.value));
                self.health_shown[c.who.index()] = c.health.value;
            }
            // Gang hook: the canes and the throw marker by the character's state (characters.md 9.3.1).
            let hiding = c.who == g.player && world.shared.player.hiding != engine::world::shared::Hiding::None;
            engine::gang::parts::update(world, h, c, hiding);
        }
        world.player = self.handles[g.player.index()];
        // Sly 2 hook (HUD): the current character's vitals.
        if let (Some(l), Some(c)) = (world.sly2.as_deref_mut(), g.members.iter().find(|c| c.who == g.player)) {
            l.hud.who = Some(g.player.index() as u8);
            l.hud.health = (c.health.value, c.health.capacity);
            l.hud.power = (c.power.max > 0.0).then_some((c.power.value, c.power.max));
        }
    }
}

impl PlayerSystem for GangPlayer {
    fn gang_mut(&mut self) -> Option<&mut Gang> {
        self.gang.as_mut() // Sly 2 hook (menus).
    }

    fn gang(&self) -> Option<&Gang> {
        self.gang.as_ref()
    }

    fn load(&mut self, world: &mut World, _collision: &dyn CollisionQueries) {
        let Some(shared) = self.shared.take() else { return };
        for (who, class) in CHARACTER_CLASSES {
            self.handles[who.index()] = world.slots_of_class(class).first().and_then(|&s| world.handle(s));
        }
        let start = self.start.or_else(|| self.handles[0].and_then(|h| world.position(h)));
        let Some(p0) = start else { return };
        let members = CHARACTER_CLASSES
            .iter()
            .filter(|(who, _)| self.handles[who.index()].is_some())
            .map(|&(who, _)| {
                let mut c = Character::new(who, [p0[0], p0[1] + START_OFFSETS[who.index()], p0[2] + DROP_HEIGHT], 0.0);
                c.leave_ground();
                c
            })
            .collect::<Vec<_>>();
        if members.is_empty() {
            return;
        }
        let mut gang = Gang::new(members, shared);
        if gang.get(Who::Sly).is_some() {
            gang.player = Who::Sly;
        }
        self.gang = Some(gang);
        self.write_back(world);
    }

    fn decide(&mut self, world: &mut World, input: &FrameInput, step: &StepInfo, _collision: &dyn CollisionQueries) {
        // Vehicles hook: while the player drives a machine the gang gets an idle pad.
        let idle = FrameInput::default();
        let input = if world.shared.driving.is_some() { &idle } else { input };
        self.read_health(world);
        self.ride(world);
        let ridden = self.ride.as_ref().map(|r| r.support);
        let Some(gang) = self.gang.as_mut() else { return };
        for (b, who) in [(Buttons::LEFT, Who::Sly), (Buttons::UP, Who::Murray), (Buttons::RIGHT, Who::Bentley)] {
            if input.pressed & b.0 != 0 {
                gang.switch_to(who);
            }
        }
        let gi = GangInput {
            // Gang hook: the binocucom's view takes the left stick.
            stick: if engine::gang::binocucom_on(world) { [0.0; 2] } else { input.left },
            camera_yaw: world.shared.camera_yaw,
            held: gang_buttons(input.buttons),
            pressed: gang_buttons(input.pressed),
            camera_eye: world.shared.camera_eye,
            camera_forward: {
                let (s, c) = (engine::math::sin(world.shared.camera_yaw), engine::math::cos(world.shared.camera_yaw));
                [c, s, 0.0]
            },
            // Gang hook: the gang's stick reader fills the deflection (`player::stick`).
            deflection: 0.0,
        };
        // Guards as targets.
        let at = gang.current().map_or([0.0; 3], |c| c.position);
        let mut targets: Vec<Target> = Vec::new();
        for h in world.handles() {
            let Some(Behavior::Sly2Guard(g)) = world.behavior(h) else { continue };
            if g.knocked_out() {
                continue;
            }
            let Some(p) = world.position(h) else { continue };
            if dist(p, at) > TARGET_RANGE {
                continue;
            }
            targets.push(Target {
                id: h.index(),
                position: p,
                yaw: g.yaw,
                kind: TargetKind::Guard { robbable: !g.pocket.entries.is_empty(), launched: false },
            });
        }
        // Reactive props (class 98) with events left: an attack contact is a hit (interactables.md 3.2; the cellar's
        // vent panel, missions.md 4.3).
        for h in world.handles() {
            let Some(Behavior::Sly2Prop(p)) = world.behavior(h) else { continue };
            // What the character rides can still be struck: an elephant's headdress goes on counting hits past its
            // last event (vehicles-and-minigames.md 5.2).
            let on_ridden = ridden.is_some_and(|r| world.parent(h) == Some(r));
            if (p.done() && !on_ridden) || !world.in_world(h) {
                continue;
            }
            let Some(p) = world.position(h).filter(|&p| dist(p, at) <= TARGET_RANGE) else { continue };
            let kind = TargetKind::Object { liftable: false, attackable: true };
            targets.push(Target { id: h.index(), position: p, yaw: 0.0, kind });
        }
        // Interaction spots (class 35) that start a sequence (option 1070).
        for &s in world.slots_of_class(SPOT_CLASS) {
            let Some(h) = world.handle(s).filter(|&h| world.in_world(h)) else { continue };
            if world.options(h).and_then(|o| o.i32(SPOT_SEQUENCE)).is_none() {
                continue;
            }
            let Some(p) = world.position(h).filter(|&p| dist(p, at) <= TARGET_RANGE) else { continue };
            targets.push(Target { id: h.index(), position: p, yaw: 0.0, kind: TargetKind::Interactable });
        }
        // Treasure stands (class 37) with something to put down or take (`behavior::sly2_treasure`).
        if let Some(me) = world.player {
            for &s in world.slots_of_class(sly2_treasure::STAND_CLASS) {
                let Some(h) = world.handle(s).filter(|&h| sly2_treasure::offered(world, h, me)) else { continue };
                let Some(p) = world.position(h).filter(|&p| dist(p, at) <= TARGET_RANGE) else { continue };
                targets.push(Target { id: h.index(), position: p, yaw: 0.0, kind: TargetKind::Interactable });
            }
        }
        // Hiding barrels (class 88, interactables.md 5): Circle near one gets in.
        for &s in world.slots_of_class(sly2_world::BARREL_CLASS) {
            let Some(h) = world.handle(s).filter(|&h| world.is_active(h)) else { continue };
            let Some(p) = world.position(h).filter(|&p| dist(p, at) <= TARGET_RANGE) else { continue };
            targets.push(Target { id: h.index(), position: p, yaw: 0.0, kind: TargetKind::Interactable });
        }
        // Crawl spaces (class 27 and derived, interactables.md 9): Circle near one starts the crawl.
        for &s in world.slots_of_class(CRAWL_CLASS) {
            let Some(h) = world.handle(s).filter(|&h| world.in_world(h)) else { continue };
            let Some(p) = world.position(h).filter(|&p| dist(p, at) <= TARGET_RANGE) else { continue };
            targets.push(Target { id: h.index(), position: p, yaw: 0.0, kind: TargetKind::Interactable });
        }
        // Gang hook: hooks Sly can swing on (class 40), as targets.
        for &s in world.slots_of_class(engine::gang::parts::HOOK_CLASS) {
            let Some(h) = world.handle(s).filter(|&h| world.in_world(h)) else { continue };
            let Some(p) = world.position(h).filter(|&p| dist(p, at) <= TARGET_RANGE) else { continue };
            targets.push(Target { id: h.index(), position: p, yaw: 0.0, kind: TargetKind::Hook });
        }
        let gw = GangWorld {
            cw: &self.collision,
            filter: QueryFilter::default(),
            targets: &targets,
            help: 0.0,
            safehouse: world.shared.safe_house,
            // No pooled items are limited yet (gadget pools are not tracked in the world).
            pools: &[],
        };
        // The guards' attacks on the player.
        let player = world.player;
        let mut hurt = Vec::new();
        for d in world.take_damage_events() {
            if d.target.is_some() && d.target == player {
                hurt.push(d);
            } else {
                world.shared.damage.push(d);
            }
        }
        let mut events = Vec::new();
        // Who was hit: a hit makes the character drop the treasure he carries (pickpocket-and-pickups.md 7).
        let mut struck = Vec::new();
        let world_hits = core::mem::take(&mut world.shared.gang_hits);
        if let Some(who) = self.gang.as_ref().map(|g| g.player) {
            let gang = self.gang.as_mut().unwrap();
            let consts = gang.shared.consts;
            // After a hit a character flashes for 2 s and takes no further damage (characters.md 2).
            for f in &mut self.flashing {
                *f = (*f - step.game_dt).max(0.0);
            }
            let flashing = &mut self.flashing;
            for d in hurt {
                let source = world.position(d.source).unwrap_or(at);
                let h = Hit { amount: GUARD_HIT, kind: 0, source, source_yaw: 0.0, vector: [0.0; 3], shrunk: false };
                if flashing[who.index()] <= 0.0
                    && let Some(c) = gang.get_mut(who)
                {
                    c.hit(&consts, &h, &gw, &mut events);
                    flashing[who.index()] = FLASH_TIME;
                    struck.extend(player);
                }
            }
            // Hits from the world (lasers): on whichever member they reached.
            for wh in world_hits {
                let Some(member) = CHARACTER_CLASSES.iter().find(|c| world.class(wh.target) == Some(c.1)).map(|c| c.0)
                else {
                    continue;
                };
                let to = world.position(wh.target).unwrap_or(wh.source);
                let h = Hit {
                    amount: wh.amount,
                    kind: hit_kind(wh.kind),
                    source: wh.source,
                    source_yaw: 0.0,
                    vector: knock_vector(wh.source, to, wh.kind),
                    shrunk: false,
                };
                if flashing[member.index()] <= 0.0
                    && let Some(c) = gang.get_mut(member)
                {
                    c.hit(&consts, &h, &gw, &mut events);
                    flashing[member.index()] = FLASH_TIME;
                    struck.push(wh.target);
                }
            }
        }
        for h in struck {
            sly2_treasure::lose(world, h);
        }
        let gang = self.gang.as_mut().unwrap();
        if step.game_dt > 0.0 {
            let done = gang.update(step.game_dt, &gi, &gw);
            // Sly 2 pose hook: each character's clips for its state, posed by this frame's pose step.
            self.clips.drive(world, &gang.members, &self.handles, &done, step.game_dt);
            events.extend(done.into_iter().map(|(_, e)| e));
            // Gang hook: triggered bombs count down (1.87 s) before they go off and return to the pool.
            engine::gang::pool::step(world, step.game_dt);
        }
        // The gang's attacks on the guards.
        let Some(me) = player else {
            self.write_back(world);
            return;
        };
        // Contact kinds (characters.md 2.3), which props' response bytes go by.
        use engine::behavior::sly2_props::contact;
        let around = |world: &mut World, p: [f32; 3], kind: u32| {
            for t in &targets {
                if dist(t.position, p) <= AREA_REACH
                    && let Some(h) = world.handle(t.id)
                {
                    world.notify(h, Notice::Attack { by: me, kind });
                }
            }
        };
        for e in events {
            match e {
                // A strike (the cane combo, the punches; Murray's Triangle punches are 0x200000, not told apart
                // here) and a crossbow bolt (a fired object).
                GangEvent::Punch { target: Some(id), .. } | GangEvent::Crossbow { target: Some(id), .. } => {
                    let kind = if matches!(e, GangEvent::Punch { .. }) { contact::STRIKE } else { contact::THROWN };
                    if let Some(h) = world.handle(id) {
                        world.notify(h, Notice::Attack { by: me, kind });
                    }
                }
                GangEvent::Interact(id) => {
                    // An interaction spot runs its "used by" routine with the character using it.
                    if let Some(h) = world
                        .handle(id)
                        .filter(|&h| matches!(world.class(h), Some(SPOT_CLASS | sly2_treasure::STAND_CLASS)))
                    {
                        engine::behavior::sly2_commands::use_spot(world, h, Some(me));
                    }
                    // A hiding barrel: in, or out of the one he is in (`step_barrel`).
                    if let Some(h) = world.handle(self.barrel.map_or(id, |b| b.0.index()))
                        && world.class(h) == Some(sly2_world::BARREL_CLASS)
                    {
                        let who = self.barrel.is_none().then_some(me);
                        if sly2_world::barrel_hold(world, h, who) {
                            self.barrel = who.map(|_| (h, at));
                        }
                    }
                    // A crawl space: the crawl starts (crouching in), script event 5 on it and task event 26 with it
                    // (interactables.md 9).
                    if self.crawl.is_none()
                        && let Some(h) = world.handle(id).filter(|&h| world.class(h) == Some(CRAWL_CLASS))
                    {
                        self.crawl = Some((h, false));
                        world.raise(h, CRAWL_START, Vec::new());
                        engine::behavior::sly2_props::send_task_event_from(world, CRAWL_START_TASK, Some(h));
                    }
                }
                GangEvent::Pickpocket(id) => {
                    if let Some(h) = world.handle(id) {
                        world.notify(h, Notice::Pickpocket(me));
                    }
                }
                // Gang hook: gadget copies leave their pools (gadgets.md 6, `engine::gang::pool`): taken when the item
                // starts or is summoned, placed where a throw lands, returned when the bomb goes off.
                GangEvent::Summoned(item) | GangEvent::ItemStarted(item)
                    if engine::gang::pool::class_of_item(item).is_some()
                        && engine::gang::pool::copy_of(world, item).is_none_or(|g| g.state != 0) =>
                {
                    engine::gang::pool::take(world, me, item);
                }
                // A guard or creature Murray lifts is his to place until he throws it (characters.md 4.6): it flies
                // from above him with the throw's velocity (missions.md 4.3: the rats tossed into the water main).
                GangEvent::Lift(id) => {
                    if let Some(h) = world.handle(id)
                        && set_guard(world, h, |g| {
                            g.held = true;
                            g.flight = None;
                        })
                    {
                        self.carried = Some(h);
                    }
                }
                GangEvent::Thrown { id, velocity } if self.carried.is_some_and(|h| h.index() == id) => {
                    if let Some(h) = self.carried.take() {
                        set_guard(world, h, |g| {
                            g.held = false;
                            g.flight = Some((velocity, 0.0));
                        });
                    }
                }
                GangEvent::Thrown { id, velocity } if id <= 255 => {
                    if let Some(g) = engine::gang::pool::copy_of(world, id as u8).filter(|g| g.state == 0)
                        && let Some(t) = world.world_transform(me)
                    {
                        let from = [t.t[0], t.t[1], t.t[2] + 100.0];
                        let mut land = engine::gang::pool::landing(from, velocity, -2275.0, 3.0);
                        land[2] = t.t[2];
                        let yaw = engine::math::atan2(t.cols[0][1], t.cols[0][0]);
                        engine::gang::pool::release(world, g.object, land, yaw, true);
                    }
                }
                GangEvent::Triggered(item) => {
                    if let Some(g) = engine::gang::pool::copy_of(world, item).filter(|g| g.countdown.is_none()) {
                        engine::gang::pool::trigger(world, g.object);
                    }
                }
                // Gang hook: R3's binocucom (camera.md 6).
                GangEvent::Binocucom => engine::gang::toggle_binocucom(world, me, false),
                GangEvent::AirAttack(a) => around(
                    world,
                    at,
                    if a == engine::gang::sly::AIR_TRIANGLE { contact::AIR_HIGH } else { contact::AIR },
                ),
                GangEvent::FlopLanded { position, .. } => around(world, position, contact::AIR),
                GangEvent::Dart { to, .. } => around(world, to, contact::DART),
                _ => {}
            }
        }
        // The carried guard rides above Murray; dropped without a throw (Murray hit or falling), it gets (−400, 0, 600)
        // in his frame (characters.md 4.6).
        if let Some(h) = self.carried {
            let murray = self.gang.as_ref().and_then(|g| g.get(Who::Murray));
            match murray {
                Some(m) if m.carrying == Some(h.index()) => {
                    let (s, c) = (engine::math::sin(m.yaw), engine::math::cos(m.yaw));
                    let p = [m.position[0], m.position[1], m.position[2] + CARRY_HEIGHT];
                    world.set_world_transform(h, Affine { cols: [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]], t: p });
                }
                _ => {
                    let back = murray.map_or([0.0, 0.0, DROP_UP], |m| {
                        let (s, c) = (engine::math::sin(m.yaw), engine::math::cos(m.yaw));
                        [-DROP_BACK * c, -DROP_BACK * s, DROP_UP]
                    });
                    set_guard(world, h, |g| {
                        g.held = false;
                        g.flight = Some((back, 0.0));
                    });
                    self.carried = None;
                }
            }
        }
        // A script's Bentley toss (script ID 939): Murray holds Bentley ready to throw.
        if let Some(l) = world.sly2.as_deref_mut()
            && core::mem::take(&mut l.hold_bentley)
            && let Some(g) = self.gang.as_mut()
        {
            g.hold_bentley();
        }
        // Bentley thrown by Murray is a thrown object (contact kind 0x100, characters.md 2.3 and 4.6): a reactive prop
        // he comes within TOSS_HIT_REACH of during the flight takes the contact once (missions.md 4.3: 123934, which
        // takes only thrown objects in 1895's state 1). The reach is a stand-in for his collision against the prop's.
        let tossed = self.gang.as_ref().and_then(|g| g.get(Who::Bentley)).filter(|b| b.tossed).map(|b| b.position);
        match (tossed, self.handles[Who::Bentley.index()]) {
            (Some(at), Some(bentley)) => {
                for t in &targets {
                    if let Some(h) = world.handle(t.id)
                        && world.class(h) == Some(PROP_CLASS)
                        && dist(t.position, at) <= TOSS_HIT_REACH
                        && !self.toss_hits.contains(&h)
                    {
                        self.toss_hits.push(h);
                        world.notify(h, Notice::Attack { by: bentley, kind: contact::THROWN });
                    }
                }
            }
            _ => self.toss_hits.clear(),
        }
        // A character whose health ran out stays in its hit reaction (it gets up only with health left). Stand-in
        // for the defeat (characters.md 2.1: task event 0x10, then the job restarts at its checkpoint or the world
        // reloads), held back until the controller returns characters from drops to safe ground (physics.md 5.1):
        // without that, a knock off a ledge ends the job. Once it lies on the ground past the reaction time, its
        // counters are refilled (health to the capacity, power to the most) and it gets up where it is.
        if let Some(g) = self.gang.as_mut() {
            let hurt = g.shared.tun.hurt_time;
            let who = g.player;
            if let Some(c) = g.get_mut(who)
                && c.health.value <= 0.0
                && c.grounded
                && c.state_time >= hurt
            {
                c.health.value = c.health.capacity;
                c.power.value = c.power.max;
            }
        }
        self.step_barrel(world, me);
        // The crawl ends when the character is no longer covered (nothing over it within CRAWL_COVER) and so has room
        // to stand: script event 6 on the crawl space and task event 27 (interactables.md 9). The crawl's own states
        // (7 crouching in, 8 standing up) and its movement are the gang's and are not played: the character moves as
        // it walks. Until it has been covered once (it crouches in beside the opening) the crawl does not end.
        if let Some((h, was_in)) = self.crawl {
            let filter = QueryFilter::default();
            let covered = world.position(me).is_some_and(|p| {
                self.collision
                    .ray_cast([p[0], p[1], p[2] + CRAWL_HEAD], [0.0, 0.0, 1.0], CRAWL_COVER, &filter)
                    .is_some()
            });
            if covered {
                self.crawl = Some((h, true));
            } else if was_in || !world.in_world(h) {
                self.crawl = None;
                world.raise(h, CRAWL_END, Vec::new());
                engine::behavior::sly2_props::send_task_event_from(world, CRAWL_END_TASK, Some(h));
            }
        }
        // Medicine the played character touches: taken unless its health and power are both full.
        // Entering the safe house refills every character's health and gadget power (safehouse-and-shop.md 2).
        if world.shared.safe_house && !self.in_safe_house {
            for who in [Who::Sly, Who::Bentley, Who::Murray] {
                if let Some(c) = self.gang.as_mut().and_then(|g| g.get_mut(who)) {
                    c.health.value = c.health.capacity;
                    c.power.value = c.power.max;
                }
            }
        }
        self.in_safe_house = world.shared.safe_house;
        for m in core::mem::take(&mut world.shared.medicine) {
            if let Some(c) = self.gang.as_mut().and_then(|g| {
                let who = g.player;
                g.get_mut(who)
            }) && c.take_medicine()
            {
                world.set_in_world(m, false);
            }
        }
        // What was taken from pockets goes to the purse at once (the launches of `gang::pocket::give` are not
        // simulated yet); spilled coins when the played character reaches them.
        for e in core::mem::take(&mut world.shared.picked) {
            self.purse.receive(e);
        }
        let purse = &mut self.purse;
        world.shared.coin_drops.retain(|&(p, n)| {
            if dist(p, at) <= COLLECT_REACH {
                purse.receive(Entry::Coins(n));
                false
            } else {
                true
            }
        });
        self.write_back(world);
    }

    fn place(&mut self, world: &mut World, transform: Affine) {
        if let Some(c) = self.gang.as_mut().and_then(|g| {
            let who = g.player;
            if who == Who::Bentley {
                g.release_bentley();
            }
            g.get_mut(who)
        }) {
            c.place_at(transform.t, engine::math::atan2(transform.cols[0][1], transform.cols[0][0]));
        }
        self.write_back(world);
    }
}

#[cfg(test)]
mod knock_tests {
    use super::*;

    #[test]
    fn popup_hits_knock_back_like_0x200() {
        assert_eq!(hit_kind(KNOCK_POPUP), KNOCK_POPUP | KNOCK);
        let v = knock_vector([0.0; 3], [10.0, 0.0, 0.0], KNOCK_POPUP);
        assert!((v[0] - 750.0).abs() < 1e-3 && v[1] == 0.0 && v[2] == 700.0);
        assert_eq!(knock_vector([0.0; 3], [10.0, 0.0, 0.0], 0x800), [0.0; 3]);
    }
}
