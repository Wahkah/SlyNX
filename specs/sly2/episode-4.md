---
id: sly2-behaviour-episode-4
title: Sly 2 episode 4 (prison) - the nine jobs, task by task
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; rows 14 and 15 (`4_prison`) walked 2026-12-22:
      jobs and tasks 2388 to 2605 with their script modules in `p_prison_macro`, the sequences they start, and the
      placements, volumes, spots and props named below (packages `p_prison_ext_*`, `p_prison_int_*`,
      `p_lightning_rod_puzzle`, `p_wolf_statue`, `p_keypad`, `p_code_display`, `p_hypno_speaker`, `generator_rig`)
    used_for: every task, object, position, number and completion route below, unless marked otherwise [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp, actorai.cpp, guard.cpp, spliceglue.cpp
    used_for: what the task events and script methods mean, Murray's rage; marked [R]
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 episode 4 (prison), job by job

Tags as in [missions.md](missions.md). **Unless a line says otherwise it is [D]**: read from the records, option lists,
scripts and sequences of rows 14 and 15. The conventions, and the event-17 handling every job shares (restart on
event 16, the fail screen on 29, ending the job on an exit, the abandon icon on 61), are those of
[episode-3.md](episode-3.md) 1. Exceptions: the brawl and lightning jobs have nothing for 29, the chopper job has its own
(section 4) and shows the icon for the crawl space only, the brawl's exits into row 15 do not end it, and the heist
has nothing for exits. Here the fail screen is 2383, the abandon targets are the safe house 17240
(−7443, −10664, 352) and crawl space 77157 (6836, 1051, −109). Not checked in play.

Row **14** is the prison grounds (`p_prison_ext`), row **15** the inside (`p_prison_int`). Characters: 7 Sly,
8 Bentley, 9 Murray.

**How far this was rechecked.** Every section was read from the disc once. The parts below were then compared with the
scripts a second time; **everything else is a single reading, marked "single reading" at the head of its section, and
is not to be taken as confirmed**:

| Section | Compared twice | Single reading |
|---|---|---|
| 2 recon | the Contessa's walk, the hit handler, the failure | the task table |
| 3 hack | station placements 2 to 6 and their positions | the rest |
| 4 chopper | the job's script, 2438, the end volume | the intro row, 2441, volume 77417 |
| 5 brawl | the job's and 2449's scripts, the spawner, crawl space 77429 | 2445, 2446 and 2451 rows |
| 6 lightning | the job's script, the rods and positions, the wheels, the link table, sparks, the strike, the end of 2472 | the intro row, the colour of the glow |
| 7 bridge | the job's script, 2476, 2478, 2480, the statue pairs | 2475 and 2483 rows |
| 8 spycam | the job's script, the guards' lists, keys, stations and displays of rounds 2 and 3 | the use of a station, the photo rule, the intro |
| 9 pickpocket | the job's script, items, 2514 and 2516 | the intro row, hint 1008 |
| 10 heist | the job's script, 2538, 2540, 2546, 2558 to 2560, 2577 to 2583, the levers, 2600, the three keypads (2558 to 2576) | all other rows |

## 1. Order

| Wave | Job | Display name | Player | First … last task | Leads to |
|---:|---|---|---|---|---|
| 1 | 2390 `m4_recon` | Eavesdrop on Contessa | Bentley | 2399 … 2405 | the next job directly |
| 2 | 2406 `m4_hack` | Train Hack | Bentley | 2412 … 2425 | the next job directly |
| 3 | 2427 `m4_rc_chopper` | Wall Bombing | Bentley, then Sly | 2430 … 2441 | briefing 2443 |
| 4 | 2444 `m4_brawl` | Big House Brawl | Sly, then Murray | 2445 … 2451 | briefing 2533 |
| 4 | 2453 `m4_lightning` | Lightning Action | Sly | 2455 … 2471 | briefing 2533 |
| 4 | 2474 `m4_bomb_bridge` | Disguise Bridge | Sly | 2475 … 2483 | briefing 2533 |
| 4 | 2485 `m4_spycam` | Code Capture | Sly | 2487 … 2508 | briefing 2533 |
| 4 | 2510 `m4_pickpocket` | Close to Contessa | Sly | 2517 … 2530 | briefing 2533 |
| 5 | 2534 `m4_heist` | Operation: Trojan Tank | all three | 2536 … 2601 | row 1 (exit 2604) |

`t4_intro` (2388) starts sequence 2389 (a line), which sets it to 3. Briefing 2533 needs all five jobs of wave 4.

## 2. `m4_recon` (2390): Eavesdrop on Contessa

*Partly a single reading: see the table before section 1.*

Bentley stands in a dish on the roof and hits the walking Contessa with sleep darts; each hit lets him listen in.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2399 `t4_recon_intro` | enters the marker 49688 (7206, 36, 2549); entrance 17471 | sequence 2351; on a replay hint 995 and at once |
| 2400 to 2403 `…_hit1` to `4` | hits the Contessa with a dart, four times | the end of sequence 2398, run once for each hit |
| 2404 `…_outro` | – (option 1272) | sequence 2358 |
| 2405 `…_complete` | – (option 1272) | sequence 1997 |

- **The Contessa** is a copy of 77156. Her command list 2393 makes her walk between six points (77150 to 77155). At each
  choice, the script measures the angle between the camera's forward direction and each point, drops the point
  nearest the centre of the view and the point she was at last, and picks one of the rest at random. So she tends to
  leave the place the player is looking at.
- **A hit.** Her hit handler looks for contact kind `0x80000`. It refills her hit points, then calls the job's 1694:
  - only if Bentley is inside volume 77149 (7173, 38, 2772);
  - nothing if one of the four tasks is current now, that is, while she still talks;
  - otherwise the first available of 2400 to 2403 becomes current.
  - The task starts sequence 2398. She is put at the point she last chose and stands in a talking clip; the scene of that
    point (2352 to 2357) runs; line 1905, 1906, 1907 or 1908 is played (by task, not by place). Except after the
    fourth hit she then plays the list of that point (2395 to 2397). At the end she takes up list 2393 again and the
    task is set to 2.
- **Failure:** Bentley leaves volume 77149 after the intro is done and before 2404 is available: string 1010, "You need to
  stay on the roof to get all the information."

## 3. `m4_hack` (2406): Train Hack

*Partly a single reading: see the table before section 1.*

Bentley hacks six stations along the railway; the train gets faster each time and in the end breaks the wall.

| Task | Station placement | Position | What completes it (→ 2) |
|---|---:|---|---|
| 2412 `t4_hack_intro` | marker 60442 | (−6741, −9716, −403) | sequence 2359 or 2360 |
| 2414 `…_station1` | 17573 | (−6442, −7931, −175) | docking the hack ship: sequence 2411 |
| 2416 `…_station2` | 17577 | (−10076, −4941, 315) | the same |
| 2418 `…_station3` | 17580 | (−6986, 1816, 560) | the same |
| 2420 `…_station4` | 77404 | (−1994, 5470, 155) | the same |
| 2422 `…_station5` | 77408 | (4595, 2877, −97) | the same |
| 2424 `…_station6` | 77412 | (8456, 1449, −163) | the same |
| 2425 `…_complete` | – | – | sequence 2426 |

- Using a station (its spot 28060, Bentley only, r 50, from the front) makes the station's own task current (placement
  option 1260). The hack itself is in [vehicles-and-minigames.md](vehicles-and-minigames.md) 4 and 10.
- The path tasks 2415, 2417, …, 2423 are the checkpoints between them (options 1271 and 1272).
- **The train** is state machine 77395 on object 77389. Each finished station sets the next state and with it the speed of
  its running clip: 1.0, then 1.2, 1.4, 1.6, 1.8 and 2.0.
- **Ship lost** (task event 16 on 17344): the hack area is reset and restarted with sequence 2408 (1.5 s); the job is not.

## 4. `m4_rc_chopper` (2427): Wall Bombing

*Partly a single reading: see the table before section 1.*

Bentley bombs seven guards on the wall with the RC chopper; then Sly escapes.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2430 `t4_rc_chopper_intro` | enters the marker 49770 (7032, −10742, 1003) | sequence 2362 or 2363, which also starts the chopper 49605 |
| 2431 to 2437 `…_guard1` to `7` | kills the seven guards | the job, on task event 23 or 24 about that guard while the chopper is out |
| 2438 `…_guards_dead` | – (option 1272) | sequence 2439, which also asks for 2440 |
| 2440 `…_sly_escape` | Sly swings onto the train and reaches the safe house | volume 77426 (−6766, −10690, 170), Sly |
| 2441 `…_complete` | – (option 1272) | sequence 2069 |

- **Guards.** Copies of vulture guard 77180, placed at seven points (77166 to 77172) and walking command lists 77173 to
  77179. **Four** stand from the start; each kill brings the next 5 s later. They belong to the tasks in the order
  2437, 2431, 2432, …, 2436. They are after the chopper; each one's property 1632
  is set to **0.3 − 0.15 × the difficulty help** (0 to 1). It is the chance, drawn for every shot, that the guard fires its second kind of bullet,
  `p_vulture_guard_bullet_hs` (class 82: value −2, speed 2,000; a homing one [I, from its class]), in place of the ordinary one.
- **Missiles.** From 5 s after the start, every 5 s, a homing missile (77181) is launched at the chopper unless two are
  already in the air.
- **The bomb** (added 2026-12-23) is this job's own: placement 50733, package `rc_chopper_bomb_p_prison`. It takes −20 from everything
  but the playable characters within 400 units, and from those within 160 [D for the values]. A vulture guard has 40 hit points (option 254)
  [D], so two bombs kill one [I]. Only the chopper can do this job: a guard killed while the chopper is not in the world does not
  finish a task.
- **Chopper lost:** string 847, "Your chopper got destroyed." When all are dead (2438) the chopper's own camera 1516 is let go
  and its property 187 is multiplied by 0.35 (meaning not established; slowing down fits [I]).
- Volume 77417 holds the chopper to the area. Controls: [vehicles-and-minigames.md](vehicles-and-minigames.md).

## 5. `m4_brawl` (2444): Big House Brawl

*Partly a single reading: see the table before section 1.*

Sly finds Murray's cell; Murray beats fifty prisoners.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2445 `t4_brawl_intro_ext` | enters the marker 77428 (−1757, −6838, −440) | sequence 2366 or 2367 |
| 2446 `…_intro_int` | Sly crawls into 77429 (1010, −4752, −372), row 14 → 15 | sequence 2447 (talk; the player is Murray after it), or 2448 |
| 2449 `…_beatdown` | Murray beats 50 | its module's count |
| 2451 `…_complete` | – (option 1272) | sequence 2452 |

- Crawl space 77429 exists only when 2445 is done. Its sequence fires exit 2379 with arrival 80948, whose script asks for
  2446.
- **The count.** Any detection or hit (task events 19, 21, 23, 24) makes 2449 current. Each 23 or 24 adds 1; at **50** the
  task is done. The four wall displays 77195 to 77198 show the count. Lines: a random one of 2020 to 2028 at 1, 5, 25,
  30, 35 and 40; 1998 or 1999 at 10; 2001 at 15; 2000 at 20; 2015 to 2018 at 45, 47, 48 and 49.
- **The spawner** 17343 (`generator_rig`): five wolves' templates 77190 to 77194 used in turn; at most **4** alive (1350),
  one attempt every **0.5 s** (1354), each new one only after the last has left the spawning volume. When 2449
  becomes current it starts. The spawner adds 1 to its spawn count (1343) and only then sends the spawn notice (20524);
  the task's handler stops it when that count is at least **49**. So it sends exactly **49**.
- **Where the 50th comes from.** The count of 50 takes every knock-out reported while the job runs, not only the spawner's
  wolves. The spawner cannot start before an enemy already there has noticed or been hit by Murray (that is what
  makes 2449 current), so at least one more is always present. Placed in the brawl package apart from the spawner's
  templates: wolf 77433 (5042, −1420, −1253), which task 2446 brings in and which walks list 80939, and wolves 80885
  (2755, −3051, 416) and 80896 (4532, −3160, 408), which are fixed templates (option 1178). The one Murray meets is
  77433; with it the total is 49 + 1 = **50** [I: that nothing else is within reach]. An implementation that counts only
  spawned wolves can never finish the job.
- **How it gets going** (added 2026-12-23). Wolf 77433 is an ordinary placement and is there from the start, about 2,600 from where Murray starts
  (7512, −2080, −1213). Until he has noticed Murray or been hit, 2449 is not current and nothing is spawned. The fixed templates
  80885, 80896 and 77190 to 77194 are not opponents: they are never in the world themselves, so nothing can be fought at their
  positions, and Murray standing there meets nobody.

## 6. `m4_lightning` (2453): Lightning Action

*Partly a single reading: see the table before section 1.*

Sly turns the wheels of five lightning rods so that the current goes back into the rod.

| Task | Rod | Position |
|---|---:|---|
| 2456 `…_puzzle1` | 77205 | (−1404, 1575, 3846) |
| 2459 `…_puzzle2` | 77206 | (4734, 28, 3851) |
| 2462 `…_puzzle3` | 77207 | (2219, −9956, 891) |
| 2465 `…_puzzle4` | 77208 | (−10991, −823, 1006) |
| 2468 `…_puzzle5` | 77140 | (−4138, −1702, 3848) |

- 2455 (marker 77451 (−1387, 1045, 3750)) is completed by sequence 2371 or 2372. A solved rod asks for its task;
  that task's sequence sets it to 2 and asks for its `_complete` task, a checkpoint that sets itself to 2. When all
  five are done, 2471 (option 1272) runs sequence 2472, in which the water tower 77463 is struck and falls (state
  10250), and which completes it.
- **The wheels.** Each rod has three wheels, 88375, 88373 and 88358 (A, B and C). Each stands at **+1** or **−1**, +1 at the
  start. Using a wheel from its front turns it to the other value with a 0.75 s clip, in ten steps of 0.2; the rod is
  worked out again when the turn ends.
- **The current.** Eight pipe pieces carry a value; positive and negative are the two directions of flow. The first
  piece has 1, the rest start at 0. The links are worked out in this order. Each adds to its target: source ×
  (wheel × wheel sign, but 0 if negative) × factor.

| Link | From piece | Wheel | Wheel sign | To piece | Factor |
|---:|---:|---|---:|---:|---:|
| 1 | 88417 (first) | A | −1 | 88416 | −1 |
| 2 | 88417 | A | +1 | 88415 | −1 |
| 3 | 88416 | B | +1 | 88414 | +1 |
| 4 | 88416 | B | −1 | 88412 | +1 |
| 5 | 88412 | C | +1 | 88413 | −1 |
| 6 | 88412 | C | −1 | 88408 (last) | +1 |
| 7 | 88413 | B | −1 | 88414 | −1 |
| 8 | 88414 | A | −1 | 88415 | +1 |

- A piece's glow shows when its value is not 0 (over 0.01 either way) and runs in its direction. Sparks: 88352 while
  piece 88415 is negative, 88332 while piece 88408 is negative.
- **Solved** when the last piece is below **−0.9**.
- **Test vectors:** A, B, C all +1: 88415 = −1, the last piece 0, not solved. A, B, C all −1: 88416 = −1, 88412 = −1,
  88408 = −1, **solved**. It is the only solution. A = −1, B = −1, C = +1: 88413 = 1, 88414 = −1, 88415 = −1, not
  solved.
- **Lightning.** From the intro on, one random unsolved rod is struck every **5 s**, or every **8 s** while Sly is inside a rod's
  volume (77452, 77455, 77457, 77459, 77461). A strike is two clips of the rod's
  state machine 88430: **0.5 s of warning** (90924, sparks and a crackle), then **0.5 s of strike** (90926), during
  which the rod's collision part tagged 664 is on (clip events 15 and 16; it starts off, option 47). That part is a
  column about the rod, ±200 across and from −4 to 936 high in the rod's space, with contact kind **`0x800`** (stun) and
  value **−5**: 5 of the character's 40 units ([characters.md](characters.md) 2 and 2.1).

## 7. `m4_bomb_bridge` (2474): Disguise Bridge

*Partly a single reading: see the table before section 1.*

Sly takes the place of broken statues and knocks out patrols while Bentley plants bombs.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2475 `t4_bomb_bridge_intro` | enters the marker 77466 (7020, −5829, −270) | sequence 1953 or 2373 |
| 2476 `…_under` | knocks out the first patrol 77238 | Bentley's sequence 2477: any knock-out lets him plant the bomb |
| 2478 `…_bentley_relocate` | follows Bentley up | sequence 2479 |
| 2480 `…_on_top` | knocks out six waves | its module, when the last wave is beaten |
| 2483 `…_complete` | – (option 1272) | sequence 2484 |

- **Statues.** `p_wolf_statue` is a class-98 prop. When one breaks while the job is current, the statue is removed and the
  class-38 target in its place appears; when the statue is reset, the target goes. Holding Circle there makes Sly
  stand as a statue (hint of 2373). The target's option 816 is **13**, 825 is 1, and 818 names a camera.
  Option 825 = 1 means Sly only [R]. Kind 13 is the statue pose [I from its use; no other class-38 object with this
  value was found in the episode 3 and 4 worlds].
- **What guards test** [X, the hidden test at `0x00154770`; R for what the fields mean]. While Sly's interaction is of kind 13
  and has begun, he counts as hidden from **every** guard, whichever way he or the guard faces and however near. The
  only thing asked of the target is a flag, option 819, which must be 0; no object in rows 12 to 15 sets it. (Kind 13
  shares its branch with cover and wall-hugging, where facing does matter, but only for targets of class 12 and 34.)
  A guard still sees him when it **touches** him, or when its detector is set always to see (option 313)
  ([guards.md](guards.md) 3).
- There are twelve statue and target pairs: 77212 with 77218, 77219 with 77220, 77213 with 77221, 77222 with 77223, 77214
  with 77224, 77225 with 77226, 77215 with 77227, 77228 with 77229, 77230 with 77231, 77232 with 77233, 77216 with
  77234, 77217 with 77235. 77230 and 77232 are under the bridge.
- **The waves of 2480.** Guards are numbered 0 to 8: 0 = 77254 vulture, 1 to 3 = 77255 to 77257 wolves, 4 = 77258 vulture,
  5 and 6 = 77259 and 77260 wolves, 7 and 8 = 77261 and 77262 goats.

| Wave | First group | then after | Second group |
|---:|---|---:|---|
| 1 | 4 | 20 s | 4 |
| 2 | 1, 2, 3 | – | – |
| 3 | 4 | 20 s | 7, 8 |
| 4 | 1, 2 | 25 s | 0 |
| 5 | 5, 6, 7, 8 | – | – |
| 6 | 0 | 20 s | 0 |

  - A wave ends when nobody of it is left **and** its second group has come. The last wave is the exception: 2480 is done as
    soon as nobody is left, even if the second group has not come yet.
  - Each new wave comes from the other end of the bridge, and tells Bentley to plant his bomb and move to another random
    spot on that side.
  - Guards who are in the arrival volume of the active end (77295 or 77296) together walk in line: one leads and each of
    the others follows another at the stored offset (0, 0, 500). Outside it they stop following.
- **Failure:** a guard detects **Bentley** (task event 19 with him as the guard's target): string 1011, "You must protect
  Bentley…". Being seen as Sly is no failure in itself.
- **Where the first patrol comes from** (added 2026-12-23). 77238 is a fixed template (option 1178), a vulture guard at (6994, −9127, −423) that walks
  the path 88781 (command list 88783). The guard to beat is a **copy** of it, made together with the job's set-up:
  - on the first play when task event 12 arrives, that is, when sequence 1953's radio talk opens its window ([missions.md](missions.md), the
    binocucom events);
  - on later plays when 2475 becomes current.

  So a game that does not raise event 12 for a radio talk has no guard here on the first play, and 2476 cannot be finished.
- **2476 step by step.** Sequence 2477 has Bentley walk between four places, a new one every 4 s and never the same twice running.
  Any knock-out (23 or 24) while 2476 is current ends that: 2 s later he goes to the spot, plants the bomb (a copy of template 77236, placed
  at 77237), and 2477 sets 2476 to 2. Who is knocked out is not tested.
- **2480 step by step.** Becoming current sends wave 1. Each knock-out takes that guard off the wave's list. Standing in the arrival volumes
  or the volumes on the bridge does nothing for the task. Each end of the bridge has eight pairs of places for Bentley and his bomb; a
  used pair is not used again. The placed bombs are removed when 2483 becomes current.

## 8. `m4_spycam` (2485): Code Capture

*Partly a single reading: see the table before section 1.*

Four times: steal a guard's key, set off his security station, photograph the code he types.

| Round | Guard | Key task | Station and its task | Display (photo target) | Code |
|---:|---:|---|---|---:|---:|
| 0 | 77301 (−2890, 2007, 1720) | 2488 | 77488 (−2961, −958, 1895), 2489 | 77141 | 459 |
| 1 | 77304 (4222, −10499, −177) | 2493 | 77495 (2351, −11074, 206), 2494 | 77494 | 417 |
| 2 | 77307 (5515, 1710, −135) | 2498 | 77500 (6195, 927, −5), 2499 | 77499 | 314 |
| 3 | 77310 (−9503, −343, 402) | 2503 | 77506 (−9425, −170, 587), 2504 | 77504 | 707 |

- 2487 (marker 77486 (−1793, 10, 2442)) is completed by sequence 2374 or 2375. Round 0 comes first; 1 to 3 open together
  after it. 2492, 2497, 2502 and 2507 are checkpoints that set themselves to 2; 2508 runs sequence 2509.
- **Key:** task item "Security Station Key" (string 910) in the guard's pocket; picking it completes the key task.
- **Station:** its spot 28060 (r 100) exists while the picture task is available. Using it makes the picture task current.
  The first time, a sequence opens the padlock with the key; then the job sends the guard his list.
- **The guard** goes to the station, waits 2 s, and turns to the display. The code then shows for **8 s**. After that the
  picture task stops being current, so the alarm goes off and the station can be used again, and the guard goes back
  to his patrol.
- **The picture:** each display holds class-46 target 77142, whose option 1201 names the picture task. Taking it completes
  the task ([missions.md](missions.md) 4.3).
- **When the job is set up again,** a round from 1 to 3 whose key task is done but whose `_complete` task is neither done nor
  current has its key task put back by force (script ID 1111), so the key must be stolen again.
- **Failure:** a guard is knocked out (task event 23 or 24) while his **picture task** is not done: 1 s later string 849,
  "You killed a guard before taking a picture of his code!" After the picture he may be knocked out freely.
- **Everything that can bring up sequence 1749 here** (added 2026-12-23):
  - Only the job's own event-17 handler starts it, on task event **29**. It does not look at which job the event names.
  - Event 29 is raised by a job's fail call (script ID 1067, [missions.md](missions.md) 3.1). In this job the only fail call
    is the one above.
  - The rule covers all four guards from the start of the job. In round 0, knocking out the guard of round 1, 2 or 3
    fails it too. The pairs are 77301 with 2489, 77304 with 2494, 77307 with 2499 and 77310 with 2504; a guard who came
    from any other placement does not count.
  - It makes no difference who did it: event 23 (someone or something else) counts like 24 (the current player).
  - The other fail calls of the row belong to other jobs (2390, 2474, 2510, 2534) and to the helicopter (package
    `rc_chopper`), which fails the job it was given to when it is destroyed.
- **What looks like a failure but is not:** being seen, a late or wrong picture, and the end of the 8 s. The guard's list
  then asks for 2489 (or that round's task) as 5: it stops being current, without the fail screen, and the station can be
  used again. The player's defeat (event 16) restarts the job from its checkpoint, also without 1749.
- The crawl car 77316, hide barrel 77315, three wolf statues and one spawner are removed for the job.

## 9. `m4_pickpocket` (2510): Close to Contessa

*Partly a single reading: see the table before section 1.*

Sly takes three things from the Contessa, who walks behind bodyguards.

| Task | Item (string) | Contessa | Bodyguards | Entrance |
|---|---|---:|---|---|
| 2524 `…_item_1` | Tank Hatch Key (911) | 77319 (6975, −1640, 241) | 77317, 77318 | 77510 |
| 2526 `…_item_2` | Tank Ignition Key (912) | 77323 (42, −82, 1704) | 77320 to 77322 | 77517 (−1455, −3873, 3339) |
| 2528 `…_item_3` | Tank Patrol Schedule (913) | 77327 (−8805, −5631, 82) | 77324 to 77326 | 77518 (−6385, −7202, 685) |

- 2517 (marker 60387 (4473, −2413, 763)) is completed by sequence 2518 or 2519. Each item is a task item in her pocket and
  completes its task when picked.
- **The line.** The first guard leads; each of the others, and then the Contessa, follows the one before, 400 behind. If one
  is knocked out the line closes up: the next in line follows the one in front, or leads.
- After a theft, `_item_N_complete` runs sequence 2516: the camera watches her find out (she plays list 2523), the remaining
  guards are removed, and the task becomes 2. After the first, hint 1008, after the second, hint 1009. The next group is made when 2526 or 2528
  becomes current. 2530 runs sequence 2531.
- **Failures:**
  - she sees Sly (task event 19 on her) unless he is holding up something he has just stolen (his property 756; its
    meaning is [R]): sequence
    2514, then string 1012;
  - she is hit (21) or knocked out (23, 24): string 1013.
- **The groups are copies** (added 2026-12-23): the placements in the table are templates. The job makes the group of the item task that is current and
  hangs the waypoint 100 above the Contessa of that group. So the pocket to pick is the copy's; the boss's own body (class 64) is never the
  target. What a theft needs is in [pickpocket-and-pickups.md](pickpocket-and-pickups.md) 2.1.

## 10. `m4_heist` (2534): Operation: Trojan Tank

*Partly a single reading: see the table before section 1.*

| Task | Row | Player | What the player does | What completes it (→ 2) |
|---|---:|---|---|---|
| 2536 `t4_heist_intro` | 14 | – | enters the marker 33924 (−6753, −10053, −236) | sequence 1891, which asks for 2537 |
| 2537 `…1_intro` | 14 | Bentley | – | sequence 2299, which asks for 2538 |
| 2538 `…1_get_tank` | 14 | Bentley | uses the tank's hatch, spot 77524 (932, −7540, 313), r 100 | sequence 2539, which asks for 2540 |
| 2540 `…2_sly_hide_under_tank` | 14 | Sly | crawls under the tank and stays there | the end of sequence 2542 |
| 2543 `…3_intro` | 14, 15 | Sly | goes through the broken door | its own module, at once |
| 2546 `…3_elevator` | 15 | Sly | goes down to the ground floor | its own module, at once; sequence 2547 or 2548 (hint 1021) |
| 2549 `…3_disable_gate` | 15 | Sly | uses the console, spot 77545 (109, −1103, 298), r 150 | sequence 2550 |
| 2551 `…3_get_to_gate` | 15 | Sly | reaches volume 77553 (−1115, −93, −432) | the volume |
| 2553 `…4_intro` | 15 | Sly | – | sequence 2313 or 2314 (hint 1024) |
| 2558, 2563, 2568 `…4_get_to_keypad` | 15 | Sly | reaches a keypad's volume | sequences 2559, 2564 and 2569, which ask for the hack |
| 2560, 2565, 2570 `…4_hack` | 15 | Bentley | hacks the laser barrier away | sequence 2557, after docking |
| 2561, 2566, 2571 `…4_keypad` | 15 | Sly | – (option 1272) | sequences 2562 and following, then 2573, 2574 or 2575 |
| 2576 `…4_complete` | 15 | – | – | sequence 2318: Murray breaks out |
| 2577 `…5_intro` | 15 | Sly | – | sequence 2320 (hint 1025) |
| 2579 to 2582 `…5_speaker` | 15 | Sly | gets Murray to charge into each speaker | the speaker, when it breaks |
| 2583 `…5_complete` | 15 | – | – | sequence 2588 |
| 2590 `…6_intro` | 15 | Murray | – | sequence 2591 (hint 1026) |
| 2592, 2593 `…6_murray_lift` | 15 | Murray | lifts the two gate levers | the lever, when it is up |
| 2594 `…6_complete` | 15 | – | – | sequence 2595, then exit 2596 to row 14 |
| 2597 `…7_intro` | 14 | Murray | – (arrival 77593 asks for it) | sequence 2598 or 2599 |
| 2600 `…7_chase` | 14 | Murray | keeps up with the Contessa | the last event of her command list 77370 |
| 2601 `…7_complete` | 14 | – | – | sequence 2603, then the job's exit 2604 |

- **The tank** 77346 rides on object 77184 (state machines 72795). Entering either of its two crawl spaces (20085, 20083)
  starts sequence 2542, or lets it go on: the tank drives to the prison door, tells Sly to get out (hint 1018), waits
  until he is outside, and fires, which breaks door 77353.
- **Leaving too soon.** Crawling out (task event 27 from a class-27 object of the tank) before the tank has arrived fails the
  job 1 s later with string 1014, "You need to stay under the tank to avoid the spotlights."
- **Spotlights.** Two shooters (77350, 77351) with a light that looks for the player; for
  their bullets the script sets property 498 to −100 on what it is given [I: that takes 100 hit points].
- **Keypads.** Volumes: 77559 (−4583, 2895, 578), 77566 (603, 2024, 373), 77570 (−4588, 1109, 578). The three hacks are taken
  in the order the player reaches them: the first is always area 17351, the second 17353, the third 17355,
  whichever keypad it is. Lines before and after: 2106 and 2107, 2109 and 2110, 2112 and 2113. A lost ship restarts
  only the hack (sequence 2555). Each keypad switches on one speaker (state 784), and Murray reacts more strongly
  each time (2573, 2574, 2575). The ends of these three sequences set the current keypad task (2561, 2566 or 2571) to 2.
- **Murray in a rage** (2576 to 2583; his script ID 940) [R]. He repeats his charge at Sly for as long as it is set:
  - wind-up: he turns to face Sly, and keeps that direction;
  - charge: he turns towards Sly by at most 15 radians a second, but only while Sly is within 0.5 radian of the direction the
    charge started in; otherwise he runs on straight.
  - So Sly stands in front of a speaker and jumps aside.
- **Speakers** (class 98, `p_hypno_speaker`): 77561 (−3719, 3467, −369), 77568 (856, 2472, −562), 77572 (−3679, 647, −371), 77580
  (−1264, 3559, −569). When one breaks, its script sets the task its option 1480 names to 2.
- **The levers** use Murray's staged lift ([episode-3.md](episode-3.md) 10). Lever 80422 (−4806, 1396, −361) belongs to 2592
  and is a **three-stage** lift (kind 1); lever 80379 (−4776, 2772, −355) belongs to 2593 and is the **five-stage** lift
  (kind 2). The lever's property 1731 picks which of its three spots exists: 7471 gives spot 80403 and kind 0, 82121
  gives 80401 and kind 1, 82122 gives 80399 and kind 2. Property 1733 names the gate that follows the lever.
- **The chase.** The Contessa 77369 runs from checkpoint to checkpoint. At each she waits until Murray has reached the
  volume that goes with it (77600 to 77607, checked every 0.25 s; a later one counts too). Sly and Bentley follow
  Murray at (−150, 100, 0) and (−150, −100, 0). Music 17. No time limit or failure other than defeat was found.
  - **The end** (added 2026-12-23): at her last stop, 77607, she plays an idle clip (8656) over and over like at the others. When Murray has entered volume 77607,
    her list goes on to its last command, a message that sets 2600 to 2. Murray being anywhere else, or in earlier volumes only, does not end it.

**To build:** Murray's rage job, the tank with crawl spaces under it, hacks chosen by count, a runner who waits for
volumes, and followers at a fixed offset.

## 11. Open questions

- What property 187 of the chopper does (section 4). (Property 1632 is closed there.)
- The replay sequences were read only in outline. (Keypads 2 and 3 were read in full since: sections 1 and 10.)
- All [R] and [I] statements, and the whole of this document, need checking in play.
