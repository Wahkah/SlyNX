---
id: sly2-behaviour-episode-8
title: Sly 2 episode 8 (blimp) - the nine jobs, task by task
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; rows 38 to 43 (`8_blimp`) walked 2026-12-22:
      jobs and tasks 3339 to 3495 with their script modules in `a_blimp_macro`, the sequences they start, and the
      placements, volumes and spots named below (packages `a_blimp_ext_*`, `a_blimp_int_recon`, `a_blimp_engine_room*`,
      `a_blimp_boss_*`, `npc_clockwerk`, `a_tnt_barrel`, `a_tntbarrel_dispenser`, `a_powerbox_hanging`, `a_bulb_set`,
      `a_energy_box`, `a_engine_lift_switch`, `generator_rig`, `a_control_propeller`, `a_turret`, `a_cw_*`)
    used_for: every task, object, position, number and completion route below, unless marked otherwise [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp, actorai.cpp, spliceglue.cpp
    used_for: what the task events and script methods mean; marked [R]
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 episode 8 (blimp), job by job

Tags as in [missions.md](missions.md). **Unless a line says otherwise it is [D]**: read from the records, option lists,
scripts and sequences of the rows above. The conventions, and the event-17 handling every job shares (restart on
event 16, the fail screen on 29, ending the job on an exit, the abandon icon on 61), are those of
[episode-3.md](episode-3.md) 1. Here the fail screen is 1749 (dialog 3334). Differences are given with each job. Not
checked in play.

**How far this was rechecked.** Everything was read once. The parts in the first column were then compared with the disc a
second time. The second column was not: take it as unconfirmed.

| Compared twice | Single reading |
|---|---|
| the scripts of all jobs but 3375, of all tasks and of the sequences that finish them | the closing scenes and what is seen in them |
| the turret's strength, heat and turning; the whole script of the eye fight | how each kind of shot breaks; the damage of the rings and balls |
| which key belongs to which task; all positions given as "ID (x, y, z)" | the insides of the barrel, power box, bulb, energy box, cylinder and beak: times, stages, hit kinds |

| Row | World | Used by |
|---:|---|---|
| 38 | the outside of the blimp (`a_blimp_ext`) | every job but the last |
| 39 | the laboratory (`a_blimp_int`) | recon |
| 40 | engine room Delta | Bentley/Murray Team Up |
| 41 | engine room Beta | Sly/Bentley Conspire |
| 42 | engine room Alpha | Murray/Sly Tag Team |
| 43 | the falling wreck and the head (`a_blimp_boss_*`) | the last fight |

Characters: 7 Sly, 8 Bentley, 9 Murray. The safe house spot is 17240 (11286, 44, 975).

## 1. Order

| Job | Display name | Player | First … last task | Needs | Leads to |
|---|---|---|---|---|---|
| 3341 `m8_recon` | Blimp HQ Recon | Sly | 3343 … 3374 | 3339 | 3376 directly |
| 3375 `m8_post_recon` | none | Sly | 3376 only | 3374 | briefing 3378 |
| 3379 `m8_tntbarrel` | Charged TNT Run | Sly | 3380 … 3386 | briefing 3378 | briefing 3452 |
| 3390 `m8_engine_room_jt` | Murray/Sly Tag Team | Murray, Sly | 3392 … 3403 | briefing 3378 | briefing 3452 |
| 3405 `m8_engine_room_bentley` | Sly/Bentley Conspire | Sly, Bentley | 3408 … 3418 | briefing 3378 | briefing 3452 |
| 3420 `m8_engine_room_murray` | Bentley/Murray Team Up | Bentley, Murray | 3422 … 3449 | briefing 3378 | briefing 3452 |
| 3453 `m8_megajump` | Mega-Jump Job | Sly | 3455 … 3464 | briefing 3452 | 3468 |
| 3466 `m8_turret` | Carmelita's Gunner | Sly | 3468 … 3470 | 3464 | 3472 directly |
| 3471 `m8_boss` | Showdown with Clock-La | Sly, Murray, Bentley | 3472 … 3492 | 3470 | `t8_complete` 3495 |

- Task 3339 `t8_intro` runs sequence 3340 when it becomes available, which closes it (state 3).
- Briefing 3452 needs all four of 3386, 3403, 3418 and 3449.
- Before briefing 3378 the safe house offers only Sly; afterwards Bentley and Murray as well.

## 2. `m8_recon` (3341): Blimp HQ Recon

| Task | Row | What the player does | What completes it (→ 2) |
|---|---:|---|---|
| 3343 `t8_recon_intro_ext` | 38 | enters the marker; entrance 17471 (−7250, 5739, 2865) | sequence 3294, on a replay 3295 |
| 3344 `…_vent_ext` | 38 | breaks the vent panel 17254 and crawls in by 17476, exit 17474 | leaving through the vent |
| 3345 `…_intro_int_entrance` | 39 | arrives at 17477 (−3947, −278, 642) | sequence 22210 |
| 3346 `…_intro_int` | 39 | – (option 1272) | sequence 3296, on a replay 3297 |
| 3347 `…_spytarget_eggs` | 39 | photographs the eggs, 17478 (−5121, −81, 200) | the photo target |
| 3348 `…_clockwerk` | 39 | Clockwerk, 17480 (359, 0, 45) | the photo target |
| 3349 `…_platform` | 39 | one of the four turning platforms, 17481 to 17484 | the photo target |
| 3350 `…_spycam_checkpoint` | 39 | – (option 1272) | sequence 3351, on a replay 3352 |
| 3353 `…_spycam_spot_neyla` | 39 | goes to the front: volume 17485 (4323, 0, 47) | sequence 3354 |
| 3355 `…_neyla`, 3356 `…_arpeggio` | 39 | photographs both, 17487 and 17488 | the photo target |
| 3357 `…_spycam_complete` | 39 | puts the camera away (event 11 makes it current) | sequence 2862, on a replay 3298 |
| 3359 to 3362 `…_pickpocket1` to `4` | 39 | takes a "Speed Control Key" from each of four guards | the key (option 906) |
| 3363 `…_switch_slowdown` | 39 | opens the control station, spot 17490 (375, 2664, 183), Sly only | sequence 3364 |
| 3366, 3368, 3370, 3372 `…_switch1` to `4` | 39 | works the switch on each of the four decks | sequences 3367, 3369, 3371, 3373 |
| 3374 `…_complete` | 39 | – (option 1272) | sequence 1997; closing it asks for 3376 |

- **Photo target sizes:** eggs 100, Clockwerk 220, platforms 400, Neyla and Arpeggio 60. The last two only count while Sly is
  in volume 17485; from outside, a line says to get closer.
- **3355 and 3356** (added 2026-12-23). The volume reaches from x 3,927 to 4,483, y −499 to 624 and z −271 to 730 (its box, if it is not turned). Leaving it
  switches both targets to "too far", entering switches them back, and entering also makes 3353 current. The targets themselves stand at Neyla and
  Arpeggio (70 above her for hers), about 1,000 further on, so a picture taken right beside them, (5242, 442, 26) for example, is **outside** and does not count.
  Both pictures have to be taken from the volume after 3353 is done.
- **The key guards:** 22022 (1840, 791, −652) → 3359; 22017 (−1203, 0, −684) → 3360; 22008 (63, 0, −684) → 3361; 21999 (−4001, 0, −4) → 3362.
- **Failure:** a guard is killed while its key task isn't done. 1 s later: string 3244 before 3357 is done, string 848 after it.
- **The platforms.** Two rigs, 17245 and 17246, each carry two decks and turn the opposite way to each other.
  Their speed runs from 1 to 0 on a scale in the script; 3363 takes it down by 0.05 every 0.1 s, so in **2 s**. On a restore it is set at once.
  Then Sly can get on them. The switch spots 17497, 17500, 17501 and 17502 are on the decks, Sly only, any order.
  On a second try after a restart, the slowdown and each switch are done at once, without their scene.
- Neyla 8436 (5467, 461, 13) and Arpeggio 17244 (5212, 708, 9) stand at the front during the job.
- **Exits:** any exit but the one to row 39 ends the job.

## 3. `m8_post_recon` (3375)

One task, 3376: it is asked for when 3374 closes, plays the long scene 3299 with Neyla and Arpeggio, and leads outside, where
Clock-La flies. No play. On event 16 the job restarts. Then briefing 3378 is open.

## 4. `m8_tntbarrel` (3379): Charged TNT Run

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3380 `t8_tntbarrel_intro` | enters the marker 17505 (−5640, −2278, −193); entrance 17506 | sequence 3311, on a replay 3312 |
| 3382, 3383, 3384 `…_checkpoint1` to `3` | carries the barrel to a booster at 17462 (−2335, 6011, 156), 17510 (10244, 1642, 67), 17513 (−2405, −4603, 1249) | the barrel in the volume there |
| 3385 `…_destroy_engine_room` | – (option 1272) | at once; hint 1165, line 3221 |
| 3386 `…_complete` | puts the barrel down in volume 17273 (−9929, 3818, 2893), ±421 | its explosion: sequence 3387 |

- **The barrel** comes from dispenser 17274; a new one appears 1 s after the last is gone.
  - Carried, it is safe. **When Sly lets go of it the fuse burns 2.0 s**; a hit on it sets it off at once.
  - The explosion is worth −60.
- **Boosters:** any order. The barrel only has to come near; the booster then sticks to it. If the barrel is lost and the
  job goes on, a new one carries the boosters already collected.
- **Failures:**
  - it explodes after one or two boosters, before all three: string 1166;
  - with all three, it explodes outside volume 17273: string 1167.
  - An explosion before the first booster costs nothing.
- **At the end** the barrel becomes untouchable; if Sly is still alive after 0.5 s, sequence 3387 waits for the explosion.
- Meanwhile the four trampolines 17262 to 17265 are replaced by lifts 17268 (6339, 3547, −708), 17269 (6392, −3566, −698), 17270 (−8611, 3818,
  1799) and 17271 (−8752, −3363, 1812), because Sly cannot jump far with it [I]. Guard spawner 17272 replaces 17266 and 17267.
- **Exits:** any exit ends the job.

## 5. `m8_engine_room_jt` (3390): Murray/Sly Tag Team

| Task | Row | Player | What the player does | What completes it (→ 2) |
|---|---:|---|---|---|
| 3392 `t8_engine_room_jt_intro` | 38 | Murray | enters the marker 17524 (8940, 4996, 558) | sequence 3313, on a replay 3314 |
| 3393 to 3397 `…_throw1` to `5` | 38 | Murray | destroys five power boxes by throwing things at them [I: the tasks' names] | the box breaking |
| 3398 `…_lift` | 38 | Murray | pries the engine room door 12083 open, spot 12090 | the door reaching its top state |
| 3399 `…_open_door` | 38 → 42 | Sly | – (option 1272) | sequence 3400, exit to row 42 |
| 3401 `…_lower` | 42 | Sly | crosses the lower level: volume 17550 (2239, 0, 986) | the volume |
| 3402 `…_upper` | 42 | Sly | crosses the upper level | need not be done (option 1271) |
| 3403 `…_complete` | 42 | Sly | the engine switch, spot 18592 on 17521, r 150 | sequence 3404 |

- **The power boxes**, any order:

| Box | Task |
|---|---:|
| 17288 (−6190, −4530, −130) | 3393 |
| 17292 (−6195, 4526, −141) | 3394 |
| 17296 (7029, −8, −198) | 3395 |
| 17297 (−2249, −6107, −185) | 3396 |
| 17301 (−2245, 6105, −223) | 3397 |

  Only hits of kind `0x10000` hurt them: a guard, swarmer or prop in flight, thrown or knocked away (characters.md 2.4). The first hit raises an alarm and calls three pelicans (none at 17296). **The third
  hit** breaks it: three stages, each with the default count of one [R]. Only then does the box's task become current, and it is done at once.
- **3398** (added 2026-12-23) waits for Murray at the door's own spot (r 100) and his presses; nothing else sets it, and it does not end by waiting.
- **3402** needs no act of its own: it counts as done for 3403 from the start (option 1271). So 3403 can follow as soon as Sly works the switch 18592. A test must go on to
  that switch and not wait for 3402.
- **The door** is worked by repeated presses and falls back between them [I]; volume 17543 (−1585, 5938, 1112) leads back in once 3399
  is done.
- **Failures:** none of its own; the job has no event 29 handling. **Exits:** any but the one to row 42 ends it.

## 6. `m8_engine_room_bentley` (3405): Sly/Bentley Conspire

| Task | Row | Player | What the player does | What completes it (→ 2) |
|---|---:|---|---|---|
| 3408 `t8_engine_room_bentley_intro` | 38 | Sly | enters the marker 17555 (6471, −2684, 2334) | sequence 3315, on a replay 3316 |
| 3409 to 3413 `…_pickpocket1` to `5` | 38 | Sly | takes an "Engine Room Key" from each of five guards | the key (option 906) |
| 3414 `…_open_door` | 38 → 41 | Sly | opens the door, spot 17561 (−9053, −3114, 1998), Sly only | sequence 3415, exit to row 41 |
| 3416 `…_bulbs` | 41 | Bentley | shoots out twelve pairs of bulbs | all twelve |
| 3417 `…_boxes` | 41 | Bentley | up on the second level, volume 17567 (2239, 0, 986): bombs twelve energy boxes | all twelve |
| 3418 `…_complete` | 41 | Bentley | the engine switch | sequence 3419 |

- **The key guards** each show a waypoint 200 above them: 17306 (9696, −1443, 32) → 3409; 17307 (293, −5493, −244) → 3410; 17308 (3725, 0, 463) →
  3411; 17309 (−6584, 510, −867) → 3412; 17310 (−8857, 4562, 1828) → 3413.
- **Failure:** one of them is killed before its key is taken: 1 s later string 848. Event 29 shows the fail screen.
- **The bulbs** (17316 to 17327) are twelve pairs, two pairs on each of six turning rings.
  - A pair breaks at the second hit. After the first one the current goes to the other bulb of the pair [I: from hint line 2947].
  - **Hitting another pair first** starts sequence 3407: a body of 1,000 damage fills the whole room, so Bentley dies.
- **Volume 17567 only makes 3417 current** (option 440, state 4); it never completes it. The job keeps a list of the bulb pairs and one of the boxes still whole, and
  sets 3416 or 3417 to 2 when the list is empty. Things broken while another job is current do not leave the list. Both lists are full again each time the job
  begins (added 2026-12-23).
- Each box takes no hit but the kind 256 (`0x100`), the bombs' [I for the name], and tells the job when it breaks.
- **The boxes** are 17328 to 17339. During 3417 generator 17343 sends enemies: at most four at a time, tried every 1.5 s.
- **Exits:** any but the one to row 41 ends the job.

## 7. `m8_engine_room_murray` (3420): Bentley/Murray Team Up

| Task | Row | Player | What the player does | What completes it (→ 2) |
|---|---:|---|---|---|
| 3422 `t8_engine_room_murray_intro` | 38 | Bentley | enters the marker 17570 (8724, −4991, 561) | sequence 3317, on a replay 3318 |
| 3423 `…_hack_station1` | 38 | Bentley | hacks 17573 (6885, 1948, −394) | docking the hack ship |
| 3425 `…_hack_station2` | 38 | Bentley | hacks 17577 (−6505, 5223, 1952) | the same |
| 3427 `…_hack_station3` | 38 | Bentley | hacks 17580 (−652, −5728, 801) | the same |
| 3428 `…_open_door` | 38 → 40 | Murray | – (option 1272) | sequence 3429, exit to row 40 |
| 3430 `…_start_lift` | 40 | Murray | – (option 1272) | at once |
| 3431 to 3438 `…_lift1` to `8` | 40 | Murray | lifts eight cylinders by repeated presses | each in its top state |
| 3439 `…_lift_complete` | 40 | Murray | – (option 1272) | at once; opens the way up |
| 3440 to 3447 `…_flop1` to `8` | 40 | Murray | thunder-flops each cylinder from above | each knocked in |
| 3448 `…_destroy_switches` | 40 | Murray | – (option 1272) | at once |
| 3449 `…_complete` | 40 | Murray | the engine switch | sequence 3450 |

- 3424 and 3426 (`…_hack_path2`, `3`) are the checkpoints between the stations (options 1271 and 1272).
- The hacks use fields 17350, 17352 and 17354 with focus 17351, 17353 and 17355 ([vehicles-and-minigames.md](vehicles-and-minigames.md) 4 and 10).
  A lost ship restarts only the hack (sequence 2408).
- **The cylinders:** 17030 (−204, −767, −172), 17356 (767, 206, −172), 17357 (−211, 768, −172), 17358 (−761, 199, −172), 17359 (1004, −1004, −172), 17360 (1008,
  1008, −172), 17361 (−1012, 1012, −172), 17362 (−1004, −1004, −172); any order.
  - **Lifting** (corrected 2026-12-23): spot 12090 on each, Murray only, r 100, starts a hold with sequence command 705, lift kind **0**
    ([episode-3.md](episode-3.md), the lift of 2317). So there are **two** held stages, 459 and 463, of 1.5 s and 6 presses each, then 464, the top [D for the kind;
    R for the use]. The machine's other stages (460 to 462) are passed at once. If he drops it, it falls back to 458 in 0.5 s.
    The move to 464 (0.5 s) is what finishes the lift task [D].
  - **Flopping** (added 2026-12-23): only the Thunder Flop (contact kind `0x4`) counts, and only on the cylinder's top piece (10123). It
    drives the cylinder 75 units down in 0.5 s; the end of that clip finishes the flop task [D].
  - On a restart a cylinder whose lift is done stands at the top, any other at the bottom [D].
- Every finished lift makes generator 17346 send one enemy. During the flops generator 17343 sends them all the time.
- **Failures:** none of its own; no event 29 handling. **Exits:** any but the one to row 40 ends it.

## 8. `m8_megajump` (3453): Mega-Jump Job

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3455 `t8_megajump_intro` | enters the marker 17589 (10826, 1656, 753); entrance 17590 | sequence 3319, on a replay 3320 |
| 3456, 3458, 3460, 3462 `…_switch1` to `4` | touches the ball on each of four towers | the ball; sequences 3457, 3459, 3461, 3463 |
| 3464 `…_complete` | – (option 1272) | sequence 3465 |

- **The balls**, any order: 17592 (−1168, 6005, 4863), 17595 (−1168, −6005, 4863), 17598 (−9979, −6494, 6463), 17601 (−9998, 6696, 6463).
- **Mega Jump** (item 31, [gadgets.md](gadgets.md)) is Sly's only while 3455 is done and the job is not finished: then it is put on
  slot 2 (R2). In every other state it is taken from him and its slot cleared.
- **Failures:** only his death. No event 29 handling. **Exits:** any exit ends the job.

## 9. `m8_turret` (3466): Carmelita's Gunner

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3468 `t8_turret_intro` | enters the marker 17609 (10826, 1656, 753); entrance 17610 | sequence 3321, on a replay 3322 |
| 3469 `…_shoot_clockwerk` | shoots Clock-La down | her points at 0 |
| 3470 `…_complete` | – (option 1272) | sequence 2019, which asks for 3472 |

- **Clock-La** has **1,500** points in the job's own count. The turret's bullets take **15**, so 100 hits. Her bar shows 25% + 75% × the share
  left, because the rest is for section 10.
- **The turret** (17382) has **300** points; at 0 it is destroyed and the job restarts [I: by event 16]. It turns
  ±0.78 both ways, at 0.4 and 0.8 a second [I for the units].
  - R1 fires two barrels in turn. **Heat:** every 0.25 s of firing adds 2, not firing takes off 6; at **20** the guns stop
    until the heat falls: at once when the button is let go, after 1.5 s if it is held.
- **Her shots.** 2.5 s after the start, and then every **10 s + 5 s × the difficulty help**, she sends three, **1.5 s + the help** apart. The first of
  the three goes to the end of the list each time:

| Her points | The three shots |
|---|---|
| above 1,200 | ball, ball, ball |
| to 900 | phase shot, ball, phase shot |
| to 600 | ball, ball, ring |
| to 300 | ring, ring, ring |
| to 0 | ring, phase shot, ring |

  - A ball or phase shot costs the turret 25, a ring 50 (a ring only while its script has it switched on). Each can be shot: a ball breaks at one hit, a phase shot at two [I].
  - The first row stands until the count **equals** 1,200, the next until 900, and so on. Bullets of 15 always hit these values
    exactly; another damage value would skip them.
- **Eyes.** 10 s after the start, and then every **22 s + 10 s × the help**, her eyes light up and she slows to half. If she
  loses 60 points from then on, the eyes go out; otherwise they fire a laser missile.
- There is no exit rule and no abandon icon.
- **3469 never ends by waiting** (added 2026-12-23): without fire from the turret nothing changes her points, and her own shots destroy the turret in the end.

## 10. `m8_boss` (3471): Showdown with Clock-La

**Row 43 is reached in normal play** (added 2026-12-23) [D; R for when it fires]. Job 3466's own exit (option 1259) is 3332, a warp to
world `0x003`, sector 16036375 = row 43. It fires when Carmelita's Gunner is won. The warp is in the macro package, so
every world of the episode has it. A world list or dump without row 43 is incomplete: this fight is played there.

| Task | Player | What the player does | What completes it (→ 2) |
|---|---|---|---|
| 3472 `t8_debris_fall_intro` | Sly | – ; entrance 13293 (−12754, 0, 86318) | sequence 3323, on a replay 3324 |
| 3473 `…_chase` | Sly | falls and jumps through the wreck to her back | volume 11874 on her, Sly only |
| 3475 `…_on_back` | Sly | – (option 1272) | sequence 3325, on a replay 3327 |
| 3476 `…_bash_head` | Sly | breaks both her eyes (option 1272) | both broken |
| 3477 `…_fall_complete` | Sly | – (option 1272) | sequence 3478 |
| 3481 `t8_open_head_intro` | Murray | – (option 1272); entrance 11219 | sequence 3482, on a replay 3483 |
| 3484 `t8_murray_open_head` | Murray | pries her beak open, spot 8658, Murray only | the beak in its top state: sequence 3485, then Bentley plays |
| 3488 `t8_bentley_activate_destruction` | Bentley | bombs two generators in her head, then the chip, spot 8159 | sequence 3490 |
| 3492 `t8_heist_done` | – | – (option 1272) | sequence 3493 |

- **The eyes** are 8292 and 8348. The bar counts down **20** hits, both eyes together; each eye breaks after ten: ten stages of one hit each [R for the one hit]. They can only
  be hurt during 3476.
- **What ends 3476** (added 2026-12-23): only the second eye breaking. The volumes 7741 and 7743 just tell the task which side Sly is on; entering them completes nothing. They and the
  eyes are parts of her body and move with her head, so their places have to be taken from her pose at that moment. The eyes report hits only while 3476 is the current task. Before
  and after it they take no damage at all.
- **Her defence** goes by where Sly is. Each side of her head has a volume (7741, 7743).
  - While he is on a side whose eye is whole, that eye lights up after **1 s**, and after its shot again every **6 to 8 s**.
  - The lit eye charges in its own time, faster with less difficulty help (clip speed 0.25 without help, 0.15 with full help),
    then fires a laser missile of 3 s life at him: object 8278, speed 6,000, contact kind `0x800`. It names no value
    and no radius, so the defaults hold: **−10**, one ordinary hit, and 200 ([interactables.md](interactables.md) 8). It leads at most 0.3 sideways and 0.15 up or down of its length ahead.
  - She also turns to the side he stands on. A broken eye never fires again.
- **The generators** in the head are 8198 and 8246, for one half of the shield each. When both are broken, sequence 3486 opens the way
  to the chip at 8159.
- **Failures:** the player's death restarts the job. There is no event 29 handling and no exit rule. The job also names a
  routine for events 23 and 24 that exists nowhere on the disc; build nothing for them [I].
- On task event 31 the job resets `m8_turret` and makes 3468 available again. The event is sent when a whole job is reset: when the player
  leaves it for another job's checkpoint, or by the reset method (script ID 1079) [R]. An ordinary death does not send it, so it
  goes back to the last checkpoint of this job only.
- Package `a_blimp_boss_sweep` also has a sweeping attack over a bridge (state machine 11205). The two script entries that would set
  her up for it are called by nothing in this job [I: not used].
- After 3490 the exit 3494 leaves for row 1.
- **The end, in order** (added 2026-12-23) [D for the steps]. Using the chip's spot 8159 runs sequence 8161, whose only step makes 3488 **current** (state 4); it does not complete it. 3488 then starts sequence 3490. So a
  test that makes 3488 current by itself skips the generators and the chip. Near its end 3490 fades out, holds a last
  view for 7 s, asks for 3488 done and raises the signal on which its script fires exit 3494. 3492 becomes current; after a timer of 0 s it starts 3493, whose only step sets 3492 to 2. That
  completes the job. **The world has to keep running through the exit's wipe for this**; [level-flow.md](level-flow.md) 4.2 and 10 tell what follows, and what a build has to do if it
  loads at once. 3495 is only an end marker: nothing completes it and nothing waits for it.

## 11. To build

- A key pickpocketed from a guard that must stay alive (2, 6).
- A carried explosive with a fuse that burns only when let go, and boosters that stick to it (4).
- Props that only thrown things break (5); paired bulbs with a deadly mistake (6).
- Cylinders lifted by repeated presses and then flopped in from above (7).
- An item that a job lends and takes back (8).
- A turret with heat and its own points against a flying opponent with shot lists by points left (9).
- An opponent with two breakable eyes that watch their own side (10).

## 12. Open questions

1. (Closed: event 31 and the eye missiles, section 10.)
2. (Closed 2026-12-23: what gives a hit of kind `0x10000`, characters.md 2.4.)
3. How fast doors, cylinders and the beak sink between presses (sections 5, 7 and 10).
