---
id: sly2-behaviour-episode-3
title: Sly 2 episode 3 (temple) - the ten jobs, task by task
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; rows 12 and 13 (`3_temple`) walked 2026-12-22:
      jobs and tasks 2168 to 2349 with their script modules in `i_temple_macro`, the sequences they start, and the
      placements, volumes, spots, pools and props named below (packages `i_temple_ext_*`, `i_temple_int_*`, `booty`,
      `i_fountain_pool`, `i_spice_pickup`, `i_laser_fence_grinder`, `rajan`)
    used_for: every task, object, position, number and completion route below, unless marked otherwise [D]
  - kind: reference-project
    what: >-
      SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp, booty.cpp, trigger.cpp, gang.cpp, guard.cpp,
      spliceglue.cpp, photo.cpp
    used_for: what the script methods and task events do, the treasure rules, the hold-the-lever rule; marked [R]
  - kind: disc
    what: rows 12 and 13, packages `i_laser_fence_grinder`, `i_tnt_barrel`, `i_tntbarrel_dispenser` and their clips (2026-12-23)
    used_for: the fences' two tests and the fuse (section 7) [D]
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 episode 3 (temple), job by job

Tags as in [missions.md](missions.md): [D] disc, [X] executable, [R] reference, [I] inferred. **Unless a line says
otherwise it is [D]**: read from the records, option lists, scripts and sequences of rows 12 and 13. Positions are
world positions, rounded. "r" is a radius. Task states are those of missions.md 4 (1 available, 2 done, 4 becomes
current). Sequence commands are in [sequence-commands.md](sequence-commands.md). Not checked in play.

Row **12** is the temple grounds (`i_temple_ext`), row **13** the temple interior (`i_temple_int`). Characters: 7 Sly,
8 Bentley, 9 Murray.

## 1. What all ten jobs share

**Order.** The task graph opens the jobs in three waves, each behind a briefing:

| Wave | Job | Display name | Player | First task … last task | Leads to |
|---:|---|---|---|---|---|
| 1 | 2170 `m3_recon` | Spice Room Recon | Sly | 2171 … 2183 | briefing 2186 |
| 2 | 2187 `m3_waterbug` | Water Bug Run | Sly | 2188 … 2190 | briefing 2279 |
| 2 | 2192 `m3_free_elephant` | Freeing the Elephant | Sly | 2195 … 2211 | briefing 2279 |
| 2 | 2232 `m3_lead_rajan` | Leading Rajan | Bentley | 2239 … 2258 | briefing 2279 |
| 3 | 2213 `m3_heartneela` | Neyla's Secret | Sly | 2214 … 2230 | briefing 2295 |
| 3 | 2264 `m3_tntbarrel` | Spice Grinder Destruction | Sly | 2265 … 2273 | briefing 2295 |
| 3 | 2280 `m3_turret` | Blow the Dam | Bentley | 2283, 2284 | briefing 2295 |
| 3 | 2286 `m3_steal_ruby` | Rip-off the Ruby | Sly, then Murray | 2287 … 2293 | briefing 2295 |
| 4 | 2296 `m3_heist` | Operation: Wet Tiger | all three | 2297 … 2321 | the boss |
| 5 | 2324 `m3_boss` | Showdown with Rajan | Sly, then Murray | 2327 … 2342 | row 1 (exit 2349) |

- A briefing needs **all** jobs of its wave done. Briefings 2186, 2279 and 2295 are tasks without a job, set
  themselves to 3 on becoming current, and fire an exit with a movie (2185, 2278, 2294) back to row 12.
- `t3_intro` (2168) starts sequence 2169, which sets it to 3 after 0 s and so opens 2171.

**How a task becomes current** ([missions.md](missions.md) 4, 4.2): by option 1272 (as soon as it is available), by a
spot or volume that names it (options 1076, 440), or by a sequence command 642. The arrival points of row 13 do the
last: each starts a walk-in sequence that ends by asking for its task (398 → 95336 → task 2174; 399 → 95321 → 2224 if
2224 is available; 400 → 95303 → 2270). Where a task below has none of these, that is said.

**The doors into the temple** (row 12, `i_temple_ext_rig`; all lead to row 13 through exit 2161, whose arrival point
the door's sequence sets first):

| Door | Kind | Position | r | Arrival point |
|---:|---|---|---:|---:|
| 97572 | spot | (3461, 6830, 2201) | 400 | 397 (Rajan's office) |
| 97561 | crawl space | (−8443, 7468, −51) | – | 398 (pipe) |
| 97562 | spot | (−3827, 6403, 1696) | default | 399 |
| 97563 | spot | (3655, −1154, 88) | 200 | 400 (grinder tunnels) |

Most jobs add the door they need in some task states and take it away in others.

**Every episode-3 job's event-17 handler** also does this:

- task event 16 (defeat): restart from the checkpoint (script ID 1068).
- task event 29 (a failure counted): start sequence 1749, which shows the fail screen 2163.
- task event 26 from an exit that is not the job's own way: end the job (1069).
- task event 61 (an interaction target near Sly starts to be offered) for the safe house door 17240
  (−3200, −6101, 1983) and the temple doors: call the world's script ID 861 with that object. It puts the "this
  abandons the job" icon on the target [R].

**Failing with a reason.** Where a task below "fails with string N": the job's fail call (1067) is made and string N is
the reason line on screen 2163 (option 986).

**To build:** the arrival-point sequences, exit 2161 with a changeable arrival point, event 61 with the abandon icon,
and the reason line.

## 2. `m3_recon` (2170): Spice Room Recon

Sly finds the way into the temple and takes four photographs.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2171 `t3_recon_intro` | enters the marker 49688 (−9108, 561, −86); entrance 403 on a restart | sequence 2131 (binocucom talk); on a replay at once, with hints 951 and 2 |
| 2172 `t3_recon_enter_pipe` | presses Circle at spot 97740 behind the waterfall (−8522, 7545, 36), r 50 | sequence 2173 |
| 2174 `t3_recon_int_intro` | crawls into the pipe 97561 and arrives in row 13 | sequence 2132; on a replay hint 950 and at once |
| 2175 `t3_recon_teach_rail_slide` | reaches volume 95412 (−12892, 6928, 846) | sequence 2133; on a replay hint 946 and at once |
| 2176 `t3_recon_spy_entrance` | crawls into the access tube (volume 95445) | sequence 2177 (one line) |
| 2178 to 2181 | photographs the four targets | the photo target itself |
| 2182 `t3_recon_spycam_complete` | puts the camera away, or leaves by the tube | see below |
| 2183 `t3_recon_complete` | – | sequence 2184 (Sly walks out, one line) |

- **The pipe.** Spot 97740 is a class-35 spot with option 1084 = 1 and 1076 = (2172, 4): using it makes 2172 current.
  Sequence 2173 walks Sly to 97741, plays his reach clip 17495 on the gate 97644, sends the gate's state machine
  58817 to its open state 1556, and sets 2172 to 2. The crawl space 97561 exists only in states 2 and 3 of 2172, so
  the gate must be opened first. Crawling in leads to arrival 398.
- **2175 is optional.** It carries option 1271, so 2176 is open to Sly even if he never touches volume 95412.
- **2176.** Its state 1 adds the waypoint 95653 (−10554, 11560, 431). Volume 95445 (−9984, 12124, 534) starts
  sequence 95449, which carries Sly through the tube to 95441 (−14165, 12002, 2125) and then asks for 2176. Going
  back, volume 95443 (−14565, 12746, 1968) starts 95447, which returns him to 95427 and asks for **2182**.
- **Photo targets** (class 46, option 1201 names the task; [missions.md](missions.md) 4.3 has the photo rules):

| Task | Target | Position | Subject | Line |
|---|---:|---|---|---:|
| 2178 | 95419 | (−12606, 9553, 2613) | the Clockwerk heart | 1733 |
| 2179 | 95417 | (−12438, 11844, 1645) | the crane's controls | 1732 |
| 2180 | 95421 | (−9787, 9921, 1714) | the entrance | 1734 |
| 2181 | 95415 | on Rajan 12934, offset (0, 0, 200) | Rajan | 1731 |

- **2182** carries option 1272. While it is available, task event 11 (the photo prompt closes) sets it to 2, so the job
  waits until the player lowers the camera. If it is asked for while still locked (Sly leaves by the tube without all
  four pictures) its refusal handler shows hint 648, "You haven't taken all the pictures you need."
- **Volume 95423** (class 25, (−14095, 11853, 2321)) shows hint 767 while Sly is inside and removes it when he leaves.
- **On the job's start in row 13** its event 19 hangs target 95415 on Rajan, adds Rajan, and removes the two key
  guards 95170 and 95172 (they belong to section 5). Object 33442 is taken away while the photo prompt is up (task
  events 9 and 11).
- Leaving by any door except the one to arrival 398 ends the job, unless 2182 is done.

**To build:** state-machine goals from a sequence, the tube's walk-through sequences, a photo target attached to a
character, hints that stay while inside a volume, the refusal handler (script event 18).

## 3. `m3_waterbug` (2187): Water Bug Run

Sly carries a fragile water bug from a pool to Rajan's office, resting it in other pools on the way.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2188 `t3_waterbug_intro` | enters the marker 97742 (−8674, −1596, 2380); entrance 97744 on a restart | sequence 2147 (talk, first time) or 2148 |
| 2189 `t3_waterbug_deposit` | carries the bug to door 97572, then puts it in the bowl in the office | the bowl (below) |
| 2190 `t3_waterbug_complete` | – (option 1272) | sequence 2191 |

- **When 2188 becomes current** it takes away any treasure Sly already carries, starts the sequence, and applies its
  own switch group 5.
- **The pools.** Eight placements of `i_fountain_pool`, each holding a class-37 stand 17366, 60 above the pool, which
  accepts only treasure kind 6715 (option 1171), starts empty (1167 = −1) and locked (1169). Rules for treasure and
  stands: [pickpocket-and-pickups.md](pickpocket-and-pickups.md) 7.

| Pool | Position |
|---:|---|
| 97564 | (−9211, −2109, 2354), where the bug starts |
| 97565 | (−4933, −2606, 616) |
| 97566 | (499, −7895, 90) |
| 97567 | (9006, 1625, 459) |
| 97568 | (4440, 5841, 1600) |
| 97569 | (6277, 4789, 899) |
| 97570 | (4855, −6998, 1264) |
| 97571 | (3412, 5198, 2092), by the door |

  - 2188 at state 1: pool 97564's stand holds treasure 17816 (the water bug), the others are emptied, and all are
    switched off.
  - 2188 at state 2: all stands get activation radius 10000, are unlocked and switched on.
- **The bug** (treasure 17816): kind and mesh group 6715, no loot record, may be taken during a job, **fragile** (any hit
  makes Sly drop it), no time limit of its own.
- **Out of the water** (module 0 of `booty` and state machine 6713):
  - picked up: state 17817, and a **14-second** timer starts;
  - put into a pool: state 17822, and the timer is cancelled;
  - after 14 s out of water: state 17831, "unhappy". Its 1-second clip repeats; at each repeat it makes a noise where
    Sly is (noise object 6711, kind 3). The noise's reach starts at 0 and grows by **300** each repeat up to
    **3000**, its height range by 100 up and down each time, and the clip plays 0.05 faster each time. So it does not
    fail the job, it draws the guards. The briefing says the same (lines 1739 and 1740).
- **Losing it.** Task event 48 (carried treasure dropped) with 17816 fails the job 1 s later with string 979, "You lost
  the bug."
- **The door.** Spot 97572 exists in states 2 and 3 of 2188, with waypoint 97743 (3600, 6572, 1998), and leads to arrival
  397 in row 13. The bug is still carried after the level change [I; the script does not put it back].
- **The bowl.** Placement 96124 (1942, 12066, 2068) in row 13 is one more `i_fountain_pool`, its stand carrying option
  1076 = (2189, 2). Putting the bug in completes 2189. The task's module keeps the stand unlocked and empty in state
  1, and full and locked in states 2 and 3.
- **The job's start in row 12** adds zone 77144 and removes 89200, 97559 and 97560; its end reverses this and takes
  the bug away from Sly.
- Leaving by any exit except the one to arrival 397 ends the job.

**To build:** carried treasure across a level change, stands that accept one kind, task events 26, 27, 47, 48, the
14 s timer and the growing noise.

## 4. `m3_free_elephant` (2192): Freeing the Elephant

Sly picks six spice plants high in the jungle and pours them into the elephant's basket. Row 12 only.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2195 `t3_free_elephant_intro` | enters the marker 97746 (−4882, −3777, 633) | sequence 2134, or on a replay hint 953 and at once |
| 2197, 2199, 2201, 2203, 2205, 2207 | presses Circle at each plant, in any order | the first time in the game a prize sequence (2198 and the shared 2196, screen 2194); afterwards at once |
| 2209 `…_spice_complete` | – (option 1272, needs all six) | its own module: hint 955, line 3201, then 2 |
| 2210 `…_deposit_spice` | presses Circle at the basket spot 97747 (−7082, −2986, 294), r 400 | the spot, option 1076 = (2210, 2) |
| 2211 `…_complete` | – (option 1272) | sequence 2212 |

- **The plants** (package `i_spice_pickup`; each holds a class-35 spot 101281 for Sly only, r 75):

| Task | Plant | Position |
|---|---:|---|
| 2197 | 97580 | (−4075, −869, 2477) |
| 2199 | 97581 | (−6929, 3366, 2455) |
| 2201 | 97582 | (−8919, 5969, 2945) |
| 2203 | 97583 | (−6832, −5157, 2954) |
| 2205 | 97584 | (1355, −8289, 3072) |
| 2207 | 97585 | (4815, −740, 1916) |

- Each plant task is also a checkpoint with its own entrance (97748, 97750, …). The counter on screen is object 2193
  (class 129).
- Using the basket early is refused, and 2210's refusal handler shows hint 954.
- **The elephant** 97573 walks the carrier 97577 round (clip 97578, a 50 s loop) in its harness 97574. In sequence 2212
  Sly pours, the elephant charges and the dish's state machine 97762 breaks. Failure: none of its own was found.

## 5. `m3_heartneela` (2213): Neyla's Secret

Sly keeps up with Neyla across town, then steals half of the heart. Rows 12 and 13.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2214 `t3_heartneela_intro` | enters the marker 97772 (−7462, 3989, −391) | sequence 2215 (talk) or 2216 |
| 2219 `…_at_door` | follows Neyla | an event of Neyla's command list 60243 near its last point (−4396, 5542, 1620) |
| 2220 `…_open_door` | reaches volume 97777 (−4108, 6355, 1829), Sly only | sequence 2221 |
| 2224 `…_int_checkpoint` | enters door 97562 (arrival 399) | sequence 2137, or hint 956 and at once |
| 2225, 2226 `…_key_1`, `_2` | picks the two key guards' pockets | the key itself |
| 2228 `…_drop_heart` | uses the winch spot 96081 (−12439, 11837, 1649), r 100 | sequence 2229 |
| 2230 `…_complete` | takes the heart at spot 96106 | sequence 2231 (prize, screens 1730 and 1731) |

- **The chase.** On its start the job creates Neyla 97594 at (−6616, 3443, 416), hangs waypoint 97595 on her, plays music
  12, and clears seven guard zones and the spawner 97593. When 2219 becomes available she starts her command list; she
  waits for Sly for 5 s, plus up to 10 s scaled by the difficulty help (missions.md 6).
  - task event 51 (she gave up waiting) fails with string 832;
  - task event 21, 23 or 24 on her (she was hit) fails with string 834.
- **The keys.** Guards 95170 (−12323, 7028, 1382) and 95172 (−12610, 10261, 1863) carry task items 22020 and 22013
  (class 92, name string 909, "Clockwerk Heart Winch Key"; option 906 names the task). Picking the pocket gives the
  key and completes the task. **Knocking out a guard who still holds his key** fails the job 1 s later with string
  848.
- **The winch.** Sequence 2229 opens padlocks 96027 and 96025, lowers the heart on the winch 96085 (state machine 96122
  to state 1556), and removes the guards. 2228 can be asked for before both keys are taken; it is then refused [R].
- Barrier 95655 (class 86) closes the heart room while 2224 is locked.

## 6. `m3_lead_rajan` (2232): Leading Rajan

Bentley lures Rajan to three watermelons with noisy darts, and robs him while he sleeps. Row 12 only.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2239 `t3_lead_rajan_intro` | enters the marker 97784 (2951, 549, 1198) | sequence 2146, or hint 960 |
| 2240, 2246, 2252 `…_sleep1` to `3` | leads Rajan into a melon's volume | sequences 2241, 2247 and 2253 |
| 2243, 2249, 2255 `…_retrieve1` to `3` | presses Circle beside the sleeping Rajan (Bentley only, r 400) | sequences 2244, 2250 and 2256 |
| 2245, 2251, 2257 `…_item1_complete` to `3` | – (options 1271 and 1272) | their own modules, at once: checkpoints |
| 2258 `…_complete` | – | sequence 2262 |

| Melon | Volume (Rajan only) | Fruit | Bentley's spot |
|---:|---|---|---|
| 1 | 97602 (8354, 265, 656) | 97785 (8437, 271, 208) | 97789 (8230, 211, 211) |
| 2 | 97603 (3280, −4543, 570) | 97791 (3277, −4668, 383) | 97795 (3079, −4608, 420) |
| 3 | 97604 (4267, 4645, 896) | 97797 (4404, 4712, 890) | 97801 (4404, 4504, 892) |

- **The darts.** While the job runs, Bentley's dart kind (script ID 757, option 774) is 1. Kind 0 is the sleep dart, kind 1
  the **sonic dart**, which is a noise where it lands [R]. Rajan hears it at double range ([guards.md](guards.md))
  and goes to look [R].
- **Rajan** 97601 starts at (1512, 3950, 407) on the patrol path 102206.
- **Asleep.** The sleep sequence calls the job's 1765: Rajan stops his pursuit, eats and falls asleep (command lists
  2242, 2248 and 2254), and the blueprint 97605 is hung on him. Hint 961 comes 7 s later. The prize sequence calls
  1766: Rajan wakes (list 2233), or, when all three are taken, 2258 is asked for.
- **Failures:** he is hit, string 976; he is knocked out, 977; he detects Bentley (task event 19), sequence 2237 and
  string 978; **180 s** run out, string 975. The timer starts again on task event 22 about Rajan, and at each 1765
  and 1766.

## 7. `m3_tntbarrel` (2264): Spice Grinder Destruction

Sly walks explosive barrels through the tunnels. Rows 12 and 13.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2265 `…_intro_ext` | enters the marker 97803 (3710, −1023, −94) | its own module, at once; in row 12 it also starts sequence 97609, which takes Sly through door 97563 to arrival 400 |
| 2270 `…_intro_int` | arrives (sequence 95303 asks for it) | sequence 2149, or hint 963 |
| 2266 to 2269 `…_fence1` to `4` | blows up the laser fences | each fence, when it breaks |
| 2271 `…_grinder` | reaches volume 95740 (−7946, −2330, −685) | sequence 2150, or a hint |
| 2272 `…_reminder` | reaches volume 95716 (−7258, −4864, −791) | line 1814 |
| 2273 `…_complete` | leaves a barrel by the grinder and gets away | sequence 2274 |

- **Fences** (package `i_laser_fence_grinder`): 95840 (−4648, −2464, −1361), 95838 (−3781, −254, −1232), 95836
  (−6618, 522, −1032) and 95744 (−4722, 1303, −1207). Only the exploding barrel breaks one here. **Two tests keep
  everything else out, and both must pass** ([interactables.md](interactables.md) 3.2) (added 2026-12-23):
  - **Contact bytes.** The package's option 53 gives every hit kind the response 4 (a contact that does nothing), then
    kind `0x100` (thrown and exploding objects) the response 8 (a hit). The cane is kind 2, so it gets 4. An engine that
    keeps the class's default byte 8 for the other kinds lets the cane through.
  - **Trigger classes** (option 1025). The package lists class 101 (Bentley's mine) and each of the four placements
    adds class 79, both with the flag off. The hitter must be of one of these classes; the flag off means that a mere
    touch never counts. The cane's hitter is Sly, class 53, so the cane fails this test too.
  - One hit is enough: the prop has one event with hit count 1. Its script event 5 then sets the task.

  Nothing follows the fence tasks, so the job does not require them; the way through does. A fence whose task
  was done earlier is set broken (goal 1546) when the state is restored.
- **Barrels.** Two dispensers, 95842 (−9387, −5064, −1679) and 95844 (−5495, 876, −1312), release barrel 95845, a class-88
  hiding barrel ([interactables.md](interactables.md) 5) with a fuse. Sly jumps in and walks with it; when he
  leaves it, or it is hit, the fuse runs and object 18407 (class 79) explodes. A new barrel is then released. Guards do
  not see Sly in it while he stands still (line 1811).
- **The fuse, step by step** (added 2026-12-23) [D for the data, R for the clip events' meanings]. The barrel's state
  machine 27600 has three states, 30756 → 30757 → 30758, and runs through them by itself
  ([animation.md](animation.md) 8).
  1. **Released:** the barrel takes its own charge 18407 (radius 200, contact value −60, hits only when told), and its
     option 832 is set to 300.
  2. **Lit,** by script event 6 (Sly left it) or 11 (a hit): option 832 becomes −5000, the charge is added to the world and
     27600 is started in state 30756, unless it is already running. A **hit** also snaps the machine from 30756 to
     30757, on a barrel that was already lit too, so the 2 s are skipped.
  3. **30756 → 30757** is clip 98048, **2.0 s**, the blinking fuse. If the barrel is no longer in the world at its end, the
     machine is stopped and nothing explodes.
  4. **30757 → 30758** is clip 98049, 1.0 s. As it starts, its script sets the charge off (script ID 493), which gives the
     hits; the clip plays explosion 27575 and sound 213, hides the barrel's mesh groups 27572 and 11723 and turns off its
     collision group 11725.
  5. **As that clip ends** its last events show the mesh and turn on the collision again, ready for the next use, and a
     type-8 event **removes 95845 from the world**. So the blast does not remove the barrel by hitting it: it is invisible
     and without collision from the explosion on, and leaves the world **1.0 s later**.
  6. When the charge has gone off (its script event 5), the dispenser waits 1 s, plays clip 27607 (1.17 s) and releases
     the next barrel as that clip ends.
- **Option 832 = −5000 does not remove anything.** It is the height above the barrel from which Sly may still jump in
  ([interactables.md](interactables.md) 5). At −5000 he never can, so nobody gets back into a lit barrel.
- **The end.** Volume 95742 (−7698, −4159, −883) accepts only class 88. When Sly leaves the barrel (task event 27) with it
  inside the volume (the barrel's **origin** is what counts, [interactables.md](interactables.md) 4), 2273 becomes current; 0.5 s later, if Sly is alive, sequence 2274 runs, otherwise 2273 stops being
  current. Sequence 2274 opens the vault and waits for the barrel's explosion (signal 17275).
- The briefing line 1806 says barrels "wont work" on floor lasers.

## 8. `m3_turret` (2280): Blow the Dam

Bentley steals a helicopter and shoots the dam to pieces. Row 12 only.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2283 `t3_turret_intro` | enters the marker 17609 (7641, −1778, 412) | sequence 2151; on a replay hint 967 |
| 2284 `t3_turret_complete` | brings the dam to 0 | the dam's last break stage asks for it; sequence 2285 completes it |

- **The flight.** Turret 97626 hangs on carrier 17611, which follows clip 17393, a **40.08 s** loop. The player only aims
  and fires. Turret health 300 (option 1393 and its maximum).
- **The dam** 97628 (class 98) has **400 hits**, one for each hit taken, and changes at 75, 50 and 25 % (the reactive-prop
  stages of [interactables.md](interactables.md)). Bar: screen 2281, label string 847.
- **Four enemy helicopters** 97618 to 97621 (`i_tiger_chopper_ext`) follow paths 97614 to 97617 (clips of about 30 s). Each
  dies to 1 hit and returns on its path's next round. They get faster and aim better as the dam breaks:

| Dam stage | Path speed | Aim factor |
|---|---:|---:|
| whole | 0.85 | 0.1 |
| below 75 % | 0.95 | 0.2 |
| below 50 % | 1.0 | 0.25 |
| below 25 % | 1.05 | 0.25 |

- **Failure:** the turret is destroyed, string 981, "You must destroy the dam". Music 20.
- After the job the turret 97661 stays usable at volume 97807.

## 9. `m3_steal_ruby` (2286): Rip-off the Ruby

Sly breaks the ruby loose; Murray carries it down to two buyers without letting it break. Row 12 only.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2287 `…_intro` | Sly enters the marker 97816 (4, 3846, 2938) | sequence 2138 or 2139 (hint 957) |
| 2288 `…_intro_murray` | hits the ruby's mount 97818 through four break stages | the last stage asks for 2288; sequence 2140 or 2141 (hint 958) switches to Murray at 97706 (−3207, −5417, 1899) |
| 2289 `…_trainer` | Murray reaches volume 97821 (76, 2739, 1865) | sequence 2142 or 2143 (hint 959) |
| 2290 `…_return1` | carries the ruby to the first buyer | Bentley's sequence 97639, then sequence 2144 |
| 2291 `…_return1_complete` | – (option 1272) | its module: puts the ruby on cushion 97641 (checkpoint) |
| 2292 `…_return2` | carries it on to the last buyer | sequence 97643 |
| 2293 `…_complete` | – (option 1272) | sequence 2145 |

- **The ruby** 97640 (class 98, `i_ruby`) must be thrown up with Murray's Thunder Flop before he can carry it (line 1840).
  Its breaking fails the job with string 980.
- **There is no break speed** [R for the rule; D for the ruby's records and the cushion's script]. A carried object that
  leaves Murray's hands is armed, and the **first contact of any kind** after that disarms it and gives it a hit from
  itself of contact kind `0x20000`. The ruby takes every kind of hit but two (class 98's default), has one event with
  one hit, and so breaks, however softly it lands. This holds for a throw, for putting it down, and for losing it when
  Murray is hit.
  - **A cushion saves it** because its trigger volume 97642 (±100 about a point 110 above the cushion) acts first: when the
    ruby, not held, enters it, the script stops it from colliding (69), clears its velocity, and attaches it to the
    cushion. So the volume must be tested before the ruby's contact with the cushion or ground is answered.
  - A hit by a class-56 (enemy) object breaks it too, without the break effect (its script sets bit 1 of 935).
- **The cushions** (`i_ruby_cushion`), inflated by Bentley as he runs ahead: 97633 (211, 1675, 1374), 97634
  (−4006, 1681, 1400), 97635 (−4616, 2549, 1470), 97636 (−4511, 5062, 1628), 97641 (−7291, 6149, 1622, the first
  buyer); then 97637 (−3896, −2205, 143), 97638 (−1930, −5071, 276) and 97721 (−657, −5399, 306, the last buyer).
- **How the sequences advance.** Both are one long Bentley sequence with waits. A ruby on a cushion sends the waiting
  sequence a signal (script ID 640) with the **cushion's ID**; Murray-only volumes (101952, 101988, 101982, 101954)
  send theirs the same way. Bentley bombs the gate 97824 on the way. The last command of 97639 asks for 2290, and that
  of 97643 sets 2292 to 2.
- Volume 97827 (−3461, −3038, 327) opens the spawner door 102006 on the second leg.

**To build:** a carried object that breaks on its first contact, cushions that catch it first, sequences that wait for a signal by ID.

## 10. `m3_heist` (2296): Operation: Wet Tiger

Row 12 only. The job carries option 1242.

| Task | Player | What the player does | What completes it (→ 2) |
|---|---|---|---|
| 2297 `t3_heist_intro` | – | enters the marker 33924 (2793, −6423, 1343) | sequence 1891, which also asks for 2298 |
| 2298 `…1_intro` | Murray | – | sequence 2299 or 2300 (hint 968) |
| 2302 `…1_murray_get_to_mouth` | Murray | reaches volume 97840 (3299, 3255, 725), beats the guards | its module: see below |
| 2303 `…2_start_lift` | Murray | uses the lever spot 97841 (1185, 3392, 541), r 150 | sequence 2304 |
| 2305 `…3_intro` | Bentley | – (option 1272) | sequence 2306 or 2307 (hint 970) |
| 2308 `…3_protect_murray` | Bentley | shoots down 35 seeker bombs | its module's count |
| 2312 `…4_intro` | Murray | – | sequence 2313 or 2314 (hint 971) |
| 2317 `…4_lift` | Murray | mashes the face buttons | sequence 2318 |
| 2319 `…5_intro` | Sly | – (option 1272) | sequence 2320 (hint 972) |
| 2321 `…5_destructo` | Sly | leaves a TNT barrel in the temple's mouth | sequence 2322, which also asks for boss task 2327 |

- **2302.** On becoming current it shows hint 969 and opens the spawner door 97646, which sends 4 guards. When the spawner is
  spent and every one of them is beaten (task events 23 and 24), line 1850 plays and the task is done.
- **2308.** Bentley fires from turret 97661. Bombs 97662 ride six carriers 97649 to 97654 (clips of 26 to 29 s). The first
  comes after 0.5 to 2 s, the next 2.5 to 5 s after each kill, **35 in all**. Inside volume 97845 a bomb speeds up by
  1.2. Failures: a bomb reaches volume 97846 (1315, 3292, 422), string 982; Bentley's bullets (73234) hit Murray,
  string 983.
- **The lift (2317).** Murray holds the lever 97843 (sequence command 705). While he holds [R]:
  - the lift is a row of held stages, each **1.5 s** long and needing **6 presses** of any face button;
  - enough presses in the 1.5 s: on to the next stage; too few: back. More than 1 s without a press: he drops it;
  - **which row is used** is the third argument of sequence command 705 [D], the lift's kind. The next stage in each
    [D, tables at `0x002C0908` and `0x002C0948`; R for their use]; 458 is dropped and 464 is up:

    | Kind | Stages held | Too few presses at each |
    |---:|---|---|
    | 0 | 459, 463, then 464 | 458; 459 |
    | 1 | 459, 461, 463, then 464 | 458; 459; 461 |
    | 2 | 459, 460, 461, 462, 463, then 464 | 458; 459; 459; 460; 461 |

    So the kinds have 2, 3 and 5 stages, and kind 2 falls back **two** stages from 461, 462 and 463. The temple's lever
    is kind 2 in every sequence that starts a hold (2304, 2306, 2307, 2315);
  - the lever's own state machine follows his.
  - The lever's top clip 105245 makes 2317 current, which starts sequence 2318. Its dropped clip 105251 calls the
    task's 1783, which fails with string 984.
- **2321.** Dispenser 97669 (−10163, 476, 116); the mouth is volume 97664 (7, 5193, 921). The rule is the one of 2273
  (section 7): leave the barrel inside, be alive 0.5 s later.

## 11. `m3_boss` (2324): Showdown with Rajan

Row 12 only.

| Task | Player | What the player does | What completes it (→ 2) |
|---|---|---|---|
| 2327 `t3_boss_intro` | Sly, entrance 97868 (−1195, −1762, 1198) | – | sequence 2328 or 2330 (hint 966) |
| 2331 `…_lightning` | Sly | climbs the spires after Neyla through Rajan's lightning | volume 97880 (0, 3863, 3086), which also asks for 2332 |
| 2332 `…_sly_capture` | Murray, entrance 97881 (−285, −20, 238) | – | sequence 2334 or 2338 |
| 2339 `…_pool` | Murray | beats Rajan | 4 s after task event 23 or 24 on him |
| 2342 `…_complete` | – (option 1272) | – | sequence 2343, then the job's exit 2349 |

- **Lightning.** Rajan runs command list 97679, whose strike clips 95637, 95641 and 95643 are chosen by random goals;
  the strikes come from storm object 97915 at targets 97916 to 97918. The spires are package `i_splinter_spire`.
- **The pool fight.** Rajan 97688 (300, 0, 185), 1600 hit points and the attacks of
  [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.2 and 7.4. His bar is screen 2340, updated on each task
  event 21. The fight camera is 97689.
  - His attacks are allowed in pattern: 95601 never twice in a row; after 95605 three others must come first; 95599 and
    95603 always.
  - His ground strike 95613 (3.33 s) electrifies the water (object 97855) from 2.67 s to 3.25 s. At 1.67 s, with a
    chance of 0.7, the helpers get out of the water: of eleven perches, each one that is at least 600 from both Murray
    and Rajan calls the nearest free helper within 900 to it.
  - Spawner 97691 keeps up to 3 monkeys and goats in the pool.
  - The first time his hit points are under 80 %, sequence 2341 plays one of lines 1878 to 1880 and sends all helpers,
    and every later one, to zone 103727 near (−106, −211, 224).
- **Defeat in the pool:** when 2332's play count leaves remainder 1 on division by 5 (the first attempt, the sixth …),
  sequence 2326 (a taunt, 5 s) starts instead of the immediate restart [I: the restart then follows the taunt].
- **A reset of the whole job** (task event 31) also resets heist job 2296 and makes 2297 available again, so the boss is
  reached through the heist.

## 12. Classes and mechanics this episode needs that no other spec covers

- Growing noise from a carried object (section 3), treasure stands with a kind filter
  ([pickpocket-and-pickups.md](pickpocket-and-pickups.md) 7).
- Sonic darts and one guard who only investigates (section 6).
- Murray's staged lift (section 10), a fragile carried object with cushions (section 9).
- Water that is switched to a damaging state for part of a clip (section 11).

## 13. Open questions

- (Answered.) 2272, 2302 and 2303 have no separate replay branch: they do the same every time they become current [D].
- Whether a Thunder Flop that lands on the ruby without starting a carry breaks it.
- All [R] and [I] statements, and the whole of this document, need checking in play.
