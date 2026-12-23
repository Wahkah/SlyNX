---
id: sly2-behaviour-episode-5
title: Sly 2 episode 5 (castle) - the eight jobs, task by task
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; rows 17, 19, 20, 21, 22, 23, 24, 25 and 26
      (`5_castle`) walked 2026-12-22: jobs and tasks 2624 to 2825 with their script modules in `p_castle_macro`, the
      sequences they start, and the placements, volumes, spots and props named below (packages `p_castle_ext_*`,
      `p_castle_battlezone`, `p_castle_heist_*`, `p_castle_wolftomb_ghost`, `p_castle_guardbreak_rig`,
      `p_castle_waterrails_rig`, `p_castle_ewok*_rig`, `p_ewok_controller`, `p_tank_driveable`,
      `npc_un_tank_battlezone`, `npc_cantessa_tank`, `npc_biplane_bomber`, `p_blimp_turret`, `npc_boss_contessa`)
    used_for: every task, object, position, number and completion route below, unless marked otherwise [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp, actorai.cpp, guard.cpp, spliceglue.cpp
    used_for: what the task events and script methods mean; marked [R]
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 episode 5 (castle), job by job

Tags as in [missions.md](missions.md). **Unless a line says otherwise it is [D]**: read from the records, option lists,
scripts and sequences of the rows above. The conventions, and the event-17 handling every job shares (restart on
event 16, the fail screen on 29, ending the job on an exit, the abandon icon on 61), are those of
[episode-3.md](episode-3.md) 1. Here the fail screen is 1749 (dialog 2618). Differences are given with each job. Not
checked in play.

**How far this was rechecked** (2026-12-22):

| Part | State |
|---|---|
| Every pair "object ID (position)" | compared with the records by a program |
| The scripts of all eight jobs and of the tasks and volumes named; the enemy tank, the player's tank, Carmelita's tank, the plane, the turret, the Contessa, the trap switch and its traps | compared with the disc twice |
| What the sequences do (sections 2 to 9), except 2647, 2751, 2753, 2754, 2764, 2774, 2782, 2785, 2807, 2809 and 2823 | **single reading** |
| The photo targets' options (2 and 3); volumes 59366 and 59427 (4) | compared with the disc twice |
| Shell speeds and values (7); the station objects, hit points, speeds and walls (8); the turret's 45 hits and bullet value (9.4); clip lengths of the paths | **single reading** |

| Row | World | Used by |
|---:|---|---|
| 17 | the castle grounds (`p_castle_ext`) | every job |
| 19 | water rails | Stealing Voices, third door |
| 20 | guard break | Stealing Voices, first and second door |
| 21 | wolf tomb | Ghost Capture |
| 22 | the "Re-Education" Tower and the crypt tunnel | recon, Crypt Hack, the heist |
| 23, 25, 24, 26 | the four trap rooms, in playing order | Mojo Trap Action |

Characters: 7 Sly, 8 Bentley, 9 Murray. The abandon targets are the safe house spot 49525 (11539, 2107, 900), the
crypt spot 60069 (−3750, 1357, 2970) and the tomb spot 60083 (−1987, −7145, 80); each job shows the icon only for those
it does not use itself.

## 1. Order

| Wave | Job | Display name | Player | First … last task | Leads to |
|---:|---|---|---|---|---|
| 1 | 2626 `m5_recon` | Know Your Enemy | Sly | 2627 … 2640 | briefing 2642 |
| 2 | 2643 `m5_ghost` | Ghost Capture | Sly | 2644 … 2662 | briefing 2691 |
| 2 | 2664 `m5_ewok_trap` | Mojo Trap Action | Bentley | 2669 … 2681 | briefing 2691 |
| 2 | 2682 `m5_kidnap` | Kidnap the General | Murray | 2683 … 2686 | briefing 2691 |
| 3 | 2692 `m5_pickpocket` | Stealing Voices | Sly | 2693 … 2714 | briefing 2744 |
| 3 | 2715 `m5_battlezone` | Tank Showdown | Murray | 2716 … 2723 | briefing 2744 |
| 3 | 2727 `m5_hack` | Crypt Hack | Bentley | 2729 … 2742 | briefing 2744 |
| 4 | 2746 `m5_heist` | Operation: High Road | all three | 2747 … 2819 | `t5_complete` 2825, row 1 (exit 2824) |

`t5_intro` (2624) comes before 2627. Each briefing needs all the jobs of its wave. Between briefing 2744 and the heist
stands task 2745 `t5_paraglide_purchase` (options 1272 and 1273). **It is a gate:** the heist does not open until the player owns the
Paraglide (item 27, bought in the safe house). The task looks every 2 s, sets itself to 3 as soon as it is owned, and otherwise reminds:
line 2366 and its hint for Sly, 2367 for Bentley and Murray, at once and then about every 120 s.

## 2. `m5_recon` (2626): Know Your Enemy

Sly photographs four things on the grounds, climbs into the tower and photographs five more.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2627 `t5_recon_intro` | enters the marker 49688 (8341, 2487, 491); entrance 49690 (8540, 2478, 802) | sequence 2606; on a replay hint 1069 and at once |
| 2628 to 2631 `…_spytarget_1` to `4` | photographs a target on the grounds | the photo target (option 1201) |
| 2632 `…_enter_tower` | gets into the tower | arriving in row 22: volume 60300 (−16299, −11513, 26) sets it to 2 and 2633 to 4 |
| 2633 `…_interior_intro` | – ; entrance 33697 | sequence 2607; on a replay hint 1071 and at once |
| 2634 to 2638 `…_spytarget_5` to `9` | photographs a target in the tower | the photo target |
| 2639 `…_spycam_complete` | – (option 1272) | task event 11 while it is current (the photo view has closed [I]) |
| 2640 `…_complete` | – (option 1272) | sequence 1997 |

- **Photo targets** (class 46: size option 1195, framing 1197 where given, longest distance 1203):

| Task | Name (string) | Hangs on | Size | Distance |
|---|---|---|---:|---:|
| 2628 | Neyla's HQ | 60295 (8854, −2102, 242) | 150 | 3,000 |
| 2629 | Assault Tank | 60056, moved to 200 above tank path 60055 | 150 | 3,500 |
| 2630 | Blimp | 60058, moved to 1,100 above the blimp 60057 (4151, 443, 2749) | 700 | 10,000 |
| 2631 | Boat | 60060, moved onto the boat 60059 (4775, −4322, −860) | 300 | 8,000 |
| 2634 | Shadow Guard | 65794 | 150 | – |
| 2635 | Carmelita | 60065, moved onto Carmelita 12710 | 150 | – |
| 2636 | Clockwerk's Eyes | 60305 (−14446, −11342, 111) | 75 | – |
| 2637 | Mind Shuffler | 60306 (−13669, −12239, −257) | 150 | – |
| 2638 | Old Terminal | 60307 (−16020, −11014, −23) | 80 | – |

  Framing (1197) is 0.4 for the four outside targets. The tank, blimp and boat targets are made children of the moving
  object by their task's load handler, so they move with it.
- 2637 becomes available only when 2636 is done (task graph).
- **The way in** is the window spot 75122 (−367, −4599, 4941), r 250: sequence 75120, then exit 60226 to row 22.
- Reminders: line 2153 and hint 1070 the first time the photo view closes before Sly is in; line 2154 when he passes
  volume 60301 (−1064, −4379, 3377).
- **How the tasks end** (added 2026-12-23).
  - 2632 needs the window spot: Sly uses it, its sequence plays and the exit takes him to row 22. The arrival there is what sets the task; volume 60301 only
    plays a line.
  - The pictures of the tower are of targets in the tower, and Carmelita's (2635) hangs on her body, which lies at (−14530, −10889, −424).
  - 2639 becomes current with the last accepted picture, while the photo view is still open. Closing the view is what ends it. If a
    picture is counted without the view being open, no event 11 follows and the task waits until the binocucom has been opened and closed once more.
- **Exits:** any exit except the one to row 22 ends the job.

## 3. `m5_ghost` (2643): Ghost Capture

Sly breaks a coffin in the wolf tomb, photographs the nine ghosts that escaped over the grounds, and lets them go
down Neyla's chimney.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2644 `t5_ghost_intro` | enters the marker 60308 (16, −5348, 138); entrance 60309 (−27, −5326, 489) | at once; sequence 2610, on a replay hint 1061 |
| 2645 `…_enter_tomb` | uses the tomb door 60083 | becoming current; it then stays 5, active behind the others |
| 2646 `…_free_them_all` | breaks the lid 60313 (2802, −6258, −1159) in row 21 | sequence 2647, started when the lid is gone |
| 2649 `…_take_pictures` | leaves the tomb; entrance 60343 (−2194, −7193, 619) | sequence 2612; on a replay hint 1063 and at once |
| 2650 to 2658 `…_spytarget_…` | photographs the nine ghosts, in any order | the photo target |
| 2660 `…_spytargets_complete` | – (option 1272) | at once |
| 2661 `…_drop` | uses the chimney spot 60345 (9371, −3311, 1096), Sly, r 35 | the spot (option 1076) |
| 2662 `…_complete` | – (option 1272) | sequence 2663 |

- **In the tomb.** 2646 becomes current when Sly enters volume 60312 (4491, −6291, −1059).
  - The lid has four stages, one hit each. When the last is gone it raises event 5, and that starts 2647. Nothing else ends the task:
    the wolves need not be beaten, and nothing done in row 17 counts. Sly has to go into the tomb through door 60083 (−1987, −7145, 80) first.
  - Six upright coffins stand around it: 60071 (2145, −5253, −1384), 60072 (1998, −5640, −1387), 60073
    (2256, −7255, −1387), 60074 (2089, −7000, −1387), 60075 (3229, −6776, −1389), 60076 (3209, −5930, −1350). When Sly
    comes near one, a wolf (60070) is made and sent at him, if the coffin holds a body and with the chance in option
    1307 of the coffin: 1 here, so always. In states 2 and 3 of the task they are replaced by six plain ones
    (60315 to 60320).
  - Every 7 s the task looks whether any coffin still has its trigger or any of its wolves is still there. If none, and the
    task is not done, line 2184 plays ("Try breaking open that coffin in the middle of the room") and the check ends.
- **The ghosts** (size 150, framing 0.4 except the last, 0.6):

| Task | Ghost | Position | Distance |
|---|---:|---|---:|
| 2650 | 60321 | (11303, −419, 166) | 7,000 |
| 2651 | 60323 | (−4324, 2669, 4839) | 2,500 |
| 2652 | 60324 | (−6154, 4446, 198) | 3,000 |
| 2653 | 60325 | (−851, −4842, 6226) | 3,000 |
| 2654 | 60326 | (7359, 8303, 1036) | – |
| 2655 | 60327 | (−700, 5459, 887) | 4,500 |
| 2656 | 60328 | (8978, −3130, 1337) | – |
| 2657 | 60288 | (1161, −6373, 47) | – |
| 2658 | 60344 | (−4724, −190, 706) | 4,000 |

  Each is there while its task is available (state 1). Taking the photo makes the task current, which completes it. While 2649 is available, the four patrol points 56032, 56034, 60066
  and 21988 and the points 60067 and 60068 (the job's list 1596) are taken out of the world; photographing ghost
  60288 puts them back.
- **Exits:** leaving for any row but 17 and 21 ends the job; so does leaving for 17 before 2646 is done.

## 4. `m5_ewok_trap` (2664): Mojo Trap Action

Bentley carries a collector into four rooms. It fills by itself; he works the traps so that the wolves do not break it.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2669 `t5_ewok_trap_intro` | enters the marker 60367 (−5942, −6270, −75) | arriving in row 23 |
| 2670 `…_trainer` (row 23) | takes the collector and fills it | sequence 2671, which asks for 2672 |
| 2672 `…_hall_door` | goes to the keypad door, spot 60370 (−4834, 4007, 1308) | the spot, which asks for 2673 |
| 2673 `…_hall` (row 25) | fills it | sequence 2674, which asks for 2675 |
| 2675 `…_tomb_door` | spot 60374 (−12, −5444, −384) | the spot, which asks for 2676 |
| 2676 `…_tomb` (row 24) | fills it | sequence 2677, which asks for 2678 |
| 2678 `…_water_door` | spot 60378 (78, 3, −760) | the spot, which asks for 2679 |
| 2679 `…_water` (row 26) | fills it | sequence 2680, which also sets 2681 |

- **The collector** is treasure 17818 (state machine group 17846), fragile. In row 23 it stands on 30738
  (−16074, −11520, −455), and filling starts 1 s after Bentley takes it. In the other rooms he brings it with him (each
  task hands it to him when it becomes current), and filling starts when he enters volume 59427. He carries it all the time.
- **Losing it.** Task event 48 (carried treasure dropped) fails the job 0.5 s later with string 1072, "The Bad Mojo collector
  was destroyed." So one hit on Bentley is enough [I, from the fragile flag].
- **The stand matters** (added 2026-12-23). In row 23 filling is started by the stand 30738 when Bentley takes the collector from it, not by the
  collector. A collector handed to him in another way fills nothing.
- **Filling is by time, not by kills.**
  - The room's statue launches one ghost missile at Bentley at once and one more every 5 s, 1.5 s in flight. In row 26
    two statues take turns.
  - Each arrival counts one. The gauge shows 0.92 × count ÷ needed.
  - When the count is reached no more wolves are made. 2 s later volume 59366 starts watching, and when no wolf (class 57)
    is left inside it, the room's closing sequence runs. It looks at that moment and again each time a wolf leaves the volume (one that is removed counts as leaving [I]), and
    only counts if Bentley still carries the collector. So a room takes at least the time below plus the 2 s, with nothing visible to do but survive.

| Row | Needed | Time to fill (from the 5 s step) | A wolf every | Volume 59366 |
|---:|---:|---:|---|---|
| 23 | 12 | 56.5 s | 2.5 s | (−14500, −11494, −138) |
| 25 | 24 | 116.5 s | 2.5 s | (9076, −4795, 283) |
| 24 | 20 | 96.5 s | 2.5 s | (2855, −6276, −1046) |
| 26 | 15 | 71.5 s | 1.75 s, and 0.5 s after every sixth | (−25208, −7399, 301) |

- **The wolves** come by turns from two placements, 59558 and 59431, behind the two gates. The spawner is object 2668,
  a class-2 timer added when filling starts. If the placement has no free copy, that turn is skipped.
- **A trap switch** (`p_ewok_controller`): spot 59310, r 140, from the front only (local x of the user above 0).
  - Ready (state 60048, green): the trap's clip 32560 plays once and the switch goes to 60049 (red). It is ready again
    after 0.33 s (the change to red) plus the time in the last column: the clip's length plus the switch's own extra
    time (property 1591).
  - Not ready: nothing but Bentley's button motion; every second such press may play a line.

| Row | Switch | Position | Trap's harm (contact kind, all −100) | Extra | Clip + extra |
|---:|---:|---|---|---:|---:|
| 23 | 59314 | (−15209, −11908, −453) | the crusher 61260: crush `0x400` | 3 s | 4.67 s |
| 23 | 59316 | (−15214, −11063, −453) | the same crusher | 3 s | 4.67 s |
| 23 | 59318 | (−15317, −11513, −453) | the same crusher | 8 s | 9.67 s |
| 25 | 59314 | (9074, −4235, 0) | six blades 61931: `0x200`, coming on one after another from 0 to 0.38 s, all off at 0.67 s | 6 s | 7.67 s |
| 25 | 59316 | (8755, −4213, 0) | pendulum 61853: `0x200` | 1 s | 2.67 s |
| 25 | 59318 | (9095, −3486, 0) | 61850: crush `0x400`, live 0.17 to 0.25 s | 14 s | 15.67 s |
| 25 | 61848 | (9624, −4194, 0) | 61962: `0x200`, live 0.08 to 0.33 s | 2 s | 3.67 s |
| 24 | 59275 | (3130, −5256, −1394) | 61186: crush `0x400`, live to 0.25 s | 24 s | 25.67 s |
| 24 | 59314 | (3561, −6284, −1376) | flames 61125: `0x1000`, live to 1.33 s | 24 s | 25.67 s |
| 24 | 59316 | (2576, −6273, −1261) | 61163: `0x80000`, the whole room, from 0.08 s | 30 s | 32.5 s |
| 24 | 59318 | (3133, −7318, −1387) | 61260: crush `0x400`, live to 0.25 s | 24 s | 25.67 s |
| 26 | 59275 | (−25189, −6617, 2) | 59368: stun `0x800`, the water | 20 s | 20.5 s |
| 26 | 59314 | (−25773, −7190, 3) | flame 59404: `0x1000` | 0 | 1.67 s |
| 26 | 59316 | (−25210, −7231, 3) | 59378: `0x4000`, live to 1.33 s | 0 | 1.67 s |
| 26 | 59318 | (−24676, −7191, 3) | flame 59424: `0x1000` | 0 | 1.67 s |

- **Exits:** leaving for any row but 17 and 23 to 26 ends the job.

## 5. `m5_kidnap` (2682): Kidnap the General

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2683 `t5_kidnap_intro` | enters the marker 60380 (−5508, −509, 1864); entrance 60381 (−5349, −456, 2021) | at once; sequence 2617, on a replay hint 1067 |
| 2684 `…_initial_grab` | Murray picks the General up | the General's script, when he enters state 22 |
| 2685 `…_carry_to_safehouse` | carries him to the safe house | volume 73681 (11379, 2332, 778), see below |
| 2686 `…_complete` | – (option 1272) | sequence 2689 |

- **The General** is a copy of the goat placement 60092 (−6756, −3350, 1222), walking command list 73684. His hit points
  are set to 1,000,000, and set back to that after every hit, so blows do not kill him.
- **His states** (numbers: [guards.md](guards.md) 2.1). His script is told each state that is added or removed:

  | State | Meaning | What his script does |
  |---:|---|---|
  | 22 | held by Murray, from the grab until he is on the floor again after being let go or thrown | on adding: 2684 done |
  | 19 | carried (inside 22) | on adding: the end volume enters the world, sequence 2687 (his cries) starts; on removing: both go; if 2685 is current, one of the lines 2199 to 2202 plays |
  | 29 | pursuing | at once given list 73688, one clip (45146), in its place: he never fights |
  | 30 | walking or waiting calmly | on adding: sequence 2688, line 2203; on removing: it stops |

- **To finish it** Murray has to pick this copy up by hand and walk into the end volume with him; Murray in the volume without him does nothing, since the volume is
  not there then (added 2026-12-23).
- **Dropping him is no failure.** He can be picked up again as often as needed, and 2684 stays done. While he is carried he makes a noise
  every 1.0 s that guards hear [R].
- **What kills him:** a contact of kind `0x800`, `0x1000`, `0x2000` or `0x4000` knocks him out at once, whatever his hit points. Every other
  kind only takes hit points, which are then set back. So blows, throws and landing on the ground never kill him.
  - **Water** (`0x2000`): the moat, class-89 waters 67552 (1119, −1070, −807), 67554 (657, 124, −807), 67556 (3295, −584, −807),
    67558 (2134, 1522, −807), 67560 and 67562. It acts when he is in the water, moving down and not held by an action of his own [R].
  - **Fire** (`0x1000`): the laser birds and Murray's own fire (parts 505 and 6958).
  - `0x800`: transformers (`p_transformer`) and tanks. `0x4000`: Sly.
  - Falling where there is no floor also removes him, as any guard ([R]: nothing within 600 below for 0.1 s) [I for him].
- **Nothing here can block the job:** it is either completed or failed and restarted.
- **The end volume** is in the world only while the General is in state 19. It answers Murray (class 54) and counts
  only if Murray is neither throwing (clip 490) nor slamming (clip 492) at that moment.
- **Failure:** the General is killed (task event 23 or 24 about him), 0.5 s later: string 1074, "You have to protect the
  General from fire and water."
- He cries out while carried: a random line of 2204 to 2210, heard from 100 to 1,500 away; line 2203 is heard from 500 to 2,000.
- **Exits:** any exit ends the job.

## 6. `m5_pickpocket` (2692): Stealing Voices

Three rounds of two keys, a door and a room.

| Round | Keys (tasks) | Guards | Door (task) | Door spot | Row, entrance | Room (task) | Ends with |
|---:|---|---|---|---|---|---|---|
| 1 | 2694, 2695 "Guard Tower Key" | 60134 (5557, 6797, −216), 60136 (5557, 7318, −216) | 2697 | 60069 (−3750, 1357, 2970) | 20, 60397 | 2698 | the wire tap |
| 2 | 2701, 2702 "Castle Front Door Key" | 60138 (−1731, −3045, 3369), 60140 (−5371, 3408, 2343) | 2704 | 60402 (−710, 0, 155) | 20, 60408 | 2705 | the voice modulator |
| 3 | 2708, 2709 | 60142 (−6097, 4858, 9), 60144 (−6585, 3708, 9) | 2711 | 60418 (8278, 1963, −616) | 19, 33697 | 2712 | splicing both into the cable |

- 2693 `t5_pickpocket_intro`: marker 60387 (4106, 8022, 397), entrance 60388; done at once, with sequence 2616 or hint 1065.
  2700 and 2707 are the starts of rounds 2 and 3 (entrances 60399 and 60415), done at once. 2714 (option 1272) ends the
  job with sequence 2531, in which the dish 60427 turns.
- **Keys** are pickpocket items (class 92, option 906 names the task) given to the two guards by their placements (option 309). Any
  key task of a round that becomes current first makes both guards, takes the grounds' own vulture spawner 60146 away
  and hangs a waypoint on each guard. The door task ends that: the spawner returns, the waypoints go, and the guards stay with
  a draw distance of 4,500.
- **Failure:** a guard is killed while he still holds a key whose task is not done: 1 s later string 848, "A guard
  carrying a key was killed!"
- **Doors.** Each door shows two padlocks while its task waits or is current; using the spot opens both, sets the door
  task to 2 and asks for the room's task. The first door's spot starts sequence 75221 while the job is current (Sly walks up, uses a key on each padlock, 2697
  is done, 2698 is asked for) and then 75219, the ordinary way in; without the job it starts 75219 alone. The spot does not name the task
  itself, only the sequence does (added 2026-12-23).
- **Round 1's room** (row 20, west part) has a gate, 60148. Only the **first** guard detection (task event 19) counts. If
  no player character is in volume 60147 (−12383, −11515, 80) at that moment, the gate goes from state 5394 to 5395 in
  0.5 s: it shuts [I: 5394 is its starting state, and the way in leads through it]. It goes back to 5394, in 1.67 s, when
  a swarming creature leaves volume 60394 (−14500, −11485, 33) and none is left inside. The wire tap
  is spot 60392 (−12094, −11514, −159), r 70: sequence 2699. The way out is spot 60396 (−17407, −11515, −224) or volume 60395
  (−16956, −11515, −191).
- **Round 2's room** (row 20, east part): two vultures, 63748 (−19868, 3784, 956) and 63831 (−18100, 900, 564). The
  modulator is spot 60405 (−19501, 5670, 1205), r 70: sequence 2706. The way out is volume 60407 (−14390, 585, 730). Line 2327
  plays after 20 s unless a guard was knocked out first (task event 22 [I for the meaning]).
- **Round 3's room** (row 19): volume 60422 (−25129, −9387, 397) at the far end starts sequence 2713, which removes the
  swarming creatures, fits both devices and sets 2712.
- **Exits:** leaving for any row but 17, 19 and 20 ends the job.

## 7. `m5_battlezone` (2715): Tank Showdown

Murray drives a tank and destroys six others.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2716 `t5_battlezone_intro` | enters the marker 60430 (1384, 1605, 87); entrance 60429 | at once; sequence 2724, on a replay line 2269 and the tank at once |
| 2717 to 2722 `…_kill_tank_1` to `6` | destroys tanks 60157 to 60162, any order | the tank's own script when it is wrecked |
| 2723 `…_complete` | – (option 1272) | sequence 2725 |

- **Set-up** (job property 1265): the six tanks take their fighting state; the spawners 60151 and 60146, five cars (60152 to
  60156) and the Contessa's own tanks' path objects 60055 and 60150 leave the world. The closing sequence undoes it. There is **no event 26
  handling**, and event 29 restarts the job instead of showing the fail screen.
- **The player's tank 60164** (2648, 3721, −195), class 50 object 72886:
  - **Tracks.** Each stick drives one track: stick (−1 to 1, values under 0.3 count as 0, rounded to tenths) × property 1625,
    **425**. The two are added for the speed forward, so 850 with both full.
  - Turning: the rate about the vertical axis is 0.175 (property 1666) × 425 ÷ 80 (property 1668) × (A − B), so
    0.93 × (A − B) radians per second [I for the unit]. A is the right stick's y (script ID 905), B the left stick's
    (901); see [scripts.md](scripts.md), the pad object. So each stick drives the track on its own side: right stick
    forward alone gives a positive turn, to the left. The left stick is the left track [R]; a positive turn about the axis
    that points up is to the left, so the two agree.
    One track full: 0.93; both against each other: 1.86.
  - **Gun.** While the fire button is held (R1, mask 8), one shell a second (clip 19763). Shell 72925: speed 4,000, value −200.
  - **Aim.** Every 0.33 s the nearest target in volume 72929 (6,580 deep, ±3,153 wide) is taken; tanks go before the
    guards in it. With none, straight ahead.
  - **140 hit points.** Enemy shells take 20: seven hits. An item that heals gives twice its worth. At 0, or on a hit of kind
    `0x2000`, the job fails (the first way with a line from 2306 to 2313).
- **An enemy tank** (72683) drives along its own closed path (clip option 1572, 17 to 51 s long) and stops for another tank in
  volume 72842 before it.
  - It takes a number of hits drawn at the start: 4 or 5 (property 1617); **tank 6 (60162) always 3**. One hit before
    the end it changes to its damaged look (event 1557).
  - **What counts as a hit** (added 2026-12-23): only contacts of kind `0x100` (thrown and fired objects) [D]; every other kind, Murray's
    fists included, does nothing. Each one that counts takes one off, whatever its value [D]. So the task needs the player's tank and its shells.
  - It fires shells of speed 1,500 and value −20 when it sees the player; the chance is tried 0.2 at a time, every 0.15 s
    (0.7 every second in the state machine of the rest of the episode, 72848).

## 8. `m5_hack` (2727): Crypt Hack

Bentley carries an acid battery through the crypt tunnel of row 22 to three stations.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2729 `t5_hack_intro` | enters the marker 60442 (−4581, −351, −517); exit 72565 to row 22, entrance 60443 (−7263, −4780, 441) | becoming current |
| 2730 `…_battery` | takes the battery from 60176 (−1603, 8158, −378) | sequence 2731 |
| 2732 `…_station1` | station 60446 (−1533, 8469, −378) | docking: sequence 2733 |
| 2734 `…_path2` | carries it on; entrance 60450 (−932, 8253, −462) | volume 60451 (−808, 3103, 581), sequence 2735 |
| 2736 `…_station2` | station 60453 (−775, 2809, 400) | docking: sequence 2737 |
| 2738 `…_path3` | entrance 60457 (−634, 2900, 432) | volume 60458 (−6137, −4698, 581), sequence 2739 |
| 2740 `…_station3` | station 60459 (−6197, −4307, 393) | docking: sequence 2741 |
| 2742 `…_complete` | – (option 1272) | sequence 2426 |

- **The battery** is treasure 17819, fragile. Losing it (task event 48) fails the job 0.5 s later: string 1073, "The portable
  battery was destroyed." On each path task Bentley is given it again.
- **Taking it** (added 2026-12-23). The stand 60176 starts 2731 when the battery is taken from it. 2731 sets 2730 to 2 and then runs station 1's own
  sequence (28058), so Bentley walks to the first station by himself and the hack begins. A battery handed to him in another way does not
  end 2730.
- **A station** is spot 28060 of the receptacle, Bentley only, r 50, from the front; the station object's option 1260
  names the task, which becomes current.
- **The hack fields.** The job's method 1286 gives the station's focus and field; the rules are in
  [vehicles-and-minigames.md](vehicles-and-minigames.md) 4 and 10. Ship 17344 has 100 hit points.

| Station | Focus, field | Generators (50 hit points) | Turrets | Walls |
|---:|---|---|---:|---|
| 1 | 17350, 17351 | 8 slow | 1 | 65354 |
| 2 | 17352, 17353 | 6 slow, 2 middle | 1 | 65341 |
| 3 | 17354, 17355 | 6 slow, 2 fast | on the dreadnought: 3 | 65291, 65320 |

  A slow, middle or fast generator makes enemies of speed 150, 450 or 750. The dreadnought has 100 hit points and speed 200.
- **Ship lost:** the field's objects are reset and the hack starts again with sequence 2408 (1.5 s). The job goes on.
- **The tunnel's floor** has spike tiles (`p_spike_tile_crypt`): stepping on one starts it, 0.1 s after the time in script
  value 521 of its touch detector 61668 (stream option 419 = 4); the spikes deal −10, knock-back `0x200`, and stay 1.58 s.
- There is **no event 26 handling**.

## 9. `m5_heist` (2746): Operation: High Road

| Task | Row | Player | What the player does | What completes it (→ 2) |
|---|---:|---|---|---|
| 2747 `t5_heist_intro` | 17 | Murray | enters the marker 33924 (3428, −21, 34) | sequence 1891 (the keypad, the lights go out) |
| 2748 `…_paraglide_to_blimp` | 17 | Sly | paraglides to the blimp 60057, from 60476 (−5348, 3104, 4355) | sequence 2754, see 9.1 |
| 2755 `…_free_carmelita_intro` | 22 | Sly | – ; entrance 60499 (−16802, −11489, 79) | sequence 2760 |
| 2761 `…_free_carmelita_hack` | 22 | Bentley | hacks field 60232, focus 60231 | docking: sequence 2763 |
| 2765 `…_free_carmelita_freed` | 22 | Sly | – | sequence 2770 |
| 2771 `…_free_carmelita_complete` | 22 | Sly | – | sequence 2772, exit 60238 to row 17 |
| 2773 `…_neela_chase_intro` | 17 | Sly | – ; entrance 60544 (−951, −4616, 3307) | sequence 2774 |
| 2775 `…_neela_chase_keep_up` | 17 | Sly | keeps up with Neyla | volume 60555 (−3456, −299, 3019), Sly |
| 2776 `…_neela_chase_complete` | 17 | Sly | – (option 1272) | sequence 2777 |
| 2780 `…_turret_intro` | 17 | Bentley | – ; entrance 60567 (−129, −4376, 4934) | sequence 2782 |
| 2784 `…_turret_destroy_planes` | 17 | Bentley | shoots down 20 planes | the count |
| 2786 `…_turret_complete` | 17 | – | – | sequence 2789 |
| 2790 `…_boss_1_intro` | 17 | Sly | – (option 1272) | sequence 2791, on a replay 2792 |
| 2795 `…_boss_1_battle` | 17 | Sly | beats the Contessa | her defeat (task event 23 or 24) |
| 2798 `…_boss_1_complete` | 17 | Sly | – (option 1272) | sequence 2804 |
| 2808 `…_tank_chase_intro` | 17 | Murray | – (option 1272); entrance 60429 | sequence 2809 |
| 2810 `…_tank_chase_follow` | 17 | Murray | stops Carmelita's tank | the tank's last hit |
| 2812 `…_tank_chase_complete` | 17 | – | – | sequence 2814 |
| 2815 `…_boss_2_intro` | 17 | Sly | – (option 1272) | sequence 2816, on a replay 2817 |
| 2818 `…_boss_2_battle` | 17 | Sly | beats her again | her defeat |
| 2819 `…_boss_2_complete` | 17 | Sly | – (option 1272) | sequence 2821 |

**When the job becomes current** in row 17 the two spawners 60146 and 60151, three breakable barrels (60191 to 60193), seven oil drums, the paths
60055 and 60150 and the two crypt spots 60083 and 60069 are removed. Once 2786 is done the blimp and the
three plane paths go too. The six tanks of section 7 drive around as part of the battle, with 40 to 50 hits each during Neyla's chase
and the turret, 3 to 5 during the tank chase. There is **no event 26 handling**; event 16 is ignored while the job's flag 1616 is set (a boss's
own losing scene).

### 9.1 Paraglide

- The blimp follows clip 60211 (84.27 s, looped). Sly has to come into volume 60478 on it, which slows the clip to 0.3
  and starts sequence 2753: the door opens and **two wolves** (60220) come out.
- Volume 60483 (its cabin deck) then waits until Sly is in it and no swarming creature (class 57) is. That starts 2754.
- **Falling:** leaving volume 60479 (−5384, 3195, 4472; about 13,800 × 11,600 × 7,100) with hit points left starts 2751: the wolves go,
  the blimp's clip starts again and Sly is back at the start. It is not a failure.
- **All of it is needed** (added 2026-12-23): 60478 has to be entered by Sly on the moving blimp, both wolves have to be beaten, and Sly has to be inside 60483 when the
  last one goes. 60483 is brought into the world by 2753 only, and it is looked at when a creature leaves it, not when Sly enters. Entering it before
  the wolves are there, or with one of them alive, does nothing.

### 9.2 The hack in the tower

As in section 8; the field has two slow generators for gunships and two middle ones. Ship lost (event 16, handled by the task itself): the field is reset and restarted with sequence 2764.

**Carmelita's scene** (2765; added 2026-12-23). Sequence 2770 is all there is to the task, and it waits for her. It gives Carmelita (12710) command
list 2766 without waiting, then twice waits for signal 60516. The list sends that signal only after its first command: use the marker 60515
(−14646, −11154, −427), 290 from the table she lies on, which puts her there. The list then plays clip 13191 and holds. Later 2770 gives her lists 2767 and 2769 and
the Contessa lists 2768 and 2759, all without waiting; five lines are spoken, and at the end it sets 2765 to 2. So if she does not run lists given by command 711 in this
row, the scene stands still at the first wait and the job with it.

### 9.3 Neyla

- Neyla (8436) runs command list 60243 over 19 curves, with three bouncers she leaves behind (60557, 60558 and 60559)
  and a guillotine (70756) that drops 0.5 s after she passes.
- **Failure**, string 833, "Neyla got away with a Clockwerk Eye!":
  - Sly leaves volume 60244, which moves with her: 3,750 behind to 1,927 ahead on its x axis, ±3,750 across, ±15,000 high;
  - Sly enters volume 60554 (−3809, 1383, 4544), a wrong way;
  - 3 s after her list has reached its end, if 2775 is not done.

### 9.4 The turret

- **Guns** of the blimp turret 60260: two barrels, a shot every 0.33 s while the fire button is held, value −40.
- **Heat:** every 0.25 s, +2 while firing and −6 while not; at 18 it is overheated: no shots, and with the button still held it takes
  1.5 s more before it starts to cool.
- **45 hits** end it: sequence 2785 and the job fails.
- **Planes** (`npc_biplane_bomber`) take three hits: three stages, and a stage with no count takes one [R]. Three fly from the start (60254, 60256, 60258); one shot down comes back
  after 6 to 8 s. A fourth, 73385, makes one pass each time the turret reaches one of the volumes 60572 to 60577 on its
  120 s flight.
  Their guns count one hit each; every 10 to 20 s (the first time after 2 to 4 s) a plane more than 4,000 from the played
  character on the ground plan drops a bomb.
- **The bomb** (`mortar_bullet`, class 79, object 72277) appears 0.5 s later under the plane with 0.3 of its speed and falls with
  2,000 per s²; it lasts at most 4 s [I for the 4]. Value **−10**, radius **400** against the playable characters and 450 against
  other things. It does not aim.
- The count starts at 20. The gauge shows the part done; every third kill plays a line. Only planes shot down count, each reported by its last stage;
  the volumes 60572 to 60577 are for the turret's flight and end nothing (added 2026-12-23).

### 9.5 The Contessa

Both fights use boss 64 (280 hit points; attack windows in [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.4).

| | First, 60263 (−2493, −952, 2980) | Second, 60277 (−4577, 3252, 4510) |
|---|---|---|
| Behaviour set | 66235 | 66236 |
| Moves | staff blow 65630 to 900; three spider bombs 65628 at any distance, at least 5 s apart | the same and the spell 65626 to 750, never twice running |
| Zone Sly must stay in | 74139 | 74213 |
| Pull-back path | 73070 | 72975 |

- **Leaving the zone.** Every second the script looks whether Sly's current zone is hers. If not: 0.3 s later a homing missile
  (0.33 s in flight), then 0.2 s later a beam holds him from her staff and sequence 65479 carries him back along the path.
- **The spell (second fight only).** Its volumes and effects are live from 1.0 to 2.67 s of 3.33 s. When it catches Sly, task event 55
  turns on the second camera 60280 and a set of picture effects (and stops the spell from being chosen again);
  event 56 turns both off [I for "catches"].
- Below 75 % of her hit points in the first fight, sequence 2797 plays Carmelita's call to Bentley.
- **Losing:** if Sly's hit points reach 0 while the intro task has run at most twice, the scene 2807 (or 2823) plays and
  restarts the job at its checkpoint; later it is an ordinary loss.

### 9.6 The tank chase

- Murray's tank is the one of section 7, with track speed **550** instead of 425.
- **Carmelita's tank 60165** follows path 60269 (78.58 s at full rate). Every 0.25 s its rate is set from the distance d to
  Murray's tank, times 1 + the difficulty help (0 to 1):

| d × (1 + help) | over 5,000 | over 3,500 | over 2,500 | over 1,200 | less |
|---|---:|---:|---:|---:|---:|
| Rate | 0.2 | 0.5 | 0.7 | 0.9 | 1.0 |

- **Failure**, string 1076: d itself passes **6,000**, or her tank reaches volume 60612 (3421, 0, 230), the end of the way.
- **Hits:** four stages of 1, 3, 1 and 1 hits, six in all [I: a stage with no count takes one]. Lines 2431 and 2434 play after the first
  and after the fifth. After the last the task is done, and the tank's rate is halved every 0.25 s until it is under 0.1.
- **Ambushes on the way.** Seven volumes place wolves when her tank enters them. A second volume further on has them start
  throwing at Murray's tank, each after 0.3 to 0.8 s (0.9 s for the second group). They are removed when his tank leaves a
  third volume.

| Volume | Position | Wolves |
|---:|---|---:|
| 60614 | (−5423, 1639, −159) | 5 |
| 60615 | (−2241, −6287, 11) | 5 |
| 60616 | (478, −1653, 255) | 3 |
| 60617 | (−344, 2624, 255) | 3 |
| 60618 | (−5300, 6482, 380) | 2 |
| 60619 | (−6255, −3641, 174) | 3 |
| 60620 | (−4094, 1924, −165) | 3 |

  Each volume works once, except 60615, whose script does not remove it. The throwing and leaving volumes were read for
  the first two groups only.
- Breaking prop 60621 takes the guillotine 70756 (−6052, 4493, 12) out of the world.

## 10. To build

- Traps driven by timed switches, and a room that ends when time is up and the wolves are gone (section 4).
- A tank with two tracks, aiming by itself, and enemy tanks on closed paths (section 7).
- A fragile carried object that is also handed to the player at a checkpoint (sections 4 and 8).
- A follow volume tied to a running character, and a rate that depends on the distance (9.3, 9.6).
- A boss that fetches the player back into her zone (9.5).

## 11. Open questions

1. The tank's turn direction follows from the mapping of the sticks and was not checked in play (section 7).
2. (Closed: the General's states and what kills him, section 5.)
3. The gate 60148: that 5394 is the open state is inferred (section 6).
4. What Sly's controls do under the Contessa's spell; only the switches of the script were read (9.5).
5. (Closed: the planes' bombs, 9.4.)
6. The size and place of each trap's harmful part is in the trap object's collision data; only kinds and times are
   given here (section 4).
7. The three path objects of the planes and the tanks' closed paths were not copied out; they are clips of the
   objects named.
