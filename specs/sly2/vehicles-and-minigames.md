---
id: sly2-gameplay-vehicles-and-minigames
title: Sly 2 driven machines, turrets, hacking, dance, the combat car and bosses
side: reference
status: draft
sources:
  - kind: disc
    what: row 14 (p_prison_macro record condition lists, 2026-11-20)
    used_for: section 10.3, where sequences 2410/2411 come from [D]
  - kind: executable
    what: SCUS_973.16 (SHA-256 a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73), option-table entries 47, 362, 364, 365 at 0x2AC880 + 40 × ID and their routines; the knock-back routine at 0x1A16C8 (hit-kind tests at 0x1A170C and 0x1A1714) and its floats at 0x2BFACC to 0x2BFAD4 (2026-11-18)
    used_for: what option 364 stores; contact kind 0x8000
  - kind: disc
    what: all 43 worlds (2026-11-18), every option-364 value on class-120 objects and every clip it names (length, events); the scripts of rows 28 and 37 that read option 255 (script ID 381); Jean Bison's module and the sawmill boss job's module
    used_for: the action-to-clip table, Bison's fight rules
  - kind: reference-project
    what: sly2-decomp src/new_100008 (routines 0x104408, 0x1044B0), src/rwm-steprun (0x20AF38, 0x20AF88), src/step-rwm (animation-reference bind, start and done routines), src/aseg (label search); SafeHouse Sly2-Release damage.cpp, damage.h, pcguard.cpp
    used_for: the animation-reference rule and the 0x8000 reaction, checked against the executable where noted
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; all 43 worlds
    used_for: >-
      every-depth walk of all 121,153 object bodies (0 failures) collecting every record of classes 50 and 56 to 78
      with its option list; job and task records (job names, world rows); constants read from the executable after
      the hash check (addresses given where used)
  - kind: reference-project
    what: >-
      SafeHouse @ c70803ce (2026-11-12), Sly2-Release: turret.cpp/.h, hack.cpp, vehicle.cpp/.h, vehiclecontrol.cpp,
      vehiclebindings.cpp, dance.cpp, guardstart.cpp, po.cpp
    used_for: behaviour rules and option meanings marked [R]; every constant it cites was re-read in the executable
  - kind: reference-project
    what: sly2-decomp @ 33e2bab9 (2026-11-12), data tables naming the dance script commands
    used_for: confirmation that the dance commands are script built-ins [R]
  - kind: disc
    what: SCUS-97316, 2026-11-18 re-walk (collision parts of classes 56-78 with their contact kinds and values; part-switch events 15/16 in every boss package's clips; boss option lists)
    used_for: boss attack parts, hit windows and amounts, escape records [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release (guardstart.cpp boss options 231, 254-258, 1340, 1350; aihit.cpp hit handling; asegevent.cpp events 15/16)
    used_for: what the boss options do and how a fight is staged [R]
  - kind: executable
    what: SCUS_973.16 (SHA-256 a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73), option table at 0x2AC880 (entries 1342-1356, 1363, 1396, 372, 699-701) and the class map at 0x279AD0 (script ID to stream option per class) (2026-11-19)
    used_for: dance option layout, the dance command options, hack script IDs (section 10)
  - kind: disc
    what: SCUS-97316, 2026-11-19 re-read of the option values of rows 8-11 (class 114 sequences, class 121 director, class 68 dancers) and the scripts of every job macro that handles task events 16, 19, 52-54 and 57 (palace, blimp, sawmill, castle, prison)
    used_for: dance windows on the disc, how dance and hack results reach the job, how the hack ship is brought in (section 10)
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release dance.cpp, scpt.cpp (dance command builders), hack.cpp, damage.cpp, projectile.cpp, launcher.cpp, turret.cpp, vehiclecontrol.cpp (2026-11-19)
    used_for: task events raised by the dance and the hack, projectile speeds and radii [R] (section 10)
  - kind: disc
    what: SCUS-97316 rows 8 and 11 (2026-12-22), job `m2_dance_audition`, task 2058 and sequence 1946
    used_for: section 5.1, what completes 2058 and how row 11 is reached [D]
  - kind: executable
    what: "SCUS_973.16, option table entries 717, 718 and 725; the jump code at 0x001990A0; the one read of the opponent flag at 0x00208ED8 (2026-12-23)"
    used_for: what properties 710 and 410 do [X]
  - kind: executable
    what: SCUS_973.16 (SHA-256 a511a94b…6a73), option table entry 1368 and the class option map for classes 71 to 76 (2026-12-23)
    used_for: section 4.5
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release/hack.cpp (reset routines, walls) (2026-12-23)
    used_for: sections 4.5 and 4.6 [R]
  - kind: disc
    what: SCUS-97316, the hacking areas of rows 14, 32, 38 and the row of `m5_hack` (every object in them, the area switch 17348 and its clips, the scripts of the `hack_…` packages) (2026-12-23)
    used_for: section 4.6
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 driven machines, turrets, hacking, dance, the combat car and bosses

Sly 1 had dedicated minigame levels ([../sly1/minigames.md](../sly1/minigames.md)). In Sly 2 the same kind of play
lives inside **jobs** ([missions.md](missions.md)) of ordinary worlds, built from a handful of classes plus scripts.
Tags: [D] disc data, [O] observable, [R] reference behaviour, [I] inferred. Rows are level-table rows
([disc.md](disc.md) 6, 7). Job names are the game's own strings.

## 1. Which job uses what [D]

Job → world rows from the jobs' task records ([missions.md](missions.md)); classes from the walk.

| Job (game name) | Rows | Play | Classes involved |
|---|---|---|---|
| `m2_turret` Battle the Chopper | 8 | turret | 69 (`turret_player`) |
| `m3_turret` Blow the Dam | 12 | turret | 69 |
| `m8_turret` Carmelita's Gunner | 38 | turret | 69 |
| `m5_battlezone` Tank Showdown | 17 | driven tank, turret | 50 (`TANK_DRIVEABLE_ROOT`), 69 |
| `m2_rc_chopper` RC Bombing Run | 8 | remote-control chopper | 50 (`rc_chopper_root`) |
| `m4_rc_chopper` Wall Bombing | 14 | remote-control chopper | 50 |
| `m6_rc_chopper` Aerial Assault | 27, 29 | remote-control chopper | 50 (also in row 30) |
| `m7_robot_war` RC Combat Club | 32, 33 | combat car battle | 77 (`robot_tank`), 108 (ammo) |
| `m4_hack` Train Hack | 14 | hacking | 72 to 76 |
| `m5_hack` Crypt Hack | 22 | hacking | 72 to 76 |
| `m7_boat_hack` Boat Hack | 32 | hacking | 72 to 76 |
| `m2_dance_audition` Dominate the Dance Floor | 11 | dance | 68 (`dancer`), 121 |
| `m2_heist_dance` Tango with Carmelita | 11 | dance | 68, 121 |
| `m1_boss` Printing Press Duel | 5 | boss | 59 (`npc_dimitri`) |
| `m3_boss` Showdown with Rajan | 12 | boss | 61 (`npc_rajan`) |
| `m7_bear` Old Grizzle Face | 32 | boss-like | 66 (`npc_bear`) |
| `m7_boss` Brains over Brawn | 37, 32 | boss | 62 (`npc_jean_bison`) |
| `m8_boss` Showdown with Clock-La | 43 | final boss | see 7.3 |

The hacking packages are also stored in rows 15 and 38, and the `powerchop_player` machine (class 50) in rows 32
to 37 and the `attract_mode_player` machine in row 0, without a job of the table naming them [D]; what they are for
is open. Other job types with no dedicated class (paraglide rides, the water bug, the mega-jump, the engine rooms)
are scripted behaviour of the characters and are not covered here.

## 2. Driven machines (class 50)

Class 50 is a plain **player object**: a solid with the trailing name string ([classes/solid-object.md](classes/solid-object.md))
that the game can make the current player [D for the layout, R for the role]. It has **no machine-specific code**:
the remote-control chopper, the driven tank and the other machines are animated and steered by their own scripts
and state machines through the script built-ins ([scripts.md](scripts.md)), with their tuning stored as **custom
script properties** in the record's option list [R].

| Name | Records | Rows |
|---|---:|---|
| `rc_chopper_root` | 4 | 8, 14, 29, 30 |
| `powerchop_player` | 6 | 32 to 37 |
| `TANK_DRIVEABLE_ROOT` | 1 | 17 |
| `attract_mode_player` | 1 | 0 |

The RC chopper template is identical in its four worlds [D]. Its custom properties (typed option entries of options
3, 4, 5 and 8, each: property ID, value type, value) [D]:

| Property | Type | Value |
|---:|---|---|
| 1529 | object | −1 |
| 1530 | bool | false |
| 1531 | float | 0.25 |
| 1532 | object | 50744 |
| 1533 | float | 0.5 |
| 1534 | object | 3615 |
| 1535 | float | 0.6 |
| 1536 | float | −8000 |
| 1537 | int | 2100 |
| 1538 | float | 0.1 |
| 1539 | float | 20 |
| 1540 | float | 3000 |
| 1542 | int | 1000 |
| 1543 | float | 2.0 |
| 1378 | float | 4000 |
| 1516 | bool | true |

A placement can change these: `m4_rc_chopper`'s sets 1532 to bomb **50733** and 1529 to the job, 2427 ([episode-4.md](episode-4.md)
4) [D]. Most are explained in 2.1; the rest is defined only by the chopper's script. The machine's control loop therefore has to be implemented by running its script, not as native behaviour [I].

### 2.1 `m2_rc_chopper` (job 2063, row 8) (added 2026-11-28) [D unless marked]

- **Start.** Task 2067 (`t2_rc_chopper_destroy_enemy`, option 1272) calls the job's property 1265 on becoming current.
  That:
  - hides the area's other objects;
  - shows the health bar (screen 2064);
  - adds the RC chopper (placement **49605**, package `rc_chopper`, root 50723, class 50) and the jeep (17612);
  - starts the intro sequence 2066.

  2066's value 77139 sets the chopper's option 806 to 1, which makes **the chopper the player**. The intro's end sets
  its 69 to 5.
- **The pad.** The chopper's per-frame handler (event 1) reads its pad object, the chopper's option 810 (class 137:
  900 / 901 stick x / y, 902 the stick's angle, 903 its size, 908 buttons pressed, 909 held).
  - **Steering.** When the stick is past 0.3, the heading turns toward the stick's angle by at most property 1538 =
    0.1 per frame [I for "per frame"].
  - **Flying.** Each frame it adds a push of 1537 / 1539 = 2100 / 20 forward. A volume can set a guide point, and
    the push toward it is scaled by 1540 / 1539. The velocity (option 187) is clamped to 1537 = **2100**.
  - **Dropping bombs: Cross.** When Cross is pressed and the 0.5 s cooldown (1533) has passed, it leases a bomb from
    placement 50744 (1532) and releases it at its own velocity × 0.6 (1535), plus (0, 0, −8000) (1536).
  - The Square weapon is gated by 1530, which is false here, so it is off.
- **Its health.** 100 (s2487 / s2488). A hit (event 11) costs 20, or for a thrown object (class 79) the size of that
  object's option 498. The bar shows what is left.
  - At 0 the chopper explodes (50468's 616), and 2 s later the job counts a failure (1067): "Job Failed" and a
    retry, through the job's handler for event 29.
- **The jeep** (package `jeep_target`, root 118489, class 98, nested in 17612). 17612's patch names the job (1529 /
  1348 = 2063) and **1857 = task 2067**. The jeep's module 0 answers its own value events:
  - **119844, a hit:** a camera shake. It counts the hit and sets the job's bar to (15 − hits) / 15, so **15 hits**.
  - **30808, start:** every 5 s it leases a missile from 51203, up to 1858 live, and fires it at the chopper's height
    and position.
  - **49660, destroyed:** it asks **task 1857 = 2067 for state 2** and stops firing.
- **The end.** 2068 (`t2_rc_chopper_complete`, "Destroy jeep", 1272) becomes current and starts 2069, which sets
  2068 → 2. On 2068's state 3 its module calls the job's property 1601, which:
  - removes the chopper, the jeep and their helpers;
  - restores the area;
  - makes Bentley (8) the player again (option 806).
- **The route's trigger volumes** 106993–107004 (in `i_palace_ext_rc_chopper`). Each is used once (event 5, then it
  removes itself), and either:
  - leases enemies or bombs from placements 118440–118457 at set delays (0.5 to 9 s), or
  - plays a music cue (1709–1713).

  Volume 77417 sets the chopper's guide point (1526) while the chopper is inside it.

## 3. Turrets (class 69)

A gun or grapple launcher the player sits in [R]. Six records [D]: `turret_player` (object 28548) nested in job
packages of rows 8, 12, 17 and 38, and `grapple_turret` / `c_grapple_turret` at top level in hubs 2 and 32.

### 3.1 Options

| Option | Meaning | Default [R] | Disc values [D] |
|---:|---|---|---|
| 1000 | tilt limits (rad) | (−0.7, 0.7) | row 8: (−0.75, 1.4); rows 12, 17, 38: (−0.78, 0.78); grapple turrets: (0, 1.5) |
| 1001 | pan limits (rad) | (−1.5, 1.5) | row 8: (−1.5, 3.0); rows 12, 38: (−0.78, 0.78); row 17: (−0.8, 0.8); grapple: (−1.5, 1.5) |
| 1010 | field of view range (rad), near and far | (0.1, 1.0) [D at `0x002C4400`] | (1.0, 1.0) row 8; (0.8, 0.8) others; (0.7, 0.7) row 32 |
| 1007 | build its own rotation controller | 1 | 0 on the grapple turrets |
| 1008 | camera mount object | itself | 42826 on the grapple turrets |
| 1009 | smooth the camera | 1 | 0 on four records |
| 1002, 1003 | projectile pool, launcher | | not set on the disc (set by scripts) |
| 13 | activation radius | | 6000 on `c_grapple_turret` |

### 3.2 Aim, zoom, fire [R]

- **Aim (left stick).** Each axis is cubed and scaled by a gain `g = (1 − f)·0.5 + f` where `f` is the current field
  of view in radians; the angular acceleration is `10·g` times the cubed input. The angular speed decays toward 0 by
  a smoothing of `(5, 0, 0.5)` [D at `0x002C4408`], reverses to 0 when the input opposes it, and is capped at
  `1.3·f·0.9` (pan) and `1.3·f·0.8` (tilt). Up/down follows the game's reverse-aim setting. Pan and tilt are then
  clamped to the option limits.
- **Zoom (right stick, vertical).** The zoom fraction `u` (0..1) changes at `(2 − u²)·y·|y|` per second
  [D for `(2, 0, −1)` at `0x002C4420`]; the field of view is the near value at `u = 1` and the far value at `u = 0`.
  When near equals far (Battle the Chopper's 1.0/1.0), the player may still zoom to half of it.
- **Fire.** Any of the eight face/shoulder buttons pressed this frame takes a free object from the projectile pool,
  throws it from the launcher, and raises script event 5 on the turret.
- **Camera.** While current, the turret takes the view at stack priority 9 ([camera.md](camera.md)).

### 3.3 `m2_turret` "Battle the Chopper" (row 8) (added 2026-11-28) [D unless marked]

- **The player.** Task 2016 (`t2_turret_attack_chopper`, character 9 Murray, checkpoint 106881 in row 8) mounts
  Murray on turret 28548 when it becomes current (missions.md 4.3). The left stick aims and the right stick zooms
  (section 3.2). **Any of the eight buttons fires** one shot from the turret's pool through its launcher [R].
  Row 8's limits: tilt −0.75 … 1.4 rad, pan −1.5 … 3.0 rad (options 1000 and 1001), zoom 1.0 / 1.0.
- **The target.** The chopper is placement **106716**, a copy of `i_tiger_chopper`, whose root **118349** is a class-98
  prop with its own module 0.
  - When told the turret's position (its property 1824), it sets its contact bytes so that only kind **0x100** counts
    as a hit (script ID 125 with (256, 8)). The turret's shots are fired objects of that kind, so only they hurt it.
  - It also shows its health bar (screen 118350).
- **Its health.** Property 1775 = **102** is the maximum, and 1774 is the current value, starting at 1775.
  - Every hit raises the prop's script event 16 (once per hit [R]). The handler lowers 1774 by 1 (never below 0) and
    sets the bar to 1774 / 1775.
  - A watcher every 5 s sets the chopper's damage look (state machine 118371 on 118341): 119835 at full health, 119814
    at half or less, 119813 otherwise.
- **Winning.** When the prop's last event is done it raises script event 5 (interactables.md 3.2). Module 2 of
  `i_palace_ext_turret`, bound to 106716, then sets **2016 → 2** if job 2012's script ID 1081 is true and 2016 is in
  state 1. The hit counts of the prop's event list are not decoded here, so the exact number of shots is [I]: the bar
  suggests 102.
  - 2018 (`t2_turret_complete`, "Destroy the chopper") follows. Its switch keeps 106716 only in state 0.
- **The chopper's attack** (its module 0, the scheduled procedure `s3574`):
  - It fires bursts at the stored turret position: it leases a bomb from placement 100661 (script ID 1019) and sends
    it through launcher 9070 (method 1803; 504 = the target point).
  - **Burst and pause.** A burst is `s3817` shots (3 or 4), `s3819` s apart; then it waits `s3820` s. Both times are
    multiplied by 1 + 2 × the difficulty help (op103), so it fires more slowly with more help.
  - **Stages.** The values its state machine raises (event 4) set the stage:

| Value | Shots | Bombs from | Gap | Pause |
|---|---:|---|---:|---:|
| 105226 (start) | 3 | 105209 | 2.0 s | 6.0 s |
| 119813 | 3 | 105209 | 1.9 s | 6.0 s |
| 119814 | 3 | 105210 | 1.9 s | 6.0 s |
| 119815 | 4 | 105209 and 105210 | 1.7 s | 5.0 s |
| 119816 | 4 | 105209 and 105210 | 1.0 s | 4.0 s |

  - On value 49660 it hides the bar and fires its remaining live bombs (their 493).
  - What a bomb does to the turret, and any failure rule, were not traced.
- **How the chopper moves** (added 2026-11-28) [D]. The chopper copy rides carrier **118341** (class 48, in
  `i_palace_ext_turret`). State machine 118371's clips 119836–119843 move the carrier's transform 0 between fixed
  points; there is no path or curve:
  - the start hover at about (3449, −9373, 4000), about 9,900 from turret 28548 at (2745, 245, 1717);
  - legs to about (8964, 1760, 3223) and (8278, 1959, 3334), about 6,300 away;
  - (6413, 4786, 4257), (5850, 4212, 4271) and (6061, 4089, 4245), about 5,500 away.

  The 5 s watcher's goals (119835 at full health, 119814 at half or less, 119813 otherwise) choose among them.
- **The turret's heat and firing** (module 1 of `i_turret`, on the turret; added 2026-11-28) [D unless marked]. The
  turret's parent (root 27891, its patch) holds the properties:
  - 1391 = **14**, the most heat;
  - 1392 = 0, the current heat;
  - 1393 = **5** and 1394 = 5, the turret's hit points and their maximum.

  The script's event 1 runs every **0.25 s** (it postpones itself with op107) and reads the pad's held buttons
  (option 810's 909):
  - **R1 held** (bit `0x8`) and not overheated (1387 false): heat + **2**, limited to 14.
  - **R1 held while overheated:** a 6-tick countdown (1.5 s) runs, and then the turret cools.
  - **R1 not held:** it cools. Cooling takes **6** off the heat per tick, down to 0.
  - **Reaching 14** sets **overheated** (1387) and starts the countdown at 6. As soon as the heat is below 14 again,
    the flag clears.
  - So about 1.75 s of firing overheats it. One cooling tick ends the overheat, and about 0.75 s brings it from full
    to cold.
  - The heat bar (screen 28538) shows 1 − heat / 14. The warning object 28550 shows above 0.8 and hides below 0.5. The
    two smoke emitters' rate (129) is the heat share, at least 0.01. Effect 28531 shows while overheated.
- **Shots come from the script, not from the native fire.** The native fire (any button) only raises script event 5,
  because the turret's pool and launcher options are not set (section 3.2) [D for the unset options].
  - On event 5, while R1 is held and the turret is not overheated, the script switches state machine 28576 between
    goals 30822 and 30823: the two barrels.
  - That machine's clips raise value 30809 (modules 4 and 5). Each time, if the turret is not overheated, it leases a
    projectile from placement 73399 or 73402 (one per barrel) and fires it through launcher 9070 (method 508), with a
    sound.
  - Value 30827 keeps the alternation going while R1 is held.
  - So **holding R1 is automatic fire**, and the rate is set by the barrel clips.
- **The turret's hit points.** Each hit on the turret (event 11) costs 1 of 5: a camera shake, and bar 28536 shows
  1393 / 1394. At 0 the turret calls 1383, which dismounts Murray and resets its state machine. In job 2012 it also
  plays one of the voice lines 1586–1591.
- **What moves the carrier** [D]. The chopper's watcher (module 2 of `i_palace_ext_turret`, bound to 106716) is
  scheduled by the module's event 0, at world load, and repeats every **5 s**. Each time, if the chopper (106716) is
  in the world (script ID 41), it sets state machine 118371's goal on carrier 118341 by the chopper's health
  (1774 / 1775):
  - full: **119835**;
  - half or less: **119814**;
  - otherwise **119813**.

  The machine then runs its transitions toward the goal, playing the clips listed above. A carrier that never moves
  means the watcher isn't running (it must start at world load, not with the task), the chopper isn't in the world,
  or the machine isn't being driven to its goal. Which clip leads to which goal state was not traced.
- **Open: shot range.** The turret's pool and launcher (stream options 1002 / 1003, script IDs 914 / 915) are not set
  in the data, and the script that sets them was not found.
  - A projectile ends when its end time passes, when its speed drops below option 392, or on contact. Its speed
    comes from the launcher [R].
  - So the shots' actual reach is unknown. A reach of 800 × 4 s = 3,200 would fall short of every stage above.

## 4. Hacking games (classes 72 to 76)

Bentley's top-down shooter, played far above the level (about z = 25,000) [R]. Classes and packages [D]:

| Class | Role | Packages (records) |
|---:|---|---|
| 72 | the ship the player drives | `hack_ship` (5) |
| 73 | enemies, turrets and generators | `hack_enemy`, `hack_turret`, `hack_generator`, `hack_generator_middle`, `hack_generator_slow`, `hack_gunship`, `hack_gunship_slow`, `gunship_generator`, `hack_dreadnought`, `hack_mine_dropper`, `hack_mine_dropper_generator`, `hack_mega_turret`, `base` (26) |
| 74 | shots and timed pieces | `hack_bullet`, `hack_bullet_big`, `hack_bullet_bounce`, `hack_mine` (7) |
| 75 | the exit dock | `hack_lock` (5) |
| 76 | walls of beads strung along curves (4.4, 4.6) | `hack_wall…` (22, nested) |

The hack starts when Bentley uses the job's station; the station's script enables the ship and the camera follows
it [R].

### 4.1 Shared rules [R]

- **Hit points**: option 1363 sets the maximum (default 10), 1364 the current value. On a hit the points drop by the
  hit's damage; at 0 the object dies: it gives option 1365's **points** to whoever killed it, sets off its burst
  object (option 1366), and leaves the world.
- **Knock-back** on a non-fatal hit: away from the hit point in the horizontal plane, at speed `a + d·(b + d·c)`
  where `d` is the damage and `(a, b, c)` is option 1369 (default (300, 50, 0) [D at `0x002BE7D0`]), clamped to
  option 1370 (default (0, 800) [D at `0x002BE7E0`]).
- Contacts between hack objects have no friction and no bounce.

### 4.2 The ship (class 72)

- **States**: −1 out of the world, 0 idle, 1 driven, 2 hit, 3 docked, 4 destroyed [R].
- **Drive (left stick)**: target velocity = stick direction × stick deflection × 1000 [D at `0x002BE7E8`]; the ship
  accelerates toward it with gain 5 per second [D `(0, 5, 0)` at `0x002BE810`] and turns toward the stick heading
  with `(25, 0, 0.25)` [D at `0x002BE800`]. No gravity.
- **Guns (right stick)**: every gun turns to the right stick's heading and fires while the stick is deflected [R].
  Guns are option 1371 pairs (gun part, state machine), up to 4.
- **Hit**: while not hit, docked or destroyed, a hit costs hit points, raises task event 15 and enters state 2 until
  the hit animation ends; at 0 points the ship is destroyed (state 4) [R].
- HUD bar (option 1373) shows `1 − points / maximum`; engine loop sound option 1374 with volume following the stick.

### 4.3 Enemies (class 73)

States −1 out, 0 idle, 1 aim, 2 attack, 3 chase, 4 dying [R]. Per state, option entries give the distance and
angle ranges to enter and to stay (options 1380, 1381) [D for the entries, R for the meaning]. Turn gain
`(25, 0, 0.25) × option 1376` [D at `0x002BE870`]; push gain `5 × option 1377` [D at `0x002BE87C`]; speed scale
option 1382 (default 250). An enemy that carries points dies when it touches the ship [R].

### 4.4 Shots (class 74), docks (class 75), walls of beads (class 76)

- **Shots**: a lifetime, a target and a turn rate (options 1389, 1390, 1391); a non-piercing shot dies on its first
  contact; piercing shots (1388) bounce with elasticity 1 [R].
- **Dock**: option 1394 names the dock point. While waiting, the ship within **50** units of the dock point
  [D at `0x002BE880`] starts docking (ship state 3); when the docking animation ends the dock is done and raises
  task event 57 [R]. What ends the hack is the exit dock's own script (4.6).
- **Walls of beads**: up to 4 entries (path, count, group size, radius); each bead has **30** hit points
  [D at `0x002BE8AC`] [R for the role].

### 4.5 Reset for another try (added 2026-12-23) [R]

Script ID 454 (stream option 1368, no arguments) puts one hacking object back to its start. The jobs call it on every object
of the hack area after the ship is lost (section 10.2). For every class the hit points go back to the maximum, and a
removal that is still waiting from its death is cancelled. Then:

| Class | Further |
|---|---|
| ship (72) | driven if it has the controls, else idle; the HUD bar is drawn again |
| enemy (73) | idle |
| dock (75) | closed and waiting; its door machines go to their "off" states |
| wall of beads (76) | every bead back with full hit points, spaced evenly along its path (section 4.4) |

The jobs' reset routine visits every object of classes 71 to 76 in the area. Besides 454, it calls script property **1290**
on an object that is not of class 76 and whose property **1289** is true: the generators only, set by their own data (ships, docks,
enemies and turrets have 1289 = false) [D]. A generator's 1290 removes the enemies it has made and starts its waiting times from
the beginning [D].

The reset does not add an object to the world; the script does that itself (script ID 39).

### 4.6 How a field is played and won (added 2026-12-23)

**The course of a hack** [D]:

1. Using the station makes its task current. The task's script calls the job's 1286 with the field's state and area, and starts
   sequence 2410 (10.3).
2. The switch 17348 (a state machine; 17345 is "no field") goes to that state. The transition's clip adds the area to the world and
   puts the ship at the field's **start marker** with full hit points. When the switch leaves the state, the area is removed after
   0.5 s.
3. The player flies ship 17344 to the **exit dock**.
4. When the docking clip ends, the exit dock's script starts sequence 2411 (or the job's own), which asks the task for state 2.

**Nothing has to be destroyed.** No script counts the enemies; reaching the exit dock is the only condition. Turrets, generators
and walls only stand in the way.

**Docks** (`hack_lock`) have two uses:

| Use | How to tell | Effect |
|---|---|---|
| exit | the placement's script handles event 6 | event 6 starts the sequence that finishes the task |
| door switch | the placement has entries of option 1393 | opens the door each entry names |

An option-1393 entry is (flag, object, state machine, state). Entries with flag 1 are applied when the dock is opened, those with flag 0
when it is reset [R]. On the disc 17435 is the open state and 17840 the closed one [D]. In `m5_hack` two exits are door
switches as well.

Docking, step by step [R]: the ship comes within 50 units of the dock point → it is held (state 3) and drawn to the point while clip
27914 plays → at the clip's event 30781 the script calls script ID 235 on the dock: the doors open, task event 26 → the clip ends:
task event 57, the ship is driven again, the dock's script event 6, task event 27.

**What is in a field** (template values [D], behaviour [R]):

| Object | Hit points | Behaviour |
|---|---:|---|
| ship `hack_ship` | 100 | its bullets fly at 2,000 from (50, 0, 0) in the ship's frame. `hack_ship_bounce` (episode 8) has bullets that bounce and last 5 s |
| `hack_enemy` | 5 | chases the ship at 750 from within 2,000 and gives up beyond 2,500; costs the ship 10 on contact and dies |
| `hack_turret` | 30 | aims and fires at a ship within 1,000 and ±0.5 rad; bullet speed 750, with a small random spread |
| `hack_mega_turret` | 60 | the same within 2,000; bullet speed 6,000 |
| `hack_generator…` | 50 | makes one enemy at a time until it is destroyed |
| `hack_gunship` | 30 | flies at the ship at 400 from 800 to 9,000 away (once moving, from 600 to 9,500), shoots from within 1,000; 10 on contact |
| `hack_mega_gunship` | 60 | the same at 460, from 1,200 to 9,000 (1,000 to 9,500); shoots from within 1,200, bullet speed 6,000 |
| `hack_mine_dropper` | 40 | chases at 750 from within 800 to 6,000 (keeps on from 600 to 6,500); leaves mines that last 15 s; 10 on contact |
| wall of beads `hack_wall…` | 30 a bead | see below |

- **Chasing.** An enemy follows a path over the field's own walking surface. The path is planned again when the ship or the enemy has moved
  more than 100 units, or after 5 s. It steers for the point 200 units further along the path, and enemies push each other apart.
- **Generators** go through a list of waits (property 1375), over and over. After each wait a clip (27884) makes the next enemy. The
  template's lists, in seconds, are 1, 1, 5 (generators), 4, 5 (gunship generators) and 2, 4 (mine-dropper generators). A placement can
  have its own list and a first delay (tables below). Property 1297 is the enemy being made; 1290 is the reset (4.5).
- **Walls of beads.** Each option-1398 entry is (path, beads, group size, bead radius). The beads slide along the path so as to stay
  between the ship and the way through: they gather around the path's point nearest to the ship. That point is looked for over the whole path every 0.5 to
  0.75 s and near the last one in between. A bead moves at up to 1,500, with an acceleration of up to 4,500. A bead that is hit is knocked aside and cannot be hit again for 0.15 s. A bead that touches the ship costs it 10 and is gone. The last
  bead of an entry raises task event 58; no script uses it. So the player shoots a gap and flies through.

**The fields.** Positions are (x, y) in the area's own frame, at the height of the area (about z = 25,000). All [D].

`m4_hack` (row 14):

| Task | State, area | Start | Exit dock | Door switch → door | Turrets | Generators: waits (first delay) | Wall: beads |
|---|---|---|---|---|---|---|---|
| 2414 | 17350, 17351 | 27992 (923, −855) | 44792 (696, 555) | 44795 (1519, 48) → 44794 | 89042, 65355 | – | 27983: 8, 8 |
| 2416 | 17352, 17353 | 27959 (533, 1888) | 27961 (146, 883) | – | 89026, 89028, 80539, 80541, 80543 | – | – |
| 2418 | 17354, 17355 | 27904 (−2235, 2351) | 27906 (−569, 718) | – | – | 80502: 1, 1, 6 (0.5); 80504: 1, 1, 5 | 89023: 6, 8, 10 |
| 2420 | 60231, 60232 | 65283 (−2212, −2136) | 65246 (−900, 118) | – | 89012, 89014, 89016, 89018 | 89020: 1, 1, 5 | 89005: 8, 8, 8 |
| 2422 | 77162, 77163 | 88987 (1276, −2876) | 88993 (354, −850) | – | – | gunships 88995: 6; 88997: 5, 7 | 88992: 6, 8, 10 |
| 2424 | 77164, 77165 | 88965 (−1834, −4091) | 88971 (−102, −947) | 88973 (−732, −5444) → 88983; 88975 (−2155, −2445) → 88984 | – | gunships 88977: 3, 17 (8); 88979: 1, 1, 8, 1, 9 (0.5); 88981: the same, no delay | 65291: 6, 8, 10 |

`m5_hack`: the generators, turrets and walls are in [episode-5.md](episode-5.md) 8. The exits lie outside the areas, so they are given in world
positions here: station 1 dock 27994 (−5547, −3588), also the switch of door 44794, sequence 2733; station 2 dock 27961 (−6189,
−3588), also the switch of door 60454, sequence 2737; station 3 dock 27906 (−5864, −941), sequence 2741; all at z 25,089. Starts, in the areas: 27992 (10055,
3497), 27959 (−10496, −3595), 27904 (−5889, −7397); area 17351 is at (−11307, −7111), the other two at (0, 0). Carmelita's hack in
`m5_heist` (60231, 60232) has start 65283 (−9983, −3589), its area at (3337, 9786), and the exit dock 65246 at (−4451, 6199), sequence 2763.

`m7_boat_hack` (row 32): **the three hacks share one field**, area 33519, and each later one adds to it. The switch's clips add 33519 as well as the
station's own area. Every start is at (0, −8455).

| Part | Contents |
|---|---|
| 33519, in all three | exit dock 44792 (0, 0); door switch 44795 (261, −4150) → door 44794 (0, −3788); turrets 44798 (−240, −5296), 44801 (240, −5296); mine-dropper generators 44803 (−1469, −52), 44812 (1462, −52), 44814 (−402, −5643), 44816 (420, −5643): 2, 4; wall 44797: 18, 18 |
| 17351, first station | nothing but the start marker |
| 17353, second | turrets 44831 (−119, −4152), 44833 (0, −1439); wall 44835: 18 |
| 17355, third | turrets 44818 (1125, −4974), 44820 (0, 1357), 44822 (−119, −4152), 44824 (0, −1439), 44826 (−1125, −4974); wall 44828: 18, 18 |

The reset after a lost ship covers 33519 and the station's own area.

`m8_engine_room_murray` (row 38):

| Task | State, area | Start | Exit dock | Door switch → door | Mega turrets | Generators | Wall: beads |
|---|---|---|---|---|---|---|---|
| 3423 | 17350, 17351 | 27992 (−732, 576) | 27994 (236, 1254) | – | 27967, 27969, 27971, 27973, 27975, 27977, 27979, 27981 | – | 27983: 4 × 10 |
| 3425 | 17352, 17353 | 27959 (230, 1543) | 27961 (238, 4182) | 27942 (1505, 4076) → 27928; 27954 (−1036, 4064) → 27956 | 27929, 27932, 27934, 27936, 27938, 27940, 27944, 27946 | 27918, 27948, 27952: 1, 1, 5 | 27923: 12, 12 |
| 3427 | 17354, 17355 | 27904 (264, 4594) | 27906 (440, 9908) | – | – | mega gunships 27877, 27902: 4, 5 | 27862: 10, 10 |

Open: none of this was checked in play.

## 5. Dance (classes 68 and 121)

Both dance jobs are in row 11 [D]. A **director** (class 121) runs the dance; **dancers** (class 68, package `dancer`)
play the moves [R]. The dance script issues three commands: set the director's state with the button prompts, add a
beat (dancer, button, music time), and set a dancer's default move [R].

- Director states: 0 off, 1 prompts shown with the game paused, 2 playing [R].
- **Timing window**: 0.4 s early and 0.4 s late around each beat's music time (director defaults) [R].
- **Score of a press**: `1 − u`, where `u` is the time from the beat divided by the early or late window [R].
  Wrong button −0.8, pressed twice −0.2, too early −1.5, missed −1.5 [R]. Negative scores are scaled by
  `clamp(1.2 − 0.6·h, 0, 1)` with `h` the job's difficulty help [D for `(1.2, −0.6, 0)` at `0x002BDBE0`].
- The mean of the last 8 scores (kept within −1.5..1, smoothed) drives the crowd's 3 reaction levels and the job's
  script; each score raises task event 54 [R].

### 5.1 `m2_dance_audition` (job 2055, row 11) (added 2026-11-28) [D unless marked]

- **The tasks.** The job's module 68 sets up the dance in row 11. Each task starts one sequence when it becomes
  current (modules 69–72):

| Task | Name | Option | Sequence |
|---:|---|---|---|
| 2057 | `t2_dance_audition_intro` | — | 1945, with the current character |
| 2058 | `t2_dance_audition_opening` | 1272 | 1946 |
| 2059 | `t2_dance_audition` | 1272; checkpoint 106189 in row 11, character 106193 | **1947**, with dancer 106193 as starter |
| 2060 | `t2_dance_audition_complete`, "Complete the dance" | 1272 | 1952 |

  The job's exit (1259) is 2056.
- **What completes 2058, the opening** (added 2026-12-22): the last command of sequence **1946** asks 2058 for state 2.
  The player does nothing. 2058 starts 1946 with the current character as soon as row 11 has loaded (option 1272).
  - 1946 pauses the game (kind 3), brings in Sly (7), Neyla (8438) and, through sub-sequence 1662, Carmelita (12710).
  - Neyla gets guard command list 1950 and Carmelita list 1949. Lines 1625 to 1632 play.
  - Sly walks (command 662) to the markers 106351, 106343, 106327, 106321, 106335, 106323 and 106349 with walk clip
    4468, and plays clips 4536 and 1547.
  - If 2058 never completes, one of these waits never ends: a walk that doesn't arrive, a clip that doesn't report its
    end, or a line wait ([sequence-commands.md](sequence-commands.md) 3) [I].
- **Getting to row 11** (added 2026-12-22): sequence 1945 (row 8) sets 2057 to 2; when it stops, its module's event 6
  fires exit 106673, which loads the ballroom.
- **Who dances.** Sequence 1947 removes Sly (7), Neyla (8438), Bentley (8) and 12934, and adds the dancer
  **106193** (class 68) and 106186. Command 632 then makes **106193 the player** (missions.md 4.3).
- **The beats.** 1947 holds **92 beats** (command 700: music time, button, optional object), from 8.0 s to 134.0 s of
  the music. By button:
  - Triangle (`0x10`): 40;
  - Circle (`0x20`): 26;
  - Cross (`0x40`): 22;
  - Square (`0x80`): 4.

  Between the beats, the sequence:
  - sets the director's state (699: 1 prompts shown, 2 playing, 0 at the end);
  - plays move clips on 106193 (635);
  - sets the dancer's default move (701);
  - waits on music times (704).

  Scoring follows section 5's rules.
- **What paces the beats** (added 2026-11-28) [R; the music clock is routine `0x001FE3F8`]. A beat (record 0x4A) and
  a wait of command 704 (record 0x4E) hold the sequence until **the top music stream's play time** reaches their
  time, and presses are scored against the same clock. Neither the game clock nor the frame count is used.
  - A port without sound must provide that clock: 0 when the dance's music stream starts, advancing with game time,
    stopped while the game is paused [I].
  - A clock that reads as "already past" with no stream lets the whole sequence run through in one frame.
- **Winning.** The sequence's last commands set the director to state 0 and **2059 → 2**. So the dance succeeds by
  reaching its end.
- **Failing.** Each scored press raises task event 54 with the director. The job's event-17 handler tests the
  director's running mean (script ID 1169 = stream option 1355, a float at +0x284).
  - **Below −0.75** it counts a failure (script ID 1067). That broadcasts task event 29 (0x1D) and raises the
    difficulty help by 0.1.
  - The job's handler for 29 stops 1947 (script ID 530), sets the fail screen 1973's reason to string 670 ("Job
    Failed!") and starts **1948**. 1948 resets the scene (Sly and Neyla back, the dancer removed) for another try.

### 5.2 `m2_elephant_rampage` (job 2070, row 8) (added 2026-11-28) [D unless marked]

Sly breaks two elephants out of their pen, then knocks the jewels off their headdresses as they run: three jewels
per elephant, one task each.

- **The tasks in order:**
  - **2072** (intro, Sly, checkpoint 106778 area): starts sequence 1955.
  - **2073** "Break elephants out of pen". Its state-1 switches bring in 106962, 106963 and two `f_mini_rat`
    placements, 106767 and 106768, with their 887 / 886 set to 1000 / 1500. It starts 2074, which plays the pen
    clip and sets 2073 → 2.
  - **2075** (intro 2). The first time it starts sequence 1956; otherwise it shows hint 895 "Break the jewels off of
    the elephants' headdresses." and is done.
    - It becomes current on task event 27 (0x1B) from **106769 or 106770**. Those are class-27 crawl spaces
      (interactables.md 9), so finishing a crawl through either makes it current.
    - On state 1 it calls the job's start (1265); on state 2 the job's 1836, which plays the looping clip 106764.
  - **2076–2078** (`collect_1a`–`1c`) and **2079–2081** (`collect_2a`–`2c`): the three jewels of each elephant. They
    are listed on HUD screen 2071 (option 1151 × 6).
  - **2083** "Get gems off the elephants" (1272): starts the finale 2085. On its state 3 it calls the job's end
    (1601).
- **The elephants** are placements 106765 and 106766 of `npc_runner_elephant`. The headdress is a part of the
  elephant (a prop) with module 4 of that package:
  - **Every hit by something** (script event 16 with a hitter): it marks the hit as the player's, shakes the camera
    and plays burst 118754.
  - If the elephant's part 118720 answers 1476 true (the jewel can be taken now [I]), it adds 1 to a counter.
  - At **7** counted hits it starts **sequence 2082** with the elephant as starter, resets the counter and hides mesh
    group 118738.
- **Sequence 2082** (module 86) raises its own values in order. They:
  - attach object 106772 to the elephant's point 106771;
  - set the job's 1837;
  - play the grab (command 659, Sly with 106772);
  - set state-machine goals;
  - on **106777**, take the **first task** in the elephant's task list (property 1841), ask it for **state 2**, and
    drop it from the list.

  On 106775, when only one task is left in that list, it starts the elephant's final sequence 106776 and a music cue.
  So **each 7 counted hits on an elephant's headdress finish one of its three tasks**. The lists hold 2076–2078 and
  2079–2081 [I for which list is which elephant].
- **Collecting.** When 2076 or 2079 reaches state 2, its module sets both elephants' 1840 to true. The job's 1839 then
  plays music 3190 once.
- **What the player does** (added 2026-11-28) [D unless marked]. Sly **rides an elephant and strikes its headdress**.
  - Each elephant (root 106972, package `npc_runner_elephant`) carries trigger volume **118720** on its back. Its
    module 1:
    - keeps property **1476** = true while something counting is inside (event 5 sets it, event 6 clears it);
    - on entry, gives the first object inside (Sly) the elephant as his property 710 (the object his **jumps move with**,
      see "Riding" below) and clears his 410;
    - when the elephant's 1840 is set and 13283 is in the world, sets the elephant's state machine 106973 to goal
      44220;
    - on leaving, undoes these and sets goal 388.
  - **Riding: what 710 does and when it ends** (added 2026-12-23).
    - 710 is a plain object field of a playable character (stream option 717). Beside it is a number, stream option
      718, default 1 [X for the fields; R for the default].
    - The game uses it **only in the air**: while he jumps or falls, the speed his stick asks for has the velocity of
      that object × the number added to it. So Sly jumping on a running elephant keeps up with it and comes down on
      its back [X].
    - It does not hold him on the back. While he stands there, ordinary contact with the moving body carries him.
    - **Nothing in the game ends it by itself**: not standing somewhere else, landing or being hit. It is set and
      cleared by scripts; no other use of the field was found in the executable [X].
    - So here it ends when volume 118720 reports that **nobody is inside** (event 6): its module then clears 710 and
      sets 410 again. A volume looks again only when its hold time (1 s) is over, so a jump off and back on within that
      time may go unnoticed (interactables.md 4) [R].
    - Taking the volume out of the world while he is inside runs the same leave event first [R]. So removing the
      elephant's back also ends it, provided the volume is properly removed and not just deleted.
    - The elephant can also **throw him off**: on event 4 with value 119874 another of its modules clears the current
      player's 710 and launches him to its point 118744 (elevation share 0.5, air-control share 0.25) [D for the script].
    - **410** (stream option 725, a flag, default on [D]) only affects how guards are ranked as this character's
      opponents. While it is off, a guard that is chasing him, hitting him or launching him doesn't get the top
      rank, and a guard within 700 doesn't get the "near" rank; the ranks for standing in the guard's own area and for
      being within 3,000 remain [R; X: read in that one place]. So he isn't pulled into the fight stance on the
      elephant's back [I].
  - The headdress is a class-98 prop (for example 6451) with module 4. Its event-16 handler (every accepted hit) does
    nothing unless script ID 929, the hitter, is set (interactables.md 3.2). It counts the hit only while 118720's 1476
    is true, that is while Sly is **on the elephant**.
  - **7 counted hits** start sequence 2082, which finishes the next task in the elephant's list (property 1841), as
    above. Three times per elephant finishes 2076–2078 or 2079–2081.
  - So Sly must jump onto a running elephant and attack its headdress seven times without falling off, three times
    per elephant [I for "running" and "falling off"].
- **The job's other handlers** (module 80, event 17):
  - task event 16 restarts the job (1068);
  - task event 29 (a failure counted) starts sequence 1749;
  - task event 26 from a door ends the job (1069);
  - task event 61 from the markers 106703–106709 calls the world's 861 on them.

  No failure rule of its own was found in the job's script [D for the handlers].

## 6. The combat car battle (class 77)

RC Combat Club (row 33) [D]: the player's car and the computer-driven cars are copies of one wheeled vehicle, `robot_tank`
(object 39009, the only class-77 record) [D].

### 6.1 Data [D]

- **Wheels**: option 1419, six entries (transform ID, radius, suspension range): radius **20**, range **−10 to 5**,
  transforms 39024, 39022, 39020, 39018, 39016, 39014.
- **Weapons**: option 1420, two entries of four object references (weapon index, state machine, aim part, anchor).
- **Steering side**: option 1421, transform 27891, range −5 to 5.
- Engine sound option 1434 = 425.

### 6.2 Behaviour [R]

- **Health**: maximum option 1426 (default 100); a hit lowers it by the hit's damage; at 0 the car is defeated
  (mode 3) and raises its event 5, which the job's script turns into the task result. A HUD bar (option 1428) shows
  the fraction, optionally inverted (1429). Mode changes play state-machine goals 115 to 118 [D for the table at
  `0x002C2208`].
- **Ammunition**: three kinds, each up to 30. Ammo pickups (class 108; kind option 1435, amount 1436, default 30)
  refill a kind on contact, capped at the maximum, then turn to "collected" (goals 119 to 121 [D at `0x002C2248`]).
  A weapon fires only when its kind has at least its cost.
- **Player control**: the stick's camera-relative heading steers; holding **Cross** drives at the maximum speed
  (default 500); weapons fire on their held or pressed buttons.
- **Computer control** (states): 0 approach (with a ready weapon: drive to its range, circling at angle
  `acos(r / max(1.25·r, d))` for tactics 2 and 3 [D for 1.25 at `0x002C20E8`]), 1 attack (stop, turn, fire when the
  aim error is under 0.3 rad in pan and pitch; next attack after a random 1 to 1.5 s), 2 fetch an ammo pickup
  (pickups scored by distance, preferring the one already chosen by `−200 + 0.8·d` [D at `0x002C20C0`]), 3 retreat
  at 0.85 × maximum speed.
- **Contacts**: no friction against other cars or slopes steeper than normal z 0.7, otherwise 0.5; elasticity 0.1.

## 7. Bosses and story characters (classes 59 to 68)

### 7.1 What changed from Sly 1

Sly 1's bosses had fixed phases × hits ([../sly1/minigames.md](../sly1/minigames.md)). In Sly 2 every boss and story
character runs the **shared enemy engine** of the guards ([guards.md](guards.md) 2): its moves are option-243 action
entries, its health is option 254, and its fight is driven by the job's tasks and scripts, which count hits and
switch phases [R]. There is no per-boss phase table in the data [D: no such option or class].

### 7.2 Templates [D]

| Class | Package | Rows stored | Hit points (254) | Block (257) | Near / far range (292 / 293) | Action entries (243) |
|---:|---|---|---:|---:|---|---:|
| 59 | `npc_dimitri` | 2, 5 | 360 | — | 2,200 / 2,500 | 18 |
| 60 | `neela` | 0, 2, 11, 12, 17, 22, 30, 39, 43 | 8,000 | — | — | 5 |
| 61 | `npc_rajan` | 11, 12, 13 | 1,600 | 50 | — | 19 |
| 62 | `npc_jean_bison` | 11, 28, 30, 32, 35, 37 | 900,000 | 500 | 450 / 550 | 10 |
| 63 | `npc_carmelita` | 0, 11, 12, 22, 27, 38, 43 | 999,999,999 | 999,999,999 | 350 / 500 | 18 |
| 64 | `npc_boss_contessa` | 11, 12, 14, 15, 17, 22 | 280 | 40 | 2,200 / 2,500 | 19 |
| 65 | `npc_arpeggio` | 11, 39 | 8,000 | 20 | — | 14 |
| 66 | `npc_bear` | 27, 32, 36 | 10,000 | — | 500 / 600 | 15 |
| 67 | `npc_bear_cub` | 27 | 100 | 10 | — | 18 |
| 68 | `dancer` | 11 | — | — | — | 0 |

- Option 257 is a **block** capacity: hits are absorbed by the block before they reach the hit points (the
  remaining block is option 258) [R].
- Hit points so large that ordinary attacks cannot end the fight (Carmelita, Jean Bison) mark fights won by other
  means: Bison's job counts trap hits through the remaining-hit-points option 255 and advances its tasks on those [R].
- Option 35 (gravity): (0, 0, −4000) on Dimitri, Neela and the Contessa; (0, 0, −1750) on the others that set it [D].

### 7.3 The final boss

The `m8_boss` job runs in row 43 (`a_blimp_boss_fi…`), which holds Neela (60) and Carmelita (63) templates but no
class of 56 to 68 named for the opponent [D]. She is no
enemy character: `npc_clockwerk` is plain scenery (root 7674, class 48) with breakable parts of class 98 (the eyes 8292
and 8348), moved by state machines and run by the job's scripts [D]. The fight is in [episode-8.md](episode-8.md) 10, the turret
fight before it in section 9 there.

### 7.4 Boss attacks, windows and how a fight moves on (2026-11-18 findings)

**Attacks.** A boss strike works like a guard's ([guards.md](guards.md) 6.3): a collision part with a contact kind and
value, switched on and off by events 15/16 in the attack clip [R for the mechanism, D for the data]. Parts and windows
found [D]:

| Boss | Clip (length) | Part on from … to | Part tag: contact kind, value |
|---|---|---|---|
| Dimitri (59) | 123819 (2.0833 s) | 1.0 … 1.25 s | 56221: `0x200`, −10 |
| | 123820 (1.5 s) | 0.7 … 0.9167 s | 59482: `0x200`, −10 |
| | 9183 and 422 (1.6167 s) | 0.8333 s … end | 9086: `0x200`, −10 |
| Rajan (61) | 95611 (2.6667 s) | 1.5 … 1.75 s | 95609: `0x400` (crush), −10 |
| | 95613 (3.3333 s) | 2.5833 … 2.6667 s | 95607: `0x400`, −10 |
| | 417 (2.5 s) | 0.75 … 1.0 and 1.5 … 1.6667 s | 56221: `0x200`, −10, then 95607 |
| Contessa (64) | 65630 (2.3333 s) | 0.8333 … 1.6667 s | 19869: `0x400`, −10 and 65518: `0x200`, −10 together |
| | 422 (1.6667 s) | 1.3333 … 1.5 s | 9086: `0x200`, −10 |
| | 65634 (1.5 s) | 0.6667 … 1.1667 s | 19869: `0x400`, −10 |
| bear (66) | 34485 (1.3333 s) | 0.5 … 1.0 s | 34477: `0x200`, −60 |
| | 17901 (1.3333 s) | 0.5 … 1.0 s | 19869: `0x200`, −20 |
| Neela (60) | 1496 (0.6667 s) | 0.35 … 0.4167 s | 8495: `0x2`, −8000 |
| Carmelita (63) | 13179 (1.6667 s) | 0.3333 … 1.0 s | 13056: `0x200`, −10 |

Dimitri also carries parts that none of his own clips switches: tags 59478 and 19869 (`0x400`), 95248 (`0x1000`
stun), 95246 (`0x200`) and 19919 (`0x800` stun), all −10 [D]; they are switched by other packages' clips or scripts
[I]. Jean Bison's parts are −15 and −10 (`0x200`) and −20 (`0x400`, radius 590) [D]; the clips that switch them were not
located. What each amount costs the player: [characters.md](characters.md) 2.1.

**How a fight moves on.** The data holds no phase table [D]. A fight is staged by the boss job's tasks and scripts
([missions.md](missions.md), [scripts.md](scripts.md)) on top of these boss options [R]:

- **Hit points** (254, read back and set through 255) and **block** (256/257 capacity, 258 remaining). A hit first
  wears down the block, playing the boss's block clip while it holds; then it lowers the hit points; at 0 the boss
  is knocked out and the tasks hear task event 23 or 24 ([guards.md](guards.md) 7) [R].
- **Busy** (231 or 1350): while set, hits are not offered to the boss at all; cutscenes set it so scripted blows do
  not restart the fight [R].
- **Escape records** (1340, four object IDs each): places the boss retreats through between stages. Only Dimitri
  carries them on the disc, 4 records [D for the count, R for the meaning].
- **Scripted stages:** scripts read the remaining hit points (255) and move the job's tasks on at their own
  thresholds; for Jean Bison the job counts trap hits through 255 and advances through its later tasks (3282 to 3285)
  [R]. The thresholds live in the scripts, not in option values [D: no boss carries a threshold option].

### 7.5 Jean Bison's fight: attack windows, stages and hit counting (2026-11-18 findings)

**Where.** Bison's package (`npc_boss_canada`; the class-62 object 32250 with option 254 = 900,000 hit points and
257 = 500 block) is stored in rows 11, 28, 30, 32, 35 and 37 [D]. The fight is row 37 (`c_sawmill_boss_pz`), run by
module 165 of the sawmill macro package; there his placement is object 32248 [D] (a placement ID names the copy's
root, scripts.md 5).

**His attacks** [D]. He has two actions (option 233): **19643 → clip 32389** (2.0 s) and **32373 → clip 32387**
(0.6667 s) (guards.md 6.4). Clip 32389 switches his part 32280 (`0x400` crush, −20, radius 590) on from 0.1667 s to
1.5 s and his part 32276 (`0x200` knock-back, −15) on from 0.8333 s to 1.3333 s. His part 32278 (`0x200`, −10) is
switched by no clip on the disc. His own module turns parts 32280, 32278 and 32270 off whenever he raises event 14,
through option 47 (disable a collision part by its tag; executable routine `0x100EB0`) [D for the module, I for when
event 14 is raised].

**When each attack may be used** [D for the scripts; I for the event meanings]. Before using an action Bison raises
event 24 (object, action), and its answer allows or refuses the action:

- action **19643** is always allowed;
- action **32373** is refused until the fight's **12th counted hit**; after that it is allowed at most once per
  random interval: each use sets the next allowed time to now plus a random time between the two ends of a range,
  set to **2.5 … 3.5 s** when the job begins (Bison's custom property 1464).

**Hit counting** (option 255, script ID 381: Bison's remaining hit points) [D for the script; I for the event]:
whenever Bison raises event 11 (object, attacker, contact kind; raised when he is hit, see scripts.md 6), the job script counts the hit only
if the attacker is **not Bentley** (object 8) **and** his remaining hit points went down since the last counted hit.
900,000 hit points do not run out in play, so the count, not the hit points, ends the fight. On counted hits:

| Count | What happens |
|---:|---|
| 4 | after 1 s, if Bentley's current health (option 727) is above 0, task 3282 is requested current |
| 8 | a repeating 2 s call, started by the job's task changes, is cancelled |
| 12 | after 1 s, if Bentley's health is above 0, task 3283 is requested current; action 32373 becomes available |
| 16 | after 1 s, task 3284, same condition |
| 20 | the repeating call is cancelled; after 1 s, task 3285, same condition |

After every counted hit the fight's gauge (screen object 3275, option 982) is set to (20 − count) / 20 [D for the
value, I that it is the boss bar]. The fight is therefore **20 counted hits** in stages at 4, 12, 16 and 20. Hits by
Bentley never count; which hits reach Bison at all is decided by his block and busy options (7.4) and by the scripts
of the stage tasks [R] [I].

## 8. Test vectors [D]

- Combat car: row 33, class 77, object 39009, body at decompressed offset `0x68DEA3`; first wheel entry bytes
  `06 00 70 98 00 00 01 00 00 00 a0 41 0a 00 00 00 20 c1 00 00 a0 40` (int 39024, float 20.0, range −10 to 5).
- Hack ship: row 14, object 17344 at `0x50A9A3`; options 1363 = 100, 1371 = (28012, 28008), 1373 = 28006,
  1374 = 355. Enemy 27921 at `0x5386D3`: 1363 = 5, 1365 = 10, 1376 = 1.0, 1377 = 0.5. Turret 44800: 1363 = 30.
  Generator 27920: 1363 = 50. Gunship 27887: 1363 = 30, 1365 = 10, 1369 = (0, 20, 0), 1370 = (0, 1000).
- Turret: row 8, object 28548 (nested) at `0x8DBF7E`: 1000 = (−0.75, 1.4), 1001 = (−1.5, 3.0), 1010 = (1.0, 1.0).
- RC chopper: object 50723, rows 8 (`0x9396B3`), 14 (`0x29BD03`), 29 (`0x382033`), 30 (`0x5FCE3`), properties as in 2.
- Executable constants (after the hash check): `0x002BE7D0` (300, 50, 0, 0); `0x002BE7E0` (0, 800); `0x002BE7E8`
  1000; `0x002BE800` (25, 0, 0.25); `0x002BE810` (0, 5, 0); `0x002BE870` (25, 0, 0.25); `0x002BE87C` 5;
  `0x002BE880` 50; `0x002BE8AC` 30 (integer); `0x002C4400` (0.1, 1.0); `0x002C4408` (5, 0, 0.5); `0x002C4420`
  (2, 0, −1); `0x002C2208` (115, 116, 117, 118); `0x002C2248` (119, 120, 121); `0x002C20C0` (−200, 0.8, 0);
  `0x002C20E8` 1.25; `0x002BDBE0` (1.2, −0.6, 0).

## 9. Open questions

1. The meaning of the RC chopper's custom properties and how its script flies it.
2. What `powerchop_player` (rows 32 to 37) and `attract_mode_player` (row 0) are used for.
3. The final boss's class and fight rules (7.3).
4. Each boss fight's phase rules (in their scripts), and the damage the gang's attacks deal against the hit points
   and blocks above.
5. The grapple turrets' behaviour in the hubs.
6. The dance director's options (class 121) on the disc; the window and score values above are the reference's
   defaults.
7. Everything [R] needs checking in play.

## 10. Minigame questions answered (2026-11-19 findings)

### 10.1 Dance director options and commands

- **Options 1344 to 1346 are not the three dance commands** [D]. On the director (class 121) they are: 1344 the
  early window (seconds), 1345 the late window (seconds), 1346 a crowd entry (an object and its first state). The
  rest of the director's options: 1347 score range, 1348 how many scores make the mean (8), 1349 smoothing,
  1350 to 1353 the early, wrong-button, pressed-twice and missed scores, 1354 the director state (script ID 342),
  1355 the mean (read only, script ID 1169), 1356 clear the scores (script ID 1170) [D for the layout, R for the
  meanings]. On the dancer (class 68): 1342 its idle animation, 1343 its move entries (button, good animation,
  flags, bad animation, missed animation) [D layout, R meaning].
- **The three commands are options of the sequence (class 114)** [D]: 699 set the director state (one value),
  700 add a beat (music time, button, move, dancer; dancer −1 means the sequence's current subject), 701 set a
  dancer's default move (animation object, dancer). Their script IDs are 694, 695 and 696 [D].
- **On the disc** (rows 8 to 11) [D]: 68 uses of 699, 190 of 700 (for example music time 8.02 s, button 16, move −1,
  dancer −1) and 62 of 701. Row 11's director sets 1344 = **0.2** and 1345 = **0.2**, so the window in play is 0.2 s
  each side, not the 0.4 s default given in section 5. 1346 is set 93 times (each with first state 1575). The dancer
  moves use buttons 16, 32, 128 and 64.
- **How a result is reported**: there is no script event 5 carrying the mean [R]. The director raises task event
  **52** when a beat's music time passes, **53** on each press and **54** on each score [R]. The jobs read the mean
  themselves: jobs 2055 and 2116 (the palace macro) on task event 54 count a failure (script 1067, which is 1238)
  when the mean is below **−0.75** [D]. Sequences 1947 and 1960, on their event 4 with value 106678, play a sound
  manager cue when the mean is above 0.7 [D for the test, I for its purpose].

### 10.2 Hack loss and docking

- **Ship destroyed**: raises task event **16**, the same event a defeated gang member raises [R]. A hit that leaves
  the ship alive raises 15; an enemy killed 24; a dock opened (script 235, stream option 1396) 26; docking
  abandoned 27; docking done **57**; a swarm entry cleared 58 [R].
- **What the jobs do with 16** [D]: in the blimp, sawmill, castle and prison macros the job's event handler checks
  whether the object is the hack ship 17344. If so it resets every hack object (script 454, and on generators property 1290:
  section 4.5), puts the focus back (class-136 script option 478, stream option 372: first to 17345, then the saved
  focus) and restarts the hack's sequence (2408, or 2555). If not, it restarts the job at its checkpoint (script
  1068, which is 1239).
- **Task event 57 is queued, but no script on the disc handles it** [D]: the hack ends through the dock's own
  sequence and task state, not through a job handler.
- The hack ship 17344 sets option 1363 (maximum hit points) to **100**, not the default 10 of section 4.1 [D].

### 10.3 How the hack ship is brought in

- Each hack macro's load handler adds two job properties [D]: 1285 (put the hack focus back on 17345) and 1286
  (focus object, hack area).
- In the prison hub [D], each hack task (2414, 2416, 2418, 2420, 2422, 2424) has a handler for event **19** (the
  task becomes current) that calls its job's 1286 with a (focus, area) pair (17350 and 17351, 17352 and 17353,
  17354 and 17355, 60231 and 60232, 77162 and 77163, 77164 and 77165) and starts sequence 2410 with the current
  character. 17351 is a class-48 object in package `p_prison_ext_hack`; 2410 is a class-114 sequence.
- Sequence 2411's handlers [D]: event 5 calls the current job's 1285 and the sound manager's 277 (1, 1); event 6
  maps the current task (2414 → 1913, 2416 → 1914, 2418 → 1915, 2420 → 1916, 2422 → 1917), stores that value as
  property 1600 of sequence 2361 and starts that sequence (script ID 235), which says voice line 1913 to 1917; then it asks the
  current task for state 2. (Corrected 2026-12-23: an earlier version took this step for the opening of a dock.) Sequence
  2557 does the same without the voice line.
- The station Bentley uses is an interaction object (class 35; for example 28060 for `t4_hack_station1`) [R]; the
  keypad package's event 4 sets 28060's option 779 to −1 [D].

- **Where 2410 and 2411 are (added 2026-11-20)** [D]: both are class-114 records of the kept package
  `p_prison_macro` in row 14's world file, each with a level condition listing row 14 (2408 too; 2409 lists rows 14
  and 15). They load with the world when the current level-table row is 14; no switch or placement brings them in.
  Details and the likely cause of missing objects in missions.md 4.1.

### 10.4 Projectile numbers

- **No biplane in Sly 2** [D]: no biplane class or package among the 121,153 object bodies walked; the biplane
  belongs to Sly 1's minigames.
- **Turret** [R]: the turret fires an object from its pool through its launcher (class 112, option 1003); the shot's
  speed is the launcher's speed setting (script ID 509), so it is per launcher, not a turret constant. The missile
  family starts at 800 when no speed is given; a homing missile's speed limit defaults to 1500. Neither pool nor
  launcher is set on the disc for `turret_player` (section 3.1), so the turret job's scripts supply them.
- **Combat car** [R]: a shot's speed is solved from the target's distance and the shot's gravity, then clamped to
  the weapon attachment's speed limits; there is no single shot speed.
- **Blast and damage** [R]: a projectile's blast hits every object whose collision tree meets a sphere of radius
  200 (a player's own radius setting, else the other one, both defaulting to 200); its contact defaults to kind
  0x100 with value −10 [I that −10 is the damage].
- **Not found**: none of the figures 6,000 (turret shot speed), 3,000 (combat car), 100, 60 and 150 (hit radii) nor a
  knock-back of 10 appear in these sources; they remain unconfirmed, and the per-launcher speeds on the disc still
  need reading (open question 8 below).

### 10.5 Open questions added

8. The speed setting of each launcher used by the turret jobs (rows 8, 12, 17, 38) and the combat car weapons, read
   from the job scripts that fill options 1002 and 1003.
9. Whether the dance's 0.2 s window applies to both dance jobs or only to row 11's director.
