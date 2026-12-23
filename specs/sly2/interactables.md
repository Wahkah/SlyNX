---
id: sly2-behaviour-interactables
title: Sly 2 interactables - pads, trigger volumes, breakable props, hiding barrels, barriers, water, thrown objects
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 USA (SCUS-97316) image; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; all 43 worlds
    used_for: >-
      a scratch walk of every package of all 43 worlds: records per class, the packages that hold them, live
      instances at world start (placement multiplicity), every option ID and value on classes 9, 22, 24, 25, 27, 79,
      83, 86, 88, 89, 98; ordered option lists of individual objects (test vectors); the option table entries
      (virtual address 0x002AC880, 40-byte entries) for the options cited, read from the executable after the hash
      check; the constants 200 at 0x002BC9C8 and 500 at 0x002BC9E0
  - kind: reference-project
    what: >-
      SafeHouse @ c70803ce (2026-11-12), Sly2-Release/pad.cpp, trigger.cpp, breakable.cpp, hide.cpp, barrier.cpp,
      water.cpp, projectile.cpp, damage.cpp, activate.cpp, cls.cpp; tools/sly2_classes.py and sly2_world.py
      (earlier reference-side research)
    used_for: >-
      which class does what, state rules, timings and defaults marked [R]; every option meaning was checked
      against the option table entry it names (field offset or method) and against the values found on the disc
  - kind: reference-project
    what: sly2-decomp @ 33e2bab9 (GPL-3.0; facts only), the symbol map for the class loaders
    used_for: which classes share a loader layout (cross-check only)
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release/interact.cpp, jt.cpp (the Circle-button choice, interaction kind 8) (2026-11-26)
    used_for: class 27 as the crawl space (section 9) [R]
  - kind: disc
    what: SCUS-97316 row 4 (`1_nightclub/03_0x03e`) walked 2026-11-26 (2,965 bodies, 0 failures); crawl space 124027, volume 133043 and their modules in `f_nightclub_disco_rig`
    used_for: section 9's class-27 example [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release/projectile.cpp (2026-12-23)
    used_for: when a flight ends (section 8) [R]
  - kind: executable
    what: SCUS_973.16 (SHA-256 a511a94b…6a73), the class-98 contact test 0x001BADF0, the volume update 0x00149440, the barrel choice at 0x00198158 to 0x001981D0, option-table entry 832 (2026-12-23)
    used_for: sections 3.2, 4 and 5 where dated 2026-12-23 [X]
  - kind: executable
    what: SCUS_973.16 (same hash), routines 0x001BAED8, 0x00184028, 0x00184040, 0x00183F08, 0x00183F50, 0x00184238, 0x00194688, 0x00194A40, 0x001938C0, constants 0x002BF660 (250), 0x002BF664 (1000), 0x002BE900 (1000) and option-table entries 1029, 1047, 1068 to 1084; the disc's values of 1069, 1073, 1074, 1081, 1082 and 1084 on classes 35 to 37 (2026-12-23)
    used_for: script IDs 930 and 936 (section 3.2) and who may use a spot, how near and which one answers (section 9) [X] [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release/jt.cpp, breakable.cpp (2026-12-23)
    used_for: the defaults of a spot's set and what a scripted hit leaves out [R]
  - kind: disc
    what: "all 43 worlds: classes 9, 11, 12, 13, 19, 27, 38, 39, 40 with options, lengths and counts; the climbing, rope and side-step clips of the three characters (2026-12-23)"
    used_for: section 5b, everything marked [D]
  - kind: executable
    what: >-
      SCUS_973.16 (hash above): the start values of classes 11, 12, 13, 19, 27, 34, 38, 39; the search 0x0019B110 with its
      constants 0x002BF8E0 to 0x002BF90C; the climb set-up 0x0019DE10, limits 0x0019E110 and thresholds 0x0019E1E0;
      the edge-hang numbers 0x002BF740 and 0x002BF8A4; the Circle choice on the ground 0x001938C0 (2026-12-23)
    used_for: section 5b, everything marked [X]
  - kind: reference-project
    what: "SafeHouse @ c70803ce, Sly2-Release/jumptgt.cpp, jump.cpp, jumpledge.cpp, climb.cpp, climbsurf.cpp, interact.cpp, jt.cpp (2026-12-23)"
    used_for: section 5b, everything marked [R]
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 interactables

A delta of [../sly1/interactables.md](../sly1/interactables.md). Sly 2 keeps the same ideas (things that react when
touched, hit or entered) but stores them differently: buttons became **pads**, Sly 1's many breakable classes became
one **reactive prop** class driven by an event list in its options, hiding baskets became **hiding barrels**, and
hazard volumes are gone (damage comes from contact values on objects, section 8). Class IDs are those of
[object-stream.md](object-stream.md) section 3; option IDs are stream option IDs (the index into the executable's
option table, [object-stream.md](object-stream.md) 1.1). Tags as in [../sly1/gameplay-overview.md](../sly1/gameplay-overview.md).

What is **not** here: lasers and alarms ([alarms-sensors.md](alarms-sensors.md)), the pickpocket item dispenser (class
99, `pickpocket_item_dispenser`) and pickups ([pickpocket-and-pickups.md](pickpocket-and-pickups.md)), gadget objects
(classes 100 to 102, [gadgets.md](gadgets.md)), mission waypoints (class 107, [missions.md](missions.md)).

## 1. Counts

Records are object records in package object lists, top-level and nested; "live" counts every record once per
instance of its package that exists when the world starts (the package's own copy when it is kept in place, plus one
per placement in a live package, recursively) [D]. Objects that scripts create later (thrown ammo, for example) are
not live at start [D]. Records nested inside other solid bodies are not multiplied [I: a lower bound for those].

| Class | Role (ours) | Records | Live at start, all worlds | Packages (most common) [D] |
|---:|---|---:|---:|---|
| 98 | reactive prop (section 3) | 574 top + 43 nested | 4,071 | `i_palace_ext_bombbridge` 17, `i_barrel_single` 10, `c_fragile_bottle` 8, `c_chair` 8, `p_wolf_statue` 7, `p_armor` 7 |
| 83 | pad (section 2) | 68 + 24 | 240 | `c_sawmill_bearcave` 14, `p_bouncer_neela` 9, `a_bouncer_bellows` 5, `c_bouncer_tarp` 4, `i_basket_bouncer` 3, `jb_seesaw` |
| 24 | trigger volume (section 4) | 320 | 333 | `p_castle_ext_heist` 27, `jb_intro_rig` 16, `f_nightclub_cellar_rig` 13 |
| 25 | trigger volume (same rules) | 2 | — | `f_nightclub_heist_rig`, `i_temple_int_recon` |
| 86 | barrier (section 6) | 51 + 58 | 49 | `jb_intro` 8, `jb_intro_chase` 6 |
| 88 | hiding barrel (section 5) | 8 | 41 | `i_tnt_barrel` 2, `c_barrel_hide` 2, `disguise_barrel`, `disguise_barrel_static`, `p_hide_barrel_static`, `a_tnt_barrel` |
| 89 | water (section 7) | 41 + 17 | 45 | `i_palace_ext` 7, `p_castle_ext` 6, `c_train_ext` 4 |
| 79 | thrown object (section 8) | 81 + 19 | 7 | `rock_throw_ammo` 29, `bomb_throw_ammo` 11, `c_bison_bomb` 6, `pipe_bomb_throw_ammo` 5 |
| 27 | volume naming an object (section 9) | 38 | 38 | `p_prison_ext_rig` 5, `f_nightclub_cellar_rig` 4 |
| 22 | plain volume (section 9) | 13 | 13 | `f_nightclub_heist_rig` 8 |
| 9 | climbing surface (section 9) | 8 | 7 | `c_sawmill_ext` 5, `c_sawmill_bearcave` 2, `c_iceberg` 1 |

Live instances per world (rows of the level table, [disc.md](disc.md) 6) [D]:

| Row | Level package | 98 | 83 | 24 | 86 | 88 | 89 | 27 | 22 | 9 | 79 |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | `jb_intro` | 152 | 6 | 27 | 19 | 0 | 4 | 0 | 0 | 0 | 0 |
| 1 | `dvd_menu` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | `f_nightclub_exterior` | 243 | 15 | 11 | 3 | 0 | 2 | 0 | 2 | 0 | 0 |
| 3 | `f_nightclub_cellar` | 179 | 0 | 13 | 0 | 0 | 0 | 4 | 0 | 0 | 0 |
| 4 | `f_nightclub_disco` | 168 | 5 | 9 | 0 | 0 | 2 | 1 | 0 | 0 | 0 |
| 5 | `f_nightclub_heist` | 81 | 4 | 2 | 0 | 0 | 0 | 1 | 8 | 0 | 0 |
| 6 | `f_nightclub_moulinrouge` | 122 | 8 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `f_nightclub_waterpump` | 57 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 8 | `i_palace_ext` | 167 | 56 | 20 | 3 | 0 | 11 | 4 | 0 | 0 | 0 |
| 9 | `i_palace_int` | 221 | 4 | 9 | 0 | 5 | 0 | 0 | 0 | 0 | 0 |
| 10 | `i_palace_basement` | 59 | 1 | 3 | 3 | 0 | 1 | 2 | 0 | 0 | 0 |
| 11 | `i_palace_ballroom` | 36 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 12 | `i_temple_ext` | 103 | 16 | 21 | 1 | 0 | 1 | 2 | 0 | 0 | 1 |
| 13 | `i_temple_int` | 103 | 1 | 17 | 1 | 0 | 1 | 0 | 0 | 0 | 0 |
| 14 | `p_prison_ext` | 133 | 17 | 32 | 4 | 24 | 1 | 5 | 0 | 0 | 1 |
| 15 | `p_prison_int` | 327 | 4 | 7 | 2 | 0 | 0 | 1 | 0 | 0 | 0 |
| 16 | `p_prison_vault` | 2 | 0 | 1 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| 17 | `p_castle_ext` | 351 | 9 | 35 | 1 | 0 | 6 | 3 | 0 | 0 | 0 |
| 19 | `p_castle_waterrails` | 2 | 0 | 1 | 1 | 0 | 3 | 0 | 0 | 0 | 0 |
| 20 | `p_castle_guardbreak` | 19 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 21 | `p_castle_wolftomb` | 25 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 |
| 22 | `p_castle_heist` | 26 | 4 | 4 | 0 | 0 | 1 | 0 | 1 | 0 | 0 |
| 23 | `p_castle_ewoktrainer` | 9 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 24 | `p_castle_ewoktomb` | 7 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 25 | `p_castle_ewokhall` | 6 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 26 | `p_castle_ewokwater` | 4 | 0 | 2 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| 27 | `c_train_ext` | 151 | 24 | 20 | 6 | 0 | 4 | 0 | 1 | 0 | 1 |
| 28 | `c_train_cabins` | 120 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 29 | `c_train_a` | 102 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 30 | `c_train_b` | 92 | 0 | 10 | 1 | 0 | 0 | 3 | 0 | 0 | 0 |
| 31 | `c_train_c` | 78 | 2 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 32 | `c_sawmill_ext` | 127 | 31 | 37 | 1 | 9 | 2 | 4 | 0 | 5 | 0 |
| 33 | `c_sawmill_mulch` | 60 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| 34 | `c_sawmill_burn` | 19 | 3 | 2 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| 35 | `c_sawmill_lighthouse` | 154 | 0 | 5 | 0 | 0 | 0 | 2 | 1 | 0 | 0 |
| 36 | `c_sawmill_bearcave` | 0 | 14 | 1 | 0 | 0 | 0 | 2 | 0 | 2 | 0 |
| 37 | `c_sawmill_boss` | 3 | 0 | 0 | 1 | 0 | 3 | 0 | 0 | 0 | 0 |
| 38 | `a_blimp_ext` | 265 | 6 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 2 |
| 39 | `a_blimp_int` | 99 | 2 | 1 | 1 | 2 | 0 | 2 | 0 | 0 | 0 |
| 40 | `a_blimp_engine_room_murray` | 79 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 41 | `a_blimp_engine_room_bentley` | 19 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 42 | `a_blimp_engine_room_jt` | 16 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 43 | `a_blimp_boss_final` | 85 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |

Option 13 (the activation radius, [clock-and-loop.md](clock-and-loop.md)) is set on most of these: on pads 6,000
(29 records), 4,000 (15), 7,000 / 5,000 / 3,000 (3 each); on reactive props 4,000 in the examples below [D].

## 2. Pads (class 83)

Sly 1's buttons (class 40) became **pads** [D for the class, R for the role]: solid objects that react when an
object stands on them or hits them. On the disc they are mostly launch pads (packages `…_bouncer_…`, `jb_seesaw`,
`i_buoy_lillypad`, the bear-cave pads) [D].

### 2.1 Options [D: IDs, fields and values; R: meanings]

| Option | Meaning | Default | Values on the disc |
|---:|---|---|---|
| 413 | **kind**: 0 touched by a listed object; 1 hit once; 2 hit toggles on and off; 3 the player using the pad's action object (option 414) | 0 | 0 (87 records), 1 (5) |
| 417 | object IDs that count (up to 8; none = any) | — | one record: object 9 (Murray) |
| 418 | classes that count, by the test of [object-stream.md](object-stream.md) 3.1 (up to 8; none = any) | — | 52 (true for 52 to 55, the three playable characters) on 77 records |
| 419 | re-arm time in seconds | 1.0 | 0.25 (59), 4.0 (6), 0.1 (3), 1.0 (3), 15.0 (1) |
| 421 | no sound on trigger | 0 | 1 on 78 records |
| 422 | (an unknown flag, field +0x1F0) | 0 | 1 (3) |
| 423 | stays triggered (does not move on to the hold state) | 0 | not used |
| 415 | animations started on trigger / release (object reference, flag) | — | 6 records |
| 424 | state-machine goals on trigger / release: (trigger or release, root object, state machine, goal) | — | 16 records |

### 2.2 States [R]

| State | Meaning |
|---:|---|
| 0 | idle |
| 1 | triggered |
| 2 | holding |
| 4 | re-arming |

- **Kind 0:** each frame the pad looks for a contact with an object that passes its lists. A contact makes it
  triggered (state 1). Contacts are ignored from an object that is in its "bounced" jump state, or that bounced off
  something less than 0.15 s ago [R].
- **Kinds 1 and 2:** a hit (an attack contact) from an object that passes the lists triggers the pad from idle. Kind 2
  toggles: a hit while triggered returns it to idle, and a hit while idle triggers it again only once the re-arm time
  has passed since the last change [R]. The cane-hit bells are kind 2 [R]; the disc has none, only kinds 0 and 1 [D].
- **Entering state 1 from 0** (the trigger actions): script event 5 on the pad; sound 2 at the pad unless option 421
  is set; the trigger list (animations of option 415, goals of option 424, task-state requests); then state 2 unless
  "stays" is set; the pad's listeners are told [R].
- **State 2** lasts the re-arm time (it is renewed while the player keeps using the pad's action object), then state
  4. From 4, kind 1 returns to idle; the others go back to state 1 silently [R]. A kind-0 pad in state 1 with nobody
  on it goes to 0, which runs the **release actions**: script event 6 and the release list [R].
- A **launch pad** is a kind-0 pad whose script (event 5) launches the toucher toward a target point stored in the
  pad's script after 0.05 s [R].

### 2.3 Launching [R]

The launch velocity from the toucher's feet to a target point, for an elevation parameter `g` (0 to 1) and the
toucher's gravity `a` (default (0, 0, −2275), [physics.md](physics.md)):

- `e = max(0, atan2(Δz, d))`, where `d` is the horizontal distance and `Δz` the height difference;
- launch angle `θ = e + (π/2 − e) · sin g`;
- `q = a_z / (2 (Δz − d tan θ))`; no launch if `q ≤ 0`;
- speed `= d · √q / cos θ`, along the horizontal direction to the target raised by `θ`.

The toucher is put in its "launched" jump state with air control toward the horizontal part of that velocity, with a
weight given by the script [R].

## 3. Reactive props (class 98)

Most props (chairs, crates, pots, statues, bottles, barrels, fence posts, control panels, the newspaper boxes) are
class 98 [D]. Sly 1's breakable classes 33 to 39 have no counterpart; what a prop does when hit is described by an
**event list** built from its options [D for the options, R for the behaviour].

### 3.1 The event list

The options are read in order and build the list; an item belongs to the event that is current when it is read [R].

| Option | Adds | Data [D] |
|---:|---|---|
| 1025 | a **trigger class**. With any in the list, only hits from objects of a listed class, by the test of [object-stream.md](object-stream.md) 3.1, count (3.2); with the flag on, such an object also sets the prop off by touching it | class, flag. Values: (0, off) 159, (56 guards, on) 158, (101 mine, off) 12, (0, on) 11, (52 playable characters, on) 9 |
| 1030 | a **new event**, which becomes current | event ID: −1 on 891 of 935 |
| 1031 | the **every-event** entry (its items run with every hit) | — (7 records) |
| 1032 | the current event's **hit count** | −1 (139), 25, 3, 7, 5, 2 |
| 1039 | item: add an object to the world | object ID |
| 1042 | item: remove an object (−1: the prop itself) | object ID |
| 1040, 1043 | item: show / hide a mesh group | group ID |
| 1041, 1044 | item: turn a collision group on / off | group ID |
| 1033 | item: the **source** object for the next explosion or drop | object ID |
| 1034 | item: **explode** an explosion object (class 31 or a class with its layout) | object ID; 1,260 uses |
| 1035 | item: camera shake | 1 use |
| 1036 | item: controller rumble | not used |
| 1037 | item: **drops** (pickups) | −1 (369: the game's default drop), 0 (13: none), 1 (6) |
| 1038 | item: script event 4 on the prop, with a value | 85 uses |
| 1045 | item: request a task state (task, state) | 41 uses |

Show/hide and collision items read **before any event** apply at once, setting up the prop's intact look [R]. A prop
holds at most 32 events of at most 64 items each [R].

### 3.2 Hits [R]

- **Who hit it: script IDs 929 and 935** (added 2026-11-28) [D for the entries, R for when they are set]. On a
  class-98 prop:
  - script ID **929** is stream option 1028, a field at +0x16C holding an object: the **last hitter**, the sender of
    the last accepted hit;
  - script ID **935** (stream option 1046, +0x168) is that hit's flags: `0xE` when the current player character hit
    it, 8 for a hit of kind 0x100, 0x10000 or 0x20000 or from a class-59 sender, else 0. A script may set
    bit 1 to stop the event's items.

  Both are set when a hit is accepted, before the prop's deferred hit runs. That hit raises script event 16 first,
  then runs the current event's items. So an event-16 handler always sees 929 as the hitter, and 929 is null only
  when no hit has been taken yet.
- **Two more script IDs on props** (added 2026-12-23) [X: `0x001BAED8`]: **930** (stream option 1029, field +0x170) is the contact kind of
  the last accepted hit. **936** (stream option 1047, no arguments) hits the prop from a script: it sets 929 to the null object and 930 to 0,
  then queues the same deferred hit as an attack. So event 16 is raised, the current event's items run and its hit count goes up, whatever the
  contact bytes and trigger classes say. It doesn't touch 935. As the player is not the hitter, nothing drops and nothing shakes [R].
- **What scripts do with 930** [D]: outhouses, drums, vats and fences choose the way they break by it, for example at once for `0x20000` and after 0.2 s
  for anything else, or a different sound for the kinds in the mask 2174.
- **Default contact bytes** (added 2026-11-26) [D]. A class-98 prop's init (`0x001BAB50`) sets the response byte of
  every hit kind to **8** (a hit), then kinds `0x80001` (bits 0 and 19) to 0 (calls of `0x001F7918` at `0x001BAB70` and
  `0x001BAB84`). So a prop that no script has sealed can be broken by any attack. Scripts change the bytes with script
  ID 125 (characters.md 2.3).

- A **hit** is an attack contact on the prop, or a touch by an object of an active trigger class.
- **Which attack contacts count** (added 2026-12-23) [X: `0x001BADF0`]. Both tests must pass:
  1. the combined response byte of the contact's kinds has bit 8 set and bit 4 clear. With any other byte the contact is
     taken but does nothing;
  2. if the prop has trigger classes, the hitter is the prop itself or belongs to one of them, whatever the on/off flag.
     A prop without trigger classes takes hits from anyone. A guard or prop in flight counts by its **own** class
     (characters.md 2.4).
- A hit runs the current event's items, then counts toward the event's hit count; when the count is reached, the next
  event becomes current. After the last event the prop raises script event 5 and tells the tasks (task event 0x11).
- An event with a hit count of −1 (or 0) never advances, and its show/hide, add/remove and collision items are not
  run: it only plays its explosions, drops and other effects on every hit (a prop that clanks after it is wrecked).
- Each hit makes **noise** from the fixed noise template 706 (radius 1,500, [guards.md](guards.md)) at the prop,
  unless a guard hit it.
- **Camera shake and rumble** happen only for hits by the current player's character. **Drops** happen for those too, and
  for a hit whose kind is exactly `0x100`, `0x10000` or `0x20000` or whose hitter is of class 59 [R]. A guard knocking a prop over
  drops nothing. The shake and the rumble (0.3 s, the item's pattern): [jolt-and-rumble.md](../sly1/jolt-and-rumble.md).
- Events have IDs: the special IDs 1,545 and 1,546 mean "the first event" and "past the last". Scripts can move a prop
  to any event; moving backwards undoes the items in reverse.
- A copied prop starts in its source's state at the moment the copy is made.

### 3.3 Examples [D]

The trash can of world row 2 (package `f_trash_can`, object 131450, body at `0x6D243`, 19,479 bytes):

1. Before any event: hide mesh groups `0x20193` and `0x2018F`, turn off collision groups `0x20191` and `0x2018D`.
2. Event 1: explode `0x20186`; hide group `0x20197`, collision off `0x20195`; show group `0x20193`, collision on
   `0x20191`; drop the default pickups.
3. Event 2: explode `0x20186`, `0x20181`, `0x2018B`; hide `0x20193`, collision off `0x20191`; show `0x2018F`, collision
   on `0x2018D`; drop.
4. Event 3: explode `0x20186`, `0x20181`; hit count −1 (it rattles forever).

So the can goes intact → dented → wrecked, dropping pickups at each step [I].

The money crate (row 2, package `money_crate`, object 95360, body at `0xEBE93`): one event: explode `0x200E`, remove
itself, drop the default pickups [D].

## 4. Trigger volumes (classes 24 and 25)

Sly 1's trigger volumes (classes 41, 42). The volume's shape is its collision mesh and tree
([classes/paths-and-volumes.md](classes/paths-and-volumes.md) 6) [D].

| Option | Meaning | Values on the disc [D] |
|---:|---|---|
| 432 | object IDs that count (up to 8) | 7 (Sly, 56 records), 8 (Bentley, 17), 9 (Murray, 15), others |
| 433 | classes that count | 52 playable characters (61), 53 Sly (14), 54 Murray (14), 57 (7), 56 guards (7), 70 (6) |
| 434 | hold time in seconds (−1: never) | not used: always the default 1.0 |
| 436 | no sound | not used |
| 438 | stays in state 1 | 1 (2 records) |
| 439 | state-machine goals on enter / leave | 3 records |
| 440 | task-state requests on enter (task, state; up to 4) | 77 records |
| 441 | script object started on enter | 39 records |
| 443 | **tracking**: keeps the ordered set of members inside | 1 (16 records) |
| 26 | removed at world start (scripts add it later) | 71 records |

Behaviour [R]:

- **States** 0 (empty), 1 (occupied), 2 (holding). Entering with a counting object: script event 5, the tasks' event
  0x1A, sound 2 (unless no sound), the enter list (animations, goals, task requests, script start), then state 2. After
  the hold time it returns to 1 and checks again; when nothing counting is inside it goes to 0: script event 6, the
  tasks' event 0x1B, the leave list.
- A **tracking** volume stays held while any member is inside and raises script event 9 whenever its set of members
  changes.
- Removing a volume with something inside first runs its leave actions.
- **The point that is tested** is the object's **origin**: its world position, the same as script ID 34 gives (added
  2026-12-23) [X: `0x00149440`, with `0x001A62E8` for the position and `0x00227C90` for the point in the volume's shape]. The
  object's size, collision and centre of mass play no part. An object that is not in the world is skipped. With neither
  objects (432) nor classes (433) given, the playable characters count.
- Scripts read the state, the first object found inside and the member list through the volume's script options
  528, 534 and 533 ([scripts.md](scripts.md) script option IDs, not stream option IDs).

## 5. Hiding barrels (class 88)

Sly 1's hiding baskets (class 58). Packages: `c_barrel_hide`, `disguise_barrel`, `disguise_barrel_static`,
`p_hide_barrel_static`, and the TNT barrels `i_tnt_barrel`, `a_tnt_barrel` [D]. 41 live at start, 24 of them in the
prison hub [D].

- The player gets into a barrel and moves with it on (the barrel follows its holder), unless option 828 is 0: then it
  stays put [R]. Option 828 = 0 on 4 records (the `…_static` ones) [D].
- While a character is inside, or jumping in or out, the barrel does not collide with it [R].
- A followed barrel hangs from its holder's anchor point, kept level about the vertical; free barrels are pulled level
  by a spring (constants 0, 45, 4.5) with angular damping (0, 7.5, 0.75) [R].
- **Hit while standing:** it makes noise (template 706), closes the holder's binocucom, puts the holder back on the
  ground, falls over (state 3) and raises script event 11 [R]. A hit on a hiding player is passed to the barrel
  ([characters.md](characters.md)).
- Default barrel height 300 [R].
- **Option 832** (script ID 778, `f32`) is how far **above** the barrel's origin the player may be and still jump in: a
  barrel is passed over when its z + this value is below the player's z (added 2026-12-23) [X: `0x001981B0`]. The default is the
  largest `f32`, no limit. The jump also needs the player within 600 of the barrel [X] (*whether that distance includes
  the height was not checked*). The TNT barrels set 300 when released and −5000 when lit, which closes them
  ([episode-3.md](episode-3.md) 7) [D].

## 5b. What Circle catches in the air, and climbing (added 2026-12-23)

Nothing in this section has been measured in play. The terms are those of Sly 3's
[interactables.md](../sly3/interactables.md) 5b, so the two can be compared line by line.

### 5b.1 The classes

| Class | What it is | Different records [D] | Its line or point | User set at start [X] |
|---:|---|---:|---|---|
| 11 | climbing pipe or ladder | 224 | a curve, 57 to 12,154 long (half of them under 993), none closed | **1: Sly only** |
| 13 | walkable or sliding rope, rail | 307 | a curve, 82 to 13,333 long, one closed | 7: all |
| 39 | post or spire top | 155 | a point | 7: all |
| 19 | **hook** Sly swings or hangs on | 68 | a point | 7: all |
| 12 | ledge to press against | 40 | a curve, 27 to 4,142 long, 8 closed | 7: all |
| 9 | climbing surface | 9 | a mesh ([classes/paths-and-volumes.md](classes/paths-and-volumes.md) 4) | it has none |
| 27 | crawl space | section 9 | a volume | 7: all |
| 38 | fixed spot | 12, all in `p_prison_ext_bomb_bridge`, removed at start | a point | 7: all |
| 34 | wall to press against | 0 | — | 7: all |
| 40 | a point that is caught **without** Circle | 1, in `c_heist_log_buoy` | a point | — |

**Class 40 is not the hook.** All swinging and hanging is on class 19.

The user set holds one bit per character: 1 Sly, 2 Bentley, 4 Murray. That a rope allows all three does not help
Bentley and Murray, because the search itself offers ropes, posts and hooks to Sly alone (5b.2).

How many a world holds when it starts, one per placement [D]. Counted are the packages that the world keeps in place, those of
its jobs included, and everything placed in them; what a job places later is not. Rows without any are left out.

| Row | Level package | 11 pipe | 13 rope | 39 post | 19 hook | 12 ledge | 9 surface |
|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | `jb_intro` | 0 | 7 | 0 | 0 | 0 | 0 |
| 2 | `f_nightclub_exterior` | 35 | 22 | 1 | 0 | 10 | 0 |
| 3 | `f_nightclub_cellar` | 3 | 13 | 0 | 0 | 1 | 0 |
| 4 | `f_nightclub_disco` | 10 | 23 | 0 | 0 | 3 | 0 |
| 5 | `f_nightclub_heist` | 0 | 20 | 0 | 0 | 0 | 0 |
| 6 | `f_nightclub_moulinrouge` | 10 | 17 | 0 | 0 | 0 | 0 |
| 8 | `i_palace_ext` | 6 | 44 | 83 | 0 | 32 | 0 |
| 9 | `i_palace_int` | 13 | 2 | 8 | 0 | 15 | 0 |
| 10 | `i_palace_basement` | 0 | 2 | 3 | 0 | 3 | 0 |
| 12 | `i_temple_ext` | 48 | 34 | 49 | 0 | 11 | 0 |
| 13 | `i_temple_int` | 4 | 10 | 23 | 0 | 0 | 0 |
| 14 | `p_prison_ext` | 71 | 44 | 122 | 18 | 1 | 0 |
| 15 | `p_prison_int` | 4 | 2 | 6 | 9 | 0 | 0 |
| 17 | `p_castle_ext` | 77 | 23 | 89 | 19 | 2 | 0 |
| 19 | `p_castle_waterrails` | 0 | 4 | 0 | 1 | 0 | 0 |
| 20 | `p_castle_guardbreak` | 0 | 0 | 1 | 0 | 0 | 0 |
| 21 | `p_castle_wolftomb` | 4 | 0 | 0 | 0 | 0 | 0 |
| 22 | `p_castle_heist` | 4 | 0 | 0 | 0 | 0 | 0 |
| 25 | `p_castle_ewokhall` | 1 | 0 | 0 | 0 | 0 | 0 |
| 27 | `c_train_ext` | 29 | 20 | 22 | 28 | 1 | 0 |
| 28 | `c_train_cabins` | 0 | 0 | 0 | 2 | 1 | 0 |
| 29 | `c_train_a` | 1 | 0 | 1 | 0 | 0 | 0 |
| 30 | `c_train_b` | 5 | 0 | 1 | 4 | 2 | 0 |
| 31 | `c_train_c` | 1 | 0 | 1 | 0 | 2 | 0 |
| 32 | `c_sawmill_ext` | 26 | 36 | 59 | 54 | 0 | 7 |
| 33 | `c_sawmill_mulch` | 2 | 9 | 5 | 4 | 0 | 0 |
| 34 | `c_sawmill_burn` | 2 | 10 | 2 | 1 | 1 | 0 |
| 35 | `c_sawmill_lighthouse` | 10 | 0 | 0 | 0 | 1 | 0 |
| 36 | `c_sawmill_bearcave` | 2 | 0 | 4 | 2 | 0 | 2 |
| 37 | `c_sawmill_boss` | 0 | 4 | 0 | 0 | 0 | 0 |
| 38 | `a_blimp_ext` | 55 | 118 | 67 | 11 | 0 | 0 |
| 39 | `a_blimp_int` | 10 | 28 | 11 | 0 | 0 | 0 |
| 42 | `a_blimp_engine_room_jt` | 0 | 0 | 24 | 0 | 0 | 0 |
| 43 | `a_blimp_boss_final` | 17 | 29 | 13 | 0 | 0 | 0 |
| | all | 450 | 521 | 595 | 153 | 86 | 9 |

**Options** [D for the values, X for the fields' places, R for the meanings]. "Default" is what an object without the option has.

| Class | Option | Meaning | Default | On the disc |
|---:|---:|---|---|---|
| all but 9 | see below | **height allowance**: how far the character may be above the target | no limit | |
| 11 | 838 | the direction a climber faces, given at the pipe's first point | (1, 0, 0) | on 213 |
| 11 | 839 / 840 | sound on gripping / on letting go | 8 / 9 | 6 and 7 on 60 |
| 11 | 841 | a flag, meaning not established | | 1 on 20 |
| 11 | 844 | height allowance | no limit | 1,000 on 10523 (row 12); 200 on 67927 and 67931 (row 17) |
| 11 | 849 | **user set** | 1 | 7 on ladder 11216 (`c_ladder_train`, rows 29 and 30) only |
| 13 | 858 | **the rope is a slide** | no | on 50 |
| 13 | 859 / 860 / 861 | a slide's top speed / its share of gravity / a curve the stick is compared with instead | 1,000 / 1 / none | never |
| 13 | 864 / 869 | height allowance / user set | no limit / 7 | 800 (4), 1,000 (4), 1,500 (1) / never |
| 39 | 852 / 857 | height allowance / user set | no limit / 7 | 1,400 (4), 100 (1) / never |
| 19 | 1011 | kind of hook; 3 = Sly hangs still on it (state 22) instead of swinging | | 3 on 62 of 68 |
| 19 | 1016 | where Cross sends him from a kind-3 hook (5b.8) | none | on 59 |
| 19 | 1019 / 1024 | height allowance / user set | no limit / 7 | 500 on 17 / never |
| 12 | 806 | which ends of the ledge have an end pose: bits 1 and 2 | 3 | 0 on 18 |
| 12 | 808 | camera zone | none | on 18 |
| 12, 11, 39, 19 | 811, 845, 853, 1020 | the Circle mark is shown on it (section 9, option 1081) | | 1 on 4, 3, 4, 4 |
| 38 | 816 / 825 | the interaction it starts / user set | | 13 / 1 on all 12 |
| 40 | 870 | how far beside the point he may pass | 100 | 200 |

Switching off: any of them is out of play while it is not in the world (option 26 or a script). A hook also has a switch of its
own, on at the start [X].

### 5b.2 The catch in the air

**Circle**, pressed on a frame in which the character is in the air and not already flying to a target, hanging or
gliding, starts one search (`0x0019B110` [X]). The press is used up only if a target is found [R]. An ordinary jump does **not**
aim by itself, apart from the two classes at the end of this section.

| Target | Class | Who | Limits | Added to the cost | Upward speed |
|---|---:|---|---|---|---|
| post or spire | 39 | Sly | height allowance | −250 | relaunch |
| rope, nearest point | 13 | Sly | height allowance; lands from 50 to length − 50 | none | relaunch |
| hook | 19 | Sly | switched on; height allowance; within 1,000 | none | as it is |
| climbing surface | 9 | Sly | within 1,000 | none | relaunch |
| Murray, hands raised to throw | — | Bentley | — | −500 | relaunch |
| pipe | 11 | by the user set | height allowance; within 1,000; from 50 to length − 50 | +1,250 | as it is |
| ledge, wall | 12, 34 | by the user set | height allowance; ledge from 30 to length − 30 | × 1.25, then +500 | as it is |
| fixed spot | 38 | by the user set | height allowance | −250 | as it is |

[X] for every number in the cost column, for the user test and for the 50, R for the rest.

1. **Relaunch.** The new upward speed is the larger of the present one and 700 + 0.5 × the present one, the second never above **700** [X].
2. **Fit, for everything but hooks and pipes.** The flight time T is the time at which he comes *down* to the target's height. If
   he cannot get that high there is no target. The target is led by its velocity × the smaller of 0.15 s and T. The cost is ½ × T × (size of the
   horizontal acceleration at the start + size of it at the end) [R].
3. **Fit, for hooks and pipes.** His own path, unchanged, only has to pass within his **reach** of the point (Sly: 200, with the cane),
   between 0.25 and 3 s from now. Inside the reach the cost is the distance − the reach, so never above 0; outside it he has to be pushed sideways, which costs more. If the path is more
   than the reach too high or too low there is no target [R].
4. The cost must be **below 2,500** before the last-but-one column is added [X].
5. **Clear path.** The path is checked in steps of 0.1 s. Something solid in the way rejects the target, unless it is within 100 of the end [R].
6. **In flight** the target is followed and the path worked out again on every frame. When the cost of the rest of the path goes above **10,000** he falls [R].

On arrival Sly goes into state 8 on a pipe, 7 on a rope, post, ledge or fixed spot, 3 on a hook (22 if its kind is 3) and 21 on a
climbing surface; Bentley on a pipe into 13, Murray into 20 [R].

**Caught without Circle** [R]: hiding barrels (88; free, top not below him) and class 40, within 600 horizontally, cost below 1,500, his path passing
within 100 of the point (25 when he is not rising; option 870 for class 40).

**From the ground** Circle works on a pipe or hook within **250**: Sly reaches out with the cane, the others with a hand, and
are drawn onto it. On a ledge or wall it starts pressing against it, on a crawl space the crawl [X: `0x001938C0`]. Ropes and posts can't be taken from the
ground.

### 5b.3 Pipes and ladders

- **Holding on.** The point 45 ahead of and 40 above the body's middle is kept on the pipe's line; all three characters have the same
  numbers [X: `0x0019DE10`]. The body stands along the pipe and faces along option 838, which is turned along with the pipe where it bends.
  So he hangs on the side that 838 points away from [R].
- **Speed** comes from the clips [D], mixed by how far the stick is pushed [R]:

| | Slow clip | Fast clip | Speed |
|---|---|---|---|
| Sly | 173: 150 in 1.0 s | 174: 135 in 0.5 s | 150 to 270/s |
| Bentley | 681: 140 in 1.0 s | 682: 140 in 0.5 s | 140 to 280/s |
| Murray | 681: 135 in 1.0 s | 682: 135 in 0.5 s | 135 to 270/s |

- **Direction.** The stick is compared with the way the pipe runs **on the screen**. He starts at a push over 0.35, stops under 0.25,
  and turns back only when the stick points the other way by more than 0.7 [R].
- **Ends.** Head up, the held point stays from 100 after the start of the line to 35 before its end; head down, from 35 to
  100. A closed pipe has no ends [X: `0x0019E110`]. He slows to a stop there. He does not climb off at the top, and does not step off at the floor [R].
- **Head up or down.** On a steep pipe (upright part of its direction over 0.5) he turns until his head is up. On flat stretches he turns towards the way he
  goes. Turning has its own clip (172 for Sly, 0.3333 s) [R] [D].
- **Leaving.** Only **Cross**, remembered for 0.25 s and not taken during the grip clip: jump kind 2, up at 700. It has no sideways
  push of its own; the stick steers it like any jump. No button lets him drop [R]. When the pipe leaves the world he falls.

### 5b.4 Ropes

- The feet are kept on the line. Sly walks with clips 148 and 149: 114.8 in 3.0 s and 340.5 in 0.5333 s, so **38 to 638/s** by the stick [D] [R].
- The stick is compared with the rope's horizontal direction in the world, or with option 861's curve; the thresholds are those of the pipe [R].
- On an open rope he slows down and is held 50 before the end he walks towards. He doesn't fall off [R].
- **Cross** within 0.1 s is an ordinary jump (kind 1). No button lets him drop [R].
- **Square and Triangle** strike with the cane while he stands on a rope or a post, as on the ground [R].
- **A slide** (option 858) has no walking. Gravity pulls him along the line, up to option 859, and at an open end he falls off [R].

### 5b.5 Posts and spires

The feet are kept on the point. The stick only turns him. **Cross** within 0.1 s is an ordinary jump (kind 1); he can't step
off. A moving post carries him; when it leaves the world he falls [R].

### 5b.6 Ledges: two different things

- **Hanging from an edge** has nothing to do with class 12, and needs no button. While **falling**, he grabs any solid edge
  between a floor (upright part of its normal over 0.7) and a steep side when he comes down onto it, if the space 60 back and 70 up is clear.
  He hangs 37 out from the edge and 25 below it [X for the four numbers, R for the rest]. **Cross** after 0.25 s is jump kind 3, up at 800, and with
  no stick 100 forward. He can't move along the edge, and falls when the edge goes away [R]. The
  reference tests no character here, so all three hang [I].
- **Class 12** is a ledge to press against, taken from the ground or by the catch. Circle has to be **held**; letting go of it ends it. The stick moves him sideways at the
  side-step clips' speed (Sly 160 in 1.3333 s, 120/s [D]), up to 30 before an open end. Cross within 0.1 s is an ordinary jump [R].

### 5b.7 Climbing surfaces

He is held off the mesh by option 771's first number (Sly 53 [D]) and faces it. The stick moves him over it in all directions, up being
up the surface; at its open edges he stops [R]. **Cross** (remembered for 0.25 s) jumps off it, jump kind 18, up at 900. **Square** lets go and he falls [R].

### 5b.8 Hooks

- **Swinging hook** (6 of 68): the swing, its release with Cross and the reach are in [characters.md](characters.md) 9.1.1.
- **Hanging hook** (option 1011 = 3; 62 of 68, nearly all in Canada). Sly hangs still (state 22), his body kept 60 behind and 50 below the hook's point in the
  hook's own frame (option 772 on Sly [D]), and leans with the stick, left or right [R].
  **Cross** (remembered for 0.25 s) throws him towards the hook's **target, option 1016**: the next hook, an object or a curve, on 59 of them [D]. Leaning turns the
  target point by up to 0.5 rad to that side; on a curve it picks the place along it. Without a target he aims 300 above and 50 behind the hook. The
  speed is multiplied by how far the stick is pushed. This is jump kind 12 [R].
- **Square** lets go of either kind: he falls [R].

### 5b.9 Several in reach

- **In the air** the lowest cost wins, after the additions of 5b.2. The target he has just left costs **1,000** more [X]. In practice a pipe is taken only when
  nothing else fits (+1,250), and a post before a rope at the same effort (−250). The stick plays no part in the choice, except that a rope's landing speed follows it [R].
- **On the ground** the rule of section 9 applies: the best four are kept by priority and distance, and Circle takes the first
  one it can use within 250.

### 5b.10 What differs from Sly 1

| | Sly 1 ([player-moves.md](../sly1/player-moves.md)) | Sly 2 |
|---|---|---|
| jump off a pipe | 798 up | 700 up |
| jump off an edge | 912 up | 800 up |
| place on an edge | 37 out, 25 below | the same |
| pipe ends | hands 35, feet 100 | the same |
| turning back on a pipe | needs a stick change of 0.5 | needs the stick 0.7 the other way |

## 6. Barriers (class 86)

Sly 1's barriers (class 52): solid objects whose collision applies only to some objects (the intro's walls Murray
walks through, the guards' fences) [R].

| Option | Meaning | Values [D] |
|---:|---|---|
| 456 | object IDs in the list | 42 uses |
| 457 | classes in the list (up to 4 count) | 52 (36), 56 (10), 57 (7), 51 (5), 54 (4), 53 (3) |
| 458 | mode | 0 (33), 1 (14) |

- **Mode 0:** objects in the lists collide with the barrier; everything else passes through [R].
- **Mode 1:** objects in the lists pass through; everything else collides as usual [R].
- A barrier is its own physics root, so its collision parts never join a parent's [R].
- Each object in contact (up to 16) is reported to the barrier's script by event 5, readable through script option
  534 [R].

## 7. Water (class 89)

| Option | Meaning | Values [D] |
|---:|---|---|
| 878 | flow velocity of the water | one use: (0, −150, 0) |
| 874, 875 | splash explosions (object IDs) | 52 / 29 uses |
| 880, 881 | wake emitter, ripple object | 53 each |
| 876 | contact value given to objects in it | 0 (1), −1000 (1) |

Behaviour [R]:

- The water's collision parts are sensors. An object with a **buoyancy** (its option 59; drag option 60) that
  overlaps it floats in proportion to how much of its height is under the surface, is dragged toward the flow, damped
  in rotation and turned upright.
- An object entering while falling faster than 100 units/s **splashes**: sound 19 and the splash explosion where it
  crossed the surface.
- Floating objects make a wake: sounds 75 to 78 by relative speed and the wake emitter.
- The contact value −1000 on one water is a lethal contact for the characters [I].

## 8. Thrown objects (class 79) and damage by contact

Class 79 is everything thrown at a target that hurts on impact: rocks, bombs, pipe bombs, the chopper's bombs [D]
(classes 81 and 82, darts, bullets and missiles, use the same rules [R]). They are created by scripts and launchers,
never live at start except 7 [D].

| Option | Meaning | Default | Values [D] |
|---:|---|---|---|
| 383 | impact radius against other objects | 200 (at `0x002BC9C8`, [D]) | 400 (18), 300 (16), 100 (9), 200, 600 (4 each), 5 (4) |
| 384 | impact radius against the playable characters | 200 | 200 (16), 0 (12), 160 (8), 300 (8), 400 (7), 100 (6) |
| 385 | flight kind: 0 ends on contact; 1 sticks to what it hits | 0 | 1 (48) |
| 386 | orientation at impact: 0 its z axis to the surface normal, 1 facing its velocity, 2 its x axis to the normal, 3 kept | 0 | 3 (19) |
| 387 | no hits at the end (a dud or a decoration) | 0 | 1 (29) |
| 388 | burst density of the impact explosion | 0 | 1.0 (68), 0.5 (4), 2.0 (1) |
| 391 | contact filter of the hits | `0x100` | `0x200` (6), `0x100` (5) |
| 394 | owner (whose burst plays at the end) | — | 90 uses |
| 395 | **contact value** of the hits | −10 | −20 (22), −60 (7), −10 (5), −5 (5), −100 (2), −500 (2) |
| 396 | noise at impact | 1 | 0 (2) |
| 398 | sticks only to some contacts | 0 | 1 (6) |

At the end of its flight [R]: every object whose collision touches a sphere of the impact radius (the player
radius for the playable characters) gets a contact message with the filter and the contact value, and a push of 500
away from the impact (500 at `0x002BC9E0`, [D]); the owner's explosion plays; the fixed noise 709 sounds at the impact
unless option 396 is 0; the object leaves the world and raises script event 5. A hit by another thrown object ends a
flight 0.25 s later.

**Values that a placement replaces** (added 2026-12-23) [D: every class 81 and 82 template and placement of all 43 worlds].
The template's value holds only where no placement gives its own. These do; a build that takes the template's value
gets the wrong damage or speed:

| Placement | Fired by | Template: value, speed | In the game: value, speed | Also |
|---|---|---|---|---|
| 12734 `bullet` | boar (episode 1), moose (6, 7), pelican (8) and vulture guards (4, 5) | −10, 6,000 | **−5, 10,000** | impact radius 100, against characters 5 |
| 12734 `npc_dimitri_bullet` | Dimitri | −10, 6,000 | **−5, 10,000** | impact radius 20, against characters 5; contact filter `0x800` |
| 73399, 73402 | the outside turrets of episodes 3 and 5 (`i_turret_ext`, `p_blimp_turret`) | −20, 18,000 | **−40**, 18,000 | episode 2's `i_turret` replaces nothing: −20, 12,000 |
| 73232, 73235 | the enemy biplanes of episode 5 | −20, 12,000 | **−1**, 12,000 | |
| 100661 | the four helicopters of episode 3 | 0, flight time 7 s | 0, flight time **2 s** | ends when slower than 50 |
| 72831 | the enemy tanks of episode 5 | −20, 4,000 | −20, **1,500** | episode-5.md |
| 19728 `tank_bullet` | the same tank package's second gun | −20, 4,000 | −20, **3,000** | |
| 50708, 50715 | `npc_rc_boss` (episode 6) | 0, 2,000 | the same | |

**The helicopters' bombs do not use script ID 492.** Their 2 s come from the placement's option **410**, the homing flight
time (scripts.md 7) [D: placement 100661, block 100663]. It sets when the bomb reaches its target, not when it ends; it
ends on contact, or once slower than 50. Script ID 492 (option 389) is called only by [D]: the hand-thrown bombs
(2 s), the Contessa's shots, the biplane bomber of episode 5 (4 s), the robot tank (`robot_tank`) and module 111 of
`a_blimp_macro` (3 s each).

Option 406 is the speed at launch and 409 the speed it changes to in flight (scripts.md 7); 12734, 72831 and 19728 set
both to the same number, so theirs is constant. The guards' second, homing bullet `p_vulture_guard_bullet_hs` is not replaced: −2, 2,000.

**When a flight ends** (classes 79 to 82; added 2026-12-23) [R; X for the field of 392]. A leased or placed projectile has
**no lifetime of its own**. It ends at the first of these:

- a contact, when its flight kind (385) is 0. Kind 1 sticks instead and is not ended by contacts;
- an accepted hit on it: at once, or 0.25 s later if the hitter is a thrown object;
- the time a script sets with script ID **492** (seconds from now; it can only bring the end forward);
- script ID **493** (stream option 390): at once (corrected 2026-12-23: the text gave 390 as the script ID);
- its speed falling below option **392** (default 0, so normally never).

A shot that misses everything therefore flies on for as long as it updates, and its copy stays out of the pool, unless
its script used 492. Leaving the world is what makes the copy free again ([classes/placement.md](classes/placement.md) 2.1).
Leasing it again clears the old end time.

**Contact values and damage.** Sly 2 has no hazard-volume class: damage is the negative **contact value** that an
object hands to whatever it hits or holds (thrown objects, option 395; water, option 876; guard attacks,
[guards.md](guards.md)) [D for the values, R for the role]. How a value becomes health loss is in
[characters.md](characters.md) [I: −10 is one ordinary hit].

**Falling into hazards.** A character that lands somewhere unsafe is returned to its last safe ground: by a jump when
the jump would take at most 1.25 s, otherwise by moving it there at once with a camera cut and a fade [R].

## 9. Other classes

- **Class 27** (99 different records: 38 placed on their own in the level rigs, the other 61 inside tables, racks, cars and the like, 48 of them in
  reactive props) [D]: a volume whose only data is option 1182, an object ID (all 99), and option 1189 on 56 [D]. The table of section 1
  counts only the 38. With the tables in it, a palace or prison hub is full of crawl spaces, and most of them are furniture. **It is a crawl space** (added 2026-11-26) [R unless marked]:
  - **Entering.** When the player presses Circle, the Circle-button choice goes through the tracked targets within
    250 units. A class-27 volume starts **interaction kind 8, the crawl**.
  - **Event 5.** The crawl starts in state 7 (crouching in). Entering that state stops the character, plays the
    crouch-in clip and raises **script event 5** on the volume. That also broadcasts task event 26 with the volume.
  - **Crawling.** In the crawl the stick moves the character forward, back and sideways at the crawl clips' speeds.
  - **Event 6.** The crawl ends when the character is no longer covered and has room to stand: state 8, standing up.
    That state raises **script event 6** on the volume (task event 27).
  - So events 5 and 6 come from the player's own crawl, not from entering the shape or a timer.
  - Example (row 4, `f_nightclub_disco_rig`) [D]: crawl space 124027's module 9 adds volume 133043 on event 5 and
    removes it on event 6. The volume therefore exists only while Sly is crawling there (missions.md 4.3).
- **Classes 35 to 37, interaction spots: who may use one** (added 2026-12-23) [X: `0x00184028`, `0x00184040`]. A spot holds a set of the three characters:
  - option **1073** (an object) adds that character. On the disc: Sly (7) on 12 spots, Bentley (8) on 10, Murray (9) on 6 [D];
  - option **1074** (a class) adds 53 Sly, 55 Bentley or 54 Murray; 52 stands for all three. On the disc, class 35: 52 on 30, 54 on 8,
    53 on 8, 55 on 5; class 37: 52 on 11 of 15 [D];
  - option **1084** writes the whole set as bits: 1 Sly, 2 Bentley, 4 Murray. On the disc: 1 on 10 spots, 2 on 3, 3 on 2 [D];
  - a spot with neither is **for everyone** [R]. Class 36 (lifting bars and the like) starts with Murray in the set, and all 204 records say 54 as well [D] [R];
  - several of these add up. The spot is offered, and Circle works, only for a character in the set [R].
- **Interaction spots: how near, and which one answers** (added 2026-12-23) [X: `0x00183F08`, `0x00183F50`, `0x00184238`, `0x00194688`,
  `0x00194A40`, `0x001938C0`; R for the prompt and the mark]:
  - **The distance** is measured in space, height included, from the character's own position to the spot's. The character's position is the middle of the
    body, not the feet: about 75 above the floor for Sly, 68 for Murray (characters.md 2.3).
  - **Option 1069 is not the reach itself.** Circle works up to **1069 + 150**, the edge included. So valve spot 80398 (20) answers within 170,
    one with 35 within 185, the common 150 within 300, 400 within 550.
  - **Without 1069 it is 200**, so the reach is 350. That goes for 42 of the 157 class-35 records.
  - The spot must also be in the world, allow this character, and be within its own option 13 (1,000 when not set, as on every spot of the disc).
  - **The choice.** For every target in range the game works out: distance − (1069 − 100) for a spot, plain distance for other targets (pipes, hooks, ledges, crawl
    spaces …). It drops those above 1,000 and keeps the best **four**: higher option 1081 first, then the smaller number. Those four are then sorted by
    that number **alone**. Circle takes the first one it can do something with, up to 250. So with two spots in reach the one with the
    smaller **distance − 1069** answers, not simply the nearer one.
  - **Option 1081** is this priority, default 1 for spots, not an on/off switch. It also decides the mark: a target with priority 1 gets the Circle mark, one with
    0 or −1 doesn't, but can still be used. The exception is the first of the four when it has a prompt: it gets the mark too. On the disc: 0 on 10 class-35 spots, −1 on 11 of the 15
    treasure stands [D].
  - **Option 1082** is the prompt, a string ID. Only the first target's prompt is shown, up to a **plain distance of 250** whatever the
    spot's 1069, and not over another prompt. So at valve spot 80398 the text shows from 250, but Circle works from 170. On the disc: 21 spots, strings 837 to 842 [D].
- **Class 22** (13 records): plain volumes with no options [D]; read by scripts as shapes (a script asks whether a point
  is inside) [R].
- **Class 9** (8 records in 3 worlds): climbing surfaces Sly climbs on (section 5b.7)
  [R]; layout in [classes/paths-and-volumes.md](classes/paths-and-volumes.md) 4 [D].
- **Dispensers.** No class dispenses objects. A "dispenser" (the newspaper boxes, the TNT barrel drop) is a prop whose
  script places a fresh copy of a package when the previous copy is used up; the copy and the dispenser's script tell
  each other about themselves with script event 14 when the copy is made [R].

## 10. Test vectors [D]

- **Pad:** world row 2, package `p_bouncer_neela`, object 8448, body at `0x5CE0D3`, 6,055 bytes. Its options, in order:
  413 = 0 (touched), 418 = class 52, 419 = 0.25 s, 421 = 1 (no sound), 13 = 6,000.
- **Reactive props:** the trash can and the money crate of section 3.3.
- **Option table entries** (each 40 bytes at `0x002AC880 + 40 × ID`; word 2 is the field offset or loading method,
  word 7 a setter):

  | Option | Words 0–2 | Word 7 |
  |---:|---|---|
  | 413 | `0000101a 00000082 000002a8` | `00000000` |
  | 419 | `00000001 00000092 000001e8` | `00000000` |
  | 1030 | `00000012 00000400 0010c8c8` | `00000000` |
  | 1034 | `00000006 00000100 00000000` | `001bba90` |
  | 383 | `00000001 00000092 0000015c` | `00000000` |
  | 395 | `00000005 00000092 000001f0` | `00000000` |

- **Totals live at start:** 4,071 reactive props, 333 trigger volumes, 240 pads, 49 barriers, 45 waters, 41 hiding
  barrels.

## 11. Open questions

- Option 422 on pads, option 1189 and the role of class 27, and the "unknown flag" fields of volumes (436 to 438).
- Whether contact value −10 is one unit of health, and what −1000 does (instant defeat is assumed).
- The launch pads' target points and elevation values live in their scripts; they are not decoded here.
- Live counts do not multiply records nested inside other solid bodies, and ignore per-level conditions on records.
- Every [R] statement needs checking in play.
