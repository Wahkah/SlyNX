//! Sly 2 behaviours (specs/sly2), attached to Sly 2 worlds by [`attach`]. First: guards and swarming creatures
//! (guards.md), with the noises they hear (section 4) and the pockets they carry (section 8).
//!
//! **Guards** (classes 58 guard, 57 swarming creature). One job runs at a time (section 2):
//!
//! - **patrol**: stands at its post (routes, option 273, are not followed yet);
//! - **investigate** (4.2): walks to the noise it accepted, looks for 5.5 to 6.5 s (swarmers search after 2 s), then
//!   goes home;
//! - **pursue** (6): while the player is seen, or lost for less than 5 s: closer than the far range (option 293,
//!   default 1,200) it closes in, within the near range (292, default 800) it stops and attacks; it raises an alarm
//!   noise (kind 4, template 710) at most once a second; 5 s without the target ends the pursuit;
//! - **act** (6.1): an attack (option 233's action objects: distance, height and angle ranges, wait after) hurts the
//!   player;
//! - **hit / knocked out** (7): hit points from option 254 (default 40); a hit it did not see coming within 0.2 s
//!   knocks out at once unless option 333 is set; option 232 ignores hits; knocked out, it forgets what it saw and
//!   spills half its pocket's coins (rounded up).
//!
//! **Sight** (3): the eye is 80 above the guard; the view volume (option 315's object) is taken as its box (the
//! guard volume's extents, 3) until the volume meshes are read; option 313 always sees, 314 never; option 312 bit 0
//! sees hidden players, bit 1 sees through solids. **Hearing** (4.1): noises reach by height range and a radius that
//! grows over their first second. **Pockets** (8): `gang::Pocket`, filled from the guard row of the executable's
//! table (`World::shared.pockets`) when the guard starts; a pickpocket takes the next entry (`Pocket::take`).
//!
//! Placeholders (marked): the walk and chase speeds (the animations' root motion moves Sly 2 guards, not read yet),
//! the damage of an attack, and the hit strength of the gang's attacks.

use alloc::boxed::Box;
use alloc::vec::Vec;

use formats::geometry::Affine;

use super::{Behavior, ClassBehavior, Cx};
use crate::gang::{Entry, Pocket};
use crate::math::{length, sub};
use crate::object::Handle;
use crate::world::shared::damage;
use crate::world::{Notice, World};

/// Option IDs (Sly 2 stream options, guards.md).
pub mod opt {
    /// Hit points.
    pub const HIT_POINTS: u16 = 254;
    /// Block capacity: hits are absorbed by it before they reach the hit points (vehicles-and-minigames.md 7.2).
    pub const BLOCK: u16 = 257;
    /// Ignores hit damage.
    pub const IGNORE_HITS: u16 = 232;
    /// Attacks (action objects, *add*).
    pub const ACTIONS: u16 = 233;
    /// Near and far pursuit ranges.
    pub const NEAR: u16 = 292;
    /// See [`NEAR`].
    pub const FAR: u16 = 293;
    /// Detector flags: bit 0 sees hidden players, bit 1 sees through solids, bit 2 only level geometry blocks.
    pub const DETECT_FLAGS: u16 = 312;
    /// Always sees.
    pub const ALWAYS_SEE: u16 = 313;
    /// Never sees.
    pub const NEVER_SEE: u16 = 314;
    /// View volume.
    pub const VIEW: u16 = 315;
    /// The detector's second volume: an escort stops once the player is outside it (guards.md 4.4).
    pub const SECOND_VOLUME: u16 = 316;
    /// An escort's speed factor by the distance to the player, `a + d(b + d c)` (guards.md 4.4).
    pub const ESCORT_SPEED: u16 = 1119;
    /// The low and high bounds of [`ESCORT_SPEED`].
    pub const ESCORT_SPEED_RANGE: u16 = 1120;
    /// Patrol route: a command list (class 113).
    pub const ROUTE: u16 = 273;
    /// A task item in the guard's pocket (pickpocket-and-pickups.md 5).
    pub const POCKET_ITEM: u16 = 309;
    /// Lowest noise kind it takes.
    pub const MIN_NOISE: u16 = 323;
    /// Home object.
    pub const HOME: u16 = 327;
    /// Not knocked out by surprise.
    pub const NO_SURPRISE: u16 = 333;
    /// Action objects: distance range, height range, wait after, angle (degrees), enabled.
    pub const ACT_DISTANCE: u16 = 353;
    /// See [`ACT_DISTANCE`].
    pub const ACT_HEIGHT: u16 = 354;
    /// See [`ACT_DISTANCE`].
    pub const ACT_WAIT: u16 = 355;
    /// See [`ACT_DISTANCE`].
    pub const ACT_ANGLE: u16 = 356;
    /// See [`ACT_DISTANCE`].
    pub const ACT_ENABLED: u16 = 363;
    /// Noise templates (class 117): perception, radius, height range, lifetime, kind.
    pub const NOISE_SEEN: u16 = 1090;
    /// See [`NOISE_SEEN`].
    pub const NOISE_RADIUS: u16 = 1091;
    /// See [`NOISE_SEEN`].
    pub const NOISE_HEIGHT: u16 = 1092;
    /// See [`NOISE_SEEN`].
    pub const NOISE_LIFETIME: u16 = 1093;
    /// See [`NOISE_SEEN`].
    pub const NOISE_KIND: u16 = 1094;
    /// Noise templates' method: make a noise (position, owner) and give it back.
    pub const NEW_NOISE: u16 = 1095;
}

/// Classes.
pub mod class {
    /// Swarming creature or pop-up enemy.
    pub const SWARMER: i16 = 57;
    /// Guard.
    pub const GUARD: i16 = 58;
    /// Bosses and story characters on the guards' engine (vehicles-and-minigames.md 7.1 and 7.2: Dimitri 59 to
    /// the bear cub 67).
    pub const BOSS_FIRST: i16 = 59;
    /// See [`BOSS_FIRST`].
    pub const BOSS_LAST: i16 = 67;
}

/// Eye height above the guard (3).
pub const EYE_HEIGHT: f32 = 80.0;
/// The guard view volume's box in its own frame (3), and how far ahead of the guard it sits.
pub const VIEW_BOX: ([f32; 3], [f32; 3]) = ([-116.0, -661.0, -341.0], [934.0, 661.0, 315.0]);
/// See [`VIEW_BOX`].
pub const VIEW_AHEAD: f32 = 166.0;
/// A target record not refreshed this long ends the pursuit (6).
pub const LOST_AFTER: f32 = 5.0;
/// Alarms repeat at most this often (4.3).
pub const ALARM_REPEAT: f32 = 1.0;
/// A hit counts as a surprise when the attacker was not seen this recently (7).
pub const SURPRISE_WINDOW: f32 = 0.2;
/// Swarmers start searching this long into an investigation (4.2).
pub const SWARMER_SEARCH: f32 = 2.0;
/// Default pursuit ranges (6).
pub const DEFAULT_RANGES: (f32, f32) = (800.0, 1200.0);
/// Default attack ranges (6.1): distance, height, wait after, angle in degrees.
pub const DEFAULT_ATTACK: ([f32; 2], [f32; 2], [f32; 2], f32) = ([0.0, 300.0], [-5000.0, 5000.0], [0.2, 0.5], 10.0);
/// Walking and chasing speeds. *Placeholder*: Sly 2 guards move by their animations' root motion.
pub const WALK_SPEED: f32 = 250.0;
/// See [`WALK_SPEED`].
pub const CHASE_SPEED: f32 = 550.0;
/// Turning speed, radians per second. *Placeholder*, as [`WALK_SPEED`].
pub const TURN_RATE: f32 = 4.0;
/// A guard's strike (guards.md 6.3): every guard's striking part (tag 13056) sends knock-back (`0x200`) with value
/// −10, i.e. 10 health units.
pub const GUARD_STRIKE: (f32, u32) = (10.0, 0x200);
/// A swarmer's strike: most species bite for −3 with knock-back (guards.md 6.3; goose −5 and some parts −10 with other
/// kinds; the per-part values are in the collision parts, read once `formats-sly2` gives their contact fields).
pub const SWARMER_STRIKE: (f32, u32) = (3.0, 0x200);
/// Gravity on a thrown creature: the gang's gravity (characters.md 3, the jump speeds' 2275).
pub const FLIGHT_GRAVITY: f32 = -2275.0;
/// The radius a thrown creature meets surfaces with. *Placeholder*: its collision parts are not read yet.
pub const FLIGHT_RADIUS: f32 = 30.0;
/// How far a guard or creature steps up onto a floor, and down onto one without falling. *Placeholder*: guards.md 5
/// gives the step physics, not these heights.
pub const STEP_UP: f32 = 50.0;
/// See [`STEP_UP`].
pub const STEP_DOWN: f32 = 50.0;
/// How far below where it was loaded a falling creature is taken out of the world. *Placeholder*.
pub const FALL_LOST: f32 = 3000.0;

/// The floor under `from` within `drop`, leaving out guards' and creatures' own bodies (they are where they were
/// loaded, not where they are). The body has a width: when the ray at its centre finds nothing (a seam between two
/// surfaces), the highest floor under four points [`FOOT_RADIUS`] around it.
/// The floor under `from` within `drop` (guards' and creatures' bodies left out), for the command lists.
pub fn floor_under(cx: &Cx<'_>, from: [f32; 3], drop: f32) -> Option<f32> {
    floor_below(cx, from, drop)
}

fn floor_below(cx: &Cx<'_>, from: [f32; 3], drop: f32) -> Option<f32> {
    floor_below_point(cx, from, drop).or_else(|| {
        [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]]
            .iter()
            .filter_map(|o| {
                floor_below_point(cx, [from[0] + o[0] * FOOT_RADIUS, from[1] + o[1] * FOOT_RADIUS, from[2]], drop)
            })
            .reduce(f32::max)
    })
}

/// The half-width a guard or creature stands on. *Placeholder*: its collision parts are not read yet.
pub const FOOT_RADIUS: f32 = 30.0;

fn floor_below_point(cx: &Cx<'_>, from: [f32; 3], drop: f32) -> Option<f32> {
    floor_ray(cx, from, drop).or_else(|| {
        // A floor whose stored surfaces do not cover the point (an incomplete outline; the rats' spawn point beside
        // the generator): the collision trees' one-sided rule, as the gang's controller uses.
        let cw = cx.collision.collision_world()?;
        let g = cw.tree_ground_probe(from, drop, &crate::collision::world::QueryFilter::default())?;
        g.is_ground.then_some(g.point[2])
    })
}

fn floor_ray(cx: &Cx<'_>, from: [f32; 3], drop: f32) -> Option<f32> {
    let mut top = from;
    for _ in 0..4 {
        let left = drop - (from[2] - top[2]);
        if left <= 0.0 {
            return None;
        }
        let (p, _, o) = cx.collision.ground(cx.world, top, left)?;
        let actor = o.is_some_and(|h| cx.world.class(h).is_some_and(|c| crate::world::sly2::is_a(c, 56)));
        if !actor {
            return Some(p[2]);
        }
        top = [p[0], p[1], p[2] - 1.0];
    }
    None
}

/// The pocket entry standing for a task item (option 309): not a loot kind (those are 1114 to 1143).
pub const POCKET_TASK_ITEM: i32 = -1;

/// An escort job's state (guards.md 4.4): 0 walking (the player in the view volume, until the player leaves the
/// second volume), 1 waiting, and how long it has waited.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Escort {
    pub state: u8,
    pub out_for: f32,
}

/// The escort's give-up wait in seconds (option 1121, script ID 974), and its default when unset. The scripts set
/// it (m1_neela's job: 5 + 15 × the difficulty help, guards.md 4.4); the default is a *placeholder* for a world
/// whose scripts do not.
pub const ESCORT_GIVE_UP: u16 = 1121;
pub const ESCORT_WAIT: f32 = 10.0;

/// An escort's speed factor at distance `d` from the player (guards.md 4.4): `a + d(b + d c)` from option 1119,
/// clamped to option 1120's low and high values; 1 without option 1119 or a player.
pub fn escort_speed(o: Option<&crate::object::options::OptionStore>, d: Option<f32>) -> f32 {
    let (Some(o), Some(d)) = (o, d) else { return 1.0 };
    let Some([a, b, c]) = o.vec3(opt::ESCORT_SPEED) else { return 1.0 };
    let f = a + d * (b + d * c);
    match o.pair(opt::ESCORT_SPEED_RANGE) {
        Some([lo, hi]) if lo <= hi => f.clamp(lo, hi),
        _ => f,
    }
}

/// How far down a ledge a pursuit drops (see the walk). *Placeholder* for the navigation regions' drop links.
pub const PURSUIT_DROP: f32 = 600.0;

/// How far below the next point of its path a guard may fall (see the walk). *Placeholder*.
pub const PATH_SLACK: f32 = 400.0;

/// How long a knocked-out swarming creature stays before it leaves the world. *Placeholder*.
pub const SWARMER_LINGER: f32 = 2.0;

/// How long a thrown creature passes through what it starts inside (characters.md 4.6: a dropped load does not
/// collide with Murray until 0.1 s after they part).
pub const FLIGHT_CLEAR: f32 = 0.1;
/// The longest flight before a thrown creature stops where it is. *Placeholder*, a guard against flying forever.
pub const FLIGHT_TIME: f32 = 3.0;
/// Hit points one attack of the gang takes when its contact value is not known (a thrown object, a blast, a hit of
/// no kind). *Placeholder*.
pub const GANG_HIT: f32 = 20.0;

/// The hit points a gang attack takes: its part's contact value by character and contact kind (characters.md 2.3:
/// Sly's strikes 10, the Silent Obliteration juggle 100; Murray's punches 20, his flop 5, his charge 10; Bentley's
/// strike 5; the sleep dart 0), else [`GANG_HIT`].
pub fn gang_hit_value(class: Option<i16>, kind: Option<u32>) -> f32 {
    use super::sly2_props::contact;
    let Some(kind) = kind else { return GANG_HIT };
    if kind == contact::DART {
        return 0.0;
    }
    match (class, kind) {
        (Some(53), 0x4000) => 100.0,
        (Some(53), 0x2 | 0x4 | 0x8 | 0x10 | 0x20 | 0x20_0000) => 10.0,
        (Some(54), 0x2 | 0x20_0000) => 20.0,
        (Some(54), 0x4) => 5.0,
        (Some(54), 0x40) => 10.0,
        (Some(55), 0x2) => 5.0,
        _ => GANG_HIT,
    }
}
/// An action's animation reference (guards.md 6.4): (object ID of a clip or state machine, start index).
pub const ACTION_ANIM: u16 = 364;
/// Clip events that switch damage parts on and off by tag (guards.md 6.3).
pub const PART_ON: i8 = 15;
/// See [`PART_ON`].
pub const PART_OFF: i8 = 16;
/// Event raised when hit (vehicles-and-minigames.md 7.5): (object, attacker, value).
pub const EVENT_HIT: u32 = 11;
/// Event raised before using an action: (object, action); the scripts' answer allows or refuses it.
pub const EVENT_ACTION: u32 = 24;
/// Two-character framing (camera.md 2.1): a method on Rajan, 1 on, 0 off.
pub const PAIR_FRAMING: u16 = 1438;
/// Rajan's class (the only one that frames a pair).
pub const RAJAN_CLASS: i16 = 61;
/// Murray's class (the other of the pair).
pub const MURRAY_CLASS: i16 = 54;
/// Bentley's class: his hits never count in a boss fight (vehicles-and-minigames.md 7.5).
pub const BENTLEY_CLASS: i16 = 55;

/// Jean Bison's fight (vehicles-and-minigames.md 7.5). His second attack is refused until the 12th counted hit,
/// then allowed once per random interval. The job scripts answer event 24 with this rule; the script host gives
/// events no answers yet, so the guard applies it itself.
pub mod bison {
    /// His second action (clip 32387).
    pub const SECOND_ACTION: i32 = 32373;
    /// Counted hits before it is allowed.
    pub const SECOND_AFTER: u32 = 12;
    /// The random interval between its uses (custom property 1464), seconds.
    pub const SECOND_INTERVAL: [f32; 2] = [2.5, 3.5];
}

/// A noise (4): a short-lived point of interest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Noise {
    /// Where.
    pub position: [f32; 3],
    /// Who made it.
    pub owner: Option<Handle>,
    /// For alarms (kind 4): what the alarm is about.
    pub target: Option<Handle>,
    /// Kind.
    pub kind: i32,
    /// Full radius.
    pub radius: f32,
    /// Height range relative to the noise.
    pub height: [f32; 2],
    /// Lifetime in seconds (negative: permanent).
    pub lifetime: f32,
    /// Seen through the view volume rather than heard.
    pub seen: bool,
    /// Game time it was made at.
    pub born: f32,
}

impl Noise {
    /// Whether the noise reaches `p` at game time `now` (4.1): inside the height range, and within the radius, which
    /// grows over the first min(lifetime, 1) s from 15 %.
    pub fn reaches(&self, p: [f32; 3], now: f32) -> bool {
        let dz = p[2] - self.position[2];
        if dz < self.height[0] || dz > self.height[1] {
            return false;
        }
        let grow = if self.lifetime < 0.0 { 1.0 } else { self.lifetime.min(1.0) };
        let u = if grow > 0.0 { ((now - self.born) / grow).clamp(0.0, 1.0) } else { 1.0 };
        let r = self.radius * (0.15 + 1.1 * u - 0.25 * u * u);
        let d = sub(p, self.position);
        d[0] * d[0] + d[1] * d[1] <= r * r
    }

    /// Whether it is still alive at `now`.
    pub fn alive(&self, now: f32) -> bool {
        self.lifetime < 0.0 || now - self.born <= self.lifetime
    }
}

/// The fixed noise templates by object ID (4.1): radius, lifetime, seen, kind.
pub fn fixed_template(id: i32) -> Option<(f32, f32, bool, i32)> {
    Some(match id {
        706 => (1500.0, 0.25, false, 0),
        707 => (1500.0, -1.0, true, 0),
        708 => (750.0, 0.25, false, 0),
        709 => (2500.0, 0.35, false, 1),
        710 => (4000.0, 0.5, false, 4),
        711 => (1500.0, -1.0, false, 3),
        712 => (1000.0, 0.25, false, 0),
        _ => return None,
    })
}

/// Makes a noise from template `template` (a class-117 object's ID, or one of the fixed templates) at `position`.
pub fn make_noise(
    world: &mut World,
    template: i32,
    position: [f32; 3],
    owner: Option<Handle>,
    target: Option<Handle>,
    now: f32,
) {
    let (mut radius, mut lifetime, mut seen, mut kind) = fixed_template(template).unwrap_or((1500.0, 0.25, false, 0));
    let mut height = [-200.0, 500.0];
    if let Some(o) = world.find_sly2_id(template, None).and_then(|h| world.options(h)) {
        radius = o.f32(opt::NOISE_RADIUS).unwrap_or(radius);
        lifetime = o.f32(opt::NOISE_LIFETIME).unwrap_or(lifetime);
        seen = o.i32(opt::NOISE_SEEN).map_or(seen, |v| v == 1);
        kind = o.i32(opt::NOISE_KIND).unwrap_or(kind);
        height = o.pair(opt::NOISE_HEIGHT).unwrap_or(height);
    }
    let noises = &mut world.shared.noises;
    noises.retain(|n| n.alive(now));
    if noises.len() >= 64 {
        noises.remove(0);
    }
    noises.push(Noise { position, owner, target, kind, radius, height, lifetime, seen, born: now });
}

/// What a guard is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    /// At its post.
    Patrol,
    /// Going to a noise, then looking.
    Investigate {
        /// Where.
        at: [f32; 3],
        /// Seconds looking left (counted once there).
        look: f32,
        /// Seconds since it started.
        time: f32,
    },
    /// Chasing the player.
    Pursue,
    /// Going back home after giving up.
    Return,
    /// Knocked out.
    KnockedOut,
}

/// An attack (an action object, 6.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attack {
    /// Horizontal distance range.
    pub distance: [f32; 2],
    /// Height range.
    pub height: [f32; 2],
    /// Wait after, seconds.
    pub wait: [f32; 2],
    /// Half the angle within which the target must be, radians.
    pub half_angle: f32,
    /// The action object's ID (−1: the default attack).
    pub action: i32,
    /// Its clip's length (option 364), seconds; 0 when it has none (the attack lands at once).
    pub length: f32,
    /// The windows its clip switches damage parts on (events 15 and 16): (on, off, part tag), the first
    /// [`Attack::windows`] used.
    pub strike: [Window; MAX_WINDOWS],
    /// How many of [`Attack::strike`] are used.
    pub windows: u8,
}

/// A strike window: (on, off, part tag), seconds into the attack's clip.
pub type Window = (f32, f32, u32);

/// At most this many strike windows are kept per attack clip (the wolf's bite has three).
pub const MAX_WINDOWS: usize = 6;

/// A damage part of a guard's body (guards.md 6.3, classes/solid-object.md 2 row 7): its tag, contact kind and
/// the health units a touch takes (the contact value negated).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DamagePart {
    /// The tag clips switch it by.
    pub tag: u32,
    /// Contact kind bits.
    pub kind: u32,
    /// Health units a touch takes.
    pub amount: f32,
}

/// The damage parts of a body: its collision parts with a contact value below 0 (in the object's own record and
/// the records under it).
pub fn damage_parts(world: &World, h: Handle) -> Vec<DamagePart> {
    let mut out = Vec::new();
    let Some(r) = world.sly2_record(h) else { return out };
    let mut stack = alloc::vec![r];
    while let Some(r) = stack.pop() {
        let formats_sly2::stream::Body::Solid(s) = &r.body else { continue };
        for p in &s.collision {
            if p.contact_value() < 0 && p.contact_kind() != 0 && !out.iter().any(|d: &DamagePart| d.tag == p.tag()) {
                out.push(DamagePart { tag: p.tag(), kind: p.contact_kind(), amount: -f32::from(p.contact_value()) });
            }
        }
        stack.extend(s.children.iter());
    }
    out
}

/// An attack being played: which, for how long, whether it has landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Acting {
    /// The attack.
    pub attack: Attack,
    /// Seconds into it.
    pub t: f32,
    /// Which windows have struck (bit per window).
    pub landed: u32,
}

/// A Sly 2 guard or swarming creature.
#[derive(Clone, Debug, PartialEq)]
pub struct Sly2Guard {
    /// A swarming creature (class 57).
    pub swarmer: bool,
    /// Hit points left.
    pub hit_points: f32,
    /// Block left (option 257).
    pub block: f32,
    /// A boss or story character (classes 59 to 67).
    pub boss: bool,
    /// The job.
    pub job: Job,
    /// The detector's state for the player: 0 unseen, 1 seen, 2 lost.
    pub sight: u8,
    /// Game time the player was last seen.
    pub last_seen: f32,
    /// Game time of the last alarm raised.
    pub last_alarm: f32,
    /// Seconds until it may attack again.
    pub attack_wait: f32,
    /// The pocket.
    pub pocket: Pocket,
    /// Its post (where it stood when the world started).
    pub post: [f32; 3],
    /// Heading, radians.
    pub yaw: f32,
    /// Attacks.
    pub attacks: Vec<Attack>,
    /// Hits that reached it (for tests and the HUD).
    pub hits_taken: u32,
    /// The command list it is running (class 113), if any.
    pub commands: Option<super::sly2_commands::CommandRun>,
    /// Its patrol route (option 273: a command list), run again whenever it is free and has no other list.
    pub route: Option<Handle>,
    /// Its view volume (option 315), resolved at load.
    pub view: Option<Handle>,
    /// Its detector's second volume (option 316), resolved at load (an escort's, guards.md 4.4).
    pub second: Option<Handle>,
    /// Seconds of the current run time left (negative: pausing for up to `route_pause`).
    pub route_clock: f32,
    /// Length of the current pause time.
    pub route_pause: f32,
    /// The attack it is playing.
    pub acting: Option<Acting>,
    /// Its body's damage parts (guards.md 6.3).
    pub parts: Vec<DamagePart>,
    /// Hits counted as a boss fight counts them: not by Bentley, and only when the hit points went down.
    pub counted_hits: u32,
    /// Hit points at the last counted hit.
    pub counted_at: f32,
    /// Game time from which Bison's second attack may be used again.
    pub second_allowed_at: f32,
    /// Lifted by Murray (characters.md 4.6): the carrier places it, and it does nothing of its own.
    pub held: bool,
    /// Thrown or dropped (characters.md 4.6): its velocity while it flies, under [`FLIGHT_GRAVITY`], until it
    /// meets a surface (or after [`FLIGHT_TIME`]).
    pub flight: Option<([f32; 3], f32)>,
    /// Step physics (guards.md 5): its fall speed, and whether a floor was ever found under it (until then it moves
    /// at its height, as where no collision queries are available).
    pub fall: f32,
    pub floored: bool,
    /// The step being walked follows a curve (a path command), where the step physics applies (guards.md 5).
    pub on_curve: bool,
    /// Walking to a use's floor (command 13 on a target that is not a curve), under step physics.
    pub ballistic: bool,
    /// Seconds since it was knocked out (a swarming creature leaves the world after [`SWARMER_LINGER`]).
    pub down_for: f32,
    /// Its knock-out has been told to the tasks (once; a reset keeps it, a release of its copy clears it).
    pub ko_noticed: bool,
    /// An escort job (guards.md 4.4: script ID 970, m1_neela's chase), while it runs.
    pub escort: Option<Escort>,
    /// The task item in its pocket (option 309), until it is taken.
    pub pocket_item: Option<Handle>,
}

impl Sly2Guard {
    /// A guard for object `h`.
    pub fn new(world: &World, h: Handle) -> Sly2Guard {
        let o = world.options(h);
        // Its actions: option 233 values, and the action entries the loader kept (the usual form on the disc).
        let mut ids: Vec<i32> = o.map(|o| o.all(opt::ACTIONS).filter_map(|v| v.as_i32()).collect()).unwrap_or_default();
        if let (Some(level), Some(slot)) = (world.sly2.as_deref(), world.slot(h)) {
            for (_, _, args) in level.actions.iter().filter(|(s, id, _)| *s == slot && *id == opt::ACTIONS) {
                ids.extend(args.iter().filter_map(|a| match *a {
                    crate::object::Arg::Int(n) => Some(n),
                    crate::object::Arg::Short(_, n) => Some(i32::from(n)),
                    _ => None,
                }));
            }
        }
        ids.dedup();
        let attacks: Vec<Attack> = ids
            .into_iter()
            .filter_map(|id| world.find_sly2_id(id, Some(h)))
            .filter_map(|a| attack_of(world, a))
            .collect();
        let w = world.world_transform(h).unwrap_or(Affine::IDENTITY);
        Sly2Guard {
            swarmer: world.class(h) == Some(class::SWARMER),
            hit_points: o.and_then(|o| o.f32(opt::HIT_POINTS)).unwrap_or(40.0),
            block: o.and_then(|o| o.f32(opt::BLOCK)).unwrap_or(0.0),
            boss: world.class(h).is_some_and(|c| (class::BOSS_FIRST..=class::BOSS_LAST).contains(&c)),
            counted_at: o.and_then(|o| o.f32(opt::HIT_POINTS)).unwrap_or(40.0),
            counted_hits: 0,
            second_allowed_at: 0.0,
            held: false,
            flight: None,
            fall: 0.0,
            floored: false,
            on_curve: false,
            ballistic: false,
            down_for: 0.0,
            ko_noticed: false,
            escort: None,
            pocket_item: None,
            acting: None,
            parts: damage_parts(world, h),
            job: Job::Patrol,
            sight: 0,
            last_seen: f32::NEG_INFINITY,
            last_alarm: f32::NEG_INFINITY,
            attack_wait: 0.0,
            pocket: Pocket::default(),
            post: w.t,
            yaw: crate::math::atan2(w.cols[0][1], w.cols[0][0]),
            attacks: if attacks.is_empty() { alloc::vec![default_attack()] } else { attacks },
            hits_taken: 0,
            commands: None,
            route: None,
            route_clock: 0.0,
            route_pause: 0.0,
            view: o.and_then(|o| o.i32(opt::VIEW)).and_then(|id| world.find_sly2_id(id, Some(h))),
            second: o.and_then(|o| o.i32(opt::SECOND_VOLUME)).and_then(|id| world.find_sly2_id(id, Some(h))),
        }
    }

    /// Up again, as at load: its hit points from option 254, patrolling (a pool copy leased again).
    pub fn revive(&mut self, world: &World, h: Handle) {
        let hp = world.options(h).and_then(|o| o.f32(opt::HIT_POINTS)).unwrap_or(40.0);
        self.hit_points = hp;
        self.counted_at = hp;
        self.counted_hits = 0;
        self.job = Job::Patrol;
        self.sight = 0;
        self.down_for = 0.0;
        self.commands = None;
        self.ko_noticed = false;
    }

    /// A full reset (script ID 454, stream 330; guards.md 7): hit points and block back to their start values, every
    /// AI job cleared (a knock-out included), its current place and heading its new home, its pocket refilled. The
    /// knock-out notice is not re-armed. The caller raises script events 15 and 14 around it.
    pub fn reset(&mut self, world: &World, h: Handle) {
        let noticed = self.ko_noticed;
        let fresh = Sly2Guard::new(world, h);
        self.revive(world, h);
        self.ko_noticed = noticed;
        self.block = fresh.block;
        self.pocket = fresh.pocket;
        self.escort = None;
        self.held = false;
        self.flight = None;
        if let Some(w) = world.world_transform(h) {
            self.post = w.t;
            self.yaw = crate::math::atan2(w.cols[0][1], w.cols[0][0]);
        }
    }

    /// Knocked out.
    pub fn knocked_out(&self) -> bool {
        self.job == Job::KnockedOut
    }

    /// The strike's contact (guards.md 6.3): kind and value of the guard's part with `tag` (its body's), else of
    /// its first damage part, else the default for guards or swarmers.
    fn strike(&mut self, cx: &mut Cx<'_>, player: Option<Handle>, me: [f32; 3], tag: Option<u32>) {
        let part = tag.and_then(|t| self.parts.iter().find(|p| p.tag == t)).or(self.parts.first());
        let (amount, kind) =
            part.map_or(if self.swarmer { SWARMER_STRIKE } else { GUARD_STRIKE }, |p| (p.amount, p.kind));
        if let Some(t) = player {
            cx.world.shared.gang_hits.push(super::sly2_sensors::GangHit { target: t, amount, kind, source: me });
        } else {
            cx.world.hurt_player(cx.me, damage::BLUNT, None);
        }
    }

    /// A hit (7): raises event 11 (object, attacker, value) and counts it as a boss fight does (7.5: not by
    /// Bentley, and only when the hit points went down since the last counted hit). Call before the hit points
    /// change; the count looks at the drop the previous hits made.
    fn count_hit(&mut self, cx: &mut Cx<'_>, by: Option<Handle>, value: f32) {
        cx.raise(
            EVENT_HIT,
            alloc::vec![
                script::Value::Object(Some(cx.me.to_script())),
                script::Value::Object(by.map(|b| b.to_script())),
                script::Value::Float(value),
            ],
        );
        let bentley = by.is_some_and(|b| cx.world.class(b) == Some(BENTLEY_CLASS));
        let through = (value - self.block).max(0.0);
        if !bentley && through > 0.0 && self.hit_points - through < self.counted_at {
            self.counted_hits += 1;
            self.counted_at = (self.hit_points - through).max(0.0);
        }
    }

    /// Whether the guard's detector sees `p` (3), the player's position.
    fn sees(&self, cx: &Cx<'_>, p: [f32; 3], who: Option<Handle>) -> bool {
        let o = cx.world.options(cx.me);
        if o.is_some_and(|o| o.bool_or(opt::NEVER_SEE, false)) {
            return false;
        }
        if o.is_some_and(|o| o.bool_or(opt::ALWAYS_SEE, false)) {
            return true;
        }
        let flags = o.and_then(|o| o.i32(opt::DETECT_FLAGS)).unwrap_or(0);
        if flags & 1 == 0 && cx.world.shared.player.hiding != crate::world::Hiding::None {
            return false;
        }
        let Some(me) = cx.world.position(cx.me) else { return false };
        let eye = [me[0], me[1], me[2] + EYE_HEIGHT];
        // The view volume's box, in the volume object's frame when it has one, else ahead of the guard.
        let view = self.view;
        // The view volume's own shape (the box of its collision points) when it can be read.
        if let Some(shape) = view.and_then(|v| super::sly2_props::volume_box(cx.world, v)) {
            if !super::sly2_props::in_volume(&shape, p) {
                return false;
            }
            if flags & 2 != 0 {
                return true;
            }
            let mut ignore = alloc::vec![cx.me];
            ignore.extend(who);
            return cx.collision.line_clear(cx.world, eye, p, &ignore).unwrap_or(true);
        }
        let frame = view.and_then(|v| cx.world.world_transform(v)).unwrap_or_else(|| {
            let (s, c) = (crate::math::sin(self.yaw), crate::math::cos(self.yaw));
            Affine {
                cols: [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]],
                t: [me[0] + c * VIEW_AHEAD, me[1] + s * VIEW_AHEAD, eye[2]],
            }
        });
        let local = to_local(&frame, p);
        let (lo, hi) = VIEW_BOX;
        if (0..3).any(|k| local[k] < lo[k] || local[k] > hi[k]) {
            return false;
        }
        if flags & 2 != 0 {
            return true;
        }
        let mut ignore = alloc::vec![cx.me];
        ignore.extend(who);
        cx.collision.line_clear(cx.world, eye, p, &ignore).unwrap_or(true)
    }

    fn face(&mut self, to: [f32; 3], from: [f32; 3], dt: f32) -> f32 {
        let want = crate::math::atan2(to[1] - from[1], to[0] - from[0]);
        let mut d = want - self.yaw;
        while d > core::f32::consts::PI {
            d -= 2.0 * core::f32::consts::PI;
        }
        while d < -core::f32::consts::PI {
            d += 2.0 * core::f32::consts::PI;
        }
        let step = TURN_RATE * dt;
        self.yaw += d.clamp(-step, step);
        d.abs()
    }

    /// Moves toward `to` at `speed`, stopping `stop` short; returns the horizontal distance left.
    fn walk(&mut self, cx: &mut Cx<'_>, to: [f32; 3], speed: f32, stop: f32) -> f32 {
        let Some(p) = cx.world.position(cx.me) else { return 0.0 };
        self.face(to, p, cx.dt);
        let d = [to[0] - p[0], to[1] - p[1]];
        let dist = libm_hypot(d[0], d[1]);
        let mut q = p;
        if dist > stop {
            let s = (speed * cx.dt).min(dist - stop) / dist.max(1e-6);
            q = [p[0] + d[0] * s, p[1] + d[1] * s, p[2]];
        }
        // Step physics (guards.md 5) for the swarming creatures moving along a curve. Two deviations from
        // guards.md 5: guards keep their height (with step physics Dimitri's walk drops from his start to the street
        // below and the follow does not end), and so does a pursuit, which goes straight at its target (rats chasing
        // Murray walked off ledges and were lost).
        // A guard's move to a use's floor (command 13 on a marker, guards.md 5) is under step physics too, and so is
        // any guard's walk along a curve (guards.md 5: guards moving toward targets take their height from step
        // physics).
        if self.on_curve || self.ballistic {
            q[2] = self.step_height(cx, p, q);
            // A use's move does not fall below the floor it is going to. A guard on a path does not fall more than
            // PATH_SLACK below the point it walks to: *stand-in* for the jumps its moves make over gaps (not
            // played; Neyla's 142296 crosses a gap the street level drops into).
            if self.ballistic {
                q[2] = q[2].max(to[2]);
            } else if !self.swarmer && q[2] < p[2] {
                // Only a fall is bounded: it does not lift a guard walking a lower floor toward a higher point.
                q[2] = q[2].max((to[2] - PATH_SLACK).min(p[2]));
            }
            // Fallen far below where it was loaded (over a drop with no floor under it): taken out of the world.
            // A deviation from guards.md 5, which does not say what ends such a fall.
            // Only swarming creatures: Neyla's escort walks down from a roof 3,000 above the street.
            if self.swarmer && q[2] < self.post[2] - FALL_LOST {
                self.fall = 0.0;
                cx.world.set_in_world(cx.me, false);
            }
        }
        // A pursuit keeps to the floor and does not step off an edge into nothing: with a floor within the step up
        // or PURSUIT_DROP down ahead it moves onto it (a drop down a ledge, as the navigation regions' drop links
        // allow), with none it stops (*stand-in*, guards.md 5: pursuers plan over navigation regions, which are not
        // built).
        // A pursuer with no floor under it where it stands (a world without collision, one kept at its height) is
        // left as it was.
        if self.job == Job::Pursue
            && !self.on_curve
            && !self.ballistic
            && q != p
            && floor_below(cx, [p[0], p[1], p[2] + STEP_UP], STEP_UP + STEP_DOWN).is_some()
        {
            match floor_below(cx, [q[0], q[1], p[2] + STEP_UP], STEP_UP + PURSUIT_DROP) {
                Some(z) => q[2] = z,
                None => q = p,
            }
        }
        self.place(cx.world, cx.me, q);
        // Left to go; within ARRIVED of the stop distance it has arrived (the last step lands on the stop ring, and
        // rounding left a remainder just above 0 for good, stalling path following: Dimitri's list 1825).
        let left = dist - stop;
        // A move to a use's floor has arrived only once it has come down (or up) to that floor.
        if self.ballistic && (q[2] - to[2]).abs() > STEP_DOWN {
            return left.max(1.0);
        }
        if left <= ARRIVED { 0.0 } else { left }
    }

    /// Moves straight toward `to` at `speed`, in height too; returns the distance left.
    fn ride(&mut self, cx: &mut Cx<'_>, to: [f32; 3], speed: f32) -> f32 {
        let Some(p) = cx.world.position(cx.me) else { return 0.0 };
        self.face(to, p, cx.dt);
        let d = sub(to, p);
        let dist = length(d);
        let s = (speed * cx.dt / dist.max(1e-6)).min(1.0);
        self.fall = 0.0;
        self.place(cx.world, cx.me, [0, 1, 2].map(|i| p[i] + d[i] * s));
        dist * (1.0 - s)
    }

    /// One step of a throw's flight: ballistic, stopping where a sphere of [`FLIGHT_RADIUS`] meets a surface. A
    /// trigger volume it passes counts it by its position (missions.md 4.3: the rats tossed into the water main).
    fn fly(&mut self, cx: &mut Cx<'_>, v: [f32; 3], t: f32) {
        let Some(p) = cx.world.position(cx.me) else {
            self.flight = None;
            return;
        };
        let v2 = [v[0], v[1], v[2] + FLIGHT_GRAVITY * cx.dt];
        let to = [p[0] + v2[0] * cx.dt, p[1] + v2[1] * cx.dt, p[2] + v2[2] * cx.dt];
        // Not against the characters (the thrower, characters.md 4.6), nor against what it starts inside while
        // leaving the thrower's hands.
        let hit = cx.collision.sweep_sphere(cx.world, p, to, FLIGHT_RADIUS, cx.me).filter(|h| {
            let character = cx.world.class(h.object).is_some_and(|c| (53..=55).contains(&c));
            !character && !(t < FLIGHT_CLEAR && h.t <= 0.0)
        });
        let at = hit.map_or(to, |h| [0, 1, 2].map(|i| p[i] + (to[i] - p[i]) * h.t));
        self.place(cx.world, cx.me, at);
        let t = t + cx.dt;
        self.flight = if hit.is_some() || t >= FLIGHT_TIME { None } else { Some((v2, t)) };
        if self.flight.is_none() {
            self.post = at;
            self.job = Job::Return;
        }
    }

    /// Its height after a step from `p` to `q` (guards.md 5): on the floor under `q` within a step up or down, else
    /// falling under gravity until it meets one. Floors are the world's surfaces, not guards' or creatures' bodies.
    fn step_height(&mut self, cx: &mut Cx<'_>, p: [f32; 3], q: [f32; 3]) -> f32 {
        let fall = (-self.fall * cx.dt).max(0.0);
        let from = [q[0], q[1], p[2] + STEP_UP];
        let floor = floor_below(cx, from, STEP_UP + STEP_DOWN + fall);
        match floor {
            Some(z) => {
                self.floored = true;
                if z >= p[2] - STEP_DOWN - fall {
                    self.fall = 0.0;
                    return z;
                }
                self.fall += FLIGHT_GRAVITY * cx.dt;
                (p[2] + self.fall * cx.dt).max(z)
            }
            // A use's move to a floor falls even before any floor was found under it (Neyla off the roof).
            None if self.floored || self.ballistic => {
                self.fall += FLIGHT_GRAVITY * cx.dt;
                p[2] + self.fall * cx.dt
            }
            None => p[2],
        }
    }

    fn place(&self, world: &mut World, me: Handle, p: [f32; 3]) {
        let (s, c) = (crate::math::sin(self.yaw), crate::math::cos(self.yaw));
        world.set_world_transform(me, Affine { cols: [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]], t: p });
    }

    fn knock_out(&mut self, cx: &mut Cx<'_>, by: Option<Handle>) {
        // Task event 24 with the creature (missions.md 4.3): a swarming creature killed by an accepted hit, a guard
        // knocked out by the current player character; 23 for a guard knocked out by anything else. Once each: a
        // reset (script ID 454) does not re-arm it, only a release of the copy does (guards.md 7).
        if !self.knocked_out() && !self.ko_noticed {
            self.ko_noticed = true;
            let by_player = by.is_some() && by == cx.world.player;
            let e = if self.swarmer || by_player { KILLED_BY_PLAYER } else { KILLED_OTHERWISE };
            super::sly2_props::send_task_event_from(cx.world, e, Some(cx.me));
            // Sly 3 hook (guards.md 4b): the session plays the knock-out clip, which removes the guard.
            if cx.world.sly3.is_some() {
                cx.world.shared.sly3_knocked_out.push(cx.me);
            }
        }
        self.job = Job::KnockedOut;
        self.hit_points = 0.0;
        self.sight = 0;
        // Spills half (rounded up) of the coins still in its pocket.
        let coins: u32 = self.pocket.entries.iter().map(|e| if let Entry::Coins(n) = e { *n } else { 0 }).sum();
        let spill = coins.div_ceil(2);
        if spill > 0 {
            let mut left = spill;
            for e in &mut self.pocket.entries {
                if let Entry::Coins(n) = e {
                    let take = (*n).min(left);
                    *n -= take;
                    left -= take;
                }
            }
            self.pocket.entries.retain(|e| *e != Entry::Coins(0));
            let at = cx.world.position(cx.me).unwrap_or([0.0; 3]);
            cx.world.shared.coin_drops.push((at, spill));
        }
        cx.world.shared.guards_knocked_out += 1;
    }

    fn take_notices(&mut self, cx: &mut Cx<'_>) {
        let notices: Vec<Notice> = cx.world.notices(cx.me).to_vec();
        let ignore_hits = cx.world.options(cx.me).is_some_and(|o| o.bool_or(opt::IGNORE_HITS, false));
        let no_surprise = cx.world.options(cx.me).is_some_and(|o| o.bool_or(opt::NO_SURPRISE, false));
        for n in notices {
            match n {
                Notice::Attack { .. } | Notice::Hit(_) | Notice::Blast(..) if !self.knocked_out() => {
                    self.hits_taken += 1;
                    let by = match n {
                        Notice::Attack { by, .. } | Notice::Hit(by) => Some(by),
                        _ => None,
                    };
                    if ignore_hits {
                        continue;
                    }
                    let kind = match n {
                        Notice::Attack { kind, .. } => Some(kind),
                        _ => None,
                    };
                    let value = gang_hit_value(by.and_then(|b| cx.world.class(b)), kind);
                    self.count_hit(cx, by, value);
                    let surprise = cx.time - self.last_seen > SURPRISE_WINDOW && self.sight != 1;
                    // Bosses are not knocked out by surprise: their fights are staged (vehicles-and-minigames.md 7).
                    if surprise && !no_surprise && !self.boss {
                        self.knock_out(cx, by);
                    } else {
                        // The block absorbs the hit first (option 257; what is left of it, 258).
                        let through = (value - self.block).max(0.0);
                        self.block = (self.block - value).max(0.0);
                        self.hit_points = (self.hit_points - through).max(0.0);
                        if self.hit_points <= 0.0 {
                            self.knock_out(cx, by);
                        } else {
                            // Task event 21 on entering a hit reaction, with the guard (missions.md 4.3).
                            super::sly2_props::send_task_event_from(cx.world, task_events::HIT_REACTION, Some(cx.me));
                            // An escort keeps leading (its reaction to the hit is the job's: task event 21 fails
                            // m1_neela); in pursuit its list would stop for good.
                            if self.escort.is_none() {
                                self.job = Job::Pursue;
                            }
                            self.last_seen = cx.time;
                        }
                    }
                }
                Notice::Pickpocket(_) => {
                    match self.pocket.take() {
                        // The task item: collected as if picked up (pickpocket-and-pickups.md 5).
                        Some(crate::gang::pocket::Entry::Prize(POCKET_TASK_ITEM)) => {
                            if let Some(h) = self.pocket_item.take() {
                                cx.world.shared.task_items.push(h);
                                super::sly2_pickups::task_item_request(cx.world, h);
                                cx.world.raise(h, 5, Vec::new());
                                cx.world.set_in_world(h, false);
                            }
                        }
                        Some(e) => cx.world.shared.picked.push(e),
                        None => {}
                    }
                }
                _ => {}
            }
        }
    }

    /// The noise this guard takes now, if any (4.2): kind at least its minimum, not its own, alarms only about the
    /// player; seen over heard, then higher kind, newer, nearer.
    fn pick_noise(&self, cx: &Cx<'_>, me: [f32; 3]) -> Option<[f32; 3]> {
        let min = cx.world.options(cx.me).and_then(|o| o.i32(opt::MIN_NOISE)).unwrap_or(-1);
        let player = cx.world.player;
        cx.world
            .shared
            .noises
            .iter()
            .filter(|n| n.alive(cx.time) && n.kind >= min && n.owner != Some(cx.me))
            .filter(|n| n.kind != 4 || n.target.is_some() && n.target == player)
            .filter(|n| n.reaches(me, cx.time))
            .max_by(|a, b| {
                (a.seen, a.kind, a.born)
                    .partial_cmp(&(b.seen, b.kind, b.born))
                    .unwrap_or(core::cmp::Ordering::Equal)
                    .then_with(|| dist2(b.position, me).total_cmp(&dist2(a.position, me)))
            })
            .map(|n| n.position)
    }
}

/// A walk within this of its stop distance has arrived.
pub const ARRIVED: f32 = 0.5;

/// Task events a guard raises about itself (missions.md 4.3).
pub mod task_events {
    /// Its detector's entry for the player went to "seen".
    pub const SEEN: u32 = 19;
    /// It entered a hit reaction.
    pub const HIT_REACTION: u32 = 21;
    /// It entered investigate (state 12).
    pub const INVESTIGATING: u32 = 22;
    /// An escort gave up waiting for the player (guards.md 4.4).
    pub const ESCORT_GAVE_UP: u32 = 51;
}

/// Task event 24: a swarming creature killed, or a guard knocked out by the current player character (missions.md
/// 4.3).
pub const KILLED_BY_PLAYER: u32 = 24;
/// Task event 23: a guard knocked out by something else.
pub const KILLED_OTHERWISE: u32 = 23;

fn libm_hypot(x: f32, y: f32) -> f32 {
    length([x, y, 0.0])
}

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = sub(a, b);
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

fn to_local(frame: &Affine, p: [f32; 3]) -> [f32; 3] {
    let d = sub(p, frame.t);
    let c = &frame.cols;
    let n = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).max(1e-12);
    [0, 1, 2].map(|k| (d[0] * c[k][0] + d[1] * c[k][1] + d[2] * c[k][2]) / n(c[k]))
}

/// Whether an action may be used now (the answer to event 24): Bison's second attack only after 12 counted hits and
/// once its interval has passed; every other action always.
pub fn allowed(action: i32, counted: u32, now: f32, allowed_at: f32) -> bool {
    action != bison::SECOND_ACTION || (counted >= bison::SECOND_AFTER && now >= allowed_at)
}

fn default_attack() -> Attack {
    let (distance, height, wait, angle) = DEFAULT_ATTACK;
    Attack {
        distance,
        height,
        wait,
        half_angle: angle.to_radians() * 0.5,
        action: -1,
        length: 0.0,
        strike: [(0.0, 0.0, 0); MAX_WINDOWS],
        windows: 0,
    }
}

/// The attack of action object `a` (6.1), with its clip (6.4).
fn attack_of(world: &World, a: Handle) -> Option<Attack> {
    let o = world.options(a)?;
    if !o.bool_or(opt::ACT_ENABLED, true) {
        return None;
    }
    let d = default_attack();
    let (length, list) = action_clip(world, a).unwrap_or((0.0, Vec::new()));
    let mut strike = [(0.0, 0.0, 0); MAX_WINDOWS];
    for (s, w) in strike.iter_mut().zip(&list) {
        *s = *w;
    }
    // A pair or value that is not finite (NaN or infinite on the disc) falls back to the default: a NaN wait would
    // stop the guard attacking for good.
    let pair = |id: u16, d: [f32; 2]| o.pair(id).filter(|p| p.iter().all(|v| v.is_finite())).unwrap_or(d);
    let wait = pair(opt::ACT_WAIT, d.wait);
    Some(Attack {
        distance: pair(opt::ACT_DISTANCE, d.distance),
        height: pair(opt::ACT_HEIGHT, d.height),
        wait: [wait[0].max(0.0), wait[1].max(0.0)],
        half_angle: o.f32(opt::ACT_ANGLE).filter(|a| a.is_finite()).map_or(d.half_angle, |a| a.to_radians() * 0.5),
        action: world.sly2_id(a).unwrap_or(-1),
        length: if length.is_finite() { length.max(0.0) } else { 0.0 },
        strike,
        windows: list.len().min(MAX_WINDOWS) as u8,
    })
}

/// The clip an action object's option 364 names (guards.md 6.4): its length, and the windows its events 15 and 16
/// switch damage parts on: (on, off, tag), each event 15 to the next event 16 naming the same tag (the clip's end
/// when none). A state machine or anything else: none.
pub fn action_clip(world: &World, a: Handle) -> Option<(f32, Vec<Window>)> {
    let level = world.sly2.as_deref()?;
    let slot = world.slot(a)?;
    let args = level.actions.iter().find(|(s, id, _)| *s == slot && *id == ACTION_ANIM).map(|(_, _, args)| args)?;
    let id = args.iter().find_map(|x| match *x {
        crate::object::Arg::Int(n) => Some(n),
        crate::object::Arg::Short(_, n) => Some(i32::from(n)),
        _ => None,
    })?;
    let clip = world.find_sly2_id(id, Some(a))?;
    let c = formats_sly2::anim::Clip::of_record(&world.level.bytes, world.sly2_record(clip)?, &level.table).ok()?;
    Some((c.duration, part_windows(&c.timed, c.duration)))
}

/// The part tag an event 15 or 16 names (its second `s32`; the first is −1 on the guards' clips).
fn event_tag(e: &formats::anim::Event) -> Option<u32> {
    let b = e.payload.get(4..8)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The windows (on, off, tag) of a clip's timed events 15 and 16, in time order.
pub fn part_windows(timed: &[formats::anim::Event], duration: f32) -> Vec<Window> {
    let at = |e: &formats::anim::Event| e.frame.map(|f| f32::from(f) / 60.0);
    let mut out = Vec::new();
    for e in timed.iter().filter(|e| e.kind == PART_ON) {
        let (Some(on), Some(tag)) = (at(e), event_tag(e)) else { continue };
        let off = timed
            .iter()
            .filter(|o| o.kind == PART_OFF && event_tag(o) == Some(tag))
            .filter_map(at)
            .filter(|&t| t > on)
            .fold(f32::INFINITY, f32::min);
        out.push((on, if off.is_finite() { off } else { duration }, tag));
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

impl ClassBehavior for Sly2Guard {
    fn ticks(&self) -> bool {
        true
    }

    /// Option 233 called by a script: adds an attack (an action object, by ID) to the guard (6.1).
    fn action(&mut self, world: &mut World, me: Handle, id: u16, args: &[crate::object::Arg]) -> bool {
        // Option 1438 on Rajan (class 61): 1 frames Murray and him as a pair (the pair view at priority 6), 0 ends
        // it (camera.md 2.1).
        if id == PAIR_FRAMING && world.class(me) == Some(RAJAN_CLASS) {
            let on = args.iter().any(|a| matches!(*a, crate::object::Arg::Int(1) | crate::object::Arg::Short(_, 1)));
            let murray = world.handles().find(|&h| world.class(h) == Some(MURRAY_CLASS));
            world.shared.camera_pair = if on { murray.map(|m| (m, me)) } else { None };
            return true;
        }
        if id != opt::ACTIONS {
            return false;
        }
        for a in args {
            let oid = match *a {
                crate::object::Arg::Int(n) => n,
                crate::object::Arg::Short(_, n) => i32::from(n),
                _ => continue,
            };
            if let Some(at) = world.find_sly2_id(oid, Some(me)).and_then(|o| attack_of(world, o))
                && self.attacks.len() < 8
                && !self.attacks.iter().any(|x| x.action == at.action && at.action >= 0)
            {
                self.attacks.push(at);
            }
        }
        true
    }

    fn post_load(&mut self, cx: &mut Cx<'_>) {
        // Patrol (5): option 273 names the guard's route, a command list (class 113) it runs while free.
        if let Some(list) = cx
            .world
            .options(cx.me)
            .and_then(|o| o.i32(opt::ROUTE))
            .and_then(|id| cx.world.find_sly2_id(id, Some(cx.me)))
            && cx.world.class(list) == Some(113)
        {
            self.route = Some(list);
        }
        let episode = super::sly3::pocket_row(cx.world, cx.world.shared.episode as usize); // Sly 3 hook: row e − 2
        if !self.swarmer
            && let Some(row) = cx.world.shared.pockets.as_ref().and_then(|p| p.row(episode)).copied()
        {
            self.pocket.fill(&row, cx.rng, |_| false);
        }
        // A task item in its pocket (option 309 names its placement; pickpocket-and-pickups.md 5: a task item can be
        // a pocket prize): the last entry, taken by a pickpocket (m1_heist's guard 11539 holds 123938, for 1900).
        let slot = cx.world.slot(cx.me);
        let named: Vec<i32> = cx
            .world
            .sly2
            .as_deref()
            .map(|l| {
                l.actions
                    .iter()
                    .filter(|(s, id, _)| Some(*s) == slot && *id == opt::POCKET_ITEM)
                    .flat_map(|(_, _, args)| {
                        args.iter().filter_map(|a| if let crate::object::Arg::Int(n) = *a { Some(n) } else { None })
                    })
                    .collect()
            })
            .unwrap_or_default();
        for id in named {
            let item = cx
                .world
                .find_sly2_id(id, Some(cx.me))
                .map(|h| super::sly2_commands::placed_root(cx.world, h).unwrap_or(h))
                .filter(|&h| cx.world.class(h) == Some(super::sly2_pickups::class::TASK_ITEM));
            if let Some(h) = item {
                self.pocket_item = Some(h);
                self.pocket.entries.push(crate::gang::pocket::Entry::Prize(POCKET_TASK_ITEM));
            }
        }
    }

    fn update(&mut self, cx: &mut Cx<'_>) {
        if self.held {
            return;
        }
        if let Some((v, t)) = self.flight {
            self.fly(cx, v, t);
            return;
        }
        self.take_notices(cx);
        if self.knocked_out() {
            // A knocked-out swarming creature leaves the world after a moment, freeing its pool copy for the
            // generators (missions.md 4.3: the siege's ten rats from a pool of three). *Stand-in*: what becomes of
            // a knocked-out creature is not specified; Sly 3 removes it with its knock-out clip (guards.md 4b).
            if self.swarmer && cx.world.sly2.is_some() {
                self.down_for += cx.dt;
                if self.down_for >= SWARMER_LINGER {
                    cx.world.set_in_world(cx.me, false);
                }
            }
            return;
        }
        // Kept finite so a bad value cannot stop the attacks for good.
        self.attack_wait = if self.attack_wait.is_finite() { (self.attack_wait - cx.dt).max(0.0) } else { 0.0 };
        let Some(me) = cx.world.position(cx.me) else { return };
        let player = cx.world.player_target();
        let target = player.and_then(|p| cx.world.position(p));
        // An escort job (guards.md 4.4): it runs its list from where it stopped (state 0) until the player is outside
        // its detector's second volume (option 316); then it stops and faces the player (1) until the player is back
        // inside the view volume (option 315); waiting longer than the give-up wait (option 1121), it gives up (2):
        // task event 51 with itself, and the escort ends. Without a second volume the view volume serves for both.
        if let Some(mut e) = self.escort {
            let inside = |v: Option<Handle>| {
                target.is_some_and(|p| {
                    v.and_then(|v| super::sly2_props::volume_box(cx.world, v)).is_some_and(|b| {
                        super::sly2_props::in_volume(&b, [p[0], p[1], p[2] + super::sly2_sensors::CHARACTER_CENTRE])
                    })
                })
            };
            let walking = if e.state == 0 { inside(self.second.or(self.view)) } else { inside(self.view) };
            if walking {
                e.state = 0;
                e.out_for = 0.0;
            } else {
                e.state = 1;
                e.out_for += cx.dt;
                if let Some(p) = target {
                    self.face(p, me, cx.dt);
                    self.place(cx.world, cx.me, me);
                }
                let give_up = cx.world.options(cx.me).and_then(|o| o.f32(ESCORT_GIVE_UP)).unwrap_or(ESCORT_WAIT);
                if e.out_for > give_up {
                    self.escort = None;
                    self.commands = None;
                    super::sly2_props::send_task_event_from(cx.world, task_events::ESCORT_GAVE_UP, Some(cx.me));
                    return;
                }
            }
            self.escort = Some(e);
            if e.state != 0 {
                return;
            }
        }
        // On patrol with no list running, it starts its route again.
        if self.commands.is_none()
            && self.job == Job::Patrol
            && let Some(list) = self.route
        {
            self.commands = Some(super::sly2_commands::CommandRun::new(list));
        }
        // A command list (its route, or one it was told to run) drives it while it is free (patrol, return),
        // alternating run and pause times (commands 1 and 2): standing still while a pause lasts.
        if matches!(self.job, Job::Patrol | Job::Return)
            && let Some(mut run) = self.commands.take()
        {
            self.route_clock -= cx.dt;
            if self.route_clock <= -self.route_pause {
                // A new run time, then a pause time, drawn from the list's ranges (no run range: no pauses).
                let draw =
                    |rng: &mut crate::game::rng::Rng, r: Option<[f32; 2]>| r.map(|[a, b]| rng.range(a, b.max(a)));
                self.route_clock = draw(cx.rng, run.run_range).unwrap_or(f32::INFINITY);
                self.route_pause = draw(cx.rng, run.pause_range).unwrap_or(0.0);
            }
            let pausing = self.route_clock < 0.0;
            let mut more = true;
            if !pausing {
                let arrived = run.wait < 0.0;
                run.wait = run.wait.max(0.0);
                let (step, go_on) = super::sly2_commands::step_commands(cx, &mut run, arrived);
                more = go_on;
                match step {
                    super::sly2_commands::Step::Look(p) => {
                        self.face(p, me, cx.dt);
                        self.place(cx.world, cx.me, me);
                    }
                    super::sly2_commands::Step::GoTo(p, mut speed) => {
                        // An escort's speed follows its distance to the player (guards.md 4.4).
                        if self.escort.is_some() {
                            speed *= escort_speed(cx.world.options(cx.me), target.map(|t| length(sub(t, me))));
                        }
                        // Along a curve, the step physics (guards.md 5); a use's move to a marker's floor too. Getting on
                        // a curve (606), and moving along a rail, pipe or ladder it got on, goes straight from point to
                        // point, at their height.
                        let riding = run.using && !run.ballistic;
                        self.on_curve = !run.path.is_empty() && !riding;
                        self.ballistic = run.ballistic;
                        let left = if riding { self.ride(cx, p, speed) } else { self.walk(cx, p, speed, 30.0) };
                        self.on_curve = false;
                        self.ballistic = false;
                        if left <= 0.0 {
                            // Arrived: the next step moves past the command.
                            run.wait = -1.0;
                        }
                    }
                    super::sly2_commands::Step::Idle => {}
                }
            }
            if more {
                self.commands = Some(run);
            } else if self.escort.is_some() {
                // The list's end ends the escort.
                self.escort = None;
            }
        }
        // An escorted character does not react to the player it walks with, nor does one running a list a sequence
        // or script gave it (*stand-in*: its reaction job's handling of the player is not specified; m1_boss's 1732
        // has the reset Dimitri walk lists 1726 to 1729 with Sly beside him).
        if self.escort.is_some() || self.commands.as_ref().is_some_and(|c| c.told) {
            return;
        }
        // Sight (3).
        if let Some(p) = target {
            if self.sees(cx, p, player) {
                // Task event 19 when the detector's entry goes to "seen", with the detector's owner (missions.md
                // 4.3: the follow job fails when Dimitri sees the player).
                if self.sight != 1 {
                    super::sly2_props::send_task_event_from(cx.world, task_events::SEEN, Some(cx.me));
                }
                self.sight = 1;
                self.last_seen = cx.time;
                if self.job != Job::Pursue {
                    self.job = Job::Pursue;
                }
            } else if self.sight == 1 {
                self.sight = 2;
            }
        }
        match self.job {
            Job::Pursue => {
                let Some(p) = target.filter(|_| cx.time - self.last_seen <= LOST_AFTER) else {
                    // Lost: back to its post.
                    self.sight = 0;
                    self.job = Job::Return;
                    return;
                };
                if cx.time - self.last_alarm >= ALARM_REPEAT {
                    self.last_alarm = cx.time;
                    make_noise(cx.world, 710, me, Some(cx.me), player, cx.time);
                }
                let o = cx.world.options(cx.me);
                let near = o.and_then(|o| o.f32(opt::NEAR)).unwrap_or(DEFAULT_RANGES.0);
                let far = o.and_then(|o| o.f32(opt::FAR)).unwrap_or(DEFAULT_RANGES.1);
                let d = libm_hypot(p[0] - me[0], p[1] - me[1]);
                let stop = if d > far { near } else { near * 0.5 };
                self.walk(cx, p, CHASE_SPEED, stop.min(self.attacks.iter().map(|a| a.distance[1]).fold(0.0, f32::max)));
                // An attack playing: its strike lands once while its part is on and the target is in reach.
                if let Some(mut act) = self.acting.take() {
                    act.t += cx.dt;
                    let a = act.attack;
                    let me = cx.world.position(cx.me).unwrap_or(me);
                    let reach = libm_hypot(p[0] - me[0], p[1] - me[1]) <= a.distance[1];
                    for (i, &(on, off, tag)) in a.strike[..a.windows as usize].iter().enumerate() {
                        if act.landed & (1 << i) == 0 && reach && act.t >= on && act.t <= off {
                            act.landed |= 1 << i;
                            self.strike(cx, player, me, Some(tag));
                        }
                    }
                    if act.t < a.length {
                        self.acting = Some(act);
                    } else {
                        self.attack_wait = cx.rng.range(a.wait[0], a.wait[1].max(a.wait[0]));
                    }
                } else if self.attack_wait <= 0.0 {
                    // Attack (6.1) when an action's ranges hold.
                    let me = cx.world.position(cx.me).unwrap_or(me);
                    let d = libm_hypot(p[0] - me[0], p[1] - me[1]);
                    let dz = p[2] - me[2];
                    let off = {
                        let want = crate::math::atan2(p[1] - me[1], p[0] - me[0]);
                        let mut a = want - self.yaw;
                        while a > core::f32::consts::PI {
                            a -= 2.0 * core::f32::consts::PI;
                        }
                        while a < -core::f32::consts::PI {
                            a += 2.0 * core::f32::consts::PI;
                        }
                        a.abs()
                    };
                    let (now, counted, allowed_at) = (cx.time, self.counted_hits, self.second_allowed_at);
                    let chosen = self.attacks.iter().copied().find(|a| {
                        allowed(a.action, counted, now, allowed_at)
                            && d >= a.distance[0]
                            && d <= a.distance[1]
                            && dz >= a.height[0]
                            && dz <= a.height[1]
                            && off <= a.half_angle + 0.005 * d
                    });
                    match chosen {
                        Some(a) => {
                            // Before an action the guard raises event 24 (object, action) for the scripts.
                            cx.raise(
                                EVENT_ACTION,
                                alloc::vec![
                                    script::Value::Object(Some(cx.me.to_script())),
                                    script::Value::Int(a.action),
                                ],
                            );
                            if a.action == bison::SECOND_ACTION {
                                let [lo, hi] = bison::SECOND_INTERVAL;
                                self.second_allowed_at = cx.time + cx.rng.range(lo, hi);
                            }
                            if a.length > 0.0 {
                                // Played (6.4): it strikes while its clip's damage part is on.
                                self.acting = Some(Acting { attack: a, t: 0.0, landed: 0 });
                            } else {
                                // No clip: the strike lands at once.
                                self.strike(cx, player, me, None);
                                self.attack_wait = cx.rng.range(a.wait[0], a.wait[1].max(a.wait[0]));
                            }
                        }
                        None => self.attack_wait = 0.25,
                    }
                }
            }
            Job::Investigate { at, look, time } => {
                let time = time + cx.dt;
                let left = self.walk(cx, at, WALK_SPEED, 50.0);
                let look = if left <= 0.0 || (self.swarmer && time >= SWARMER_SEARCH) { look - cx.dt } else { look };
                self.job = if look <= 0.0 { Job::Return } else { Job::Investigate { at, look, time } };
            }
            Job::Return => {
                if self.walk(cx, self.post, WALK_SPEED, 10.0) <= 0.0 {
                    self.job = Job::Patrol;
                }
            }
            Job::Patrol => {}
            Job::KnockedOut => {}
        }
        // Hearing (4.2): only while free.
        if matches!(self.job, Job::Patrol | Job::Return)
            && let Some(at) = self.pick_noise(cx, me)
        {
            let look = cx.rng.range(5.5, 6.5);
            // Task event 22 on entering investigate (state 12), with the guard (missions.md 4.3).
            super::sly2_props::send_task_event_from(cx.world, task_events::INVESTIGATING, Some(cx.me));
            self.job = Job::Investigate { at, look, time: 0.0 };
        }
    }
}

/// A noise template (class 117, guards.md 4.1). Its method, option 1095 (scripts.md: script ID 214), makes a noise
/// from the template at a position, owned by an object (or nobody), and gives back the noise object. The noise the
/// guards hear goes to `World::shared.noises`; the Sly 2 script host turns the call's result into a new run-time
/// noise object (`Sly2Level::noise_objects`, destroyed when the noise expires) whose investigation point moves the
/// noise. Called without that host, the result is the template.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoiseTemplate {
    /// Noises made from it.
    pub made: u32,
}

impl ClassBehavior for NoiseTemplate {
    fn action(&mut self, world: &mut World, me: Handle, id: u16, args: &[crate::object::Arg]) -> bool {
        if id != opt::NEW_NOISE {
            return false;
        }
        let at = args.iter().find_map(|a| match *a {
            crate::object::Arg::Vector(_, v) => Some(v),
            _ => None,
        });
        let owner = args.iter().find_map(|a| match *a {
            crate::object::Arg::Int(id) => world.find_sly2_id(id, Some(me)),
            crate::object::Arg::Short(6, oid) if oid >= 0 => world.find_nearest(oid, Some(me)),
            _ => None,
        });
        let at = at.or_else(|| world.position(me)).unwrap_or([0.0; 3]);
        let template = world.sly2_id(me).unwrap_or(-1);
        let now = world.shared.time;
        make_noise(world, template, at, owner, None, now);
        self.made += 1;
        world.action_result = Some(me);
        true
    }
}

/// The class of noise templates.
pub const NOISE_TEMPLATE_CLASS: i16 = 117;

/// The behaviour of a Sly 2 object, from its class.
pub fn for_class(world: &World, h: Handle) -> Behavior {
    match world.class(h) {
        Some(class::GUARD | class::SWARMER | class::BOSS_FIRST..=class::BOSS_LAST) => {
            Behavior::Sly2Guard(Box::new(Sly2Guard::new(world, h)))
        }
        Some(NOISE_TEMPLATE_CLASS) => Behavior::Sly2Noise(Box::default()),
        Some(85) => Behavior::Sly2Laser(Box::new(super::sly2_sensors::Laser::new(world, h))),
        Some(83) => Behavior::Sly2Pad(Box::default()),
        Some(16) => Behavior::Sly2Detector(Box::new(super::sly2_sensors::Detector::new(world, h))),
        Some(98) => Behavior::Sly2Prop(Box::new(super::sly2_props::Prop::new(world, h))),
        Some(114) => Behavior::Sly2Sequence(Box::default()),
        Some(29) => Behavior::Sly2Emitter(Box::default()),
        Some(31..=33) => Behavior::Sly2Explosion(Box::default()),
        Some(89) => Behavior::Sly2Water(Box::default()),
        Some(88) => Behavior::Sly2Barrel(Box::default()),
        Some(79 | 81 | 82) => Behavior::Sly2Thrown(Box::default()),
        Some(152) => Behavior::Sly2SoundManager(Box::default()),
        Some(super::sly2_vault::VAULT_CLASS) => Behavior::Sly2Vault(Box::default()),
        Some(113) => Behavior::Sly2Commands(Box::new(super::sly2_commands::CommandList::new(world, h))),
        Some(24 | 25) => Behavior::Sly2Volume(Box::default()),
        Some(c @ 91..=95) => super::sly2_pickups::Sly2Pickup::new(world, h, c)
            .map_or(Behavior::None, |p| Behavior::Sly2Pickup(Box::new(p))),
        _ => Behavior::None,
    }
}

/// Attaches the Sly 2 behaviours to every object of a Sly 2 world (in the world, not removed at start).
pub fn attach(world: &mut World) {
    if world.sly2.is_none() {
        return;
    }
    let handles: Vec<Handle> = world.handles().collect();
    for h in handles {
        let b = for_class(world, h);
        if !matches!(b, Behavior::None) {
            world.set_behavior(h, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::progress::Progress;
    use crate::game::systems::{FrameInput, Systems};
    use crate::game::{Game, GameConfig};
    use crate::world::WorldInfo;
    use crate::world::tests::fixture::{Fixture, at};

    #[test]
    fn noises_grow_and_expire() {
        let n = Noise {
            position: [0.0; 3],
            owner: None,
            target: None,
            kind: 0,
            radius: 1000.0,
            height: [-200.0, 500.0],
            lifetime: 0.5,
            seen: false,
            born: 0.0,
        };
        assert!(n.reaches([140.0, 0.0, 0.0], 0.0) && !n.reaches([160.0, 0.0, 0.0], 0.0), "15 % at birth");
        assert!(n.reaches([990.0, 0.0, 0.0], 0.5), "full radius after min(lifetime, 1)");
        assert!(!n.reaches([0.0, 0.0, 600.0], 0.5), "outside the height range");
        assert!(n.alive(0.5) && !n.alive(0.6));
        assert_eq!(fixed_template(710), Some((4000.0, 0.5, false, 4)));
    }

    fn guard_game() -> (Game, Handle, Handle) {
        let mut f = Fixture::new();
        f.top(58, 50, at(0.0, 0.0, 0.0));
        f.top(7, 51, at(2000.0, 0.0, 0.0));
        let world = f.world(WorldInfo::default());
        let mut g =
            Game::new(world, Progress::new_game(), Systems::null(), GameConfig { seed: 1, ..Default::default() });
        let guard = g.world.find_oid(50, None).unwrap();
        let player = g.world.find_oid(51, None).unwrap();
        let b = Behavior::Sly2Guard(Box::new(Sly2Guard::new(&g.world, guard)));
        g.world.set_behavior(guard, b);
        g.world.player = Some(player);
        (g, guard, player)
    }

    fn guard(g: &Game, h: Handle) -> &Sly2Guard {
        match g.world.behavior(h) {
            Some(Behavior::Sly2Guard(x)) => x,
            _ => panic!("not a Sly 2 guard"),
        }
    }

    #[test]
    fn non_finite_attack_settings_fall_back_to_the_defaults() {
        use crate::object::OptionValue;
        let (mut g, gh, _) = guard_game();
        g.world.set_option(gh, opt::ACT_WAIT, OptionValue::Pair([f32::NAN, f32::NAN]));
        g.world.set_option(gh, opt::ACT_DISTANCE, OptionValue::Pair([0.0, f32::INFINITY]));
        g.world.set_option(gh, opt::ACT_ANGLE, OptionValue::Float(f32::NAN));
        let a = attack_of(&g.world, gh).expect("an attack");
        let d = default_attack();
        assert_eq!((a.wait, a.distance, a.half_angle), (d.wait, d.distance, d.half_angle));
    }

    #[test]
    fn guards_see_chase_attack_and_lose_the_player() {
        let (mut g, gh, ph) = guard_game();
        g.step_fixed(&FrameInput::default());
        assert_eq!(guard(&g, gh).sight, 0, "2,000 ahead is beyond the view volume");
        g.world.set_position(ph, [600.0, 0.0, 0.0]);
        g.step_fixed(&FrameInput::default());
        assert_eq!(guard(&g, gh).job, Job::Pursue);
        assert!(g.world.shared.noises.iter().any(|n| n.kind == 4), "an alarm about the target");
        for _ in 0..120 {
            g.step_fixed(&FrameInput::default());
        }
        assert!(g.world.position(gh).unwrap()[0] > 200.0, "closes in");
        assert!(g.world.shared.gang_hits.iter().any(|h| h.amount == 10.0 && h.kind == 0x200), "strikes the player");
        // Behind the guard and far away: lost, then back to its post after 5 s.
        g.world.set_position(ph, [-5000.0, 0.0, 0.0]);
        for _ in 0..(60 * 6) {
            g.step_fixed(&FrameInput::default());
        }
        assert!(matches!(guard(&g, gh).job, Job::Return | Job::Patrol | Job::Investigate { .. }));
    }

    #[test]
    fn surprise_hits_knock_out_and_spill_coins() {
        let (mut g, gh, ph) = guard_game();
        if let Some(Behavior::Sly2Guard(x)) = g.world.behavior_mut(gh) {
            x.pocket.entries = alloc::vec![Entry::Coins(5), Entry::Coins(4), Entry::Prize(1116)];
        }
        // A pickpocket takes the first entry.
        g.world.notify(gh, Notice::Pickpocket(ph));
        g.step_fixed(&FrameInput::default());
        assert_eq!(g.world.shared.picked, alloc::vec![Entry::Coins(5)]);
        // Unseen from behind: one hit knocks out, and half the coins left (4 → 2) spill.
        g.world.set_position(ph, [-300.0, 0.0, 0.0]);
        g.world.notify(gh, Notice::Attack { by: ph, kind: 1 });
        g.step_fixed(&FrameInput::default());
        assert!(guard(&g, gh).knocked_out());
        assert_eq!(g.world.shared.coin_drops, alloc::vec![([0.0, 0.0, 0.0], 2)]);
    }

    #[test]
    fn guards_run_command_lists() {
        use crate::behavior::sly2_commands::{Command, CommandList, run_commands};
        use crate::object::Arg;
        let (mut g, gh, ph) = guard_game();
        // The player far behind (unseen); its object also holds the list, and is where command 7 walks to.
        g.world.set_position(ph, [-50000.0, 0.0, 0.0]);
        let list = ph;
        let commands = alloc::vec![
            Command { kind: 5, args: alloc::vec![Arg::Float(0.5)] },
            Command { kind: 9, args: alloc::vec![Arg::Int(1)] },
            Command { kind: 7, args: alloc::vec![Arg::Short(6, 51), Arg::Float(400.0), Arg::Int(-1)] },
        ];
        g.world.set_behavior(list, Behavior::Sly2Commands(Box::new(CommandList { commands })));
        assert!(run_commands(&mut g.world, gh, list));
        for _ in 0..20 {
            g.step_fixed(&FrameInput::default());
        }
        assert_eq!(g.world.position(gh).unwrap()[0], 0.0, "waits 0.5 s first");
        for _ in 0..60 {
            g.step_fixed(&FrameInput::default());
        }
        assert!(g.world.position(gh).unwrap()[0] < -100.0, "then walks toward the object");
    }
}

#[cfg(test)]
mod combat_tests {
    use super::*;

    #[test]
    fn bison_second_attack_waits_for_twelve_counted_hits() {
        assert!(allowed(19643, 0, 0.0, 0.0));
        assert!(!allowed(bison::SECOND_ACTION, 11, 10.0, 0.0));
        assert!(allowed(bison::SECOND_ACTION, 12, 10.0, 0.0));
        assert!(!allowed(bison::SECOND_ACTION, 12, 10.0, 12.0));
    }
}
