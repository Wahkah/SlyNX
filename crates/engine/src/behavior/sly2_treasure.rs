//! Carried treasures of Sly 2 (class 103) and the stands that hold them (class 37, a kind of interaction spot):
//! pickpocket-and-pickups.md 7, characters.md 2, saving.md 2.
//!
//! - The world's one class-103 object lists the treasures it can be (option 1152: identifier, loot record, object).
//!   A stand holds one of them by identifier: at load the one of its option 1167, later what scripts put on it
//!   (script ID 736, option 1168; −1 none). A character carries one (`Treasures::carried`, saved as `oidBooty`).
//! - Scripts ask a stand (script ID 735, option 1170) or a character (735, option 752) for its treasure, set a
//!   character's (736, option 753) and have him put it back (738, option 755). They read a treasure's identifier with
//!   script ID 831 (option 1158) and its carrier with 1012 (option 1166).
//! - **Using a stand** (Circle): the character takes what it holds, puts down what he carries, or swaps the two. A
//!   locked stand, or one that accepts another kind (option 1171), only gives task event 50. Taking gives task events
//!   26 and 47; putting down 27 and the stand's own task requests (option 1076).
//! - **Any hit** makes the carrier drop it (every definition on the disc has the fragile flag, option 1162): task
//!   event 48, with the treasure.
//!
//! *Stand-ins* `[I]`:
//! - a dropped treasure is back on its stand at once (the game throws it and returns it after 5 s), and one taken from
//!   a stand is in hand at once (the game flies it there); the carried treasure is not drawn;
//! - the game's one object per treasure is one object here, which answers for the treasure last asked about;
//! - treasures without the "during a job" flag (those of the hubs, for the safe house) can't be taken yet, so
//!   the carrying time of the timed ones (option 1173) is not counted.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::object::{Arg, Handle, OptionValue};
use crate::world::World;

/// The treasure class and the stands' class.
pub const TREASURE_CLASS: i16 = 103;
/// See [`TREASURE_CLASS`].
pub const STAND_CLASS: i16 = 37;

/// Option IDs (stream), with their script IDs in the module's notes.
pub mod opt {
    /// Treasure: a definition (identifier, loot record, kind).
    pub const DEFINITION: u16 = 1152;
    /// Treasure: the first plain option of every definition.
    pub const EACH: u16 = 1155;
    /// Treasure: this definition may be taken during a job.
    pub const IN_JOB: u16 = 1163;
    /// Treasure: its identifier (getter).
    pub const IDENT: u16 = 1158;
    /// Treasure: its carrier (getter).
    pub const CARRIER: u16 = 1166;
    /// Stand: the treasure it holds at load.
    pub const FIRST: u16 = 1167;
    /// Stand: put a treasure on it (method).
    pub const PUT: u16 = 1168;
    /// Stand: locked.
    pub const LOCKED: u16 = 1169;
    /// Stand: the treasure it holds (getter).
    pub const HELD: u16 = 1170;
    /// Stand: the only kind of treasure it accepts (−1 any).
    pub const ACCEPTS: u16 = 1171;
    /// Interaction spot: whether it can be used (0 no).
    pub const USABLE: u16 = 1081;
    /// Character: the treasure carried (getter).
    pub const CARRIED: u16 = 752;
    /// Character: carry a treasure (method).
    pub const CARRY: u16 = 753;
    /// Character: put the treasure back (method).
    pub const PUT_BACK: u16 = 755;
}

/// Task events: a treasure was put down, taken, lost, or its stand refused the character.
pub const PUT_DOWN: u32 = 27;
/// See [`PUT_DOWN`].
pub const TAKEN: u32 = 47;
/// See [`PUT_DOWN`].
pub const LOST: u32 = 48;
/// See [`PUT_DOWN`].
pub const REFUSED: u32 = 50;

/// The treasure of a stand that names none (option 1167's default).
const FIRST_DEFAULT: i32 = 700;

/// Where the world's treasures are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Treasures {
    /// What stands hold since a script or a character changed it, by slot (−1 nothing).
    stands: BTreeMap<u32, i32>,
    /// What each character carries, by class (53 Sly, 55 Bentley, 54 Murray), and the stand it was taken from.
    pub carried: BTreeMap<i16, (i32, Option<u32>)>,
    /// The identifier and carrier (slot) the treasure object answers with.
    shown: (i32, Option<u32>),
}

fn treasures(world: &World) -> Option<&Treasures> {
    world.sly2.as_deref().map(|l| &l.treasures)
}

fn treasure_object(world: &World) -> Option<Handle> {
    world.slots_of_class(TREASURE_CLASS).first().and_then(|&s| world.handle(s))
}

/// A treasure definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Definition {
    /// Its kind (−1 none), which a stand can ask for.
    pub kind: i32,
    /// It may be taken during a job.
    pub in_job: bool,
}

/// The definition of treasure `ident`, or `None` when the world lists no such one.
pub fn definition(world: &World, ident: i32) -> Option<Definition> {
    let h = treasure_object(world)?;
    let slot = world.slot(h)?;
    let actions = world.sly2.as_deref()?.actions.iter();
    let (index, kind) =
        actions.filter(|a| a.0 == slot && a.1 == opt::DEFINITION).enumerate().find_map(|(i, a)| match a.2[..] {
            [Arg::Int(id), _, Arg::Int(kind)] if id == ident => Some((i, kind)),
            _ => None,
        })?;
    // The options of one definition follow each other; each has one option 1155, its first plain option.
    let options = world.options(h)?.entries().iter().filter(|o| matches!(o.0, opt::EACH | opt::IN_JOB));
    let own = options.scan(0, |n, o| {
        *n += usize::from(o.0 == opt::EACH);
        Some((*n, o))
    });
    let in_job = own.filter(|(n, _)| *n == index + 1).any(|(_, o)| o.0 == opt::IN_JOB && o.1.as_bool() == Some(true));
    Some(Definition { kind, in_job })
}

/// The treasure `stand` holds.
pub fn held(world: &World, stand: Handle) -> Option<i32> {
    let id = match treasures(world)?.stands.get(&stand.index()) {
        Some(&id) => id,
        None => world.options(stand).and_then(|o| o.i32(opt::FIRST)).unwrap_or(FIRST_DEFAULT),
    };
    definition(world, id).map(|_| id)
}

/// The treasure `who` carries.
pub fn carried(world: &World, who: Handle) -> Option<i32> {
    treasures(world)?.carried.get(&world.class(who)?).map(|c| c.0)
}

/// The world's treasure object, answering for `ident`, or `None` without a treasure.
fn show(world: &mut World, ident: Option<i32>, carrier: Option<Handle>) -> Option<Handle> {
    let h = treasure_object(world)?;
    world.sly2.as_deref_mut()?.treasures.shown = (ident?, carrier.map(Handle::index));
    Some(h)
}

/// A treasure getter's answer: outer `None` when `option` of `h` is not one of them.
pub fn get(world: &mut World, h: Handle, option: u16) -> Option<Option<Handle>> {
    match (world.class(h)?, option) {
        (STAND_CLASS, opt::HELD) => {
            let id = held(world, h);
            Some(show(world, id, None))
        }
        (53..=55, opt::CARRIED) => {
            let id = carried(world, h);
            Some(show(world, id, Some(h)))
        }
        (TREASURE_CLASS, opt::CARRIER) => Some(treasures(world).and_then(|t| t.shown.1).and_then(|s| world.handle(s))),
        _ => None,
    }
}

/// The identifier the treasure object answers with.
pub fn ident(world: &World, h: Handle) -> Option<i32> {
    (world.class(h) == Some(TREASURE_CLASS)).then(|| treasures(world).map_or(-1, |t| t.shown.0))
}

/// A treasure method called by a script; true when handled.
pub fn call(world: &mut World, h: Handle, option: u16, arg: Option<i32>) -> bool {
    match (world.class(h), option) {
        (Some(STAND_CLASS), opt::PUT) => put(world, h, arg.unwrap_or(-1)),
        (Some(53..=55), opt::CARRY) => match arg.filter(|&i| definition(world, i).is_some()) {
            Some(i) => carry(world, h, i, None),
            None => drop(set_carried(world, h, None)),
        },
        (Some(53..=55), opt::PUT_BACK) => put_back(world, h),
        _ => return false,
    }
    true
}

fn put(world: &mut World, stand: Handle, ident: i32) {
    if let Some(l) = world.sly2.as_deref_mut() {
        l.treasures.stands.insert(stand.index(), ident);
    }
}

/// Changes what `who` carries, in the save's `oidBooty` too, and returns what it was. The treasure object gets
/// script event 6 for the treasure let go and 5 for the one taken up.
fn set_carried(world: &mut World, who: Handle, to: Option<(i32, Option<u32>)>) -> Option<(i32, Option<u32>)> {
    let class = world.class(who)?;
    let old = world.sly2.as_deref_mut()?.treasures.carried.remove(&class);
    if old.map(|o| o.0) == to.map(|t| t.0) {
        if let Some(t) = to {
            world.sly2.as_deref_mut()?.treasures.carried.insert(class, t);
        }
        return old;
    }
    if let Some(o) = old
        && let Some(h) = show(world, Some(o.0), Some(who))
    {
        world.raise(h, 6, Vec::new());
    }
    if let Some(t) = to {
        world.sly2.as_deref_mut()?.treasures.carried.insert(class, t);
        if let Some(h) = show(world, Some(t.0), Some(who)) {
            world.raise(h, 5, Vec::new());
        }
    }
    old
}

/// `who` takes up treasure `ident`, from the stand `from` when there is one.
pub fn carry(world: &mut World, who: Handle, ident: i32, from: Option<Handle>) {
    set_carried(world, who, Some((ident, from.map(Handle::index))));
}

/// `who` lets go of his treasure, which goes back on the stand it was taken from.
pub fn put_back(world: &mut World, who: Handle) {
    if let Some((ident, from)) = set_carried(world, who, None)
        && let Some(stand) = from.and_then(|s| world.handle(s))
    {
        put(world, stand, ident);
    }
}

/// `who` loses his treasure to a hit: it goes back, and the job is told (task event 48).
pub fn lose(world: &mut World, who: Handle) {
    if let Some(ident) = carried(world, who) {
        put_back(world, who);
        let object = show(world, Some(ident), Some(who));
        super::sly2_props::send_task_event_from(world, LOST, object);
    }
}

/// Whether `stand` is offered to `who`: it is in the world and on, and there is something to put down or to take (not
/// a treasure for the safe house, see the module's notes).
pub fn offered(world: &World, stand: Handle, who: Handle) -> bool {
    let off = world.options(stand).and_then(|o| o.get(opt::USABLE)).and_then(OptionValue::as_i32) == Some(0);
    world.class(stand) == Some(STAND_CLASS)
        && world.in_world(stand)
        && !off
        && match held(world, stand) {
            Some(i) => definition(world, i).is_some_and(|d| d.in_job),
            None => carried(world, who).is_some(),
        }
}

/// Whether `who` can use `stand` now: offered, unlocked, and of the kind of what he carries.
pub fn usable(world: &World, stand: Handle, who: Handle) -> bool {
    let options = world.options(stand);
    let locked = options.and_then(|o| o.get(opt::LOCKED)).and_then(OptionValue::as_bool) == Some(true);
    let accepts = options.and_then(|o| o.i32(opt::ACCEPTS)).unwrap_or(-1);
    let kind = carried(world, who).and_then(|i| definition(world, i)).map(|d| d.kind);
    offered(world, stand, who) && !locked && (accepts == -1 || kind.is_none_or(|k| k == accepts))
}

/// What using a stand did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    /// Nothing: refused.
    Refused,
    /// The character only took the treasure.
    Took,
    /// He put his down (and took the one that was there, if any).
    Put,
}

/// `who` uses `stand`: what he carries goes on it and he takes what it held.
pub fn use_stand(world: &mut World, stand: Handle, who: Handle) -> Use {
    use super::sly2_props::{send_task_event_from, task_event};
    if !usable(world, stand, who) {
        send_task_event_from(world, REFUSED, Some(stand));
        return Use::Refused;
    }
    let taken = held(world, stand);
    let given = carried(world, who);
    put(world, stand, given.unwrap_or(-1));
    set_carried(world, who, taken.map(|i| (i, Some(stand.index()))));
    if given.is_some() {
        send_task_event_from(world, PUT_DOWN, Some(stand));
    }
    if taken.is_some() {
        send_task_event_from(world, task_event::ENTERED, Some(stand));
        let object = show(world, taken, Some(who));
        send_task_event_from(world, TAKEN, object);
    }
    if given.is_some() { Use::Put } else { Use::Took }
}

/// What the characters carry, by class, for the save's `oidBooty` and for the next world.
pub fn carried_all(world: &World) -> Vec<(i16, i32)> {
    treasures(world).map(|t| t.carried.iter().map(|(&c, v)| (c, v.0)).collect()).unwrap_or_default()
}

/// Gives the characters what they carried in the world before (their stands are not in this one).
pub fn restore(world: &mut World, carried: &[(i16, i32)]) {
    let known: Vec<(i16, i32)> = carried.iter().copied().filter(|&(_, i)| definition(world, i).is_some()).collect();
    if let Some(l) = world.sly2.as_deref_mut() {
        l.treasures.carried = known.into_iter().map(|(c, i)| (c, (i, None))).collect();
    }
}
