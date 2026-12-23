---
id: sly3-behaviour-missions
title: Sly 3 jobs and tasks - records, options, state rules, events, checkpoints, save keys - differences from Sly 2
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 USA (SCUS-97464), every class-168 and class-169 record of all 39 worlds (440 + 5,519 bodies) with their
      option values (untruncated survey); executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338
    used_for: >-
      option counts and values; the option table at 0x32CA80 (value types, fields, setters); the "task becomes
      current" routine at 0x188658; the player-control routine at 0x1F4B00; the guard hit routine at 0x251C08, the hit
      record code at 0x240A28 and 0x240C78, the look-at controller at 0x12F6B8 and operation 85 at 0x1250A0 [X]; the tasks, scripts, script
      modules and placements of worlds 8 to 14 (section 9), 15 to
      22 (section 10), 23 to 30 (section 11), 31 to 34 (section 12), 35 to 39 (sections 13 and 14) and 2 (section 15);
      the menu command 0x6C and the fuse's update
      at 0x183FA8 [X]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly3-Release/game/task3.cpp, scptrun3.cpp, game/gen (class and option correspondence tables)
    used_for: the Sly 2 to Sly 3 correspondence (rows scored 80 or more) and the statement that Sly 3 runs Sly 2's task rules; marked [R]
  - kind: executable
    what: "SCUS_974.64 (hash above): the driven character's command table 0x00326B30, Bentley's state 8 and default ability, the bomb's fuse test 0x00277610; the state machine and clips of bentley_mine (2026-12-23)"
    used_for: the bomb doors (2302, 2312)
reviewed_by: pending
date: 2026-11-19
---

# Sly 3 jobs and tasks

Read [../sly2/missions.md](../sly2/missions.md) first: the task graph, states (−1 unknown, 0 locked, 1 available,
2 done, 3 closed; switch groups 4 "became current" and 5 "stopped being current"), requests, propagation, job
begin / complete / end, failure and restart, the difficulty help and the script events carry over [R]. This
document gives Sly 3's classes, options and data, and what the executable confirms. Tags as in [guards.md](guards.md).

## 1. Records [D]

- Jobs are class **168** (options and a name, e.g. `m1_ball`); tasks are class **169** (options, a prerequisite list,
  a successor list, a name, e.g. `t0_ascend_complete`; [classes/simple-layouts.md](classes/simple-layouts.md) 5).
- Every world of an episode carries the whole episode's jobs and tasks, in its macro group. 440 job and 5,519 task
  bodies on the disc; distinct: **76 jobs, 965 tasks**, the same as the save tree ([saving.md](saving.md) 2).
- Per episode: see [gameplay-overview.md](gameplay-overview.md) 5.

## 2. Job options (class 168)

"Kind" is the value type and field from the option table [X]; "Sly 2" is the reference's correspondence [R] unless
marked otherwise.

| Option | Kind [X] | Sly 2 | Meaning | On the disc [D] |
|---:|---|---:|---|---|
| 1364 | task (object of class 169) at +0x54 | 1243 | **first task** | all 440 |
| 1365 | task at +0x58 | 1244 | **last task** | all 440 |
| 1370, 1371 | 16-bit string IDs at +0x60, +0x64 | 1245, 1246 | display name and description | 329, 357 |
| 1361 | bool at +0x6C | 1242 | **keep open**: the job does not close its last task and does not autosave on completion | 5 jobs, all 1 |
| 1381 | exit (object of class 24) at +0xC0 | 1259 | exit fired when the job ends with no next task ([level-flow.md](level-flow.md) 4.4) | 155 |
| 1379 | method, 6 arguments | 1256 | a state-machine goal applied when the job begins and ends | 34, e.g. (5, 69222, 69135, 13758, 65535, 0) |
| 1387 to 1390 | save paths at +0xE0, +0xE8, +0xD0, +0xD8 | 1260 to 1263 | save keys `time_played`, `suck_value`, `focus_count`, `is_complete` (by the path's last name ID: 88, 89, 86, 87) | all 440 |
| 1366 | task at +0x5C | — | the job's **resume task**: when the previous job completes, the job that follows it supplies this task as the forced checkpoint (section 4.1) [X]. Only on Kaine Island's jobs (tasks 1841 to 1843) | 40 |
| 1372 | screen object (class 158) at +0x78 | — | a screen shown for the job, e.g. 121565 `m2_shaman_info` [D]. *Interpretation:* the job's info card, the counterpart of Sly 2's "job complete" screen (1258) [I] | 22 |
| 1385 | item-table record at +0xF8 | — | an **item granted when the job completes** (38, 39, 40: the three disguises, and others) [X: section 4.1] | 21 |
| 1386 | task at +0xFC | — | a task paired with 1385 (3451, 2353, 3885, …): while the job is current, the item 1385 counts as owned only once this task is done [X] ([scripts.md](scripts.md) 4.2, operation 146) | 21 |
| 1362 | bool at +0x70 | — | **the job ignores the player's defeat**. The job's task-event handler (`0x00186730`) reacts to event **12** (the player's defeat, [level-flow.md](level-flow.md) 7) only when 1362 is 0. With 0 it calls `0x00186EC0`, or `0x00186FE8` when the job is not the current one; the latter requests the checkpoint reload (`0x00189F38`) and runs the job's failure path (`0x001878E0`) [X]. With 1 the job does nothing, so a scripted sequence handles the defeat [I] | 30, all 1 |
| 1363 | bool at +0x74 | — | open; the job's own methods also set and clear this field at run time (`0x0018B700`, `0x0018B780`) | 4 |
| 1367 | value type `0x108A` at +0x40 | — | **completion mode**: 2 = on completion the first task goes back to state 0, so the job can be played again; otherwise (1) the last task is closed unless 1361 is set [X: section 4.1] | 62: 1 ×37, 2 ×25 |
| 1368 | method, 1 argument (`0x001860D8`) | — | adds a number to a list of at most 8 kept with the job (count +0x44, list +0x48) [X]. The values (21, 26, 11, …) are task-event numbers. *Interpretation:* Sly 2's "events that count a failure or end the job" (1236 / 1237) [I] | 37 |
| 1369 | int at +0x4C | — | open (14, 20, 19) | 17 |
| 1380 | value type `0x1065` at +0xB0 | — | **the job's picture on the job screen**: a single bit (1, 2, 4, … 128) that `0x00186930` turns into a **part ID of the job screen object** (game state +0x433C), played by `0x00262450` and tested by `0x00260758` [X]. In the normal layout, bits 1 to 128 give parts 1086, 1088, … 1100 (1102 for any other value). A second layout gives 1068 … 1082 (default 1084), and a third, mode 2, gives 1104 to 1108. The layout comes from field +80 of the object at `0x004BC244`; outside it the job's own value is used (`0x00186900`). *Interpretation:* the eight pictures are the episode's job icons; the layouts belong to the single- and two-player screens [I] | 418: 1 ×152, 4 ×63, 2 ×55, … |
| 7 | method, 2 arguments | 7 | (1852, two floats), on 5 jobs | 5 |

Not found in Sly 3: Sly 2's job object switch (1255) and the two times of 1257 (the job timer thresholds); the
job's ending and closing events are task events as in Sly 2 [R].

## 3. Task options (class 169)

| Option | Kind [X] | Sly 2 | Meaning | On the disc [D] |
|---:|---|---:|---|---|
| 1391 | job (object of class 168) at +0x6C | 1264 | the task's job | 5,137 |
| 1392 | 16-bit string ID at +0x4C | 1265 | on-screen objective | 1,103 |
| 1398 | bool at +0x5C | **1271** | while available, the task already **counts as done** for its successors' prerequisites, in requests only (section 4.1b) | 45, all 1 |
| 1399 | bool at +0x60 | **1272** | the task **becomes current as soon as it becomes available** | 3,010 (1 ×2,871, 0 ×139) |
| 1400 | arrival point (class 40) at +0xA8 | 1274 | **checkpoint** | 2,136 ([level-flow.md](level-flow.md) 5.3) |
| 1401 | 16-bit world slot at +0xAC | 1275 | the world the task starts in (15 ×296, 23 ×272, 3 ×220, …) | 2,136 |
| 1402 | method, 2 arguments | 1276 | the **character** the task starts with, and a second value (always −1): (24 Sly ×952, 25 Bentley ×385, 26 Murray ×306, …) | 2,136 |
| 1406 | exit at +0xC8 | 1278 | exit fired when the task becomes current | 104 |
| 1407 | object of class **120** at +0x70 | 1279 | an object present only while the task is available: the **mission waypoint** (`mission_waypoint`, `mission_interior_waypoint`, `mission_start_jt`) | 321 |
| 1408 | command script (class 135) at +0xCC | — | a script **started when the task becomes current** [X, section 4] | 3,563 |
| 1405 | bool at +0xC4 | — | the task is **done as soon as it becomes current** [X, section 4] | 514, all 1 |
| 1416 | method, 5 arguments | 1287 | **object switch**: Sly 2's four arguments (object, states list, owner, world) plus a fifth value (0) | 5,391 |
| 1417 | method, 7 arguments | 1288 | **state-machine goal**: Sly 2's six arguments plus a seventh (0). A task state of **−1** means "follow the task's state": the goal becomes **1763 + the task's state** (1763, 1764, 1765, 1766 for states 0 to 3; `0x00185C30`, constants at `0x00185D40` to `0x00185D54`), and the goal argument is ignored [X] | 2,513 |
| 1423 to 1427 | save paths at +0xD0 … +0xF0 | 1295 to 1299 | save keys `focus_count`, `complete_count`, `is_complete`, `state`, `from_memcard` (name IDs 86, 166, 87, 167, 168) | all 5,519 |
| 1403 | float pair at +0xB8 | — | (900, 1,800) on 8 tasks. *Interpretation:* two times in seconds, like Sly 2's job times [I] | 8 |
| 1404 | int at +0xC0 | — | a world slot (15 ×32, 14 ×9, 23 ×5) [I] | 46 |

No task carries Sly 2's "resume as current after loading" (1273): no Sly 3 option corresponds [R], and none of the
unexplained options has its pattern [I].

### 3.1 Corrections to earlier working readings

| Earlier reading | Correct |
|---|---|
| 1398 = becomes current when available, 1399 = resume after loading | **1398 = counts as done** (Sly 2 1271), **1399 = becomes current when available** (Sly 2 1272). The values agree: 1399 is set on most tasks, as 1272 was in Sly 2 |
| "counts as done" not found | it is 1398 |
| job keep-open flag not found | it is 1361 |
| 1407 names a placement (class 8) | 1407 names a **class-120** object (the mission waypoint) |
| 1402 = (24, −1) a character | correct; it is a 2-argument method, not a plain object option |

### 3.2 Script methods of tasks and jobs [X]

Scripts reach these through the class option map (`0x002ED518`; [scripts.md](scripts.md) 5). **A script names the
script option ID** (left column), not the stream option. Each entry has the script-method flag (flags bit 0), a
handler and an argument count. Every handler checks that the receiver is of the right kind, calls the routine
named below, and returns nothing.

**Tasks** (class 169):

| Script ID | Stream option | Arguments | Handler → routine | What it does | Sly 2 (stream / script ID) |
|---:|---:|---:|---|---|---|
| **1309** | 1409 | 2: state, requester | `0x0010E090` → `0x00189078` | **requests a state** through the request queue (`0x00189240`, kind 0: checked). −1 or 4 makes the task current and 5 stops it being current without changing its state (section 4.1b) [X] | 1280 / 1104 |
| **1310** | 1410 | 2: state, requester | `0x0010E138` → `0x001890B0` | the same request, **forced** (`0x00189240`, kind 1: no checks) | 1281 / 1105 |
| **1311** | 1413 | 1: integer | `0x0010E1E0` → `0x00189DA0` | raises script event 23 on the task with the integer | 1284 / 1106 |
| **1314** | 1418 | 0 | `0x0010E460` → `0x00189710` | **forces state 0**, then re-chooses the current job (`0x00189640`) | 1290 / 1110 |
| **1315** | 1419 | 0 | `0x0010E4D8` → `0x001897C8` | forces state 1, then re-chooses the current job | 1291 / 1111 |
| **1316** | 1420 | 0 | `0x0010E550` → `0x00189880` | forces state 2, then re-chooses the current job | 1292 / 1112 |
| **1317** | 1421 | 0 | `0x0010E5C8` → `0x00189938` | forces state 3, then re-chooses the current job | 1293 / 1113 |
| **1318** | 1422 | 0 | `0x0010E640` → `0x00188540` | **makes the task current** | 1294 / 1114 |

- 1315 and 1316 carry flags `0x4001` (one extra flag); the others carry `0x1`.
- The four force routines are the same code: each runs the forced request (`0x001890B0`) with its constant (0, 1,
  2, 3), then `0x00189640`.
- Read-only task properties (flags `0x80`, value at an offset): script IDs 1292 (stream 1423, +0xD0), 1319 (1424,
  +0xD8), 1293 (1425, +0xE0), 1320 (1426, +0xE8) and 1321 (1427, +0xF0). They are Sly 2's state, play count, done,
  current and state-string reads [I by the layout].
- Other script-visible task entries: 1302 (stream 1402, a 2-argument stream method; flags `0x401`), 1313 (1416, the
  object switch), 578 (1417, the state-machine goal). The stored fields are reachable through their script IDs, for
  example 1307 → 1407 (+0x70, the waypoint) and 1295 → 1391 (+0x6C, the job).

**Jobs** (class 168), the script methods (meanings by Sly 2's order [I]; handlers [X]):

| Script ID | Stream option | Arguments | Handler → routine | Sly 2 counterpart [I] |
|---:|---:|---:|---|---|
| 1259 | 1355 | 1: line | `0x0010DB10` → `0x00186E80` | **fails the job** (below) |
| 1260 | 1356 | 2: line, script | `0x0010DB98` → `0x00186EA0` | the same, after a script |
| 1261 | 1357 | 2: line, a number | `0x0010DC40` → `0x00186EC0` | the same with a number; also the defeat path of 1362, section 2 |
| 1262 | 1358 | 3: line, script, number | `0x0010DCE8` → `0x00186EE0` | the same with all three |
| 1263 | 1359 | 0 | `0x0010DDA0` → `0x00187040` | 1250 reset the play counts |

**What failing a job does** (1259 to 1262; `0x00186EE0`) [X]. Correction: an earlier version took 1259 for Sly 2's "count a
failure" and left the arguments open. All four are one routine, and each of them ends in a restart at the checkpoint.

1. Nothing happens if the job is already failing or ending (its phase, +0xB8, is not 0).
2. The line is kept (+0xC8), the number too (+0xCC; what reads it was not looked for). **Task event 32** is broadcast with
   the job as its object.
3. With a **script** (1260, 1262): it is started, and the next step waits until it is over. The script given is the scene of
   the failure, for example 2170 or 2101 [D].
4. **With a line: the failure screen** (screen object at `0x004797C0`) comes up. When its clip 886 is over, and 0.5 s
   later, it waits for **Cross**. With line **−1** this step is skipped and the restart comes at once.
5. **The restart**: the current task becomes the job's restart point, task event 33 is broadcast, and the world is
   loaded again at that task's checkpoint (`0x00186FE8` → `0x00189F38`). If no task is current, the job's first
   task is used (+0x54).

- **The line** is the ID of a text: the reason that the screen shows [I for the drawing; D for the texts]. 1223 warns that
  the guards at the doors talk to each other, 1598 that the boat must not get away.
- The game is held while the job is in any of these phases: the pause count goes up on leaving phase 0 and down on
  returning to it [I for "pause"].
- While one of the challenge modes runs (mode 0 at +0x50 of the object that `0x004BC244` names) [I for the name], a
  screen comes up in every case. There **Square** restarts and **Triangle** leaves.

**For the Venice job start:** a script that starts `t1_recon_intro` must call script ID **1309** (request, usually
state 4 or −1 to make it current, or 2) or **1318** (make current) on task 2086, or the forced forms. A call that
names Sly 2's IDs (1104 to 1114, or the stream IDs 1280 to 1294) reaches nothing in Sly 3. Script IDs 1280 and
1281 exist on tasks, but they are the stored fields +0xFC (state) and +0x100 (stream 1411, 1412). So an engine that
maps 1280 / 1281 by Sly 2's meaning writes the state field directly instead of making a request.

## 4. A task becoming current [X]

The routine at `0x00188658` (Sly 2's "become current") does, in this order:

1. Applies switch group 4 ("became current") through `0x00185DB0`.
2. Shows the task's objective prompt when it has one (field +0x4C).
3. Raises script event 22 on the task (`0x188780` onward).
4. If 1408 names a command script, starts it (`0x00226010`, with player 0's controlled object as its context [I]).
5. If **1405** is set, requests state **2** (done) at once (`0x00189078(task, 2, 0)`).
6. If 1406 names an exit, fires it.

The rest (previous task stops being current, play count, checkpoint remembered, job begins) is Sly 2's [R].

### 4.1 A job completing [X]

The routine at `0x00187270`:

1. If the job's 1367 is 2, the **first task goes back to state 0** (`0x00189B08(first task, 0)`). Otherwise, unless
   1361 is set, the last task is closed (state 3).
2. If 1385 names an item, the item is **granted** (`0x0021F5D0(item, 1)`: `0x0021F510` with the value 1, then a refresh).
   That sets the item's owned flag and raises task event 76 [X] ([scripts.md](scripts.md) 4.2, operation 147).
3. Among the last task's successors, it finds one whose job has a resume task (1366). If there is one, that task's
   ID and world are written to `oidCheckpointForce` and `widCheckpointForce` ([saving.md](saving.md) 3). Starting
   episode 8 then resumes there ([level-flow.md](level-flow.md) 3).

**What comes next** (`0x001878E0`, then `0x001874E8`; added 2026-12-22). The routine takes the first of the last
task's successors that has a task exit of its own (1406). If that successor's other prerequisites are not met, it is
dropped. With no successor left, the job's own exit (1381) fires. Of the 76 jobs, 30 have one successor with a task
exit, 12 have no successors, and 34 have successors but none with a task exit. Of those 34, 14 fire their job exit and
20 end with nothing current [D]. A successor that is already done or closed is still taken: the request does nothing
(`0x00189300`) and the job's exit does not fire [X]. No job on the disc can reach that case in normal play [D].

### 4.1a World start: restoring tasks and the "current when available" rule [X]

Every world start runs `0x00184B60`, called at `0x0025C8C0` in the world's start-up (`0x0025C2A8`). This includes a level load with
progress restored and a reload at a checkpoint. In order:

1. **Restore.** Every task is restored from the save (`0x00188CB0`), prerequisites first (the visit order from
   `0x0018A900`). For the call, the task's mode (+0xFC) is set to 1 and +0x100 to 0, and its job's +0xF0 / +0xF4
   to 1 / 0. They are put back afterwards. The restore calls the state setter directly (`0x0018A3E8`), so it does
   **not** back-fill prerequisites (below).
2. **The saved keys.** The game-state keys for the job (+0x1498) and the active task (+0x149C) are looked up. A job
   found is re-begun (`0x00186248`), and a task found is **made current** (`0x00188540`), both in mode 1 (the
   same mode values as step 1).
   Both keys are then reset to −1.
3. **"Current when available" (1399, field +0x60).** The request queue (`0x0036C6E8`) is held and its pending
   requests run (`0x00189160`, `0x00189180`). Then the game scans the **available-task list** (`0x00479498`, linked
   through +0x78). It keeps the **last** task with 1399 set that is **not the current task** (`0x00188A20`, current
   task at `0x004794C8`). If it finds one, it releases the queue and issues a **forced request for state 4**, make
   current (`0x001890B0(task, 4, 0)`). It repeats step 3 while the queue (`0x0036C6F0`) still holds requests. When
   no task qualifies, it stops.
4. A forced state-4 request (`0x00189500`) makes the task current through `0x00188540`. If the task is still
   locked (state 0) and its prerequisites hold (`0x00189008`), it first sets it available (`0x00189B08(task, 1)`).

**The available-task list holds every available task of the world, from every job and from none** [X]. The
state setter (`0x0018A3E8`) appends a task to `0x00479498` when its new state is 1 (`0x0011AF60`) and removes
it when it leaves state 1 (`0x0011B028`). Nothing else adds to the list, and no job test is made. The broadcast
of 4.2 filters by job when it delivers; **this pass does not**: it compares only 1399 and "not current".
So if a task of another job (for example an `m1_recon` task) is available with 1399 set at the world start,
the game makes it current too. A wrong result on a new game in Venice therefore points to that task's state:
it should not be available yet, because its prerequisites are not done. Limiting the pass to the current job
is not the game's rule.

**Jobs and tasks of other worlds are loaded too** (correction) [X]. The object loader (`0x00151D80`) skips a
mode-1 record whose world filter (`0x00151C98`, against the current world at `0x0047989C`) or conditions
(`0x00151D10`) do not match, **except classes 168 and 169**. A job or task of another world is created and loaded
anyway, with a marker set: a task gets +0x40 = 1, a job +0x50 = 1 (`0x00151F68` to `0x00151FB4`). A task with
+0x40 set fails the "live" test (`0x001880F0`), so it receives no task events. Every job and task of the episode's
macro group is therefore present in every world of the episode.

**Prerequisites and the restore** [X]:

- Prerequisites are **list A** of the task record and successors are **list B**
  ([classes/simple-layouts.md](classes/simple-layouts.md) 5). At post-load (`0x001881F0`) each list's OIDs are
  looked up (`0x0017E1B8`), and the counts (+0x84, +0x90) become the number found. Because other worlds' tasks are
  loaded, only an OID missing from the whole file is dropped.
- **Restore (`0x00188CB0`):** it reads the saved state (key at +0xE8) and the saved `from_memcard` flag (key +0xF0).
  - If the flag is set, the task has a job and the saved state is 1 or 2, the per-job counters are reset and the
    state becomes 1 when every prerequisite is at least 2, else 0.
  - Otherwise a saved state of 0 becomes **1 (available) only when the task has no prerequisites at all**.
  - The result goes to the state setter (`0x0018A3E8`), which appends the task to the available-task list.
  - A task never written to the save reads 0, so at a new game **only tasks with an empty list A open**.
- **Visit order** (`0x0018A900`, `0x00188B08`). The order starts at every root (no prerequisites) and walks down
  the successors. A task joins the order once all its prerequisites have been visited. Each visit records:
  - +0x104, the visit count;
  - +0x108, the **depth**: the largest depth arriving over any path (each step adds 1);
  - +0x10C, the **job-change depth**: the largest value arriving over any path. A step adds 1 when it goes from a
    task with a job to a task of a different job.

  Both are kept as separate maxima (`slt` / `movz` / `movn` at `0x00188B48` to `0x00188B5C`), so equal paths change
  nothing. The +0x10C kept need not come from the deepest path. A task's successors are visited only after its
  last prerequisite, with the task's final maxima.

  The order is then sorted (`0x0018A890`) by +0x10C, then the job's OID (−1 for none), then +0x108, then the task's
  OID. The restore appends to the available list in this order.
- **The 1399 pick** is "the last in the available list with 1399 set that is not current", with no job,
  episode or job-key filter. That is safe because at a new game the list holds only the roots.
- **New game in v_ext (world 3)** [D, simulated from the decoded records]. 150 tasks are loaded (all of `v_macro`).
  The only root is **2064 `t1_intro`** (no job, no 1399; successors 2083 `t1_intro_outside_safehouse` and 2408).
  So the available list holds only 2064. The 1399 pass picks nothing, and the job and task keys are −1
  ([saving.md](saving.md) 3), so **no task is current after the world start**. The episode's macro module then
  plays the intro and advances 2064, which opens 2083 (Sly 2's episode-intro rule [R]).
- Before the first world load, the game initialisation (`0x00184968`) sets the job, task and checkpoint keys to −1.
  Starting episode 3 chooses no task, so the world loads at point 424 ([level-flow.md](level-flow.md) 3) [X].
- **2091 in v_interpol and 2123 in v_ext** keep their prerequisites, 2089 and 2116 (both present, loaded as
  other-world tasks). Each opens through the ordinary propagation when its prerequisite is done, and not at load.
  The earlier "in-world prerequisites only" reading was wrong.

**What advances `t1_intro` (2064): the Venice intro script 2065, started by the task's own module** [D] [X]:

- **The handler** is in v_macro module **8** (at `0xB7D855` in `03_v_ext`), which **task 2064 itself** names (its
  record's module index is 8) [D].
  - Correction: an earlier count skipped modules whose `begin` holds several `define`s, which put it three too low.
    Walking the block in order gives 144 modules: module 4 is 2058's (an `s20` handler), module 5 is 2059's
    (defines s1587 and s0, then the safe house 15065), module 8 is 2064's, module 9 is 2065's.
  - It handles **script event 24**. The task's state setter (`0x0018A3E8`) raises event 24 on the task after each
    state change of a live task (the object's own module runs first). It also
    forwards the event (`0x0013BE38`) to the objects linked at +0x8 [X].
  - It reads the task's script ID 525, stream option 1415 (+0x44, the state). The condition is **"the new
    state is 1 (available)"**. The action is script method 247 on command script **2065**, which starts it (stream
    option 747, handler `0x00108918`).
- **When it fires.** On a new game the restore makes 2064 available (state 0 → 1) in mode 1. Mode 1 still counts
  as live (`0x001880F0` blocks only mode 3 and other-world tasks), so event 24 is raised and the intro starts at
  the world start.
- **What 2065 does** [D, from its 120 commands]:
  - a pause (`0x1F` (1, 3));
  - the intro scene: Bentley (runner 24) and Murray (runner 25) are added and walked through it, guard commands
    `0x62`, animations `0x16` / `0x30`, camera and state-machine goals;
  - a button prompt (`0x4E` 2048) on its own runner (15067);
  - command `0x12` 2062 (the screen fade, scripts.md 7.3);
  - **`0x1E` (2064, 3)**, a checked request 1 → 3 that closes `t1_intro`;
  - command `0x12` 424, which activates object 424, the default arrival point (`v_ext_rig`);
  - finally the cast is released and removed, and object 15152 is added back.
- **The effect.** Closing 2064 opens its successors **2083** `t1_intro_outside_safehouse` and **2408**
  `t1_cops_robbers_sentinel`, whose prerequisites are now done. 2064 has no prerequisites, so nothing is
  back-filled. After that, script 2061's requests for 2083 can succeed.
- **Expected new game in v_ext:** 2064 available → event 24 → 2065 runs the intro → 2064 closed → 2083 and 2408
  available. **Option 1399 defaults to 0**: the task's load-time setup (`0x00187E90`) does not write +0x60, so a task without the option keeps 0 [X; I that the object starts zeroed]. 2083 does not list 1399, so it does **not** become current by the 1399 rule. The setup does set the state (+0x44), +0x4C, +0xA8 to +0xB4, +0xC0 and the pending state (+0xF8) to −1, and the mode (+0xFC) to 0.
- A second module also names 2064: in `v_ext_rig`, module `0xAF50B0` handles event 5. If the task's script
  ID 1278 (stream 1395, read by `0x00188A38`) is true, it calls the game object's method 983 with (0, safe house
  15065). That is the safe-house arrival, not the intro.

**`t1_recon_tumble_lock` (2115): done when the cell lock receives event 5** [D] [X]:

- Task 2115 (`m1_recon`; prerequisite 2112, successor 2116) names v_macro module 21, which handles event 20.
  - Event 20 is the task event of 4.2: (code, object). It reaches 2115 while it is available, live, and of the
    current job.
  - **Code 29:** script method 32 (stream option 18, `0x001008D8` → `0x001C8768`) asks whether the object is
    138191 itself or a copy named 138191. If so, the task **requests its own state 2** (script ID 1309, 3.2),
    which opens 2116 `t1_recon_escape`.
  - **Code 18:** it calls the job's (1295 → 2085) method 1260 with (1563, 2101): a job method (3.2) [I: the
    restart / failure path].
- Task event 29 with object X is broadcast whenever **X receives script event 5**. The shared event handler
  (`0x001C86B8`, 4.2) does this for every class that uses it, the lock (class 79) included.
- **The chain:**
  1. 2115's switches add use point 138208 and trigger 138189.
  2. Script 2113 makes Sly use 138208.
  3. The point's module starts lock 138191 with the user, and player 0 controls the lock.
  4. When the lock gets event 5, 2115 is requested done.
- **What raises event 5 on the lock** is settled in [interactables.md](interactables.md) 5: solving the lock runs
  script 1871, and the end of that script raises event 5 on 113853 (`lock_sequences`), which passes it on to the
  lock. The lock's own code raises none.
- The trigger 138189 runs script 2098, which is a guard's dialogue loop, not the completion.

**The task mode, event 24 and requests during the restore** [X]:

- **Script ID 1280 on a task is the mode.** It is stream option 1411, value type `0x1048` at +0xFC (3.2). The
  values are:
  - **0** in live play;
  - **1** while the restore sets the task, and in step 2 of the world start;
  - 3 for silent changes (no events, `0x001880F0`).

  The implementer's reading is right: `(s1280 = 1)` means "being restored".
- **Event 24 during the restore.**
  - Each task starts at state −1 (load-time setup `0x00187E90`). The restore calls the state setter
    (`0x0018A3E8`) for every task in the world, once.
  - The setter returns at once when the new state equals the current one (`0x0018A408`), so no event fires on
    an unchanged state.
  - Otherwise it raises event 42 (before) and event 25 on the task, sets the state, then raises event 41 and
    **event 24**. All of this is gated only by the live test: in this world (+0x40 = 0) and mode ≠ 3.
  - So during the restore **every in-world task receives event 24 once, whatever state it gets, 0 included**,
    because −1 → 0 is a change. Other-world tasks (+0x40 = 1) receive nothing.
- **Requests made by those handlers are deferred until step 3** (`0x00189240`).
  - A request is queued as {kind, task, state, mode, requester}, and the **mode recorded is the task's mode at
    the time of the request** (+0xFC).
  - It runs at once only when the queue's run flag (`0x0036C6E8`) is 1 and it is the only entry.
  - The world start-up (`0x0025C2A8`) resets the flag to 0 (`0x00189118`, at `0x0025C850`) before the task
    world start (`0x00184B60`, at `0x0025C8C0`). So requests made during the restore and step 2 wait.
  - At step 3 the flag is set to 1 and the queue runs in order (`0x00189180` → `0x00189300` for checked requests,
    `0x00189500` for forced ones). Each request runs with its recorded mode, so 1.
  - Then the 1399 pass runs. After the world start the flag stays 1, so live requests run immediately (or after
    the one in progress).
- **For 2136:** restored as available in mode 1, its handler (`state = 1` and `s1280 = 1`) requests state 4.
  The request is queued, then runs at the start of step 3, in mode 1, and makes the task current
  (`0x00188540`). The 1399 pass that follows takes the last available task with 1399 set that is not current,
  so it can still move "current" to another task.
- 2138's `(state = 3) and (s1280 = 0)` therefore fires only on a live close, not when a closed task is restored.

**Starting command scripts from modules** [X]:

- Script ID **247** on a command script (class 135) is stream option 747, handler `0x00108918`. It starts the
  script **with a context object**, its one argument (`0x00225EE8(script, context)`).
- Script ID **733** is stream option 748, handler `0x001089A0`, with no argument. It starts the script with
  its default context (`0x00226010`, the same routine a task's 1408 script uses, section 4).
- **Starting a script** (`0x00225EE8(script, context)`) stores the context at +0x58 and then **raises script event 5
  on the script** (`0x00225F14`). It then starts its runners. The default start (`0x00226010`) uses
  **player 0's controlled object** (`0x001F4AD0`) as the context.
  - So every command script gets event 5 when it starts. Through the shared handler (4.2) that also broadcasts
    task event 29 with the script.
  - Script ID **740** on class 135 is stream option 756, the object at **+0x58**, i.e. **the context the script
    was started with**.
  - Script ID 740 of take-out script 2061 is therefore the character it was started for. Its event-5 handler
    runs at start, stores that character, and hands it control through method 983.

**Task 2268 `t1_follow_listen_to_lion_boss`** [D]:

- 2268's module (v_macro) answers task event 29 from object **139626** by starting script **2269** (ID 733).
- **139626 is in v_ext.** It is a **path (class 10)** nested inside the ferris-wheel object 139617 (group
  `v_ferris_wheel`, record at `0x007210EC`, 180 bytes: a transform and curve points, no options). A loader that
  skips nested records under class-47 objects misses it.
- Script 2269 is the scene where the lion boss talks at the ferris wheel. It:
  - holds the player (`0x1F`) and sets the context to the wheel;
  - plays camera keys `0x45` and turns the characters to face points;
  - gives the lion boss lists 2271 and 2270;
  - plays dialogues 1354 and 1355;
  - drives the wheel's state machine (`0x19` 139617 / 139618 → 93932);
  - places the player on 139627 (`0x22`) and removes 93224 and 93167.
- **Load condition 14** [D]. The ferris wheel (group `v_ferris_wheel`, root 139617) is a mode-1 record with
  condition 14. v_ext's option sets are 22, 19, 20 and 23, and **condition 14 is an extra condition (option 1029)
  of sets 22 and 19**:
  - 22 adds 14 and 17;
  - 19 adds 14 and 16;
  - 20 adds 15 and 16;
  - 23 adds 15 and 17.

  Table B gives condition 12 to every m1_follow task (2237 to 2266). 12 counts as none, so the world loads the
  first set, **set 22**, and the wheel loads ([conditions.md](conditions.md) 3.1) [X]. Condition 23 (sets 23 / 20, extra 15) belongs to later tasks (1826, 2141 …), and 20 to 1811 and
  table A's 2409.

  An engine that does not add a set's 1029 conditions to the match, or that picks set 20 or 23, misses the wheel.
  The choice is made at world load. No code was found that re-evaluates conditions during play [I]. So a later
  task that needs another set relies on a reload, for example an exit or checkpoint.
- **What raises event 5 on 139626: Sly starts to climb it** [X]. Class 10 is a **climbing pipe**
  ([interactables.md](interactables.md) 5b). When he takes hold of a pipe, the climbing code raises script event 5
  on it (`0x001BFB2C`), and event 6 when he lets go (`0x001BFDA8`). The shared handler then broadcasts task event
  29 with the pipe. So 2269 starts when Sly grabs the short pipe on the wheel. The same events come from hooks he
  swings on or hangs from (`0x001AE5CC`, `0x001AEB58`) and from the rails and points of his other moves
  (`0x001B4528`, `0x001B461C`).

**Crew members removed by scripts** [D] [X]:

- In v_ext the crew records are placements in `v_ext_rig`: 24 Sly (class 52 body in `jt`), 25 Bentley, 26 Murray.
- The Venice intro (script 2065) ends by removing 24 and 25 and adding **15152**, a class-33 use point in
  `v_ext_rig`, the safe-house door. The rig's arrival module then gives player 0's control to the **safe house**
  15065 with the game object's method 983 (`0x0010A9D8` → `0x001F4B00`).
- So after the intro the player is the safe house, and Sly is out of the world on purpose. A crew member comes
  back when the player leaves the safe house with a character (the safe house's own choice, Sly 2 rules [R]), or
  when a later script adds him (`0x38`). The game does not skip crew members on a take-out.

**Simuldoors (v_gauntlet, tasks 2289, 2293, 2318): a two-button timing test** [D] [X]:

- **Starting it.** Trigger 140793 (for 2289; 140795 for 2293) is a class-21 trigger present while its task is
  available (1416). Its module (v_gauntlet_gauntlet modules 11 / 10) starts script 2292 with method 247. Per the
  implementer's reading, the triggers make the task current and leaving them resets an unfinished attempt.
- **The task script 2290** (2289's 1408):
  1. dialogue 1278, then starts **2291** and waits for it (`0x17` with the wait flag);
  2. dialogue 1287;
  3. opens the door: state machine 4935 on 139703 → 13759 (`0x19`). 2289's 1417 entries give the same door state
     13758 in states 0 / 1 and 13759 in states 2 / 3;
  4. walks Bentley (25) through the door (`0x33`, `0x34` and `0x30` toward 139704 to 139706);
  5. requests **2289 → 2** (`0x1E`). That completion is the script's last step.
- **The test, script 2291** (module 71 of v_macro):
  - **Module state.** t1 and t2 are times. The window starts at 0.25 plus a term from the player's adaptive
    difficulty: the module computes 0.25 + d / 2 (d = the adaptive-difficulty value, built-in 107).
    `success` is false at start (event 5).
  - Its event-4 hooks, raised by the script's `0x15` commands, are:
    - 50517: reset t1 and t2;
    - 139707: set the calling runner's context to a marker chosen by the current task (2289 → 139711,
      2293 → 139712, 2318 → 139713);
    - 50526: t1 = now (built-in 101);
    - 139710: t2 = now;
    - 50521: success = |t1 − t2| compared with the window, then window × 1.25. It returns success and is used as
      the `if` condition.
  - Custom method 2095 returns `success`.
  - **Runner A** (Bentley's side), after hint 1293 for 20 s (`0x60`):
    1. hook 50517, then countdown dialogues 1288 to 1290;
    2. hook 139707;
    3. Bentley's interaction object 36937 (`0x29`);
    4. **hook 50526 (t1)**, and press button 139708 (`v_button_gauntlet`, state machine 50519 → 50520);
    5. wait for the dialogue;
    6. **if 50521 succeeds**, rendezvous of runners 24 and 25 at 50522 and finish; otherwise a fail line
       (1279 to 1286) and repeat.
  - **Runner B** (Sly's side): loops on "wait for **alarm 139709**", then **hook 139710 (t2)**.
- **Who sets alarm 139709.** The buttons placed for Sly carry it. Placements 145224, 145562 and 145571 (in
  `v_gauntlet_gauntlet`) set custom properties **2199 = 2291** (the script) and **2200 = 139709** (the alarm)
  with option 8. The button templates' module (in `v_button_signal` and `v_button_gauntlet`) handles **event 4**:
  it reads its owner's (+0x10) 2199 and 2200 and calls the script's ID **735** with the alarm. ID 735 is stream
  option 751, handler `0x00108A90` → `0x002261A0`, which **sets that alarm on the script**.
  - So Sly pressing his button at the marker sets alarm 139709.
  - **Open:** what raises event 4 on the button (the press interaction and its prompt) was not traced. The
    button-press animation's hook is the likely source [I].
- **Script ID 741 on a command script** (stream option 757, accessors `0x002262F0` / `0x00226320`) reads and writes
  **the context object (+0x1C) of the runner that is calling the module**. The script's current runner is at +0x54,
  and the call only applies while that runner is executing a `0x15` hook. So 139707 writes the marker to 741, which
  makes Bentley's runner act relative to the marker.
- **Commands:**
  - `0x60` (string, seconds) shows a hint (`0x0021E870`); `0x61` clears it (`0x0021E930`).
  - `0x33` is a character's whole walk along a path to its end (it starts AI job kind 243); `0x34` is a whole walk
    to an object's aim point (job kind 244). [scripts.md](scripts.md) 7.3c has both.

**Waits and rendezvous** [X, the commands' done-checks; jump table at `0x00326840`, by kind − 12]:

- **`0x0E` (alarm, clear)** passes when the alarm is set (`0x00226270`). When its second argument is non-zero it
  **clears the alarm** as it passes (`0x002261F0`). So a loop that waits with a non-zero second argument waits
  again for the next setting.
- **`0x0D` (runners, ID)** is a rendezvous. Each named runner other than this one must currently be at a `0x0D`
  whose **ID word is the same** (2291's 50522). When all the others are there (count − 1), each is marked
  released (+0x108) and every one continues. The trailing word is therefore the **meeting ID**, which tells
  rendezvous points apart.

**Bomb doors (v_gauntlet, task 2302 `t1_gauntlet_bomb_door_1`): blow the door open with one of Bentley's bombs**
[D] [X]:

- The door is copy 140958 (template `v_int_door_reinforced`, class 47), placed by placement 140800. The
  placement's option-8 properties are:
  - 2731 = the task;
  - 2728 = 145149 and 2729 = 145147, two class-145 objects of `v_gauntlet_pz`, the AI path-zone nodes on either
    side. *Interpretation:* they let the AI route through once the door is open [I].
- **The door's module handles script event 12 (a hit), with values (door, hit record).**
  - The hit record is an internal class-196 record, not a world object. Its script ID 556 (stream option
    1646, +0x1C) is the object hit; its ID 276 (stream option 1644, +0x14) is the hitting object.
  - Script ID 3 (stream option 2, `0x00100228` → `0x0013B500`) is the class test
    ([object-stream.md](object-stream.md) 3.1).
  - It acts when three things are true: the task exists; the hit's target is this door; **the hitter is a class-114
    object, one of Bentley's bombs** (gadgets.md 2).
  - Then the door opens (state machine 4935 → 13759) and the task requests state 2. Task 2302's own 1417 entries
    keep the door at 13758 in states 0 / 1 and 13759 in states 2 / 3.
- **Script 2303** (2302's 1408, run when it becomes current; 2302 has 1399):
  - Sly walks to 139722 and turns to Bentley (`0x77` = turn a character to face an object);
  - state machine 5099 on 139723 to 139725 → 1765 (the markers);
  - Bentley runs `0x76`, then seven `0x36` steps through 139726 to 139732 (`0x36` = move a character to an
    object, or where it stands; the second argument 0 or 1 chooses), and the characters face each other again.
  - The scene ends there, and play goes on.
- **How it is played**: script 2303 makes Bentley set his bomb by the door ("Control at the bomb door", below). The bomb's explosion hits the door. The hit raises event 12 on the
  door with a hit record whose hitter is the bomb, so the door opens and 2302 is done.
- `0x76` (`wbbbb`, 1,331 uses) is still not established.

**Laser rooms (v_gauntlet, task 2314 `t1_gauntlet_lasers_2`)** [D] [X for the IDs]:

- **Becoming current.** Trigger 140810 (present in state 1 through 2314's 1416) carries option 489 (2314, −1).
  So Sly (class 52, its counted class) entering it **requests 2314 make-current**.
- **Script 2315** (2314's 1408):
  1. takes instances of placements 139751 and 139752 (`0x6F`), two guards (class 58, template 56250, removed at
     the start);
  2. gives each the command list **2316**, a single command 740, kind 13 "**use an object**": object 140811
     (class 3, an anchor point in `v_gauntlet_gauntlet`), flags (1, 1). Each guard goes to that point and uses it
     (Sly 2's use command [R]);
  3. **adds trigger 139753** (`0x38`).
- **What finishes 2314: trigger 139753, once no guard is left inside it** (correction) [D] [X].
  - The trigger counts **class 58 (guards)** (option 483 = 58) and keeps its member set (option 478 = 1).
  - **Event 9 on a trigger means "the set of members changed"** (`0x0015D510`). Each frame, with the set kept, the
    trigger collects the members inside (up to 64, `0x0015D2F0`), sorts them, and compares them with the stored
    set (+0x23C count, +0x240 array). On any difference it stores the new set and raises event 9. It also raises
    event 9 with an empty set when it leaves the world (`0x0015CD50`). So event 9 covers both entering and
    leaving.
  - On a trigger, script ID 43 is stream option 28, the **in-world flag** (byte +0x2F bit 0, `0x002BE5E0`). ID 586
    is stream option 479, **the current member set** (`0x0015D6A0`, from +0x23C / +0x240). Built-in 25 is "is the
    empty list".
  - The module starts script 2317 and removes the trigger when the trigger is in the world and has no members.
    So it fires when **the last guard leaves the trigger** (or is taken out). Event 18 also removes the trigger.
  - In play the two guards walk to anchor 140811 inside 139753 and stay there. **The player has to get both
    guards out of the zone**, by knocking them out or luring them away, to open the way.
  - A knocked-out guard leaves the zone because its knock-out clip removes it from the world with an animation
    event of kind 8 ([guards.md](guards.md) 4b).
- **Script 2317:**
  1. removes **139754**, a class-47 object of `v_gauntlet_rig` that 2314's 1416 keeps in states 0 and 1. It is the
     laser barrier [I];
  2. Bentley (25), under `0x76` (25, 0, …) … `0x76` (25, 1, …, 16), uses 139755 and walks 139756 → 139757
     (`0x33` / `0x34`, radius 40);
  3. requests **2314 → 2** (`0x1E`).
- **`0x6F` / `0x70`** (handlers `0x00228FB8` / `0x00229040`) take or release a run-time **instance of a
  placement** (class 8, found by OID). `0x6F` takes the current instance (flag 1) or a new one, through
  `0x001FBF08` / `0x001FBE30` or `0x001FBEC0` / `0x001FC090` / `0x001FC0E0`. `0x70` releases it. The instance
  is the placement's template copy, placed at the placement. Flag 2 locks its row [R: the reference's
  description; the instance counts were not traced].
- **Guard command 740** (kind 13, guards.md 4a) makes the guard go to the object and use it, holding the list until
  the use ends [R].

**Control at the bomb door (2302)** [D]: script 2303 contains no `0x13` and no game-object method 983. It only
walks Sly (24) and Bentley (25), turns them to face each other (`0x77`), and steps Bentley with `0x36`, between
`0x76` (25, 0, −1, −1, 0) and `0x76` (25, 1, −1, −1, 16). So **2303 does not hand the player Bentley**.
**How the bomb gets there** (answered 2026-12-23) [D] [X]: Bentley sets it himself, driven by the script, and the player goes on as Sly.
  - 2303: he walks to 139733, says line 1264, then `0x5D`, 0.3 s, `0x5E`: triangle pressed and let go for him ([scripts.md](scripts.md) 7.3c). That puts his ordinary bomb
    down where he stands, with the door in reach. He walks to 139734.
  - 2313 is the same at the second door: path 139744, marker 139745, the bomb, marker 139746.
  - The bomb goes off by its own fuse, about 2 s later, with nobody pressing anything. Its blast (300) hits the door, whose module opens it
    and finishes 2302 or 2312 as described above. A bomb of the player's does the same.

**Brawl spawners and related methods (v_gauntlet, 2322 / 2327)** [X; partial]:

- **Script ID 825** exists only on placements (class 8): stream option 1282, handler `0x0010D2B8` →
  `0x001FBE30`. It **takes a new instance of the placement** and returns
  it. That is the script-side form of command `0x6F`.
- **Script ID 35** (stream option 21, two arguments, handler `0x00100958` → `0x001C7A00` → `0x001C7A30`)
  **re-parents an object** under a new parent: it changes +0x10 and updates the parent's child lists and the
  world's root list (`0x00479278`). The spawner uses it to hang the new instance under its spawn point.
- **Built-in 113** postpones an object's updates (scripts.md 4). The spawner's "timer" is the per-frame
  **event 1** (frame time) that the object's module defines, as in Sly 1 / 2. Built-in 113 delays the next
  updates; it does not raise an event of its own [R].
- **Commands:**
  - `0x1D` (six floats) is a **time-scale ramp** (`0x0022A430`; scripts.md 7.2);
  - `0x43` **plays a sound** through `0x0025DB38` (with a pitch offset);
  - `0x44` (sound) **stops** it (`0x0025DCA8`).
- **Class 163 (`jt`'s screen object 139786):**
  - script ID 1149 (stream option 1215) shows or resets the screen object [I: which of the two is not settled];
  - 1150 (stream option 1216) **hides** it (scripts.md 7.3);
  - 1153 (stream option 1220, two arguments) calls `0x00261580`, a screen-object setter.
- **Script ID 424 on a guard** (class 58, stream option 297, one argument) returns an integer computed from a
  vector field of the guard (`0x002533C0` → `0x00253190`). Its meaning is not settled.
- **Crew option 938** (stream option 936, value type `0x102A`) is the character's status: 0 well, 1 hurt or flashing,
  **2 down** (no health left) [X]. Capacities and hit amounts: [characters.md](characters.md) 5a.

**Option-set choice at a world load** ([conditions.md](conditions.md) 3.1) [X]. The choice is made in this
order: the current job's table-A entry, then the checkpoint task's table-B entry, then the **last table-B entry
whose task has a saved state above 0** (available counts). 12 means none, and with no match the first set loads.
For m1_turf_war: 1826 `t1_chalktalk2` is current (state 1) when v_ext loads, so condition 23 is chosen and set
23 loads.

**Turf-war battles (m1_turf_war, job 2139, battles 2151 / 2155 / 2159 / 2163): Carmelita against waves**
[D: job 2139's module, v_macro module 28 in v_ext; I where marked]:

- **Set-up.** Each battle task's script (2152 …) removes Sly (`0x39` 24) and gives player 0 control (`0x13`) of
  a **Carmelita** copy taken from pool placement 139252 (class 60, a guard-family playable character). Then it
  loops, sending the hook 139266, until **alarm 139255** is set. Each battle module's hook 139345 calls the job's
  custom method **2653 with the battle number** (1 to 4). Hook 139266 calls **2658**, the wave tick, every loop.
- **Methods the job registers** (built-in 114, on its event 0):

  | Method | What it does |
  |---|---|
  | **2653** (n) | **start battle n**: take Carmelita from pool 139252 (1207 / 1209) and the boss from 139253, set up the battle's row of the wave table, add 93224 when the row asks, and run the job's 286 |
  | **2654** | end the battle: release every enemy, return the boss and Carmelita, remove 93224, run 287 |
  | **2658** | **the wave tick** (below) |
  | **2659** (enemy, hit) | an enemy's damage handler (below) |
  | 2655 to 2657, 2660, 2661 | follow-target set-ups, the list of living enemies, and a voice line |

- **The wave table** (s6068), one row per battle: (boss flag, list of wave sizes, list of spawn choices, the
  most enemies alive at once, (two anchor objects)). For example, battle 1 is
  `(0 (1) ((139222 139223 139224 139225)) 1 (139226 139227))`. Each spawn choice is (pool, spawn point, path
  in, path out).
- **The wave tick, 2658:**
  1. each living enemy's state machine runs (s6101), and enemies that have left are dropped;
  2. while fewer enemies have spawned than the row has entries, and fewer are alive than the row's limit, it
     picks a spawn choice that no living enemy uses and spawns an enemy (s6117). The enemy is taken from the
     pool and given the custom properties 2665 to 2675 and 2406 (its spawn point, added). It is placed at the
     spawn point's anchor (139257 / 139258), given velocity 0 and the command list 2146;
  3. **when no enemy is left and Carmelita's health (940) is above 0, it sets alarm 139255 on the current
     task's script** (task script ID 1308, then method 735). That ends the battle, and the task's script
     completes it.
- **Enemy states** (custom property **2665**, the previous state in 2666, a timer in 2667):
  - −1 spawning;
  - **0** entering along the "in" path (2669), then 1 or 2;
  - **1** holding;
  - **2** attacking, after a random 3 to 5 s, using attack 139259 or 139260 by the spawn row's kind (2668), at
    random (35 %) for kind 3;
  - **3** defeated: given command list 2147 and leaving along the "out" path.

  2664 is the enemy's **current hit-reaction effect** (a playback, stopped and cleared when it ends, method 249).
- **Enemy damage, 2659:** only while the enemy is not in state 3 and its target is alive.
  - Hits from the boss's projectiles do no damage to enemies.
  - A class-89 projectile **from Carmelita** subtracts the hit's amount (124) from the enemy's 940. At 0 or
    below the enemy goes to state 3.
  - Otherwise it plays reaction 139261 and sets its look by remaining health (state machine 139264: above 66 %
    13788, above 33 % 139262, else 139263).
  - Voice lines (1690 to 1709, 1665 to 1671) are chosen at random, by whether battles 2151 or 2159 are
    available.
- **How a hit reaches 2659** [D]. The enemies come from pools whose placements bind override modules 0 and 2
  of `v_ext_turf_war`. Each handles **script event 12** (a hit): it runs the enemy's own hit handler first, then,
  when the hit's target (556) is this enemy, it calls **job 2139's method 2659** with (enemy, hit). Command list
  2146 is a single 743 (play clip 139264, flags 1), the enemy's idle.
- **Carmelita's shots** [D] [X]. Her playable projectile templates are the groups `carmelita_missile_playable`
  (8464, **class 91**) and `carmelita_missile_playable_charged` (8446, **class 92**); `carmelita_missile_fast` /
  `_slow` (8438 / 8400, class 91) are the AI Carmelita's.
  - Her mode-2 spawn points 8398, 8436, 8444 and 6676 place these. 6676, named by her option 1545, places 8464, the
    playable shot, and 8444 (option 1547) the charged one [D].
  - **A test for class 89 is true for the classes 89 to 92** ([object-stream.md](object-stream.md) 3.1). So her
    class-91 and class-92 shots pass 2659's test for 89. The class-89 groups `rock_throw_ammo`, `knife_ammo` and
    `ground_flower_throw_ammo` are other throwables, not her pistol.
  - R1 fires; amount 25 per shot, speed 4,000, with auto-aim: [characters.md](characters.md) 13.3.
- **Carmelita herself** [I]: her copy is a class-60 character with option 937 = 600 (its maximum health,
  guards.md). Her controls, movement and defeat: [characters.md](characters.md) 13.
- **Damage and the script IDs used** [X, from the class option map]:
  - On a projectile (classes 89 to 92), **552** is stream option 442, the object at **+0x1E8**: the **shooter**.
    It is set by the launcher through the setter `0x0014D1F0`, so a port must store the firing character there.
    **44** is stream option 29 (`0x00100C00` → `0x001C8F20`), "is in the
    parent chain of".
  - So 2659 tests "the shooter belongs to the boss" (the hit's 124 is set to 0) and "the shooter belongs to
    Carmelita" (the voice lines). **The damage itself is the hit's 124, which the projectile's hit supplies, and it
    is subtracted in either case.** A shot whose 552 is empty still deals its 124. It only misses the
    voice-line branch.
  - On characters and guards, **939** is stream option 937 (the maximum health, at +0x170) and **940** is stream
    option 938 (the current health, at +0x16C, clamped to 0 … maximum by its setter `0x001F43D0`).
    *Interpretation:* the maximum is option 937 (100 on the enemies, 600 on Carmelita), and the current value is
    refilled to it when the actor resets, as on taking a pool instance [I: the refill was not found. An enemy that
    starts at 940 = 0 is a port error, since 2659 then puts it straight into state 3].
  - On a guard, 461 / 462 / 463 are stream options 334 / 335 / 336: **give a command list** (0x198540), **give the
    second kind / stop** (0x1985A8), and **is it running its commands** (0x1985F0).
  - On a placement, **1207** takes an instance (`0x001FBF08`), **1209** locks its row (`0x001FC060`), **1210**
    unlocks the row (`0x001FC090`), and **1211** gives the instance back (`0x001FC0E0`).
  - **33** (stream option 19, value type `0x2008`, a getter `0x001FC118`) returns the object's **placement row
    object**, the copy's anchor. The wave code reads it from an enemy to reach the per-spawn custom properties
    2664 to 2675.
- **Between battles** [D]. Script 2142 keeps a runner that sends hook 139266 (the wave tick) forever. Between
  battles the tick spawns nothing, because its spawn count has reached the finished row's length (2653 resets it
  for the next battle). Its "no enemies left" step then sets alarm 139255 on the **current task's** script, which
  between battles is 2142's own task, and 2142 does not wait on 139255. So the stray alarm does nothing. When the
  next battle starts, its first tick spawns before it tests for an empty field, so the battle does not end at once.
- **The arena of each battle** [D: `v_ext_turf_war` modules 5 to 12]. Each battle has two boxes that count class 60, Carmelita:

  | Battle | Centre | Inner box | Outer box |
  |---|---|---:|---:|
  | 2151 | (−10177, 4001) | 140662 | 139346 |
  | 2155 | (3071, 3328) | 140664 | 139351 |
  | 2159 | (8958, 4854) | 140666 | 139356 |
  | 2163 | (−10177, 4001) | 140668 | 139361 |

  - The inner box is 6,100 to each side, the outer one 10,000; both 5,000 up and down from z 2303.
  - **Inside the inner box** the living enemies get Carmelita as their target (2656), and the outer box is put in the world.
  - **Leaving the inner box** gives them the boss (the copy from 139253) as their target again (2657), and a warning line is spoken (2661).
  - **Leaving the outer box fails the job**, with line 1711.
- **What ends 2142:** command lists given to the guards set its alarms. List **2144**, given to Carmelita's copy
  139252, is:
  1. go to 140657 at 40;
  2. wait 0.1 s and play clip 8919;
  3. **set alarm 139312 on 2142**;
  4. walk 140658 → 140659, wait 0.3 s;
  5. **set alarm 139313 on 2142**.

  Lists 2148 to 2150, given to the boss 139253, presumably set 139302 and 139308 the same way [I: not decoded]. The script's runners wait on
  these and then finish.
- **`0x1F (1, 3)`** holds the player (hold on, kind mask 3); `0x1F (0, 3)` releases it. It is paired in 2333. While
  it is on, hits on the player do not count (scripts.md 7.3b) [X].
- Carmelita's controls, movement, clips and defeat: [characters.md](characters.md) 13.

**m1_ball (job 2168, v_ext): Murray launched as a ball at tanks** [D: job 2168's module, v_macro module 36;
I where marked]:

- **World and character:** all its tasks list world 3 (v_ext) and character 26 (Murray). 2171 `t1_ball_intro`
  (waypoint 140670, checkpoint 139406) gives player 0 Murray. Its successors are 2173 and the six tank tasks
  2178 to 2183.
- **What makes 2173 `first_launch` current: Murray's first launch.** Group **`murray_ball_launcher`** has a clip
  (163095, class 130) whose module (module 1) handles **event 2** (the clip playing):
  - it **launches Murray straight up: his velocity becomes (0, 0, 5,000)**;
  - if the launcher's custom property **2760** names the current job, it calls the job's method **2677**.

  2677 sets the job's launch state to 1 and requests **2173 → 4 (make current)** if 2173 is available. So the
  first launch from a launcher pad makes 2173 current. 2173's 1417 sets the state machine 139436 on 139370 to
  15890 while it is available.
- **2175** (2173's successor) is made current by its own module (v_macro module 39). On task event 94, if the
  job's **2679** is true, it requests 2175 → 4. 2679 is "launched recently": less than 0.25 s since the last
  launch, or Murray's object 565 in the world. Code 94 is a powered bounce of the ball (9.3) [X].
- **Tanks:** the job's table pairs tanks with tasks: (139371 2178), (139372 2179), (139373 2180),
  (139374 2181), (139375 2182) and (139376 2183). Method **2678 (tank)** destroys one:
  1. it sets the tank's state machine 113916 to 139402 (destroyed);
  2. it removes the tank's effect 6097;
  3. it requests the tank's task → **2**;
  4. it sets the launch state to 1 and runs a refresh.

  The tank tasks also carry 1405 (done on becoming current). What calls 2678 on a tank, presumably the ball
  hitting it, was not found [I].
- **Failure:** the job's task-event handler calls its 1260 with (1028, 2170), the restart / failure path, in
  three cases:
  - code 29 from object 6310;
  - code 24;
  - codes 15 / 16 that hit Murray outside the launch window or with hit kinds 65,536 / 131,072.
- **On becoming current** (event 22), the job:
  - sets object 5756's 310 to 2.0;
  - schedules its update every 0.017 s (built-in 111);
  - removes the listed objects 139377 to 139394, calls 2186 on 62490 … 139401, and starts script 2169.

  Event 23 undoes this.
- **The ball's controls and physics** (Murray's ball form) were not traced. The update (s1823) only shakes the
  camera every 5 s while launched (Murray's 819) and drops the launch state when the window ends.
- **Turf-war frame order** [I]: a battle task becomes current inside a request. Its 1408 script starts at once
  (section 4), and the script's first hook (139345 → 2653) runs on that script's first step, in the same update,
  before the script reaches its wave-tick loop. A wave tick therefore cannot run between the task becoming current
  and 2653.
- **2142's main runner** finishes after alarm 139313 (Carmelita's list 2144, above). The `0x1F (1, 3)` hold is
  released by a matching `0x1F (0, 3)` or by the script ending (a script's holds are released when it stops)
  [I: the release-on-stop rule was not traced in Sly 3].

**m1_run (job 2187, v_ext, Sly): release two blimp anchors** [D; I where marked]:

- **What brings the anchors into the world: their state machine, driven by the task's state** [D] [X].
  - Group `v_blimp_anchor` holds the copy root 158960 (class 47), the anchor use point 16255 and state machine
    **5099**, with states **1763, 1764, 1765, 1766**. Its edges:
    - 1763 → 1764 plays clip 163033, whose event kind 7 **adds 16255**;
    - 1764 → 1763 plays clip 163034, which removes it;
    - 1764 → 1765 plays clip 163035, which swaps mesh groups and collision tags (kinds 13 to 16) and removes 16255:
      the anchor released;
    - 1765 → 1766.
  - Task 2194's 1417 entries are **(−1, 139451, 5099, −1, 0, …)** and (−1, 139393, 5099, −1, 1, …); task 2204's is
    (−1, 139452, 5099, −1, …). A task state of −1 makes the goal **1763 + the task's state**. So when 2194
    becomes **available (state 1)**, the copy at 139451 is driven to **1764**, and that edge's clip adds the
    anchor. Done (2) drives it to 1765, which releases it and removes the anchor.
  - The second entry, for 139393, has the instant flag set. It is applied only while restoring (mode ≠ 0) and
    then snaps.
  - So the anchors come in through **task 2194's / 2204's 1417 goals on the copy root**: no job start, placement
    bind or option 26 / 27 is involved. A port must implement the "−1 = 1763 + state" rule and run the edge clips'
    add / remove events.

- **World and character:** the tasks list world 3 (v_ext) and character 24 (Sly).
- **"Destroy target" means using a blimp anchor.** Placements 139451 (at 8099, 11005, 126) and 139452 (at
  −8180, 7743, 354) in `v_ext_run` place copies of `v_blimp_anchor` (object 16255, class 35, a use point;
  interactables.md 5). Each copy's bind sets **option 1170** (use-point task request): **(2194, −1)** on 139451
  and **(2204, −1)** on 139452. So **using the anchor makes the task current**. Waypoints 140674 (2194) and
  140680 (2204) mark them, through the tasks' 1416.
- **2194 `destroy_target_1`**, script 2197:
  - hint 1643 is cleared and the player is held;
  - camera, then a slow-motion ramp (`0x1D`);
  - guards 139440 and 139441 get lists 2195 / 2196;
  - Sly animates (`0x30`, `0x36`);
  - **the anchor's state machine 5099 on 139451 and on 139393 goes to 1765** (released);
  - camera jolt, line 1626, cameras;
  - **2194 → 2**.
- **2198 `get_tnt_2_intro`** (1399, checkpoint 140677): script 2199 plays line 1627 and closes it.
- **2200 `get_tnt_2`**: its 1416 brings in waypoint 140678 and **trigger 140679**, which names 2200. Its
  option-489 request completes it on entry [I: the trigger's request was not decoded].
- **2201 `destroy_target_2_intro`** (1399): script 2202.
- **2204 `destroy_target_2`**: using anchor 139452 makes it current. Script 2205 stops 2203, holds the player,
  plays line 1633 and the cameras, sends **anchor 139452's 5099 → 1765**, and drives 139394's state machine
  139483 to 139484. Then Sly (24) is retired from the scene and walks to 139487. The script continues with
  cameras and line 1634 [the closing request was not read: I].
- **2206 `gauntlet_intro`** (1399, checkpoint 139487) follows, with script 2207.

**m1_run after 2206: bring down the opera sign, then return and chase** [D; I where marked]:

- **2206 `gauntlet_intro`** (1399): script 2207 plays a camera the first time (test 1890 on 2206: while
  restoring) and requests 2206 → 2.
- **2208 `t1_run_gauntlet` is the opera sign.** Placement 139494 in `v_ext_run` places `v_sign_opera`. Its bind
  attaches **override module 0 of `v_ext_run`** to the sign's breakable part **158868** (class 111, a reactive
  prop, section 2 of interactables.md). The override:
  - **event 5** (the part breaking): runs the part's own handler, then requests **2208 → 4 (make current)**;
  - **event 19** (hit by a thrown or fired object): runs the part's own handler, then sets the hit flag 1110 = 1
    while 2208 is not available. *Interpretation:* the hit is ignored or deflected until the job reaches the
    sign [I].
  - **What makes 2208 current is breaking the sign's part**, not standing in trigger 140685. That trigger, a part
    of the sign present while 2208 is available (1416 with owner 139494), only shows hint 1637 for 10 s and runs
    the game object's 280 (1636) when Sly (class 52) enters (`v_sign_opera` module 1): a hint on how to bring it
    down.
  - 2208's 1417 drive the sign's state machine 139495 (140683 in states 0 / 1, 50793 in 2 / 3). The sign's
    module 4 maps those to the part's state machine (1754 / 1755).
  - How many hits break the part, and which projectile, are class 111's breakable rules (interactables.md 2)
    [I: not checked for this part].
- **Script 2209** (2208's 1408), the collapse: clears hint 1637, holds the player, plays time ramps and cameras,
  jolts and shakes the camera (`0x3F`, `0x40`), and drives **sign 139494's 139495 → 50793** and **139394's 139483
  → 139496**. It plays line 1638 and a long camera sequence, then requests **2208 → 2**.
- **2210 `return_to_bentley_intro`** (1399, checkpoint 140686, Sly): script 2211 resets 139464's state machine
  (13758, instant), places Sly via 139497, releases the hold, plays line 1638, requests 2210 → 2, and runs
  **`0x69`** (return to the nearest mission waypoint, scripts.md 7.3).
- **2212 `return_to_bentley`** (1399): its 1416 bring in 140687 to 140690 (the route and waypoints). Script
  2213 sets alarms 139504 and 139505 after 30 s each. When they fire it runs `0x69` again with lines 1647 / 1648
  (time-out reminders that put Sly back on the route). What completes 2212 is presumably reaching Bentley
  through one of the switched-in objects [I: not decoded].
- **What completes 2212:** trigger **140689** (class 21, in `v_ext_run`, switched in by 2212's 1416) counts
  object 24, Sly (option 480), and carries option 489 **(2212, 2)**. So Sly entering it requests 2212 → 2 [D].
- **2214 `chase_intro`** (1399, checkpoint 140691, Sly). Script 2216:
  - resets 139464's state machine (instant), starts **2217**, and gives the lion boss **139446** its list **2215**;
  - holds the player, plays an intro scene with lines 1599 to 1602, and Bentley's animation.

  The lion boss is placed by placement 139446 in `v_ext_run` (`v_lion_boss`, removed at the start, custom
  property 1823 = 14059). List 2215 is (732 look at 140692) then (743 play clip **8932**, flags 9): the boss's
  run is a clip with root motion [I].
- **2220 `t1_run_chase`** (successor of 2214; its 1416 shows waypoint 139447). **Script 2217**, the chase
  director:
  - one runner sends hook 139522 every 2 s;
  - Bentley plays clip 7233 (flags 8), following along;
  - three exchanges of lines (1607 to 1612, Bentley and the boss) wait on alarms 139524, 139525 and 139526;
  - **chase blockers:** instances of placements 139453 to 139459 (`v_chase_blocker`) are taken (`0x6F`, flag
    3) a few ahead. As alarms 139527 to 139530 and 15586 fire in turn, each blocker is hooked (`0x15`) and released
    (`0x70`), and the next one is taken. When the script ends, all are released.
  - **What sets the alarms: the boss's route list 2218** [D]. List 2218 (class 134, v_macro module 51) is the
    lion boss's run:
    - path follows (735), go-tos at 40 (736) and uses of jump / rail objects (740), from 140693 to beyond 140729;
    - interleaved **message commands** (733, guard command kind 4) with values 139527, 139524, 139528, 139529,
      139525, 139530, 139526 and finally 50261.
    - The list's own module handles each message (event 4). **Any value other than 50261 sets that alarm on
      the director 2217** (script ID 735). So the director's alarms (lines and blocker swaps) fire as the boss
      reaches each point of his route.
    - On the list's event 2 (given to a guard) the module adds objects 27884 and 27888 relative to the guard and
      runs the game's 286; on event 3 it removes them and runs 287.
  - **What completes the chase: the boss reaching the end of his route with Sly close.** On message **50261**,
    the last on the route:
    - if player 0's object is **inside volume 139532** (built-in 109 on its position), then on the next frame,
      if that player is not down (938 ≠ 2), the list requests **2220 → 2** (a checked 1 → 2: 2220 only needs
      to be available, **never current**);
    - otherwise it calls the job's 1259 with 1598: the failure line, and the chase restarts at the checkpoint (3.2) [X].
  - **What makes 2220 current: nothing needs to.** It has no 1399, no script and no request to make it current;
    it completes from state 1.
  - **The timer:** script 2189 (v_macro module 41) shows screen object 2191 (970) with the time allowed (its
    custom 2574, plus 0.5). Its hook loop takes 0.5 off every 0.5 s and updates the bar. When it reaches 0 while
    player 0 is alive, it calls the job's **1260 with (1649, 2190)**, the failure and restart, and stops.
  - **The blockers:** the job (2187, v_macro module 40) answers task event 29 from a class-21 trigger whose
    placement row is one of the blockers 139453 to 139459 by starting script **2188** (the boss's taunt lines 1616
    to 1621), unless the game's 283 says otherwise. An exit (class 24) raising 29 calls the job's 1263.
  - **What gives list 2218 to the boss:** script 2216's own module (v_macro module 49). On event 5 (2216
    starting) it calls job 2187's **2687**, which takes the boss from pool 139446 and places him, and then 2649.
    On event 4, raised by 2216's closing **`0x15 −1`**, it calls the job's **2068 with 2218**, which is
    method 485 of the boss: he is given list 2218, with Sly as its target [D]. No option or list
    names 2218, because the ID is passed by this module.
  - **Replacing a running list** goes through the guard's AI job of kind 200 (`0x00198540`, message {5, list}).
    Whether the old list's module gets event 3 when it is replaced was **not traced** [I: the list modules'
    events 2 / 3 match "list taken / list ended"].
  - Job methods registered for the chase include **2687** (take the boss from pool 139446 and place him at
    waypoint 139447, 200 above), 2068 (the boss's 485 toward an object and Sly), 2689 (a lerp), 2690 (the boss
    instance), 2683 / 2685 (take / give back the guards 139440 and 139441), and 2691 / 2692 (the same for
    139442 to 139445).
  - The director's hook **139522** (every 2 s) starts **noise template 2219** (class 139, guards.md) at a
    point 400 ahead of and 500 above the boss (`op133`). *Interpretation:* the boss's noise, so guards on the
    route react [I]. Hooks 139453 to 139456 set
    the blockers' instance 131 to 0.5.
- **2221 `t1_run_complete`** (1399): script 2222 is the ending.
  - It holds the player, places Sly and Bentley (139533 / 139534), gives the boss lists 2223 / 2224, and plays
    line 1622;
  - it stops 2217 and **launches Sly** (`0x37` (24, 0.5, 0.0));
  - it makes Bentley (25), Sly (24) and the boss 139536 meet at rendezvous ID 139537, with clips 8039 and 456;
  - cameras and lines 1623 / 1624 follow.
  - The successor is **1827 `t1_chalktalk3`**, the next story task, which ends m1_run.
- **Class 111 breakables** (for the sign's part 158868): Sly 3's 1128 to 1143 are Sly 2's 1030 to 1045, so
  the event list, hit counts (Sly 3's **1130**, Sly 2's 1032) and items follow Sly 2's rules
  ([../sly2/interactables.md](../sly2/interactables.md) 3.2) [R]. After the last event the part raises event 5,
  which is the trigger above. The part's own option values could not be read with the tools here (its 49 KB body
  defeats the end-anchored reader), so **the number of hits is open**.

**m1_disguise (job 2352, v_ext and v_apt): gates passed in disguise, apartment puzzles as Bentley** [D; I
where marked]:

- **Worlds and characters:** the intro and the gates are in v_ext (world 3) as **Sly (24)**; the apartment tasks
  are in **v_apt (world 5)** as **Bentley (25)**.
- **Task chain:**
  1. 2353 `intro` (waypoint 140822, checkpoint 140823; script 2354), whose successors are 2355 `use_disguise_remind`
     (script 2356) and 2357;
  2. 2357 `gate1_pass` (switches in 140824; script 2358), then 2361 `apt1_intro` (v_apt, checkpoint 139910;
     2362), 2364 `apt1_puzzle`, 2365 `apt1_complete` (1399; 2366) and 2368 `gate1_complete` (v_ext; 2369);
  3. 2371 `gate2_pass` (140829; 2372), then 2375 `apt2_intro` (2376), 2378 `apt2_puzzle`, 2379 `apt2_complete`
     (1399; 2380) and 2382 `gate2_complete` (2383);
  4. 2385 `gate3_pass_initial` (140833; 2386), then 2388 `gate3_pass_final` (140834; 2389), 2393 `apt3_intro`
     (checkpoint 140036; 2394), 2396 `apt3_puzzle`, 2397 `apt3_alarm` (1399; 2398), then 2400 `escape_intro` (v_ext, checkpoint 140071, Bentley; 2402) and 2405
     `complete` (2406), the job's last task (1365). 2405's successor is 1827 `t1_chalktalk3`, outside the job.
- **The job's module** (v_macro module 84), as decoded:
  - **Gates:** the job pairs gate objects with tasks: (139877 2357), (139878 2371), (139879 2385) and (139879
    2388). On **task event 80** whose object is the gate's current instance (script ID 1208) it
    requests that gate task **→ 4 (make current)**. Code 80 is the guard accepting the password
    ([guards.md](guards.md) 4f).
  - On task event **16** from one of those gate instances, in v_ext, it calls the job's **1259 with 1223**:
    the failure line [I: the disguise seen through].
  - **Disguise:** custom methods 2707 / 2708 (v_ext) take and give back an instance from a pool passed in.
    While a disguise is on, object 93167 is hidden. On leaving (event 23) Sly's 466 and 389 are reset and script
    2401 is stopped.
  - **Apartments (v_ext → v_apt):** on task event 29 from an exit (class 24) with mode 903 = 3, while one of
    the puzzle tasks 2364 / 2378 / 2396 is available, it calls the job's 1263. On task event 78 in v_apt, for the
    apartment doors 139884 / 139885 / 139886 while the matching puzzle task is not finished, it calls the game
    object's 1002 with that object (see "The highlight on the doors" below). The puzzles' own state machines are driven by their tasks' 1417 (93391 / 93417 / 140048 on
    93392: 13758 in states 0 / 1, 93409 in 2 / 3).
- **The gate scripts** (decoded):
  - **2358 (gate 1), 2372 (gate 2) and 2389 (gate 3, final):**
    1. the gate's lines (1191 …, 1195 …, 1202 …);
    2. the gate guard (139877 / 139878 / 139879) gets a command list (2359 / 2373 / 2390);
    3. hook 139895, then a wait for **alarm 139896** (presumably set by that list when the guard steps aside [I]);
    4. **player 0 is given Bentley** (`0x13` (25, 0)) and more lines play;
    5. **the gate task → 2**, and **exit 2048** fires to v_apt at the apartment's point (139910, 139967 or
       140036).
  - **2386 (gate 3, first try)** plays lines 1215 to 1222. It ends with a hint (1190) and line 1220, removes
    93167 and 93224, adds 139875 and 139876, and requests **2385 → 5**. That only stops 2385 being current: it
    stays **available (1)**, so 2388 is **not** opened by it [X, section 4.1b].
  - **How 2388 opens: 2385's own module and script 2387** [D; X for the task rules]:
    1. 2385 names v_macro module 97. On **task event 80**, it starts script **2387** with the event's object as
       context (script method 247), when both of these hold:
       - 2385's **1277 is above 0**. Task script ID 1277 is the field +0x54, the play counter of test 1888, so this
         means "2385 has been current at least once", that is, after 2386.
       - The event's object has **no placement row (33), or a row other than 139879**, the gate-3 guard.
       *Interpretation:* after being turned away, Sly gets the disguise accepted by **another guard** [I].
    2. **2387** keeps a counter in its module (reset by its event-17 handler; condition 140012 is "counter ≥ 1";
       hook 140021 adds 1 at the end of each run).
       - **First run** (counter 0): camera 140017, the guard (the script's context) says 1206 and 1208 through
         the game object's method 281 (hooks 140018 / 140019), and Sly says line 1207. No task changes.
       - **Second and later runs**: camera 140013, hooks 140014 / 140015 (1209, 1211), lines 1210 and 1212,
         camera 140016, then **2385 → 2 (done)**, hint 1190 and line 1213.
       - Both runs hold the player (`0x1F`) and release at the end.
    3. **2385 → 2 opens 2388.** The successor update (section 4.1b) sets 2388 from 0 to 1, because its only
       prerequisite is now 2 or more. 2388 has no 1399, so it does not become current by itself.
    4. **The gate-3 guard then lets Sly through.** The job's event-80 handler requests **4** for both pairs of
       guard 139879, in list order: 2385 (now 2, so refused without notice) and **2388** (1 → current). That
       starts **2389**, the final pass (exit 2048 to v_apt at 140036).
  - **None of the other routes is used:** the job module has no 2385 → 2 or 2388 request outside event 80, and
    2385 has no 1398.
- **Task event 80** is broadcast when a guard has accepted the password, with that guard as the object
  ([guards.md](guards.md) 4f) [X]. Task event 81 is the failure. Correction: the routine `0x0018BB20` is not part
  of the tasks and jobs, as an earlier version said, but of the guards' password job. The job requires the event's
  object to be the gate guard's current instance.
- **Game-object method 1002** (stream option 1002, handler `0x0010AE38` → `0x001B6E58`) **shows Sly's highlight
  ("aura") on the object passed**. The job uses it for the safe-house door 15152 in v_ext and for the apartment
  doors (use points) 139884 to 139886 in v_apt, on task event 78 [X for the routine; I for "highlight"].
- **The apartment puzzles (v_apt, as Bentley)** [D; apartment 1 decoded, apartments 2 and 3 assumed alike]:
  - Bentley uses the use point **139916** (class 33, switched in by 2364's 1416), which runs script **2363**. That
    script removes 139916, plays line 1167 and loops:
    1. **Stage 1:** the player is held; cameras, and the door state machine 93392 on 93391 → 13758. Bentley
       walks up. The hold is released, then hook 93395 (the game's 290 with 36). Then:
       - **`0x12` activates 139918** (class **71**, `v_apt_disguise`, with Bentley as the run's character, scripts.md
         7.3);
       - screen object **93397** (class 158) is shown (`0x1A`);
       - the script waits on `0x51` until 139918 finishes, then hides 93397 and runs hook 93398.
       - Then, if 139918's **1189** is false (class 71's stream option 1256, a bool at +0x1C0: "failed" [I]),
         stage 2 follows; otherwise a retry camera plays and the loop starts again.
    2. **Stage 2:** state machine 93392 → 93402, cameras and Bentley's animation, the hold released. Then
       **`0x18` 93391** sets the run's lookup scope to the apartment's `h_wall_safe` placement, and **`0x12`
       activates 15342** inside it: the wall safe (class **80**, the safe controller of pickpocket-and-pickups.md
       6.1). The script then waits for it to finish.
       - If its **1189** is false (class 80's stream option 1609, bool at +0x1D0, "failed" [I]): sound 490, the prize
         139920 is added, **player 0 is given Bentley** (`0x13`), the door goes to **93409** (open), the prize is
         awarded (`0x2E` (7335, 139920, 1180)) and removed, and then **2364 → 2**, **2365 → 4 (make current)** and
         the script stops.
       - Otherwise a retry camera plays and the loop goes on.
  - **One safe copy per apartment** [D] [X for the lookup]. The three apartments use three placements of
    `h_wall_safe` in `v_apt_disguise`. Each copy's safe has OID 15342, and each placement's bind sets its 1606:

    | Apartment | Puzzle script | Clue screen (class 71) | Placement (`0x18` scope) | Combination (1606) |
    |---:|---:|---:|---:|---:|
    | 1 | 2363 | 139918 | 93391 | **479** |
    | 2 | 2377 | 139973 | 93417 | **968** |
    | 3 | 2395 | 140051 | 140048 | **113** |

    All three scripts activate the same OID, 15342. The preceding `0x18` picks the copy: the runner looks
    objects up by OID through `0x00226770`, which passes the scope object set by `0x18` (runner +0x1C) to the
    OID search (`0x0017E1B8`). So "15342" means "15342 inside this placement" (scripts.md 7.3). A port that
    looks 15342 up world-wide gets whichever copy comes first: 140048's, combination 113. **Correction:** the
    order 113 / 968 / 479 given here earlier was the disc order of the placements, not the apartments'.
  - **Class 71, stage 1: a screen the player reads and then closes** [X]. Its activation (`0x001E8E40`) stores
    the user (+0x190) and enters state 0 (`0x001E8E60`). That gives **player 0's control to the class-71 object**
    and shows its screen object (option **1255**, a class-158 screen at +0x1BC, as script ID 1149 does).
    - While in state 0, the update (`0x001E8D80`) runs the screen logic (`0x001E8F38`) and tests buttons
      `0x30` (`0x001A7A80`, 0.15 s). On a press it stores **`pressed & 0x10`** in +0x1C0, which is **1189**, and
      goes to state 1.
    - State 1 gives control back to the user, hides the screen, and clears its fields.
    - So **1189 is set when the player leaves with button `0x10`** (*Triangle* [I], back out: retry). Leaving
      with `0x20` (*Circle* [I]) leaves it 0, which counts as done.
    - **What it shows: a painting under a magnifying glass** [X]. The left stick moves the point looked at, from
      the centre (0, 0) up to −1 and 1 on both axes, at stick × |stick| per second. **Cross** zooms, by how hard it
      is pressed: not pressed, no zoom; pressure up to 0.75, half; above that, full. The zoom eases (record
      `0x00324BD0`: 2.5, 0, 0.7) and enlarges the painting 1 + 2.5 × zoom times about that point, so 3.5 times at
      most. The on-screen help (string 1231) reads zoom, enter code, exit [D].
    - **Nothing is tested on this screen**: Circle always goes on to the dial. The number to find in the painting
      is the safe's combination (479 / 968 / 113 for apartments 1 / 2 / 3) [I]. Group `h_hangar_b_roster` (10.2)
      uses the same class.
    - Hooks 93405 / 93406 start and stop Bentley's effect 7295 around it.
- **Back from the apartment: Bentley leaves through the door, and the arrival point's script makes 2368 current**
  [D; X for the arrival step]. Script 2366 (2365's) plays a camera the first time and line 1168, then requests
  2365 → 2; that makes 2368 available (it is 2365's successor). The way back is a separate, player-driven step:
  1. **The apartment door is a use point.** v_apt_rig holds three class-33 use points, 139884 / 139885 / 139886
     (apartments 1 / 2 / 3), each with only options 1168 (51) and **1164, the command script started on use**:
     **2367 / 2381 / 2399**. They have no 1170 pairs, the default reach and the default mask (interactables.md
     5). Nothing else on the disc switches them out, so the door can be used at any time, before or after the
     safe.
  2. **The door script (2367 for apartment 1; 2381 and 2399 alike)** takes the player hold (`0x1F`), removes its
     own use point, plays the exit cameras and Bentley's animations, moves the door's state machine (4935 on
     139901; 139961 and 137897 for apartments 2 and 3) to 13759 and back to 13758, and **fires exit 2045** (to
     v_ext, [level-flow.md](level-flow.md) 4.5) **at arrival point 139929** `entrance_from_apt1` (2381: 139986
     `entrance_from_apt2`; 2399: 140071 `entrance_outside_apt3`). It puts the use point back at the end.
  3. **The arrival point runs a script.** 139929 and 139986 carry option 845 (the point's command script):
     **2370** and **2384**. Applying a checkpoint (`0x00280010`) ends by starting that script with player 0's
     object (`0x00226010`), after the placements, the (task, state) pairs and script event 5 on the point [X].
     140071 has no 845, but its own module answers event 5 (see "Escape and job end" below).
  4. **Script 2370** first tests a condition answered by its own module: object 139940 is "true" when **2368 is
     in state 1** (available). If so it requests **2368 → 4 (make current)** and nothing else. Otherwise (the safe
     not opened yet, or 2368 already done) it plays a short camera of Bentley coming out (hold, door state
     machine, cameras 139941 / 139943). Script 2384 is the same for **2382** `gate2_complete` [D].
  5. **2368 becomes current and runs its 1408 script 2369.** The first time (test 1888) it takes the hold, adds
     Sly and Bentley, gives **player 0 Sly** (`0x13` (24, 0)), plays lines 1169 and 1170 between Sly and
     Bentley, and then retires and removes Bentley. On later runs it only places a camera (139939). Either way it
     ends with **2368 → 2**, which opens 2368's successors (2371 `gate2_pass` onward).
  - **Checkpoint 140828** (`entrance_outside_apt1`, 2368's 1400, about 285 units from 139929) is not the arrival
    of the door exit. It is only where a restart puts the player while 2368 is the checkpoint task
    (conditions.md 3.1). It has no 845, so a restart there does not replay 2370.
  - No job handler, game method or menu takes part, and the v_apt copy of exit 2045 carries no options [D].
- **Escape and job end (apartment 3 → v_ext → safe house)** [D; X where marked]:
  1. **2397 `apt3_alarm`** (v_apt, Bentley) becomes current by its **1399**: the puzzle script 2395 requests
     **2396 → 2** once the safe opens, and the successor update makes 2397 available. 2395 then requests
     **(2405, 4)**, not (2397, 4). At that point 2405 is still locked and its prerequisite 2400 is below 2, so
     that request is refused (section 4.1b) [D; X for the rule]. *Interpretation:* a leftover with no effect [I]. Its script **2398** places a camera when being restored (test 1890), plays line 1165 and requests
     **2397 → 2**. That makes **2400 available (1)** through the successor update (section 4.1b). 2400 has no 1399.
  2. Bentley leaves by door use point 139886: script **2399** fires **exit 2045 at 140071** `entrance_outside_apt3`
     (see above).
  3. **What makes 2400 current: arrival point 140071's own module.** 140071 has no option 845. It names
     **module 2 of `v_ext_disguise`**, whose **script event 5** handler runs a zero-delay deferred call
     (operation 111 with 0.0) that does one of two things:
     - if **2400 is in state 1**, it requests **2400 → 4 (make current)**;
     - otherwise it starts script **2404**, a short camera of Bentley coming out through the door (state
       machine 4935 on 140028: 13759, then 13758).

     Applying a checkpoint raises script event 5 on the point (`0x00280010`, level-flow.md 5.2) [X]. This also
     runs when the game restarts at 140071, which is 2400's checkpoint.
  4. **2402** (2400's 1408) is the escape cut-scene:
     - It takes the hold, removes 93224 and 93167 (shown while the disguise is on, see the job module), and takes
       placement **140072** (a guard; command `0x6F` with 3) with command list **2403**.
     - It adds Sly and Bentley and gives **player 0 Bentley** (`0x13` (25, 0)), then plays the scene: lines 1183
       and 1184, door state machine 140028, character 15393 retired.
     - It **removes 15152**, the safe-house door use point, and runs hook 140086.
     - It starts **2401**, a loop that plays one of lines 1186 to 1189 every 8 to 12 seconds while test 1886
       holds.
     - Then **2400 → 2**, and it gives placement 140072 back (`0x70`).
  5. **2400 → 2 makes 2405 `complete` available.** 2405 has no 1399. Its 1416 entries keep these present while it
     is available:
     - **use point 140838** (v_ext_disguise): reach 150, mask 2 (1178). Its one 1170 pair is **(2405, 4)**, so
       **using it makes 2405 current** (interactables.md 5);
     - two class-141 objects, 140839 and 140840 (class meaning not traced).

     Use point **139267** (v_ext_rig) is kept present in state **3**. Its command script 2392 fires exit 2048 at
     140036, the apartment-3 entry: *interpretation*, a way back into apartment 3 after the job [I].
  6. **2406** (2405's 1408):
     - stops 2401 and takes the hold;
     - plays cameras and an animation with door state machine 4935 on 139038;
     - activates **2407**, a class-138 screen fade (`0x12`, scripts.md 7.3);
     - requests **2405 → 2** and plays line 1185;
     - **activates checkpoint 424** (`ENTRANCE_default`, the safe-house point in v_ext_rig), which puts the
       player there;
     - releases the hold.
  7. **Job end.** 2405 is job 2352's last task (1365), and the first task (1364) is 2353. On completion
     (section 4.1):
     - the last task is closed, since 1367 is not 2;
     - **item 38** (1385, a disguise) is granted, with 1386 = 2353;
     - the job's picture is bit 2 (1380).

     The successor update then makes **1827 `t1_chalktalk3`** available once its other prerequisites (2166, 2184,
     2221) are done.
     - The job's completion runs from its update state machine (`0x001875B0`, sub-state at +0xB8), which calls
       `0x00187270` [X]. The step that starts it when the last task becomes done was not traced [I].
- **The highlight on the doors** (job module 84, task event 78 in v_apt): the job calls 1002 on 139884 / 139885
  / 139886 only while the apartment's puzzle task (2364 / 2378 / 2396) is **not finished**. The test is task
  script ID 1278, read by `0x00188A38`: **true when the task's state is 2 or higher** (for state −1 it evaluates
  the task's stored condition instead) [X]. *Interpretation:* the door is highlighted while the safe is still
  shut; why the game highlights the way out at that point is not known [I].
- **The disguise mechanic** is in [guards.md](guards.md) 4f. Still open: what 2707 / 2708 do in detail when they
  put it on. The triggers 139916 / 139971 / 140046 are switched in by their tasks' 1416.

**m1_heist (job 2419, after `t1_chalktalk3` 1827): the episode-1 finale** [D; X where marked]

- **The job** (v_macro, module 107):
  - first task 2422, last task **1819** `t1_heist_complete`;
  - **1381 = exit 2052**, to `dvd_menu` with movie `0x135` (level-flow.md 4.5): fired when the job ends, because
    1819's successors (2512 `t1_map_intro` of job 2511 `m1_map`, and 2515 `t1_complete`) are not in this job;
  - 1380 = 255.
- **Worlds and characters:**
  - v_ext (3): Sly, later Bentley and Murray;
  - v_gauntlet (6): Sly, then Bentley;
  - v_canal (4): Bentley's boat.

  Each task's character is its 1402.
- **Placements used throughout:**
  - **140132**, a copy of the disguise-check guard group (the same group as m1_disguise's 140072);
  - **140133**, a copy of **`v_lion_boss`**: the boss, and the guard that walks Sly through the double door;
  - 140386, a copy of Carmelita (group 28).

  On becoming current (event 22) in v_ext, the job module makes sure 140132 has a live instance (or 140133 once
  2452 is finished: take and lock, methods 1207 / 1209) and shows the objects 139377, 139267 and 139091. On event
  23 it gives them back.
- **Job module 107 handlers** (task events):
  - **16** from 140132's instance in v_ext: the failure line, 1259 with 1223 (the disguise seen through, as in
    m1_disguise);
  - **73** with the object's 1345 below −0.75: restart at the checkpoint, 1260 (1462, 2457);
  - **29** in v_canal when the object's 32 test with 139806 holds: restart, 1260 (−1, 2484);
  - **78** on 15152: the 1002 highlight.
- **Custom methods by world:**
  - v_ext: 2713 / 2714 start and end the boss fight set-up (Sly's 951 and 858 on and 428 off, script 2420 started
    with Bentley, the boss's 406 set to Murray, screen 2421 shown); 2715 / 2716; and 2707 / 2708, the disguise
    pool of m1_disguise.
  - v_gauntlet: **2717 is the bomb counter**, below; 2718 / 2719 Sly carries Bentley (Sly's 466 with Bentley at
    offset (−150, −100, 0) and 389 on, then off); 2720 plays line 1414 the first time.
  - v_canal: 2698 / 2699.

| Task | World, char | Becomes current by | Completed by |
|---|---|---|---|
| 2422 `heist_intro` | 3, Sly | its mission waypoint 51591 (1407), like `t1_recon_intro` (4.2) [I] | 2423 at once |
| 2424 `disguise_intro` | 3, Sly | 1399 | 2425: binocucom briefing (lines 1442 to 1445 the first time, else hint 1447) |
| **2426 `disguise_pass`** | 3, Sly | **its own module 109**: task event 80 whose object's placement row (33) is **140132** → 2426 → 4. The job module does not take part. 140850 is present while 2426 is available | **2427**: guard 140132 gets list 2428, door state machine 139550 13759, **2426 → 2**, **exit 2049 to v_gauntlet at 140150** `entrance_heist_disguise_door1` |
| 2430 `get_to_door` | 6, Sly | 1399 (after arrival); 2432 plays the intro | **trigger 140859** (option 489 (2430, 2)) at the door. Fails (1260 with 1431 or 1432 and script 2429) on task event 77 while Sly's 869 is 38 (the disguise), on event 81, or on event 30 when the object's script ID 32 test with 1062 holds ([I]: a class test) and Sly's 615 is not 1881. Event 80 starts 2431 (a guard's reaction) |
| 2433 `double_door` | 6, Sly | 1399 | **2434**: event 80 sets its alarm 140156 (735); trigger 140861's option 490 (2434, 50523, 50523) holds alarm 50523 on it while the player is inside (interactables.md 6). The boss's copy 140133 walks Sly through the double door (lists 2435 to 2439, lines 1422 to 1429, hint 1293), then **2433 → 2** |
| 2440 `double_door_complete` | 6, Sly | 1399 (checkpoint 140866) | 2441 adds Bentley, → 2 |
| 2442 `get_bentley` | 6, Bentley | **trigger 140868** (489 (2442, 4)) | 2443: Bentley joins (lines 1433 to 1438), **player 0 Bentley**, → 2 (button and alarm below). Its successors are the six bomb tasks |
| 2446 to 2451 `bomb1` to `bomb6` | 6, Bentley | — (only available) | six **`v_tar_pipe` copies** in `v_gauntlet_heist`: **140193, 140196, 140198, 140200, 140202, 140206** (bombs 1 to 6). Each carries custom property **2731 = its bomb task** (and 2641 = the job). Their module (group `v_tar_pipe` module 0) requests **task → 2 on script event 5**, which class 111 raises when the prop **breaks**: **three accepted hits of kind `0x100`** (interactables.md 2.1) [X]. Its event-19 handler runs before each hit is applied: while the bomb task is **not available** it sets 1110 = 1, which **drops the hit**; otherwise it calls the job's 2720 |
| 2452 `disguise_complete` | 6, Bentley | 1399, once all six are done | 2453: explosions, lines 1418 and 1419, **→ 2, exit 2045 to v_ext at 51592** `entrance_heist` |
| 2454 `disguise_complete_ext` | 3, Bentley | 1399 | 2455, then activates 2456, → 2 |
| 2458 `opera_intro` | 3, Bentley | 1399 | 2459 (boss 140133 lists 2460 / 2461), → 2 |
| 2462 `opera` | 3 | 1399; its 1417 drives state machine 140256 on 140252 (140877 / 140878) | **2464**: player 0 is given **2463** (class 70) for the sequence, then Sly again, **→ 2** |
| 2466 `opera_complete` | 3, Bentley | 1399 | **2467**: Carmelita 140386 and the boss (lists 2470 to 2475), activates 2468, **→ 2, exit 2047 to v_canal at 424** |
| 2477 `canal_intro` | 4, Bentley | 1399 (checkpoint 424) | 2478: starts 2481 (player 0 given 2003, the boat), 2482 and 2483, → 2 |
| **2485 `canal_boss`** | 4 | — (only available) | placement **140401** (`v_boat_lion_boss`) binds **override module 11 of `v_canal_heist`**: on script event 5 (the boat defeated, as the canal-chase enemies) it requests **2485 → 2**. Its update starts line script 2479 when the boat's health falls below 10 %. **What moves the boss:** script **2482** (started by 2478) loops every **0.2 s**. Its module (v_macro 128) plays clip **140454** on rig **140453** (class 47, the boss's parent) when it starts. On each pass it sets the clip's rate (267) from the distance d between the player's boat owner **139840** and the rig: t = clamp(d − **2,200**, −800, 800) / 800, rate = the quadratic (1.0, −0.75, 0.25) at t (operation 85: 1.0 − 0.75·t + 0.25·t²; the coefficients are stored constant first, `0x001250A0` [X]): 1.0 at 2,200, 0.5 at 3,000 or more, 2.0 at 1,400 or less [D]. On stopping it stops the clip and hides the boss |
| 2486 `canal_complete` | 4 | 1399 | 2487: → 2, **exit 2045 to v_ext at 51592** |
| 2488 `boss_intro` | 3, Murray | 1399 (checkpoint 140892) | 2489: **player 0 Murray**, starts 2420 and 2499, → 2. Its module's event 24 tells Murray (1851) whether the task is at 0 or 1 |
| 2500 `boss_stage_1` | 3 | 1399 | module 135: on becoming current, the job's 2713 and script 2501; on **task event 15** from the boss's instance (140133) with its **940 below 500**, **→ 2** |
| 2503 `boss_transition` | 3 | 1399 | 2504 stops 2499, → 2 |
| 2505 `boss_stage_2` | 3 | 1399 | module 140: on **task event 16** from the boss's instance, **→ 2**. On stopping, script 2506 is stopped and the job's 2714 runs |
| 1819 `heist_complete` | 3 | 1399 | 2509: boss lists 2507 / 2508, activates 2510, **→ 2**. Then the job ends: exit 2052 |

- **2443's button and alarm 139709** [D; X for the alarm routine]:
  - **Placement 140186** (`v_gauntlet_heist`) copies the `v_button_signal` group. Its bind sets **2199 = 2443**
    (the script) and **2200 = 139709** (the alarm). It also binds override module 1 of `v_gauntlet_heist` on the
    button's use point **50450**: its event-17 handler runs the base handler, then sets the point's 913 to 0.
  - **Runner 24 (Sly):**
    1. `0x18` 140186 (lookup scope = that copy, scripts.md 7.3);
    2. Sly's interaction object 36937;
    3. **`0x12` 50450**: presses the button with Sly as the run's character;
    4. `0x18` −1;
    5. **`0x0E` waits on alarm 139709**.
  - The button module (`v_button_signal` module 0, owned by script 50527) reads the owner's 2199 and 2200 and
    calls the script's **735** (set alarm, `0x002261A0`) with 139709, as for the m1_gauntlet buttons above.
    That releases runner 24, and runner 25 (Bentley) meets it at the rendezvous (`0x0D`).
  - Placement 145685 is a second copy, with 2199 = 2434 and 2200 = 139709 (the double-door script).
  - Trigger 140861's 490 (2434, 50523, 50523) holds alarm 50523 on 2434 while the player is inside
    (interactables.md 6).
- **The Murray boss fight (2500 to 2505, v_ext)** [D; X where marked]:
  - **The boss** is placement 140133's instance of **`v_lion_boss`**: class 62, one of the guard classes. Its health is **940** (+0x16C); **max 1000** (stream
    option 937 = 1000 on the template). The player is Murray (2489 gives player 0 Murray); Sly and Bentley are
    added and run by scripts.
  - **Task events 15 and 16** [X]: the guard hit routine `0x00251C08` takes the hit's amount from health (940), then
    - broadcasts **15** (damaged) itself for a **small hit** that leaves health above 0;
    - for a hit that leaves 0 or less, starts the defeat reaction, whose code (`0x00232C38`) broadcasts **16**;
    - for the ordinary and the big reaction (states 5 and 6) hands over to the guard's reaction job, and **that job
      broadcasts 15 as it starts** (`0x0016D058` for state 5, `0x0016D0E0` for state 6). Falling asleep does the
      same (`0x0016D3C4`).

    So **every accepted hit that does not defeat gives exactly one 15**, always after the health has been lowered.
    **Stage 1** ends when 2499's module sees 15 from the boss with 940 below 500; **stage 2** ends on the hit that
    takes 940 to 0 or less.
  - **Correction: the boss does not use `0x00207AE0`** [X]. That routine (amount × (1 − f), at least 5 % of the
    maximum) is in the table of class **85** only. Class 62 and all of the guard family (58 to 67) use `0x00251C08`,
    which subtracts the amount as it arrives: no factor f, no minimum. The earlier "50 per hit" and "at most 11
    hits" were wrong.
  - **Murray's attacks against the boss** [D: contact kind and amount are fields of the contact parts of object 26,
    group `murray` (the `u32` and `s16` after the collision tree, [classes/solid-object.md](classes/solid-object.md)
    2); clip events 15 and 16 switch a part on and off]:

    | Part | Kind | Amount | Clips (seconds on) | Attack |
    |---:|---|---:|---|---|
    | 547 | `0x2` | **20** | 457, 458 (0.10 to 0.20 of 0.67); 244 (0.33 to 0.50 of 0.92) | the Square punches |
    | 548 | `0x200000` | **20** | 467, 468 (0.17 to 0.25 of 0.67) | the Triangle punch (uppercut) |
    | 549 | `0x4` | **5** | 556 (0.25 to 1.00 of 1.67), 450 (0.25 to 1.20 of 1.67) | Thunder Flop, the body |
    | 6189 (object 6188) | `0x1000` | **10** | the object is shown by 556 at 1.17 | a flop's shock wave [I] |
    | 546 | `0x40` | **10** | 474 (whole clip), 475 (until 0.62 of 1.00) | Berserker Charge |
    | 6308 | `0x400` | 15 | 498 (0.37 to 0.40 of 1.00) | not identified; **no effect on the boss** |
    | 6158 | `0x1000000` | 10 | — | not identified (the ball form [I]) |

    The attack names come from Sly 2's Murray, whose kinds and amounts for the same four moves are identical [I].
    The amount is scaled when the hit record is made (`0x00240C78`) only if the target is a character a player
    controls, so against the boss the table's numbers are the damage [X].
  - **Which kinds he accepts** [D]: his template's option **53** gives every kind the reaction bit **4** (small hit),
    kind `0x2000` bit 8 and kind `0x400` none. So every attack above except `0x400` counts, and in the tar each one
    takes its full amount. From 1,000 health, stage 1 (below 500) needs **26** punches of 20 and stage 2 another
    **24** if nothing refills him in between (no script was seen to); charges and flops are weaker.
  - **Every fifth hit staggers him** [D: `v_lion_boss` module 0, event 12]: the script clears the hit's kill flag
    (125); in the tar, for a hit that is not his own and whose reaction (1495) is 4, it lowers his counter 2730 from
    5, and at 0 sets it back to 5 and makes the reaction **8** (the full reaction). In mode 14059 the reaction is
    always made 4. Event 12 is raised before the hit is delivered (`0x00240A28`), so the change takes effect [X].
    The small hit only plays clip 8891 (option 277) and does not interrupt him; the full reaction does.
    - **The full reaction is state 5, not state 6**: bit 8 is the ordinary reaction ([guards.md](guards.md) 4c). His
      template has no clip for state 6.
    - It plays clip **455**, 2.33 s long, but not from end to end [D]. At 0.4 s the clip jumps to a loop at 1.67 to
      1.83 s, and at 0.65 s to one at 2.0 to 2.33 s. It ends itself at 1.42 s; the last 0.25 s run at speed 0.6.
    - *Interpretation:* the loops hold him in the air and then on the ground, and the game moves the clip on (to
      0.42 s, then to 0.67 s) when he lands and when he stops sliding. That gives **about 1.6 s plus the time in the
      loops** [I; the code that leaves the loops was not read, and nothing was timed in play].
    - It throws him back 519 units. From 1.08 s to its end a contact part around him (25134) costs Murray 3.
  - **His speeds** [D: root travel of the clips; R: a guard moves by his clip's travel]:

    | Moving | Clip | Speed |
    |---|---:|---:|
    | **chasing** (states 47, 49, 51 and 60), out of the tar | 8938 | **1,400** |
    | walking (state 14), out of the tar | 9156 | 208 |
    | stepping back; to the side, out of the tar | 8940; 8942, 8944 | 1,000; 900 |
    | any of these **in the tar** | 145507 to 145513 | **200** |
    | mode 14059 | 145469 | 660 |

    So he is much faster than Murray outside the tar. Pursuit range 1,500 near and 2,000 far in 92484, else 500 and
    650.
  - **His strikes** [D]. Each mode gives him some attack objects (class 142). An attack is allowed in its distance
    range (option 397), and plays one of its clips; the weights are the numbers in brackets [I].

    | Mode | Attack | Distance | Clips |
    |---|---:|---|---|
    | 92484, stage 1, free | 145440 | 400 to 1,000 | charge |
    | 140525, stage 1, in the tar | 145444 | 0 to 600 | slam (1), swipe (2) |
    | | 145442 | 400 to 1,100 | 145522, tar balls |
    | 140571, stage 2, free | 145435 | 400 to 1,000 | charge (2), 148057 (1), a voice clip timed like 145527 |
    | 140570, stage 2, in the tar | 145438 | 0 to 750 | slam (1), voice (1) |
    | | 140569 | 0 to 2,000 | voice |
    | | 145442 | 400 to 1,100 | 145522, tar balls |

    | Clip | Length | Hits during | Part, kind, amount |
    |---|---:|---|---|
    | 148055, charge (1,000 forwards) | 2.33 s | 1.00 to 2.00 s | 25132, `0x200`, **5** |
    | 148058, slam | 2.17 s | 1.25 to 1.42 s, then 1.42 to 2.00 s | 9661, `0x400`, **5**; then 145429, `0x200`, **5** |
    | 148059, swipe | 1.75 s | 1.00 to 1.33 s | 25132, `0x200`, **5** |
    | 145527, voice | 3.00 s | — | projectile `voicestream_ammo`, `0x200`, default amount **10** |

    The tar balls (`gooball_ammo`) are also kind `0x200` with the default amount 10. The default comes from the
    projectile set-up (`0x0014BFE4`) [X]. Murray has 60 health ([characters.md](characters.md) 5a). After a hit he
    can't be hurt until 0.5 s after his reaction, so the slam's two parts cost him 5 once. The clip names are
    descriptions [I].
  - **While he is reacting** the state masks of [guards.md](guards.md) 4c apply. He keeps the defaults: during a
    full reaction only kinds in `0x20F800` pass (the Triangle punch and the shock wave, not the Square punch), and a
    second such hit in the same reaction does not [X for the masks and defaults].
  - **The boss's modes** (`v_lion_boss` module 0, custom method **1819** (mode, target)):
    - each mode shows objects, sets animation overrides (394 / 395), his dodge decks (499) and his no-damage flag
      (389);
    - **in the tar** (modes **140525** and 140570): 389 is false and 499 gets (1, 0);
    - **out of the tar** (**92484**, 140571, 14059): 389 is true and 499 gets (0, 1); 92484 also sets chase
      distances (436 / 437 = 1,500 / 2,000).
    - modes 147881 and 147882 also have 389 false; 147881 has the (0, 1) decks.
  - **Being stuck in the tar is what makes him vulnerable** [D for the values; X for the effect]:
    - **389** (+0x2C4): while true, the hit routine sets the amount to **0**. Out of the tar he can be hit and he
      flinches, but loses no health.
    - **499** (stream option 372) is **not a hit filter**. It fills the **dodge deck** of an attack: the weights of
      "do nothing" and "dodge" ([guards.md](guards.md) 4c). (1, 0) = never dodges, in the tar; (0, 1) = dodges every
      warned attack, out of it.
  - **140522 / 140523 are tar-pool triggers, not thrown objects** [D]:
    - Placements 140136 and 140137 copy group **`v_tar_pool`** (a tar surface, class 101, a pool state machine
      140530 of class 132, and two class-21 triggers).
    - **140523** counts **object 26, Murray** (bind option 480); **140522** counts **class 58** (guards, so the
      boss; option 483).
    - Task events 29 and 30 are script events 5 and 6 on the trigger: enter and leave.
    - The stage modules react as follows:
      - **Murray enters 140523:** set alarm **140524** in the stage script (2501 / 2506; 140547 in 2504);
      - **the boss enters 140522:** boss 1819 → **140525** (stuck, 140526 as target);
      - **the boss leaves 140522:** 1819 → **92484** (stage 1) or 140571 (stage 2), with target 140527 unless
        the boss's 424 is 5.
  - **What the player does** (scripts 2501 and 2506, Sly's runner) [D]:
    - Hint 1400 (1401 in 2504) is shown, and markers 140534 / 140535 (140560 / 140561 in stage 2) are added.
    - Sly is held at a **tar valve** (placements 140533 / 140543 / 140546 in stage 1, 140572 / 140576 / 140579
      in stage 2, copies of `v_tar_valve`).
    - The script waits for **alarm 140524**, Murray standing at the pool.
    - Then the valve's state machine (140536 → 140537, then 1875) and the pool's (140530: 140531 → 140538 →
      121714) run: the pool fills with tar.
    - The loop goes round the three valves.

    *Interpretation:* Murray lures the boss into the pool while Sly opens a valve; the boss is stuck in tar and
    Murray beats him [I].
  - **2503** (transition): 2504 stops 2499, plays lines 1392, 1393 and 1360 to 1362, waits for alarm 140547 at
    pool 140137, then **2503 → 2**. **2505** then runs 2506 on pool 140137.
  - **After stage 2:** 1819 `t1_heist_complete` (1399) runs **2509**:
    - the boss's command lists 2507 / 2508 and lines 1363 to 1365;
    - the screen fade **2510** (class 138), then **1819 → 2**.

    The job is complete (1819 is its last task; 1367 is not set, so 1819 is closed). The job's **1381 fires
    exit 2052** to `dvd_menu` with movie `0x135`, the episode end (level-flow.md 4.5). 1819's successors 2512
    (`m1_map`) and 2515 (`t1_complete`) become available.
- **Bomb counter** (job 2717, v_gauntlet, called on event 24 by each bomb task with its marker and objects):
  - it sets the marker's 248 to 1755 (done) or 1754, and calls 2721 / 2722 on the objects;
  - when the task has just reached 2 in live play, it adds 1. On the sixth bomb it advances timer object 140134
    (its 1960, 1983, 1898); otherwise it calls its 1897;
  - lines 1415, 1416 and 1417 play through script 2444 at counts 1, 3 and 5.
- **Open:**
  - what classes 70 (2463) and 1062 are;
  - what event 77 / 81 mean for 2430;
  - which contact kind Bentley's bomb blast (class 114) carries: kind `0x100` is assumed, not traced [I];

**Clearing the job and task keys** [X]:

- The keys are written only by the current-job setter (`0x0018AA48`) and the current-task setter (`0x0018AAB8`):
  game +0x1498 and +0x149C hold the OID, or −1 for none (saving.md 3).
- **A task that stops being current clears the task key.** `0x00188928` (called from `0x00188620`, "stop being
  current if current") calls the setter with none.
- In live play (mode 0) the state setter (`0x0018A3E8`) calls `0x00188620` whenever a task's new state is **0
  or 3**. So **closing the current task**, as when the job's last task 2327 closes, clears +0x149C to −1. In mode
  1 (restoring) this follow-up is skipped.
- **A job that ends clears the job key.** The job end (`0x00186298` → `0x00186610`) calls the job setter with
  none.
- **When a task's play count rises** (+0x54, script ID 1277, tested by 1888) [X: `0x00188658`]. It rises by 1, and is
  saved, each time the task **becomes** current **in a world of its own** (+0x40 = 0) in a mode other than 3.
  - In another world the task does become the current task, but nothing else happens: no count, no task event 39, no
    script event 22, no start actions.
  - The restore at a world start makes it current again in mode 1, and that does count. The count is raised before task
    event 39 and script event 22 are.
  - A task that is already current is not counted again. The count goes back to 0 when the task is reset
    (`0x00188D50`, `0x0018A4EC`).
  - **Example: 2488.** It becomes current in v_canal (not its world): count 0. The restore in v_ext makes it 1, so
    script 2489's test 1888 passes and the boss's intro plays. After a retry from the checkpoint the count is 2 and
    the intro is skipped.
- **Make-current does not test the state.** `0x00188540` returns early only when the task is already current.
  The world start's step 2 relies on the keys having been cleared, and does not refuse a closed task.
- So a build that still holds 2327 in the key after the exit is missing the "state 0 or 3 → stop being current"
  follow-up (or the job-end clear). The exit itself does not touch the keys.

**m1_canal_chase** (tasks 2331 to 2350) [D] [I where marked]:

| Task | World (1401) | Character (1402) | Script (1408) | What happens / what completes it |
|---|---|---|---|---|
| 2331 `t1_canal_chase_intro` (waypoint 140821, checkpoint 139815) | 3 v_ext | 25 Bentley | 2332 | opens the binocucom on Bentley at 24 (`0x46`), plays lines 1080 to 1086 and the boat set-up, then requests 2331 → 2 and **fires exit 2047 to v_canal** (point 424) |
| 1804 `minigame_intro` (1399) | 4 v_canal | 25 | 2333 | requests 1804 → 2 at once, starts 2336 (the minigame) and 2337 (a hook loop every 0.2 s), and plays the intro cameras (line 1087 the first time, test 1888) |
| 2334 `overheat` | — | — | 2335 | line 1088 the first time (1888), then 2334 → 2. *Interpretation:* a one-time tutorial line, made current when the gun first overheats [I] |
| 2341, 2343, 2345 `enemy_1` to `enemy_3` | — | — | 2342, 2344, 2346 | each starts 2340 (line 1089 or 1090, chosen by hook conditions 139859 / 139860) and then requests its task → 2. *Interpretation:* each is made current when that enemy boat is sunk [I] |
| 2347 `minigame_complete` (1399; prerequisites 2341, 2343, 2345) | — | — | 2348 | a slow-motion ramp (`0x1D`), cameras, line 1091, activates checkpoint 2349 (`0x12`), restores the time scale, requests 2347 → 2 and **fires exit 2045 to point 51592** |
| 2350 `complete` (1399) | 3 v_ext | 25 | 2351 | the closing scene in v_ext (Bentley removed and re-added, lines 1075 and 1076); successor 1826 |

- **The minigame (script 2336)** [D]:
  - it gives **player 0 control of object 2003** (`0x13` (2003, 0)). 2003 is a class-49 controller in group
    `v_boat_player`;
  - it starts the boat-art scripts (50657, 139819) and an animation (139836, flags 8);
  - it shows hint 1092 until alarms 139838 and 139839 are both set.
- **The boat** is object 139806 (class 47, `v_boat_player` module 0). Its state is kept in the controller 2003:
  **939 = maximum hull and 940 = current hull**. On each start (event 17) the hull is refilled to the maximum.
  - **Taking damage** (event 12, a hit on the boat, when the hull is above 0 and the player is not held):
    - the controller rumbles (operation 138, pattern 10 for 0.5 s; an earlier version said the camera shakes);
    - the hull loses the hit's amount (the hit record's 124), or all of it if the hit is fatal (125);
    - dropping below 25 % starts the warning object 150018;
    - at 0, effect 37190 plays, the boat removes itself, and Sly (24) and Bentley (25) get method 130 with (256, 0,
      #t, boat). *Interpretation:* the fail and retry [I];
    - otherwise the hit reaction 150009 starts.
  - **How much each hit takes** [D] [X]. The hull is **100** (option 937 on 2003), and **every hit takes 10**, so the
    tenth sinks the boat:

    | Source | Kind | Amount |
    |---|---|---:|
    | a crate, bridge, gondola or police boat he runs into | `0x200` | 10 |
    | the boss boat's mine and shocker | `0x200` | 10 |

    - Only kinds `0x100` and `0x200` are accepted (option 53).
    - Correction: the crews and the boss do not shoot in this chase, see **The enemy boats, complete** below.
    - **The amount is not scaled by the difficulty help.** The scaling applies to a target of class 49, and the
      target here is the boat 139806, class 47 (`0x00172268`).
  - **Firing:** the boat takes an instance of projectile placement **150052** (`v_boat_player_missile`, class
    89) with script ID 825. It calls 2749 / 2748 on the art script 139819 for the heat counter [I: the overheat
    gauge]. The rest of the firing code was not decoded here.
- **Enemy boats** (`v_boat_enemy`, class-111 body 150654, module 0) [D]:
  - health 100 in the module (s2415 / s2416), but script 2337 sets it to **40 to 60** at the start (custom method 1941);
  - on event 19 (hit by a projectile), when the projectile is class 89 its damage (549) is subtracted, and the
    health bar (screen object, 1153) is updated;
  - at 0 the enemy's crew object is re-parented and hidden, and 150681 (the sinking / defeat object) is placed
    and started (41, 544).
- **The boat's frame update** (`v_boat_player` module 0, event 1, decoded) [D]. The pad is the controller's
  object 943 (s6506). Built-in calls on it: 1079 (button held), 1078 (button pressed within 0.1 s), 1072 (stick
  value), 1074 (stick magnitude). The meaning of the masks is from the pad layout [I].
  - **Forward motion is not the player's.** The boat sits under an owner (+0x10, s1665) that carries it along
    the canal. The script only sets the boat's own velocity (script ID 194) to (0, lateral, vertical).
  - **Vertical:** vertical = clamp(owner z − boat z, −1,500, 1,500), so the boat follows the owner's height.
  - **Steering (lateral):**
    - when |stick| > 0.2, lateral −= stick × 1,000 / k, where k = 4 normally and 12 in the air (state machine
      150013 not in 152160), then the result is clamped to ±1,000. The lean state is 1 or 2 by the stick's
      sign;
    - otherwise lateral × 0.89 each frame;
    - lateral resets to 0 when it changes sign.
  - The two wake effects 150043 / 150038 follow the lateral speed (none below 50).
  - **Jump:** button mask `0x40` pressed sets state machine 150013 to 15663 (lean state 3 in the air) and sets
    alarm 139839 on the hint script. Triggers 139802, 139805 and 150109 (modules 1 to 3 of
    `v_canal_canal_chase`) force the same jump on any newly entering member (ramps).
  - The animation rate (state machine 150011) follows 1 + stick + (distance to the owner's goal / 400), clamped;
    the art script 50657 gets the lean state (2750).
  - **Heat gauge:** screen object 150062, value 1 when overheated, else a lerp by heat / 100 (part 892).
- **Firing and heat** (same module) [D]:
  - while button mask `0x80` or `0x08` is held, the time is past the next-shot time, and the gun is not
    overheated, the boat **fires**:
    - it takes a missile instance of placement 150052 with ID 825;
    - it lifts it by 2 when not in the jump state, sets its damage (549) to 1, and re-parents it to the world;
    - it gives it velocity (16,000, 0, 0) in its own frame;
    - the next shot is allowed 0.1 s later, so 10 shots a second;
  - **heat** rises by 3 per shot (at most 100). At **100** the gun is **overheated** and stops firing;
  - while the button is not held, heat falls by 0.75 per frame. **Overheat ends below 80**;
  - at heat ≥ 60, script 139807 runs (a light rumble, operation 138, pattern 0 for 0.01 s; an earlier version said a camera shake); otherwise it is stopped;
  - the first shot sets alarm 139838 on the hint script (the tutorial). The art script's 2749 / 2748 mark a
    shot and a reload [I].
- **What makes the side tasks current** [D]:
  - **Overheat 2334:** job 2329's module (v_macro module 76) answers task event 29. When the object is **script
    139807**, which starts when heat reaches 60 (and a script start raises event 5, scripts.md 7.4), and 2334 is
    available, it requests **2334 → 4 (make current)**. 2334's script then plays line 1088 the first time and
    closes it.
  - When the object is the **boat 139806** (its event 5 is raised when the hull reaches 0), the job calls its
    method 1260 with (−1, 2338): the failure path [I].
  - **Enemies 2341 / 2343 / 2345:** modules 7, 6 and 5 of `v_canal_canal_chase` are override modules, attached
    to the enemy copies through their placements. On event 5 they call the handler they replace (built-in 141) and
    then **request their enemy task → 4**. Each enemy task's script (2340, then a request for 2) closes it at
    once. *Interpretation:* an enemy boat gets event 5 when it is defeated [I: the raise was not found in the
    enemy module itself]. Lines 1089 and 1090 are chosen by how many of the three enemy tasks are still at
    state 1 (2340's module: 0 left or 1 left).
- **Enemy boats:** damage per player missile is 1, so 40 to 60 hits (correction, below); the defeat object 150681 is placed
  at 150682 (v_boat_enemy module, above).
- **The owner that carries the boat** [D]:
  - The boat's owner is **139840** (class 47, `v_canal_rig`). Script 2336 applies the clip **139836** with flags
    8 (`0x16`).
  - That clip is **104.63 s** long and moves two objects along keyed position tracks: 139840 and 149995. Each
    closes on itself: the track starts and ends at (65, −11,815, 0), a loop round the canal.
  - Sampled over 1,046 steps the loop is **314,065 units** long, run at a **steady ≈ 3,000 units/s**
    (10th to 90th percentile 2,980 to 3,022). There is no deliberate speed-up or slow-down.
  - The track keys only position; heading follows the motion [I]. 149995 runs alongside, about 1,560 units
    away. *Interpretation:* the chase camera's or the pacer's carrier [I].
- **Enemy boats** (`v_boat_enemy`, class-111 body 150654) [D, partial]:
  - the enemy keeps a crew member taken from a pool (option 2737's object, script ID 1207 to take, 1209 to place)
    through custom method 1954. It poses it with command list **150691**, a single 743 (play clip 56517,
    flags 8), and sets its options 69, 951, 435, 449, 421 and 482. Method 2735 returns the crew member;
  - **defeat:** at health 0 the crew member is re-parented and hidden, and object **150681** (class 89, a
    projectile body) is moved to anchor 150682, added and started (544). *Interpretation:* the sinking
    explosion [I]. Below half health, and on ordinary hits, the hit flag 1110 = 1 is set.
- **Placements** [D] (correction). The enemy boats are copies of `v_boat_enemy` placed by **139842, 139845 and
  139848** in `v_canal_canal_chase`. Their binds attach override modules 5, 6 and 7 and set 2736 (2330, the
  health-bar screen object), 2738 (139853, 139852, 139851, the bar's part) and 2737 (150689, 150687, 150685).
  Those last three are placements inside `v_boat_enemy` of **`ecto_swarmer` guards (class 58), the crews**,
  each bound with an option-8 property. The copies are removed at the start (option 27 on the placement); script
  2337 adds them.
- **The enemy boats, complete** [D: script 2337 and its module, v_macro 79]. This answers what was open here.
  - **Appearing.** Script 2337 runs from the start of the minigame until the end. When it starts it puts the three boats in
    the world and fills their three bars. Each boat's health becomes **60 − 20 × h**, with h the difficulty help of 0 to 1
    (built-in 107). Each boat gets its crew member.
  - **Moving.** Each boat hangs on its own carrier, which is moved by its own looping clip along its own lane of the canal:

    | Placement | Carrier | Clip | Length |
    |---|---|---|---:|
    | 139842 | 139843 | 139844 | 95.78 s |
    | 139845 | 139846 | 139847 | 95.92 s |
    | 139848 | 139849 | 139850 | 95.72 s |

  - **Keeping the distance.** Every 0.2 s the script looks at the boats that are still there, in the order of the table. The first
    should be **1,800** in front of the player's carrier 139840, the second **2,600**, the third **3,300**. When a boat is sunk, the
    others move up in this order. With d the distance between the two carriers and t = (d − wanted) ÷ 800, kept from −1 to 1, the rate of
    the boat's clip is **1 − 0.75·t + 0.25·t²**: 1 at the right distance, 0.5 when it is 800 too far, 2 when it is 800 too near.
  - **No shooting.** The crew member is held in place and plays the loop 56517, which contains no shot. The attacks of its template reach
    800 at most and the boats stay further away [I for the conclusion]. So the player is hurt only by what he runs into.
  - **Sinking.** While health is left, the module cancels each hit (1110 = 1). The hit that takes the last health is not cancelled, so it
    breaks the boat like any object of class 111, and that raises **event 5** for the override modules 5 to 7.
  - **Jumping** at the ramps: triggers 139802, 139805 and 150109 are for these three boats. They make a boat jump as it enters.
- **The obstacles** [D]. About 170 placements in `v_canal_canal_chase` hang under the holder 139809.
  - **Which ones are there.** On the first try the job's method 2698 takes away 139795 to 139805, near the start, so
    that the talk is not disturbed. On a retry it takes away only 139795 to 139802. It also puts the box 139808 at (0, −43720, 0), half size 2904,
    in the world. When the player's boat enters it, one round later, 2699 brings the removed ones back.
  - **Being hit.** Running into a crate, a bridge, a gondola or a police boat gives the player's boat a hit of `0x200`, 10. A shot breaks a wooden
    crate and a gondola. A metal crate or a bridge refuses it.
  - **Hanging crates** (`v_canal_box_metal_hanging`) hang on a rope; their method 2739 lets them fall after the delay 2740 and
    puts them back after 2741.
  - The two signs at an intersection turn with triggers 149768 and 149773. Decoration.
- **The camera** [D]: the camera zone **149999**, 12-cornered, about 7,919 to each side, hangs on the player's carrier 139840 and so goes with
  him. Its values: 225 = 3; 205 = −100; 206 = (−600, 1, 0); 208 = (0, 0.25, 0); 210 = (300, 0.5, 0); 213 = −0.5; 218 = 0.25 to 0.25,
  0.5; 230 = 100; 241 = 0.8; 228 and 231 on. After option 242 comes a second set: 241 = 1; 206 = (−450, 1, 0); 210 = (350, 0.5, 0); 213 = −0.75; 221 = 0.0925 to
  0.0925 ([options-by-class.md](options-by-class.md) 2.1).
- **Losing**: script 2338 stops the enemies' hits, stops 2336 and runs the slow-motion end 2339.

**The boss boat of 2485, complete** [D: `v_boat_lion_boss` module 0, `v_canal_heist` 1 to 11, scripts 150827, 150829, 150831]

- **Health 150 − 75 × h²**, set by script 2482; one missile takes 1. His carrier keeps 2,200 in front of the player. The clip of the
  carrier is 87.95 s long.
- **He has one mode at a time.** Boxes along the canal change it when his boat enters them:

  | Mode | Script | What he does | Boxes |
  |---|---|---|---|
  | singing (at the start) | 150827 | loops clip 145458; harmless | 150800, 150802, 150806, 150808 |
  | shockers | 150829 | plays clip 145460 (1.0 s) again and again; after each one a shocker is dropped, in turn of the two kinds 147877 and 147878 | 150804, 150810, 150814 |
  | mines | 150831 | plays 145464 (1.0 s) once, then 145462 (0.3 s) again and again; after each one a mine is dropped | 150798, 150812, 150816 |

  A change sets alarm 152284 in the running script; it ends after its present clip, and the new one starts.
- **Mine** 145355: let go at the stern with the boat's place; sideways speed random from −100 to 100, spin about x and y random from −3 to 3 rad/s,
  gravity −2500. It goes away after 10 s. Touching it gives the player's boat `0x200`, 10. A missile's hit is refused.
- **Shocker** 145391: gets **0.45 of the speed of the player's carrier**, along the canal, gravity −2500; it goes away after 10 s. Its electric
  arc 145415 looks for the player's boat (139806). Touching it gives `0x200`, 10 and ends the shocker.
- At a tenth of his health script 2479 speaks a line. His health reaching 0 breaks the boat, as with the enemies.
- Octavio and the driver are guards that are only held in the boat and posed. He fires no shots here.

**Back-filling prerequisites: on every request, not on the restore** [X]:

- Every state change made by a request goes through `0x00189B08`. That routine first collects the affected tasks
  (`0x001899F0`), then sets each to its pending state (+0xF8) through `0x0018A670`. The callers are:
  - ordinary requests (`0x00189300`);
  - forced requests (`0x00189500`, used by the task methods 1314 to 1317 and by state −1 / 4 forcing);
  - the job routines `0x00187118` and `0x00187270`;
  - `0x0018A0D0`.
- The restore (`0x00188CB0`) and step 2 of the world start call the state setter directly, without back-fill.
- **The collector**, for a new state n. Each prerequisite p that has no pending state yet and whose state is below
  the target is raised to the target, and the same is done for p's own prerequisites:

| New state n | Target for each prerequisite p |
|---|---|
| 1 or 2 | p has no job: 3 (closed). p has the **same** job as the task: 2 (done). p has another job: 3, unless that job's 1361 (keep open) is set, then 2 |
| 3 | 3 |
| 0, 4, 5 | none |

- **Ordinary (checked) requests** (`0x00189300`) allow only these moves; anything else is refused and announced
  (`0x00188868`):
  - 0 → 1, only when the prerequisites hold (`0x00189008`);
  - 1 → 2 and 1 → 3;
  - 2 → 3.

  A closed task (3) never changes. A request for 3 on a task that has a job is turned into a request for 2. State
  −1 means 4 (make current), and 5 means stop being current (section 4.1b).
- **Command `0x1E` is a checked request, not a forced one.** Its handler (`0x0022776C`) passes its one (task,
  state) pair to `0x00185908`, which issues `0x00189078`, an ordinary request. Use-point pairs (option 1170) take the
  same path [X]. Exit and arrival pairs (options 841 and 847) are expected to as well [I: through the same pair
  routine, not traced].
- **Script 2061's (2418, 3) at a new game** [D]. Task 2418 `t1_title_after_chalktalk3` has no job and prerequisite
  1827 `t1_chalktalk3`, which in turn has prerequisites 2405, 2166, 2184 and 2221. At a new game 2418 is locked
  (0), so 0 → 3 is **refused**, and nothing is closed or back-filled. Later, when 2418 is available, closing it
  closes 1827 and the tasks before it. That is the game's rule: turning off back-fill is not needed once 0x1E is
  treated as a checked request.

**So yes:** after a load, or on arriving at a checkpoint (which is a world start), an available task with 1399 set
becomes current even though it did not just change to available. For `t1_recon_cell_dialog` (2091) in
v_interpol: once 2089 is done, 2091 is restored as available, and step 3 makes it current.

During play, outside the world start, the checkpoint tasks are applied as ordinary requests
(`0x00185908`, per pair (task, state)). A task reaching state 1 that way goes through the normal "becomes
available" rule.

An engine whose rules make a task current only on the change to available must add step 3 to its world-start or
restore pass. The four rules: scan the available tasks; take the last one with 1399 set that is not current; make
it current with a forced request; repeat while requests are pending.

### 4.1b Requests for 4 and 5, and the successor update [X]

- **A checked request for 4 (or −1)** (`0x00189300`) depends on the task's state:
  - **0 (locked):** the prerequisites are tested (`0x00189008`). If they hold, the task is set to 1 and then
    made current. If not, the request is refused and announced (`0x00188868`).
  - **1:** the task is made current (`0x00188540`). That first stops the current task (`0x00188620`), then runs
    the "becomes current" routine (`0x00188658`, section 4).
  - **2 or 3:** nothing happens, with no notice.
- **A request for 5** calls `0x00188620` and **never changes the task's state**. If the task is the current one
  (global at `0x004794C8`), `0x00188928` runs:
  - clears the current task;
  - broadcasts **task event 40** and applies switch group **5** ("stopped being current");
  - removes the objective prompt and raises **script event 23** on the task.

  A task that is not current is not affected. (Before those steps, a test `0x002845B0` can send the call to the
  job routine `0x001871C0` instead; that branch was not traced.)
- **Prerequisites hold** (`0x00189008`) when every prerequisite is at **2 or more**, or at **1 with 1398 set**.
- **The successor update** (`0x0018A778`) [X, re-read against the code]. Applying a state (`0x0018A670`) first
  returns at once if the task is **already in that state**: no setter call, no successor update. Otherwise it
  calls the state setter (`0x0018A3E8`, which never refuses), then runs the update for each successor (count
  +0x90, list +0x94) with the task's new state n. A successor that has a **pending state** of its own (+0xF8 ≠ −1:
  it is part of the same request batch) is skipped. For the others:

  | n (the prerequisite's new state) | What happens to the successor |
  |---|---|
  | below 0 | nothing |
  | 0 or 1 | set to **0**, whatever its state (also from 2 or 3) |
  | 2 or 3, and some prerequisite of the successor is below 2 | set to 0 |
  | **exactly 3**, and every prerequisite is at 3 **and** has a job (+0x6C non-zero) **equal to the successor's job** | set to **3** (closed) |
  | 2 or 3, otherwise | 0 → **1**; 1 and 2 kept; **3 → n** (so a closed successor drops to 2 when n is 2) |
  | 4 or more | nothing |

  - "In its own job" is per prerequisite: the prerequisite's job pointer equals the successor's, and is not null.
    A successor without a job is never closed this way. A prerequisite done at 2 never triggers the close, only n
    = 3 does.
  - This test counts only states 2 and 3. **1398 is ignored here**: a prerequisite that is only "available,
    counts as done" lets a request open the successor, but does not open it by itself.
  - Each change applies the same routine to that successor, so the update runs down the chain.
  - **Not run by the restore:** the world-start restore and step 2 call the setter directly (section 4.1a), so
    loading never relocks or closes successors.
- **Where a prerequisite can drop below 2 in the game.** Checked requests never lower a state (only 0 → 1, 1 → 2,
  1 → 3, 2 → 3 are allowed), and a request for 5 does not change the state. Lowering takes:
  - a forced request (methods 1310, 1314 to 1317);
  - the job reset (section 4.1, 1367 = 2: first task → 0);
  - or a direct set.

  For example, nothing on the disc lowers m1_recon's 2086 after script 2087's `(2086, 2)`: the only references to
  2086 are task and job lists, waypoint 121540 and that script [D]. Likewise m1_follow's 2266 only gets `(2266, 2)`
  from 2267 [D], so 2268 is opened (0 → 1), not closed. A port that sees 2089 relocked or 2268 closed is lowering
  or closing those prerequisites somewhere the game does not. Likely places: a request for 5 handled as "back
  to 1", successor updates run during the restore, or a request for 3 on a job task not turned into 2.

### 4.2 Mission waypoints (class 120) [X]

The object that task option 1407 names (for example object 121540) is a **mission waypoint**, class 120 (Sly 2's
job marker). Walking into it is what matters: the waypoint reads no button and shows no prompt of its own.

**Options** (field offsets in the object) [X]; counts over the disc [D]:

| Option | Field | Default (set at load, `0x00281AD0`) | Meaning |
|---:|---|---|---|
| 1486 | +0x130 | 0 | **kind**: 0 a job's start waypoint (counts only while no job runs), 1 a waypoint used during a job, 2 a waypoint that also counts only while no job runs (Sly 2's vault marker kind [R]), −1 a fall-back for command `0x69` (below). Disc: 1 ×50, 0 ×16, −1 ×9 |
| 1483 | +0x134 | 49 | the class test that the player's controlled object must pass ([object-stream.md](object-stream.md) 3.1): 49 is true for 49 to 88, 51 (on 15 waypoints) for 51 to 57 |
| 1484 | +0x138, +0x13C | 300, 500 | the **enter radius** and the **leave radius** (on the disc: (150, 400) twice) |
| 1488 | +0x148 | | the anchor object (class 3) |
| 1489, 1490, 1491 | +0x14C to +0x154 | | the three drawn parts: icon, line, base (class 47) |
| 1487 | +0x198 | | a flag (2 waypoints) |
| 1492, 1493 | +0x19C, +0x1A0 | 255, 255 | two masks; +0x1A0 is the mask that command `0x69` tests (below) |
| 1494 | | | a method, (1, 4500) twice |
| 1495 | +0x1AC | 5000 | a distance (1000 once) |

**Each frame** (the update at `0x00281C50`) [X]:

1. Take player 0's controlled object (`0x001F4AD0`). Unless it passes the test for the class in
   +0x134, the player is not in.
2. The player is in when its distance to the waypoint is below the enter radius, or below the leave radius once it
   is already in (the flag at +0x144). This gives hysteresis.
3. Kinds 0 and 2 never count as in while a job is running (game state +0x4044).
4. A class-51 player is checked further: one field (+0x33C) must be −1 and one of its methods must not answer 2.
   *Interpretation:* the player must not be busy, for example carrying or in a move [I].
5. When the in/out state changes, the waypoint stores it and raises **script event 5** (entering) or **6**
   (leaving) on itself.

**What the event does** [X]: the shared event handler (`0x001C86B8`) first passes the event to the
object's own script, then **broadcasts a task event**: code **29** on entering and **30** on leaving, with the
waypoint as the object (`0x001854C8` on the game state at `0x0036C700`). These are Sly 2's arrival events 0x1A and
0x1B.

**Who receives the broadcast** [X: `0x001854C8`], in this order:

1. `0x001855F0` (code 12 only; the defeat path).
2. The level values (`0x00171AA0`, which reacts only to codes 12, 16, 32 and 41).
3. Every task in the available-task list (`0x00479498`, linked through +0x78; 4.1a) whose job (+0x6C, option 1391) **equals the
   current job** (`0x004794A4`; both may be none). The task must also pass `0x001880F0`: its +0x40 is 0 and its
   state is not 3. Such a task gets **script event 20** with the values (code, object) (`0x00189DF8`). This is
   Sly 2's event 17.
4. Every object in the **task-event listener list** (`0x00479B98`) gets the same script event 20 with (code, object)
   (`0x001772D8`). Only **class 147**, the macro-package objects of the `*_macro` groups, joins this list: entering the
   world adds it (`0x00177220`), and leaving the world takes it out (`0x00177258`).
5. The current job, if there is one (`0x00186730`).
6. The sequence at `0x004BC230` (`0x002849A8`).

So, with no job current, a task that belongs to a job (such as `t1_recon_intro`) does **not** hear code 29. The job
is started by a **macro-package module** that listens to every task event [X for the delivery; the module's body is
data to decompile].

**Test vector: `t1_recon_intro` in v_ext** [D] (world 3, `03_v_ext`):

- Waypoint object 35785 (`mission_start_jt`, class 120) is placed by placement 121540 in group `v_ext_recon`.
- Task **2086** (class 169, group `v_macro`, world filter 3, no module of its own) holds 121540 (option 1407).
- The listeners in v_ext are the two class-147 objects of `v_macro`: **2058** (module index **4**, no filter) and
  **2228** (module index **57**, world filter 3).
- Their handlers for event 20 must test code 29 and the waypoint, then make task 2086 current (Sly 2's macro
  modules do it with a task-state request). Making the job's first task current begins the job (Sly 2's rule
  [R]).
- To answer exactly what they call, decompile v_macro modules 4 and 57 of v_ext. With a script interpreter, deliver
  event 20 (29, the waypoint) to objects 2058 and 2228.

The waypoint's own script is a second possible handler. It receives events 5 and 6 before the broadcast. Object
35785 names **module 0 of its group `mission_start_jt`**, and placement 121540 names none [D: the records' module
indices]. So decompile that module too.

**Custom properties of waypoints: option 8, 1990 to 1992, and 1485** [X] [D]:

- **Option 8** on class 120 is a load-time method with two arguments: (property ID, value). Its handler
  (`0x00100610`) calls `0x0013B750(object, ID, value)`, which stores a **custom property** on the object. IDs from
  1,816 up live in the object's property store ([scripts.md](scripts.md) 5), where scripts read them back. A
  loader that skips option 8 leaves these properties missing.
- Values across the disc on class-120 bodies: (1843, 14259) ×43, (1990, −1) ×16, (1992, −1) ×15, (1991, 24) ×7.
- **Test vector, v_ext** (decompressed `03_v_ext`):
  - Waypoint body 35785 (`mission_start_jt`) carries three option-8 entries, near `0x139156` to `0x139176`:
    1990 = −1, 1992 = −1, 1991 = 24. The entry bytes are `08 00 15 00 c7 07 06 00 18 00 00 00`: option 8, a
    `u16`-tagged ID, then an `s32`-tagged value.
  - Placement 121540 (`v_ext_recon`) carries one entry, `08 00 15 00 c6 07 06 00 26 08 00 00`: **1990 = 2086**,
    the task `t1_recon_intro`. Placement options apply to the placed copy (Sly 2's rule [R]).
  - So the loaded waypoint should have 1990 = 2086, 1991 = 24 and 1992 = −1.
- Meanings, as the enter handler uses them:
  - **1990** is the task this waypoint starts.
  - **1991** is the character allowed to start it. 24 is Sly's owner code (25 Bentley, 26 Murray, as in the item
    table), compared with the player's option 30 [I: that option 30 returns this code].
  - **1992** is an override object whose method 247 runs instead of the normal path. −1 means none, so the normal
    path runs.
- **1485** (script ID 1364, field +0x140, an object of class 169) has **no stream value** on any disc object. No
  write to +0x140 was found in the waypoint code (`0x00281000` to `0x00283000`) or the task code (`0x00184000` to
  `0x0018C000`), and the load-time setup does not set it. It therefore stays empty (reads as none / −1) unless a
  script writes it through script ID 1364 (not searched). A handler that reads it must cope with none, for example
  by using the task in 1990 [I].

**Game-object checks used by waypoint handlers** [X]. The game object is class 1 in the class option map. Script
option IDs 984 and 1000 are script methods with one integer argument, the player index n:

| Script ID | Stream option | Handler → routine | Returns |
|---:|---:|---|---|
| **984** | 986 | `0x0010AA80` → `0x001F4AD0` | **player n's controlled object** (field +0x110C of player record n; records of 4,544 bytes from `0x0036E740`); value type `0x2031`, an object |
| **1000** | 1001 | `0x0010ADB8` → `0x001A9478` | **whether player n is held**: true when player n's hold count (record +0x1180) is above 0. n = 0 reads player 0, n = 1 reads player 1, any other value adds both |

- The hold count goes up by one for each hold the game takes (`0x001A9630`, the pause and hold used by script
  command `0x1F` and by menus) and down by one when the hold is released (`0x001A96C8`).
- **When the player can start a job:** 1000(0) is **false** (count 0: no script, cutscene or menu holds player 0),
  and 984(0) is the character player 0 controls (in the Venice hub, Sly), not none.
- A handler that requires 1000(0) false refuses while any hold is still open. In an engine that is usually a pause
  or hold taken by a script and never released [I].

## 5. Command-script commands used by missions [R] [X where noted]

Argument letters as in [classes/animation.md](classes/animation.md) 3.

| Command | Arguments | What it does |
|---|---|---|
| `0x1E` | `wb`: task, state | sets a task's state as a checkpoint does (the checkpoint-task path, Sly 2 4) [R] |
| `0x13` | `wb`: object, player index | **gives player n's control to the object** [X: `0x001F4B00`]: player slot n (4,544-byte records from `0x0036E740`) has its controlled object at +0x110C. The old object is told it lost control, the new one that it gained it, and if the new one is a playable character (class-51 family), it becomes that player's current character |
| `0x68` | `ww`: exit, point | fires an exit at an arrival point ([level-flow.md](level-flow.md) 4.4) |
| `0x11`, `0x17` | `w`: script | stop, start another command script |
| `0x0E`, `0x0F`, `0x10` | | wait for, set, clear an alarm (script-to-script signals) |
| `0x12` | `w`: object | **activates one object**; what that means depends on the object's class ([scripts.md](scripts.md) 7.3) [X] |
| `0x6F`, `0x70` | `wb` | take, release an instance of a placement |
| `0x38`, `0x39` | `wf`: object, fade time | add an object to the world, remove it |
| `0x19` | `wwwb`: object, state machine, goal, snap | drive a state machine to a goal |

The full command list and the runner's rules are in [scripts.md](scripts.md) 7.

## 6. Saving [D]

Each job and task is saved under its own name in the save tree, with the keys of sections 2 and 3
([saving.md](saving.md) 2). Restoring follows Sly 2 [R]; the episode-8 forced checkpoint is in
[saving.md](saving.md) 3.

## 7. Open questions

1. The job options still open (1363, 1369, 7), the readings of 1372, 1403 and 1404, and what reads the number given to the job methods 1357 and 1358 (3.2).
2. The fifth argument of 1416 and the seventh of 1417 (always 0 on the commonest values).
3. Whether Sly 3 has a resume-after-loading rule at all.
4. Every [R] rule needs checking in play.

## 8. Jobs by episode [D]

Display names are option 1370's strings, as stored. "First / last" are the first and last task (1364, 1365). "Opened by"
names the prerequisites of the first task: a task without a job by name, otherwise the job it ends. "Counts" marks the
jobs of the executable's completion lists ([saving.md](saving.md) 3) [X]. Jobs are in the order the game opens them; jobs with
the same prerequisite open together. The episode number is the game's own (1 the menus, 2 training, 3 Venice, …).

**Episode 8, Kaine Island, with the prologue**

| Job | Internal name | Display name | Worlds | First / last | Opened by | Counts |
|---:|---|---|---|---|---|---|
| 1797 | `m0_jbintro` | The Cooper Vault | 35 | 1798 / 1817 | 4266 `t0_attract_mode` | yes |
| 4327 | `m6_freesly` | Carmelita to the Rescue | 35 | 1841 / 4367 | 4326 `t6_intro` | yes |
| 4369 | `m6_shark` | A Deadly Bite | 35 | 1842 / 4393 | `m6_freesly` | yes |
| 4396 | `m6_dive` | The Dark Current | 35, 36 | 1843 / 4411 | `m6_shark` | yes |
| 4412 | `m6_car` | Bump-Charge-Jump | 35 | 1844 / 4434 | `m6_dive` | yes |
| 4436 | `m6_biplane` | Danger in the Skies | 35 | 1845 / 4475 | `m6_car` | yes |
| 4479 | `m6_gauntlet` | The Ancestors' Gauntlet | 38 | 1846 / 4504 | `m6_biplane` | yes |
| 4505 | `m6_vault` | Stand Your Ground | 37 | 1847 / 4538 | `m6_gauntlet` | yes |
| 4544 | `m6_boss` | Final Legacy | 39 | 1848 / 1824 | `m6_vault` | yes |

**Episode 2, training**

| Job | Internal name | Display name | Worlds | First / last | Opened by | Counts |
|---:|---|---|---|---|---|---|
| 4577 | `m0_navigate` | (none) | 2 | 4579 / 4594 | 4573 `t0_trainer_intro` | yes |
| 4596 | `m0_climb` | (none) | 2 | 4598 / 4605 | 4573 `t0_trainer_intro` | yes |
| 4607 | `m0_ascend` | (none) | 2 | 4609 / 4619 | 4575 `t0_trainer_second_group_available` |  |
| 4622 | `m0_npc` | (none) | 2 | 4624 / 4666 | 4575 `t0_trainer_second_group_available` |  |
| 4669 | `m0_spycam` | (none) | 2 | 4671 / 4683 | 4575 `t0_trainer_second_group_available` |  |
| 4685 | `m0_bentley_npc` | (none) | 2 | 4687 / 4710 | 4575 `t0_trainer_second_group_available` |  |
| 4712 | `m0_murray` | (none) | 2 | 4714 / 4743 | 4576 `t0_trainer_murray_available` |  |

**Episode 3, Venice**

| Job | Internal name | Display name | Worlds | First / last | Opened by | Counts |
|---:|---|---|---|---|---|---|
| 2085 | `m1_recon` | Police HQ | 3, 7 | 2086 / 2134 | 2083 `t1_intro_outside_safehouse` | yes |
| 2409 | `m1_cops_robbers` | (none) | 3 | 1811 / 2415 | 2408 `t1_cops_robbers_sentinel` |  |
| 2230 | `m1_follow` | Octavio Snap | 3 | 2237 / 2274 | 2136 `t1_post_chalktalk1` | yes |
| 2283 | `m1_gauntlet` | Into the Depths | 3, 6 | 2284 / 2327 | 2136 `t1_post_chalktalk1` | yes |
| 2329 | `m1_canal_chase` | Canal Chase | 3, 4 | 2331 / 2350 | 2136 `t1_post_chalktalk1` | yes |
| 2139 | `m1_turf_war` | Turf War! | 3 | 2141 / 2166 | 1826 `t1_chalktalk2` | yes |
| 2168 | `m1_ball` | Tar Ball | 3 | 2171 / 2184 | 1826 `t1_chalktalk2` | yes |
| 2187 | `m1_run` | Run 'n Bomb | 3 | 2192 / 2221 | 1826 `t1_chalktalk2` | yes |
| 2352 | `m1_disguise` | Guard Duty | 3, 5 | 2353 / 2405 | 1826 `t1_chalktalk2` | yes |
| 2419 | `m1_heist` | OP: Tar Be Gone! | 3, 4, 6 | 2422 / 1819 | 1827 `t1_chalktalk3` | yes |
| 2511 | `m1_map` | (none) | 8 | 2512 / 2514 | `m1_heist` |  |

**Episode 4, the Outback**

| Job | Internal name | Display name | Worlds | First / last | Opened by | Counts |
|---:|---|---|---|---|---|---|
| 2577 | `m2_recon` | Search for the Guru | 8 | 2578 / 2591 | 2576 `t2_intro_outside_safehouse` | yes |
| 2596 | `m2_bridge` | Spelunking | 8, 14 | 2597 / 2621 | 1828 `t2_chalktalk_1` | yes |
| 2805 | `m2_cave` | Dark Caves | 8, 11, 12 | 2809 / 2838 | 1828 `t2_chalktalk_1` | yes |
| 2695 | `m2_dumptruck` | Big Truck | 8, 9 | 2704 / 2721 | `m2_bridge` | yes |
| 2663 | `m2_shaman` | Unleash the Guru | 8 | 1806 / 2693 | `m2_dumptruck`, `m2_cave` | yes |
| 2623 | `m2_claw` | The Claw | 8, 10 | 2627 / 2661 | 1829 `t2_chalktalk_2` | yes |
| 2730 | `m2_bar_brawl` | Lemon Rage | 8, 13 | 2731 / 2773 | 1829 `t2_chalktalk_2` | yes |
| 2780 | `m2_feed_croc` | Hungry Croc | 8 | 2786 / 2796 | 1829 `t2_chalktalk_2` | yes |
| 2839 | `m2_shaman_wayback` | (none) | 8 | 2840 / 2840 | 1829 `t2_chalktalk_2` |  |
| 2843 | `m2_heist` | OP: Moon Crash | 8, 9 | 2845 / 1820 | 1830 `t2_chalktalk_3` | yes |
| 2929 | `m2_map` | (none) | 8 | 2930 / 2932 | `m2_heist` |  |

**Episode 5, Holland**

| Job | Internal name | Display name | Worlds | First / last | Opened by | Counts |
|---:|---|---|---|---|---|---|
| 2983 | `m3_roster` | Hidden Flight Roster | 15, 16, 18 | 2985 / 3016 | 2976 `t3_intro` | yes |
| 3323 | `m3_biplane_multi` | (none) | 21 | 1814 / 3331 | 3322 `t3_biplane_multi_sentinel` |  |
| 3334 | `m3_hack_multi` | (none) | 22 | 1815 / 3339 | 3333 `t3_hack_multi_sentinel` |  |
| 3025 | `m3_frame_b` | Frame Team Belgium | 15, 16 | 3027 / 3059 | 1831 `t3_chalktalk_1` | yes |
| 3061 | `m3_frame_a` | Frame Team Iceland | 15, 16, 17, 20 | 3062 / 3099 | 1831 `t3_chalktalk_1` | yes |
| 3101 | `m3_hangar_defense` | Cooper Hangar Defense | 15, 19 | 3102 / 3135 | 1831 `t3_chalktalk_1` | yes |
| 3140 | `m3_semifinals` | ACES Semifinals | 15, 21 | 3141 / 3152 | 3138 `t3_semifinals_intro` | yes |
| 3202 | `m3_wolf` | Giant Wolf Massacre | 15 | 3204 / 3221 | 1832 `t3_chalktalk_2` | yes |
| 3225 | `m3_muggshot` | Beauty and the Beast | 15, 16 | 3226 / 3248 | 1832 `t3_chalktalk_2` | yes |
| 3160 | `m3_hoverpack_purchase` | (none) | 15 | 3161 / 3161 | 3158 `t3_hoverpack_purchase_query` |  |
| 3164 | `m3_windmill_hack` | Windmill Firewall | 15 | 3170 / 3200 | `m3_hoverpack_purchase` | yes |
| 3255 | `m3_paraglide_purchase` | (none) | 15 | 3256 / 3256 | 3253 `t3_paraglide_purchase_query` |  |
| 3259 | `m3_heist` | OP: Turbo Dominant Eagle | 15, 21 | 3261 / 1821 | `m3_paraglide_purchase` | yes |
| 3341 | `m3_map` | (none) | 15 | 3342 / 3344 | `m3_heist` |  |

**Episode 6, China**

| Job | Internal name | Display name | Worlds | First / last | Opened by | Counts |
|---:|---|---|---|---|---|---|
| 3381 | `m4_recon` | King of Fire | 24, 25 | 3383 / 3438 | 3380 `t4_intro` | yes |
| 3442 | `m4_murray_bounce` | (none) | 23 | 3444 / 3448 | 1834 `t4_chalktalk_1` |  |
| 3449 | `m4_get_job` | Get a Job | 23, 29 | 3451 / 3506 | 1834 `t4_chalktalk_1` | yes |
| 3509 | `m4_van` | Tearful Reunion | 23 | 3514 / 3532 | 1834 `t4_chalktalk_1` | yes |
| 3536 | `m4_webcam_purchase` | (none) | 23 | 3537 / 3537 | 3534 `t3_webcam_purchase_query` |  |
| 3540 | `m4_webcam` | Grapple-Cam Break-in | 23, 28 | 3543 / 3581 | `m4_webcam_purchase` | yes |
| 3584 | `m4_stealing_thiefnet` | Laptop Retrieval | 23, 26 | 3585 / 3622 | 1835 `t4_chalktalk_2` | yes |
| 3629 | `m4_zombies` | Vampiric Demise | 23 | 3632 / 3670 | 1836 `t4_chalktalk_3` | yes |
| 3672 | `m4_rccar` | Down the Line | 23 | 3673 / 3683 | 1836 `t4_chalktalk_3` | yes |
| 3684 | `m4_battery` | A Battery of Peril | 23 | 3685 / 3708 | 1836 `t4_chalktalk_3` | yes |
| 3712 | `m4_heist` | OP: Wedding Crasher | 23, 29, 30 | 3713 / 1822 | 1837 `t4_chalktalk_4` | yes |
| 3806 | `m4_map` | (none) | 23 | 3807 / 3809 | `m4_heist` |  |

**Episode 7, the pirates**

| Job | Internal name | Display name | Worlds | First / last | Opened by | Counts |
|---:|---|---|---|---|---|---|
| 4034 | `m5_map` | (none) | 31 | 4035 / 4037 | 3844 `t5_intro` |  |
| 3848 | `m5_recon` | The Talk of Pirates | 31 | 3852 / 3904 | 3846 `t5_prerecon_lipflap` | yes |
| 4209 | `m5_battle_multi` | (none) | 32 | 1816 / 4217 | 4208 `t5_battle_multi_sentinel` |  |
| 3907 | `m5_love` | Dynamic Duo | 31 | 3908 / 3983 | 1838 `t5_chalktalk_1` | yes |
| 4038 | `m5_jollyboat` | Jollyboat of Destruction | 31 | 4039 / 4066 | 1838 `t5_chalktalk_1` | yes |
| 3987 | `m5_quiet_kill_purchase` | (none) | 31 | 3988 / 3988 | 3985 `t3_quiet_kill_purchase_query` |  |
| 3991 | `m5_treasure` | X Marks the Spot | 31, 32, 34 | 3993 / 4029 | `m5_quiet_kill_purchase` | yes |
| 4071 | `m5_squid` | Crusher from the Depths | 32 | 4074 / 4096 | 1839 `t5_chalktalk_2` | yes |
| 4101 | `m5_dive` | Deep Sea Danger | 31, 32, 33 | 4102 / 4118 | 1839 `t5_chalktalk_2` | yes |
| 4120 | `m5_battle` | Battle on the High Seas | 32 | 4121 / 4141 | 1839 `t5_chalktalk_2` | yes |
| 4219 | `m5_boat_hunt` | (none) | 32 | 4220 / 4221 | 1839 `t5_chalktalk_2` |  |
| 4145 | `m5_heist` | OP: Reverse Double-Cross | 31 | 4146 / 1823 | 1840 `t5_chalktalk_3` | yes |

*Interpretation:* the display names are string IDs 4693 to 4799, two per job (the odd one the name, the even one the job
description, option 1371) [D for the values].

### 8.1 What each job needs for the first time

Mechanics that no earlier job of the story uses, in the order the jobs open, and where they are described. "Complete" means:
enough facts to build it. The two-player jobs come last in each episode.

**Episode 3, Venice**

| Job | New mechanics | Where | State |
|---|---|---|---|
| `m1_recon` | sight and light rules by volume; key and padlock; **tumbler lock** (79); a chase with a companion | 16.1; interactables 5 | complete |
| `m1_follow` | **photo targets**, following without being seen or heard, the ferris wheel | 16.2; interactables 5a | complete |
| `m1_gauntlet` | computer partner in action, doors for two, lasers, defending a partner against the clock | 16.3, 4.1a | complete |
| `m1_canal_chase` | **ships** (88) in a chase: enemy boats, barriers, boss boat | 4.1a; vehicles 7.5 | complete |
| `m1_turf_war` | **playing Carmelita** (60), waves in arenas | 4.1a; characters 13 | complete; her camera isn't described |
| `m1_ball` | **the ball** as a vehicle, tanks, tar | 4.1a; gadgets 6.4, 6.10 | complete |
| `m1_run` | two blimp anchors, bringing down the opera sign, the run after it | 4.1a | complete |
| `m1_disguise` | **disguise and password**, picture puzzle (71), safe dial (80) | 4.1a; guards 4f; pickpocket-and-pickups 6.1 | complete |
| `m1_heist` | the pumps, **the first boss** and his tar, the boat boss | 4.1a | complete |
| `m1_map` | treasure map | gadgets 6.3, 6.10.2 | complete |
| `m1_cops_robbers` (two players) | split screen, Carmelita against Sly, points for loot and defeats, power-up crates | 8.1a; characters 13.4 | complete; what makes a broken crate come back is open |

**Episode 4, the Outback**

| Job | New mechanics | Where | State |
|---|---|---|---|
| `m2_recon` | none: climbing and talk | 9.2 | complete |
| `m2_bridge` | clearing stalagmites with rocks, **pistons** pounded down, alone and three at once; the masked guard | 9.3 | complete |
| `m2_cave` | the escape against the clock, the stone as a light | 9.4 | complete |
| `m2_dumptruck` | **the truck** (81): heat, tyres, flip, load | 9.5; vehicles 7.1 | complete; 7 s of the arrival open |
| `m2_shaman` | **the Guru**: riding a guard, breaking drills | 9.6; guards 4d | complete |
| `m2_claw` | **the claw machine**, two characters in turn | 9.7 | complete |
| `m2_bar_brawl` | three characters in turn, the brawl, **the Masked Miner** | 9.8 | complete |
| `m2_feed_croc` | throwing guards to the crocodile | 9.9 | complete |
| `m2_heist` | sleep darts on a boss, throwing her explosives back from the claw, climbing the giant | 9.10 | complete |

**Episode 5, Holland**

| Job | New mechanics | Where | State |
|---|---|---|---|
| `m3_roster` | **conversations with choices**, safes on the wall | 10.2, 10.12; pickpocket-and-pickups 6.1 | complete |
| `m3_frame_b` | picking a pocket at the right moment, running guards into a moving truck, bear traps | 10.3; guards 4d | complete |
| `m3_frame_a` | **the raft** (83), sleeping guards that may not wake | 10.4; vehicles 7.3 | complete |
| `m3_hangar_defense` | throwing guards at a door, **the traps**, **the RC chopper** | 10.5; vehicles 7.2.4 | complete |
| `m3_semifinals` | **biplanes** (82) | 10.6; vehicles 7.2 | complete |
| `m3_wolf` | stalking, riding the wolf | 10.7; guards 4d | complete |
| `m3_muggshot` | Muggshot | 10.8 | complete |
| `m3_windmill_hack` | **hacking** (73 to 78) | 10.9; vehicles 3.1 | complete |
| `m3_heist` | gliding to moving gunships, bending a beam with the raft, **the Baron** on the wing | 10.10 | complete |
| two players: 10.13 | the duel, hacking for two: boards, waves, six power-ups | 10.13; vehicles 7.2.3 | complete; points per enemy and some effects open |

**Episode 6, China**

| Job | New mechanics | Where | State |
|---|---|---|---|
| `m4_recon` | pinwheels, riding a guard into a rocket, **the Panda King of the memory** (a conversation between rounds) | 11.2 | complete |
| `m4_get_job` | photographing posing guards | 11.3 | complete |
| `m4_van` | **dragging with the chopper's cable**, towing by ropes, **the turret** (68) | 11.4; vehicles 7.2.4 | complete |
| `m4_webcam` | two keys within 6 s, a guard asleep on a plate | 11.5 | complete |
| `m4_stealing_thiefnet` | walking on air, Tsao on the poles and on the ground | 11.6 | complete |
| `m4_zombies` | **the Panda King as the player** (56): loading and targeting | 11.7 | complete |
| `m4_battery` | Carmelita shoots at a Sly who runs by himself | 11.8; characters 13 | complete |
| `m4_rccar` | **the fuse** (152), a race that adapts | 11.9 | complete |
| `m4_heist` | sensor fields, pulling together with a count, steadying vases, **the dragon** | 11.10 | complete |

**Episode 7, the pirates** (added 2026-12-23)

| Job | New mechanics | Where | State |
|---|---|---|---|
| `m5_recon` | luring a guard to a tree, **the anchor**, unscrewing in four thefts, **a guard who runs away**, the insult contest | 12.2; guards 4a | complete |
| `m5_love` | boxes only for the car, the double button, **leading Penelope by sound** | 12.3 | complete |
| `m5_jollyboat` | **the jolly boat** (84): ball's range, ramming, rudders, turrets that shoot only when seen | 12.4; vehicles 7.3 | complete |
| `m5_map` | none: the treasure map | 12.10 | complete |
| `m5_treasure` | **spike mines** and shells against the jolly boat; **steering Sly's ship** (88), her cannons, the first **ship battle** | 12.5; vehicles 7.5.3 | complete |
| `m5_squid` | the Panda King against tentacles and tarballs, a ship that rolls over, a head that only a cannon hurts | 12.6 | complete |
| `m5_dive` | Dimitri in open water, **hammerheads** (126), fish that turn round, carrying to a basket | 12.7; vehicles 7.4 | complete; the jellyfish's effect is open |
| `m5_battle` | **boarding** and the captain, several ships at once | 12.8; vehicles 7.5.3 | complete |
| `m5_heist` | talk with choices, **Crusher's two tentacles**, **the sword fight** | 12.9 | complete, but how fast LeFwee gives ground is open |
| two players: `m5_battle_multi` | ship against ship | 12.10; vehicles 7.5.3 | complete; property 1533 is open |

**Episode 8, Kaine Island** (added 2026-12-23)

| Job | New mechanics | Where | State |
|---|---|---|---|
| `m6_freesly` | **shooting a beast in stages** from a boat, mercenaries thrown at her | 13.2; characters 13 | complete; some damage parts open |
| `m6_shark` | **riding sharks** and leading a pack, sea defences | 13.3 | complete |
| `m6_dive` | **Dimitri swimming** (87), shooting under water, the sea beast | 13.4; vehicles 7.4 | complete |
| `m6_car` | **punching drones** off a track with the car (85), charged jump | 13.5 | complete; the car's jump itself isn't described |
| `m6_biplane` | homing missiles, bats with shields, turrets, the flying beast; gliding onto it | 13.6; vehicles 7.2 | complete |
| `m6_gauntlet` | timed hammers, spears, hooks and swinging rails; rails of laser light | 13.7 | complete |
| `m6_vault` | the whole gang in turn, elephants, squat swarmers | 13.8 | complete |
| `m6_boss` | **Dr. M**, three rounds, each with his own attacks; a laser that he turns by where he stands | 13.9; guards 4h | complete |

### 8.1a The two-player chase `m1_cops_robbers` 2409, world 3 [D]

Tasks: 1811 (both characters are put at entrance 140841), 2413 (the game, script 2414), 2415. It has option 1362,
so a defeat doesn't fail it. Player 1 is Sly, player 2 Carmelita (placement 140112, [characters.md](characters.md)
13).

- **While it runs** (job module) the screen is split (the game object's property 1003 on). Six single objects of
  the hub and all copies of 19 others are away (what they are was not looked up). Sly has the paraglider (item 27)
  whether he owns it or not. All is put back at the end.
- **Points**, on screen 140111. The first with **5** wins.

  | Who gets one | For what |
  |---|---|
  | Sly | bringing a piece of loot to a return site (task event 66) |
  | Sly | Carmelita is defeated (task event 16) |
  | Carmelita | Sly's health reaches 0 (task event 10) |

  A defeat counts once per life. The score is looked at **0.5 s** after a point. If both have reached the goal by
  then and are level, the goal goes up by 1 and they play on. At the end the job's result (1283) is 1 for Sly, 64
  for Carmelita.
- **Loot.** Six pedestals each hold a piece; all can be used. Taking one (use point 16255) closes all pedestals and
  opens all six return sites. Delivering it, or losing it (task event 67: any hit makes Sly drop it), closes the
  sites and opens the pedestals again. A dropped piece is gone for good. Closed ones show no marker.

  | Pedestals | Return sites, on roofs |
  |---|---|
  | (−5707, 311, 97), (−932, 7831, 132), (−8059, 4242, 69), (−2862, 3314, 75), (1188, 5754, 85), (−5986, 9720, 344) | (−4158, 4208, 1283), (−200, 5164, 971), (−2109, 3310, 1128), (−3644, 8941, 1101), (−5552, 6996, 1182), (−5414, 2981, 1339) |

- **Starting again.** The defeated player's view fades out, and they are put at whichever of four markers is
  farthest from the other player: 121625 (−283, 4469, 1863), 121627 (−3373, 8427, 1086), 121629 (−6175, 3112,
  1253), 121626 (−8180, 6619, 776). Health is full again, and the view jumps there.
- **Power-up crates.** Eight (140842 to 140849). Any blow by either of the two breaks one. Who broke it gets **full
  power and one power-up** [X: `0x00154AB8`, `0x00161BE0`]:

  | Sly | Carmelita |
  |---|---|
  | 25 smoke bomb, 35 rocket boots, 37 shield, 30 mega jump | 50 to 53 ([characters.md](characters.md) 13.4) |

  Each player's four come like a shuffled pack of cards: each once, then it is shuffled again, never the same twice
  running. A new one replaces the old.
- **The announcer** speaks at a win (another set of lines when the loser has 0), at sudden death (level, one short
  of the goal), at a level score after three points in a row by one player, and at three and four in a row.
  Carmelita's missed homing shot (8446) gets a line too.

## 9. Episode 4, the Outback, task by task [D]

The game's second player-facing episode. Read from the dumped tasks, scripts and script modules of worlds 8 to 14.
Positions are in world units. "Trigger" is class 21, "use point" class 33, "script" class 135. "d" is the adaptive
difficulty value, 0 to 1, that rises with failures ([saving.md](saving.md) 3); a larger d makes the job easier. What
a task's own scripts say is summarised, not quoted. A task's script (option 1408) starts when the task becomes
current, and unless stated otherwise it ends by requesting "done" for its task.

### 9.1 Order

| Step | Task or job | Opened by |
|---|---|---|
| 1 | `t2_intro` 2555, safe house 2574, `m2_recon` 2577 | episode start ([level-flow.md](level-flow.md) 3a) |
| 2 | safe-house talk 1 (1828) | 2591 |
| 3 | `m2_bridge` 2596 and `m2_cave` 2805, in any order | 1828 |
| 4 | `m2_dumptruck` 2695 | `m2_bridge` (2621) |
| 5 | `m2_shaman` 2663 | both `m2_dumptruck` (2721) and `m2_cave` (2838) |
| 6 | safe-house talk 2 (1829) | 2693 |
| 7 | `m2_claw` 2623, `m2_bar_brawl` 2730, `m2_feed_croc` 2780, in any order; also `m2_shaman_wayback` 2839 | 1829 |
| 8 | safe-house talk 3 (1830) | all of 2661, 2773, 2796 |
| 9 | `m2_heist` 2843 | 1830 |
| 10 | `m2_map` 2929 and `t2_complete` 2933 | 1820 |

- The three talks are tasks with option 1406: exits 2594, 2728, 2841 (movies 0x136, 0x137, 0x138, back to world 8).
  Their modules request "current" as soon as the talk is available with no other task current, and "closed" when it
  begins. After each talk a follow-up task (2595, 2729, 2842) sets the next title text and starts script 2082.
- `m2_shaman_wayback` has one task, 2840, that is both first and last, has no script and no successor, and puts the
  Guru (character 29) at 121117. While the job runs, the gyrocopter 120232 is switched off by its flag (property
  2515); on ending it is switched on again. *Interpretation:* a way to walk about as the Guru; nothing depends on it
  [I].
- Jobs that end inside another world return through their option-1381 exit.

### 9.2 `m2_recon` 2577, Sly, world 8

| Task | What the player does | Completed by |
|---|---|---|
| 2578 | watches the binocular briefing (script 2087, waypoint 121540, checkpoint 120237) | its script |
| 2579 | reaches the first height | trigger 121541 at (−1579, −8948, 1855), half size 200 × 200 × 444 |
| 2580 | goes to the cave | trigger 121543 at (3154, −7310, 1798), half size 200 |
| 2582 | talk at the cave (2583, checkpoint 120244) | its script |
| 2584 | crosses the wall hooks | trigger 121544 at (−7225, −5998, 1851) |
| 2586 | goes to the Guru's hut | trigger 120246 at (−8534, 3683, 2951), half size 556 |
| 2587 | talk (2588) | its script |
| 2589 | climbs tree 120247 and wire 120248 to the miners' camp | trigger 121545 at (−1002, 8137, 2604) |
| 2591 | speaks to the Guru in the stockade | trigger 120251 at (5595, 5855, 4188) starts script 2592; the Guru (29) appears |

All five triggers count only Sly (480 = 24) and request "done" through option 489.

### 9.3 `m2_bridge` 2596, Murray, worlds 8 and 14

| Task | What the player does | Completed by |
|---|---|---|
| 2597 | briefing (2598) | its script |
| 2599 | enters the mine | use point 121548 at (3206, 7249, 1466), script 2600, exit 2546 to world 14 |
| 2602 | arrives; is told to throw rocks at stalagmites (2603) | its script |
| 2605 | clears the way | trigger 119434 (counts class 53, Murray), script 2606, which hints at the ball bounce |
| 2607 | pounds one piston down, 119432 (group `o_pillar_pound_single`) | script 2608, which opens door 119424 |
| 2609 | goes on | trigger 119418, script 2610 |
| 2611 | pounds three pistons down, 119416, 119414, 119394 (`o_pillar_pound`), so that all are down **at once** | the task's module, script 2612, door 119420 |
| 2613 | goes on | trigger 119375, script 2614: the masked guard appears |
| 2615 | beats the masked guard, 119369 | see below |
| 2618 | closing talk | its script |
| 2619 | leaves | use point 119194 (class 53), script 2620, exit 2536 to 120308 in world 8 |
| 2621 | talk with the Guru at the stockade, door 120313 | its script |

- **The bounce, event 94** [X]. Murray's ball update broadcasts it (`0x001E3AB0`, routine `0x001854C8`) with the code
  94 and **the object the ball touched** (+0x1B0C). There are no other values.
  - **When:** 0.15 s after the ball has touched down, **just after** the new upward speed has been set.
  - **Only for a powered bounce:** Cross pressed within the last 0.4 s [I for "within"; the time is an argument of the
    button test]. An ordinary bounce broadcasts nothing.
  - **Height:** h is the height that the impact speed v stands for, v² / (2g). The new height is 200 + 1.35·h with
    Cross, −100 + 0.5·h without, and −100 + 0.2·h with Circle held. It is limited by the ball's ceiling (+0x1B1C) less
    his present height. Nothing happens at 0 or less. The new speed is √(2g × height).
- **What a piston wants** [D]. The listener 119399 (module 2 of the piston groups) is in the world only while the task
  is available. It takes event 94 if the object is the piston's own moving part (**119401**) and **Murray's vertical
  speed is above 1,200**. A port that sends 94 before it sets the new speed fails this test.
- **One pound** [D]:
  1. Take the piston's running playback of clip **119397**. If there is none, start the clip on the piston at the
     time in the piston's property 2519, with speed 0.
  2. Move it forward by **0.3 × the clip's length** and let it run **backwards** at speed 1. So the piston drops at
     once and then rises.
  3. Play sound 760.
  4. If the time has reached the clip's length, complete the piston (method 12: its script event 5, task event 29).

  From the top that is four pounds. When the clip runs back past its mark (0.83 of its length), the piston is undone
  again (method 13, task event 30).
- **How fast it rises** (the clip's 116 and 117) [D]: a factor of 0.12 − 0.04·d on the single piston and 0.04 − 0.02·d
  on each of the three, never below 0.08 and 0.02. The clip is 1 s long, so the full way up takes about 8 to 12 s and
  25 to 50 s.
- **2607** [D]: when piston 119432 completes, module 4 makes 2607 current and ends the playback, so the piston stays
  down. Script 2608 opens the door and completes the task.
- **2611** [D] (o_macro module 17): the task keeps a set of the pistons that are down, adding on event 29 and taking
  off on 30. When all three are in it, script 2612 starts, and each playback is set to its end and ended there.
  - *The help* (method 2518, called at the marks 0.17, 0.33 and 0.5): t is the piston's place, 0 to 1. The task keeps
    one shared level. If t is above the level, below d/2 + 0.05, and no piston is higher up than t, the level becomes
    t. If t is then below the level + 0.05, the piston stores t in 2519 and stops there. So with help on, no piston
    rises above the level that all of them have reached.
- When the listener leaves the world the piston goes back to time 0, its playback ends, and 2519 becomes 0 [D].
- The methods of clips and playbacks used here are in [animation.md](animation.md) 4a.
- **The masked guard** is not worn down by punches. The module counts "object broken" events (13) of the three drill
  machines 119277, 119266 and 119236. The first two give a line, the third applies the hit that defeats him; his
  "defeated" event (16) then lets the task finish. The hint script 2617 (after 15 s) tells the player to uppercut
  him, grab him and throw him into the drills (119200).

### 9.4 `m2_cave` 2805, Sly, worlds 8, 11 and 12

| Task | World | What the player does | Completed by |
|---|---:|---|---|
| 2809 | 8 | briefing at 121671 (2810) | its script |
| 2815 | 8, 11 | enters the first mine (never completed, [task-completion.md](task-completion.md)) | use point 121673 at (3099, 349, 801), script 2811, exit 2544; the arrival script 2813 makes 2816 current |
| 2816 | 11 | told to reach the far end (2817) | its script |
| 2818 | 11 | (a remark only, no successor) | trigger 121674, half size 5921 × 9581 × 4737, option 489 state 4 |
| 2820 | 11 | opens lock 121003 at (6665, −78, 1176) | use point 121479; script 2821 gives the Moon Stone 121034 |
| 2822 | 11 | talk (2823): the stone is trapped | its script |
| 2824 | 11 | escapes before the time is up (never completed, [task-completion.md](task-completion.md)) | trigger 121005 at the entrance, script 2814, which makes 2825 current and takes exit 2536 |
| 2825 | 8 | arrives outside | the arrival script 2812 |
| 2826 | 8 | is sent to the second mine (2827) | its script |
| 2828 | 8, 12 | enters the second mine | use point 121680 at (5871, 4399, 2351), script 2829, exit 2545 |
| 2831 | 12 | told that the stone lights the way (2832) | its script |
| 2833 | 12 | opens lock 121003 at (140, −5042, −570) | use point 121681; script 2834 gives the staff 121056 |
| 2835 | 12 | talk (2836) | its script |
| 2837 | 12 | escapes before the time is up | trigger 121005, script 2830 |
| 2838 | 12 | — | at once (1405); the job's exit 2547 leads out |

- **Lock 121003** is a class **79** object, "o_lock" (options 1602, 1603 its two parts, 1604 a sound), placed once
  in each cave. The use point only calls its "begin" method with the user. When the lock reports itself opened (task
  event 29 naming 121003), the job makes 2820 or 2833 current with state 4, and that task's script does the rest.
  How it is picked: [interactables.md](interactables.md) 5, "The cell lock"; the class and its values are the same.
- **The countdown**: 55 + 25·d seconds in the first cave, 80 + 40·d in the second. Script 2806 takes off 0.5 s every
  half second and shows the rest as a fraction on screen 2807. At zero, if the player is alive, the job fails with
  script 2808, unless the player is out. The countdown starts when 2824 or 2837 becomes current and stops when it
  ends.
- Taking the stone changes the first cave: grinders 121029 to 121033 are off until 2820 is done, then start one
  after another, at intervals of about 0.15 s plus a random part. Objects 121676 (cave light) and 119443 (a warning
  to turn back, class 47) are swapped by option 1416 while the escape runs.
- Object 121004 is the light the stone gives in the second cave, present from the start of that visit.

### 9.5 `m2_dumptruck` 2695, Murray drives and Sly climbs, world 9

| Task | What the player does | Completed by |
|---|---|---|
| 2704 | talk at the truck 120586 (2705), exit 2539 | its script |
| 2707 | watches the truck 120533 jump in and arrives as Sly (2708). Triggers 121589 and 121590 count the truck and set alarms of the script | its script |
| 2709 | as Sly, defeats the guards 120610, 120611, 120612 on the platform | trigger 121591 (0, 508, 401), counts class 58: when no guard is left inside and Sly has health |
| 2710 | sees drill 120587 start, is taught the controls (2711) | its script |
| 2712 | as Murray, one red scorpion | 1 collected |
| 2713 | red scorpions | 8 collected in total |
| 2715 | as Sly, sent up the tower (2716); wall hooks 20489, 20478, 20467, 20447 are present from here on | its script |
| 2717 | climbs to the top | use point 121595 at (281, 59, 2221), class 52 |
| 2718 | the water drains (2719; puddle 120644 goes away) | its script |
| 2720 | red scorpions | 20 collected in total |
| 2721 | the truck is backed up to the mine and releases them (2722, trigger 121597, clip 120648) | its script |

**The scorpion hunt** (module of the job):

| Stage | Starts at | Ends at | Most alive | Red ones among those released |
|---|---:|---:|---:|---|
| 2712 | 0 | 1 | 1 | all; from a fixed point near the truck, chosen by where the truck is |
| 2713 | 1 | 8 | 10 | half |
| 2720 | 8 | 20 | 16 | one in five |

- Every 1.5 s, if fewer scorpions than the limit are alive, one more is released. Restarting a stage from its
  checkpoint puts 8 out at once, at points drawn from the 20 listed (120513 to 120532).
- **Scooped up or run over** is decided by the part of the truck that hits. The scoop at the back (contact part 124951, about
  625 behind the middle and at the height of the bed) hits with kind **`0x40000`**. The hull and the four wheels hit with
  `0x400`. All have amount 10. The job's scorpions play clip 120559 for `0x40000` and clip 124822 for `0x400`, both 1.75 s. The
  scoop comes down to the ground only when the truck's nose goes up, which is what the flip is for [I].
- A scorpion defeated while it plays 120559 was scooped up. A red one (kind 120560) then counts; another colour (kind 126496)
  gives a spoken "wrong kind" line and counts nothing.
- A scorpion defeated without it, while the truck is upright, was run over: it cools the tyres by 32 (red) or 16.
- Every scorpion is given the truck as its target when it is released. The small ones die from any hit of the truck. Their
  other options are those of a normal guard template (`o_scorpion`, class 58, gravity −3000).
- **Tyres**: a value that starts at the truck's full health. Each 0.1 s, on its wheels, it falls by 0.7 − 0.25·d, or
  rises by 3 while the truck stands in water. Below 15 % a warning is spoken (2697). At 0 the tyres burst, the
  truck's top speeds (forward, reverse) drop from 3500 and 2500 to 300 and 100, and the job fails (script 2699) with a message for the
  stage.
- **The e-brake flip** is on **R1** (pad bit `0x08`, a press counts for 0.1 s). It works at most every 0.75 s and only while
  the truck is upright (the height part of its up direction is above 0). Correction: the first number is not a sideways speed.
  With v the forward speed, taken as at least 200 either way:
  - the forward speed becomes **0.4 × v**, and **0.35 × |v|** is added to the upward speed;
  - the turning speed about the sideways axis grows by **4 × v ÷ top speed** rad/s, so the truck tips over its nose or its
    tail;
  - sound 779. Above 1750 a line is spoken.

  When the truck is not upright, the same button plays the righting clip (machine 120635 to state 120636) and sound 780.
- **Class 81** is the vehicle; its driving rules are in [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.1.1. Class 160
  (2698) is the counter on screen, with 20 marks; the load shown in the bed 120534 changes at 5, 10 and 15.

- **How the tyres burst**: one wheel after another, 0.25 s apart, from wheel 0. Its radius drops from 320 to 80, its mesh
  is swapped and its glow goes out. Before that the glow of all four fades in with the share of the heat used up. Restarting a
  stage puts everything back.
- **The camera zone** while Murray drives is the object 124909 (class 14); its distance value is −1900, and −4000 when the tyres have burst
  (script ID 337) [I for "distance"].

**The scenes, step by step.** Times are from the start of each script.

- **2708, the arrival.** Drill 120587 starts in its open state, the guards 120610 to 120612 are released.
  1. From 7.0 s (hook 120592) the truck drives itself: gravity (0, 0, −2000), target 120613, arrival distance 1000, wanted
     speed = its top speed, driving mode 2.
  2. After Murray's shout the time scale goes to 0.5. During the cut (hook 120599) the truck is put at **(−7263, 4227, 570)**, rotation (0,
     2.3, −17) degrees, velocity **(4089, −1252, 660)**, spin 0. So the flight does not depend on how the jump began.
  3. When the truck enters trigger 121589 ((−8292, 4901, 1622), half size 2542) the gravity goes back to −4500 and the wanted
     speed to 0.75 of the top speed. When it enters 121590 ((276, 1261, 0), half size 877) the driving mode is 0: it stops. The
     script then waits 1 s, puts the time scale back to 1 and places the truck at 120604.
  4. After a restart from the checkpoint the truck stands at the place at once.
- **2711, the first drill.** Sly goes to the lever, 120587's machine goes to 120622 and the talk explains the controls. At
  its end the hunt starts with stage 2712 and the truck becomes the player's (its mode 1, tyres cold).
- **2716, up the tower.** The hunt stops and the truck is taken away from the player. If it lies on its side outside the
  water, it is righted first. After a restart the stage is prepared as for 2720.
- **2719, the draining.** Sly uses the lever 120640 at the top, the drill goes down and the puddle goes. The hunt starts with stage 2720.
- **2722, the release.** Every guard is taken out of the world. The truck then drives itself backwards to 120668 at −700
  (mode 3), stops, and the bed empties. Four giant scorpions are released, 120670 three times and 120671 once, each with its
  own guard commands (2723 to 2726). The truck then drives to 120669 at 1200 (mode 2). The breakable wall 120648 at (4394, 14875,
  511) is opened by the task's own state.

### 9.6 `m2_shaman` 2663, the Guru, world 8

| Task | What the player does | Completed by |
|---|---|---|
| 1806 | delivers the staff and the Moon Stone as Bentley (waypoint 121566, script 2664); learns to transform | its script |
| 2667 | transforms | task event 89 from object kind 34973 |
| 2669 | gets on the guard's back (hint: jump, then the action button), rides him through the gate 120492 | the gate, 121573, breaking (script 2670) |
| 2673 to 2676 | (spoken hints only, a side chain) | the job module, when the Guru's mounted guard hits something: at most one line every 2 s |
| 2671 | heads for the drills | trigger 121576 at (5387, −4869, 1353), counts 29 |
| 2677 | briefing (2678) | its script |
| 2682 to 2685 | destroys four drills, in any order | drill broken (below) |
| 2686 | goes to the refinery | trigger 121586 at (−6474, 3077, 1820), half size 251 |
| 2688 | briefing (2689) | its script |
| 2690 | rams the refinery generator 120500 three times | the module counts its hits; scripts 2691 and 2692 play after the first two |
| 2693 | the rock crusher 120509 collapses (2694) | its script; exit 2540 |

- **Drills** 120495 to 120498 (template `o_thumper`, class 111, machine 121580) stand at (3597, −5746), (3212,
  −7062), (2040, −6084) and (1593, −7444), with waypoints 121579, 121581, 121582, 121583. A drill breaks only for a
  guard (class 58) whose state test 65 holds, that is, one the Guru rides or has just left. Any other hit is
  refused. The guard is defeated by the same blow. If the drill names a second object, that object must also have
  health.
- After the first, second and third drill a line tells how many are left.
- **The gate 120492** at (7006, 5274, 2919) and **the generator 120500** at (−8677, 9147, 762) accept only kind `0x200`. That
  is the hit of a ridden guard who runs into something ([guards.md](guards.md) 4d). The object that hit must be a guard with
  state test 65 true **and test 3 false**, and the task must be current. For the generator the player must also have health. Any
  other hit is refused. The drills test only 65.
- **The guard of the gate, 120464,** loses no health while he is in the world (script ID 389 on). If he is defeated anyway, for
  example by a fall, the job fails (message 2232). He first follows the guard commands 2665, then 2666, as the talk goes on.
- **While he waits for the Guru** nothing else is required: getting on is the general rule of [guards.md](guards.md) 4d.1. Task
  event 26 (the ride begins) gives the spoken hint once.
- **2667, transforming**: the gadget 34973 is one of the Guru's own (class 148, group `shaman`). Task event 89 is raised when a
  character uses a gadget; the task is done when that gadget is 34973.
- **The end**: the generator's third accepted hit breaks it, and its broken event completes 2690.
- During the job the ordinary guard groups 46466, 15726 and 46839 are removed and the job's own groups (120460,
  120461) are put in; in game modes 1 and 2, groups 15152 and 51011 are removed too.

### 9.7 `m2_claw` 2623, Sly works the claw and Murray pumps, world 10

The controlled object is the claw 120352's driver (object 2004 of group `o_claw_machine`). Murray is moved by scripts only.
Its exact rules are in **The claw machine**, below.

| Task | What the player does | Completed by |
|---|---|---|
| 2627 | (world 8) talk at the cave (2628), exit 2543 | its script |
| 2629 | tutorial (2630): drop a rock on trap 120384, throw one at trap 120386 | alarms 120385 and 120387, set when those traps break |
| 2632, 2634 | keeps the guards away while Murray pumps the first and second well | **30 s** each |
| 2636 | the third well | 30 s, then alarm 120353: the section's guards are beaten |
| 2638 | — | its script |
| 2641 | carries Murray to the second section, then guards him | alarms (below), then 30 s |
| 2644, 2646 | as 2634 and 2636 | 30 s; 30 s and alarm 120353 |
| 2648 | — | its script |
| 2651, 2656 to 2660 | carries Murray to the third section, puts flint rocks on the catapult 128435 so that they land in the six wells | the flint rock 120359 entering the well's trigger |
| 2661 | Murray is soaked in the oil (2662) | its script; exit 2541 |

- **Moving Murray**: the task waits for alarm 120354 (the claw has picked him up), 120432 (he has entered the next
  section's trigger, 121555 at (−8000, 0, 0) or 121558 at (4243, −4243, 0)) and 120358 (the claw has let him go).
  Triggers 121554 and 121557 start the script that walks him to the pick-up place when he is put down short. He
  walks to a pump by himself (triggers with option 491; pumps 120417 and 120438).
- **Wells**: placements of `o_oil_pipe` 120446, 120447, 120423 (section 1) and 120448, 120449, 120439 (section 2);
  machine 120424 has states 1763 to 1766, of which 1765 is flowing and 1766 burning. The six tasks of the third
  section each have a trigger, 121559 to 121564, half size 250, counting class 111. Any thrown object is destroyed
  on entering; only the flint rock completes the task.
- **Guards**: one generator per section (120343, 120344, 120345), releasing `npc_dingo`. Most alive 6, 8 and 8;
  interval 6, 4 and 7 s. With d the number goes down to 0.6 of that and the interval up to 1.5 times. The first
  group comes with no wait. A section's guards are "beaten" when its generator has none left alive and the number
  defeated has reached the generator's total (option 1960).
- **Power stations**: two per section (120346 to 120351, group `o_power_module`), each with as many hits as its
  property 2363; they look worse at 60 % and at 30 %. Guards aim at a station that still stands, chosen at random.
  The sum of both is shown on screen 2626. When it reaches 0 the job fails (1961). It also fails if Murray is hurt
  (1942).
- **Reach of the claw** along its rail: −60 to 60, 200 to 320, 570 to 690 for the three sections (rest place 35, 260,
  630); while Murray is being carried, from the start of the old range to the end of the new one. In the tutorial
  −30 to 45. Correction: these are not degrees. They are places on the rail, see below.
- If the player has thrown nothing at a guard after 60 s of section 1, hint 1991 is shown for 30 s.

**The claw machine** [D: its module and those of its group]

- **The rail.** The machine rides on a closed rail round the arena. The rail is a clip, 128544, of 1000.17 units that carries
  the machine; its place on the rail is the clip's time. Some places: 0 → (0, 9800), 35 → (−2046, 9608), 60 → (−3456, 9189),
  260 → (−9802, 73), 320 → (−9190, −3390), 570 → (2680, −7587), 630 → (5438, −5376), 690 → (7586, −2579), 940 → (3450, 9087). A
  range that starts below 0 wraps: −60 is 940.17. The machine always faces the nearest point of the inner curve 128546, heading
  only.
- **Left and right** move it on the rail. The step per frame grows by 1.0 × stick × frame time, up to **0.8 per frame**. A stick
  inside 0.2 counts as centred; then the step falls to 0 at 10 per second. Turning the stick over starts again from 0.
- **Forward and back** move the claw out and in. The step per frame grows by 100 × stick × frame time, up to **15 per frame**,
  and falls at 200 per second. The reach is kept from **500 to 1985**; it starts at 1414.
- **The arm** is two bars of 1000 each. With reach R, the first bar's pitch is −arccos(R ÷ 2000), the second's the opposite. So the
  claw stays at one height while it goes out and in.
- **Cross picks up and lets go.** A press counts for 0.25 s.

  | State | What happens | Goes on when |
  |---|---|---|
  | 0 open | the arm is up, both pitches lowered by 15° | Cross → 1 |
  | 1 going down | the 15° are taken back at 75° per second (0.2 s), then the claw closes (machine 125424 to state 13758) | the claw is closed → 2 |
  | 2 going up | 15° again at 75° per second | nothing caught → 5; else → 3 |
  | 3 holding | — | Cross, or the thing is gone → 5; Square, Circle or Triangle → 4 |
  | 5 letting go | the claw opens (state 13759) and drops what it holds | open → 0 |
  | 4 throwing | the clip 125409 plays; once more than 0.1 s of it has played, the claw goes to state 120357 | open again → 0 |

- **What it catches**: the first object of class 58 (guards), 111 (rocks, drums), 53 (Murray) or 89 (bombs) that enters the box at
  the claw, 400 × 400 and 375 high, below its middle. Not a guard whose state test 7 is true [I: defeated], and not Murray except while
  he may be carried. What it holds is moved to the claw's middle every frame, with both constraints held and its speed and spin at 0.
  A guard cannot act while he hangs, and gets the guard commands 125448.
- **Dropping**: the thing gets **half of the claw's own speed**. The drop comes 0.5 s into the opening clip.
- **Throwing**: the thing gets the speed **(8000, 0, 800)** in the claw's frame, forward and up. It leaves 0.83 s into the
  clip 128986 (length 1 s). A flint rock is given a hit part (`0x400`) when it is dropped or thrown and loses it again when it
  comes back from the dispenser.
- **The job hears of it**: caught (42015), dropped (120356), thrown (120357). These set the alarms 120354 and 120358 when the thing
  is Murray. When it is a drum or a bomb, being caught starts its blinking clip 47814.

**The things on the ground** [D]

- **Drum** (`o_claw_oil_drum`): bursts with an explosion of radius 480. **Big bomb** (`o_claw_mega_bomb`): radius 800. Both with
  amount 60 (option 439), at the place where they break.
- **Flint rock dispenser** (`o_claw_flint_rock_dispenser`): always holds one rock ready. When the rock is taken out and breaks, the
  dispenser plays clip 128295 and puts a new one out at its label.
- **Pit** (`o_trap_drop` 120384), **electric fence** and others: whatever breaks one raises task event 13.
- **Power station**: 25 hits, any kind except `0x100` and `0x400`. So thrown rocks and explosions do not hurt it.
- **Catapult 128435** at (4065, −4070, 0): an object of class 111 that enters its bowl and is not held by anything is fixed to
  the bowl. The script then shoots: at label 13768 of its clip the rock leaves with the speed that brings it to the target in **0.6
  s** ([scripts.md](scripts.md) 4.3, operation 73). The target is the pipe of the current task: 2651 → 120446, 2656 → 120447, 2657 →
  120423, 2658 → 120448, 2659 → 120449, 2660 → 120439.
- **Wells** take any thrown object out of the world; only the flint rock completes the task.

### 9.8 `m2_bar_brawl` 2730, all three, world 13

| Task | What the player does | Completed by |
|---|---|---|
| 2731 | goes in as Sly (door 120676, script 2732, exit 2538) | its script |
| 2733 | the three miners 120673 to 120675 are met (2741) | its script |
| 2744 | the contest is set up (2748) | its script |
| 1805 | wins the lemonade contest | script 2753, below |
| 2754 | the miners start a fight (2755) | its script |
| 2756 | wins the brawl | script 2761, below |
| 2763 | beats the Masked Miner 120836 | his "defeated" event (16) |
| 2773 | the mask escapes (2777) | its script |

- **The contest.** The four action buttons are shown in changing order on a controlled object of class 49, 2752.
  Each correct press counts one. Sly, Murray and Bentley drink in turn; their glasses hold 19, 14 and 37. Every 1.5
  s the presses per second since the last count, limited to 0.5 to 3, are taken off the glass. The drinking clip has
  three speeds: above 1, and above 2 per second if it was already at least at the middle one. Meanwhile the miners
  drink one after the other, about 15 s each plus their clips, shown as a bar that runs down in 13.5 steps of one
  second. If the last miner finishes first, the job fails (message 1805). Once Bentley is done the task is won.
- **The brawl** is played as Bentley, then Sly, then Murray. Each must defeat 4, 10 and 17 miners (4, 5 and 6 in
  game mode 2). A miner counts only if the hit that beat him came from the current fighter: for Bentley classes 54
  and 114, for Sly 52, for Murray 53. The other two fighters cannot be hurt and cannot be controlled. Each change
  refills the new fighter's health and slows time to 0.2 for a moment. After Murray's share the generator 120817
  stops, and the task ends when no guard is inside trigger 120818.
  - Miners choose a target: Murray three times in six, Sly twice, Bentley once.
  - Every 2 s object 2757 looks at three areas (triggers 120805, 120806, 120807). If one holds more than one of the
    gang, one of those not controlled is moved to a place in the emptier of the other two.
- **The Masked Miner.** Hint 1737: let Bentley and Murray stun him first. Murray fetches a barrel, and Bentley sets
  a bomb, at alternating places and in a loop; the player leads the miner to them. Bentley's bomb goes off when
  alarm 120896 is set. The mask flees at the end; the stage starts again at checkpoint 121624. The steps are below.
  - He is a dingo of kind 49856 (script ID 1823). That kind gives him **health 300**, and these rules for hits [D]
    (reaction bits as in [guards.md](guards.md) 4c):

    | His state | Kinds `0x100` (bomb) and `0x10000` (barrel) [D] | Kinds of mask `0x02221EBE` (ordinary attacks) |
    |---|---|---|
    | not dazed | the big reaction, state 6: he is **dazed** | small reaction; **damage counts as 0** (script ID 389) |
    | dazed, hits 1 to 5 | ignored | small reaction, full damage |
    | dazed, after the fifth hit | ignored | the ordinary reaction (state 5), full damage: it knocks him out of the daze |

  - So he can be hurt only while dazed, and takes **at most six hits per daze**. Leaving state 6 for any reason
    restores the first row and the count. The barrel (`o_bar_barrel_throwable`) carries kinds `0x10000` and `0x200` in its contact
    part [D], the bomb `0x100` [D: option 438].
  - His target is always Sly (the script sets it at the start of the fight). His health bar is screen object 2770.
  - **How the fight runs** [D: script 2772 and its module]. Murray and Bentley work side by side, each in a loop. They meet at two
    points of the loop, so each round uses both once.
    1. Murray changes sides every round: lever 120880 at (−693, −1311) or 120883 at (811, 1284). He walks to it and holds it
       (command `0x5C`, state 505). Meanwhile the solid 120881 or 120884 keeps Sly out.
    2. Bentley walks to (−476, 37, 38), sets a bomb, and goes back to (−2110, 750, 75). The bomb is swapped for one of the fight's own,
       from pool 120908, that lies still and does not go off by itself [I].
    3. Murray waits 2 s in the first round, 5 s later. He lets go of the lever (state 510), walks to the barrel dispenser beside it
       (120910 at (−1003, −1350) or 120911 at (318, 1359)), takes a barrel and lifts it.
    4. **The bomb goes off** when the miner enters box 120909, half size 218 × 224 × 235, which is put round it. **The barrel is thrown**
       when the miner enters box 120890 (about (−1003, −1219), half size 916 × 940) or 120893 (about (271, 1212)); Murray throws it
       at him. All three boxes set the same alarm 120896.
    5. Bentley waits 5 s after his bomb, and the next round starts.
    - The lines are spoken once or twice at first, then a random one.
  - Murray and Bentley cannot be hurt during the fight (script ID 951 on) and the player cannot switch to them.
  - The bottles and furniture of six areas are put back or broken as the scene needs (script 2764). It is only decoration.

### 9.9 `m2_feed_croc` 2780, Murray, world 8

| Task | What the player does | Completed by |
|---|---|---|
| 2786 | briefing (2789) | its script |
| 2790 | throws four guards of each of two kinds to the crocodile 120938 at (−7137, −10430, 1007) | two counters of the script, both at 4 |
| 2793 | knocks out the flashlight guard 120979 and carries him to it | the crocodile swallowing him (script 2785) |
| 2796 | the masked guard is chased and eaten (2804) | its script |

- Trigger 121653 at (−6250, −9199, 1045), half size 228 × 322 × 291, counts class 58. Its module takes the guard
  away and adds one to the counter for his kind (script ID 1823): the **first** counter, screen part 120797, counts
  **kangaroos** (kind 120954), the second, 120798, **dingoes** (kind 49854). Both stop at 4. A guard of any other kind
  is not taken and counts nothing.
- The generator 120977 keeps at most 5 − 2.5·d guards alive, one every 2 + 2·d s.
- For the job the hub's guard spawners 46466 and 15726 are taken out of the world, which frees their guards for the
  generator ([guards.md](guards.md) 4e). The marker 120980 rides on the flashlight guard. When Murray
  picks him up (task event 24) the marker moves to the crocodile; when he drops him (25) it goes back. If he is
  defeated (16) a new one is released. Trigger 121656 at (5351, −6359, 1582) gives the hint to sneak up.

### 9.10 `m2_heist` 2843, "OP: Moon Crash", worlds 8 and 9

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 2845 | Sly | starts at waypoint 121684 | script 2423 |
| 2846 | Guru | briefing (2847) | its script |
| 2848 | Guru | (a hint only, no successor) | a guard ridden by the Guru in trigger 121120 |
| 2850 | Guru | runs guards into the gyrocopter 120232 | the gyrocopter destroyed |
| 2852, 2854 | — | the gyrocopter falls; the plan starts, and Carmelita arrives (2853, 2864) | their scripts |
| 2867 | Bentley | told to shoot sleep darts (2868) | its script |
| 2890 to 2894 | Bentley | hits Carmelita 121093 five times | below |
| 2895 | — | she grows to a giant; escape to the truck (2896) | its script |
| 2901 | Bentley | on the truck's claw, world 9 (2902) | its script |
| 2905, 2906, 2907 | Bentley | throws her explosives back | script 2904, below |
| 2908 | — | she falls (2909) | its script |
| 2910 | Sly | talk: the mask must come off (2911) | its script |
| 2918, 2920 | Sly | pulls the left ring 121428 and the right ring 121434, in any order | Sly's hook (class 38) hitting the ring (task event 29) |
| 2922 | Sly | pulls the mask 121712 off | scripts 2927 and 2928 |
| 1820 | — | — | at once; job done, exit 2548 |

- **Gyrocopter.** A guard hurts it only if state test 65 holds and test 3 does not: he was ridden and has been left.
  The Guru must jump off first, because trigger 121687 (half size 1200) turns its searching state on when the Guru
  is near. A guard who reaches the rig within 0.4 rad of the right direction is turned to face it. Lines are spoken
  after the first and the second hit; that the third destroys it is [I]. The rig's property 2595 starts at 2 and
  falls towards 0.5 with each guard that came near (trigger 121688) without a hit, faster with a large d.
  *Interpretation:* a clip rate, so the target gets slower [I].
- **Carmelita, first stage.** She chases Sly, who runs by script round a course of four places (each time one of two
  neighbours is chosen). A dart counts when she takes damage (task event 15) with state test 35 true [I: asleep]
  while Sly has health; each one completes the current hit task. Then she shoots at Bentley until she is seen again.
  Sly's defeat fails the job (2120), as does her entering trigger 121068 (2121). She stops 0 to 4 extra times before
  shooting, 4·d rounded [I].
- **Second stage.** The truck has 10 points. An explosive (group `o_carm_bomb`, class 89) that enters box 121065
  costs 1 if the claw was holding that one, otherwise 2. At 0 the job fails (2122). Each explosive that reaches
  trigger 121345 on Carmelita counts one of 15, 5 for each part. Thrown explosives turn a little towards her, at
  most 0.04 rad. Part 2 ends after 5 hits or after 60 s. She throws after pauses of 2.5, 2 and 4 s, two at a time in
  part 3. Part 3 ends when all 15 are used up, so a part 2 ended by time leaves more to do.
- **Third stage.** Sly climbs her by rings, hooks and ropes that belong to group `npc_giant_carmelita`. When one
  ring is gone, a line says that one is left. If Sly is hurt the claw-hand guards' cycle starts again (alarm
  121067).

### 9.11 `m2_map` 2929, Sly, world 8

2930 completes at once, 2931 puts up the treasure map 121713 (class **153**: options 1904 list its eight points,
1905 its spoken clues) and 2932 completes at once. The job depends on nothing after it, so it is optional. 2933
`t2_complete` ends the episode ([level-flow.md](level-flow.md) 3a).

### 9.12 Not determined

- State tests 35 and 3 of a guard are read from their use only [I]. (65 is "ridden", [guards.md](guards.md) 4d.)

## 10. Episode 5, Holland, task by task [D]

Read the same way as section 9, from worlds 15 to 22; the same conventions apply.

### 10.1 Order

| Step | Task or job | Opened by |
|---|---|---|
| 1 | `t3_intro` 2976 (script 2982), then `m3_roster` 2983. It also opens the two two-player jobs (10.13) | episode start |
| 2 | safe-house talk 1 (1831, exit 3023) | 3016 |
| 3 | `m3_frame_b` 3025, `m3_frame_a` 3061, `m3_hangar_defense` 3101, in any order | 1831 |
| 4 | `t3_semifinals_intro` 3138 (script 3139), then `m3_semifinals` 3140 | all of 3059, 3099, 3135 |
| 5 | safe-house talk 2 (1832, exit 3156) | 3152 |
| 6 | `m3_wolf` 3202 and `m3_muggshot` 3225, in any order | 1832 |
| 7 | `m3_hoverpack_purchase` 3160, then `m3_windmill_hack` 3164 | `m3_wolf` (3221), through 3158 |
| 8 | safe-house talk 3 (1833, exit 3251) | both 3200 and 3248 |
| 9 | `m3_paraglide_purchase` 3255, then `m3_heist` 3259 | 1833, through 3253 |
| 10 | `m3_map` 3341 and `t3_complete` 3321 | 1821 |

- The talks work as in episode 4; the follow-up tasks are 3024, 3157, 3252.
- **The two purchases.** A "query" task (3158, 3253) starts a script that closes it again, reads whether the item is
  owned (11 hover pack, 27 paraglider) and, if not, opens the safe-house screen 9904 on page 4 or 5. The job itself
  is one task (3161, 3256). It is done at once if the item is owned; otherwise object 3162 or 3257 (class 147) does
  it on task event 76, "item acquired". The waypoint script (3163, 3258) makes the next job's first task current if
  the item is owned, and otherwise only gives a hint. Both next jobs also **grant the item** each time they begin.

### 10.2 `m3_roster` 2983, Sly then Bentley, worlds 16, 15, 18

| Task | What the player does | Completed by |
|---|---|---|
| 2985 | briefing in the hotel (2986, checkpoint 93177 in world 16) | its script |
| 2987 | talks Dimitri round | trigger 94492 at (1710, 1558, 198), half size 200, starts script 2993 (10.12) |
| 2994 | leaves the hotel (2995) | its script |
| 2996 | goes to the castle | trigger 94497 at (−5207, 5716, 1564) |
| 2998 | starts the climb | trigger 94499 at (−5887, 9165, 1592) |
| 2999 | reaches the catapult | trigger 94501 at (−5792, 7766, 3182); script 3006: the catapult 93341 is knocked down as a bridge (93342 while it falls) |
| 3007 | (as Bentley) | at once |
| 3008 | crosses and enters the hangar | trigger 94512 at (−7542, 8390, 3081), counts 25; script 3009, exit 2955 |
| 3010 | world 18, briefing (3011) | its script |
| 3012, 3014 | opens **either** of two wall safes, 93391 at (1069, −1729, 183) or 93417 at (−1765, −1725, 174) | use points 93389, 93415; scripts 3013, 3015 |
| 3016 | takes the roster | script 3017 (current as soon as one safe is open) |

- **Safes** (template `h_wall_safe`, machine 93392: 13758 closed, 93402 picture off, 93409 open). Each has two
  steps, each an object of its own that the script starts with command 0x12: first the picture puzzle (93396 or
  93420, class **71**, "painting_puzzle_1" and "_2", screen 93397), then the safe dial 15342 inside the template
  (class **80**, "dial_lock"). The rules are in 4.1a (class 71) and
  [pickpocket-and-pickups.md](pickpocket-and-pickups.md) 6.1 (class 80); the combinations are 510 and 223. Giving
  up either puts it back. The roster 93262 lies at 93264 if 3014 was done, else
  at 93265.
- Triggers 94502 and 94503 only start guard conversations (3000, 3004). Script 3004 also sets a guard that watches
  for the player; being seen is handled by script 3005.

### 10.3 `m3_frame_b` 3025, "Frame Team Belgium", worlds 15 and 16

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3027 | Murray | briefing (3028); enters the hotel | its script, which starts door script 2974 |
| 3029 | Murray | (3030) | its script |
| 3032 | Murray | makes the pilot laugh | use point 94516 at (−350, 17, 25), script 3033 (10.12) |
| 3034 | Bentley | briefing (3035); item 7, the fishing pole, is granted | its script |
| 3041 | Bentley | picks the pilot's pocket while he laughs | the stolen object taken (below) |
| 3042 | Bentley | — | script 3043, exit 2952 |
| 3044, 3048, 3049, 3050 | Guru | runs guards into the back of the moving truck 93456, four times | the hit itself, one task each |
| 3051 | Sly | lands on the truck (3052) | its script |
| 3054 | — | (a remark, no successor) | its script |
| 3056 | Sly | opens the hatch, swaps the handkerchief for the sculpture | trigger 94522 rides on the truck; safe 93462's trigger event makes the task current with state 4, script 3058 |
| 3059 | — | — | script 3060 |

- **The pocket.** Script 3040 alternates laughing and calm phases of the pilot 93458. While he laughs, and for 0.7 s
  after, taking is safe. Task event 17 (item taken) outside that time fails the job with script 3031; the pilot
  being hurt (15) or hit by something of class 89 fails it too (2391).
- **The truck.** Its back door is object 24143 (class 111). It never breaks from a hit by itself; each accepted hit
  is passed to script 3047, which completes the current one of the four tasks, and the door shows damage states
  93538, 93539, 93540. Screen 3026 shows how many hits are left. From the second hit on, the truck drops bear traps
  behind it (placement 93535, template `h_beartrap`). Which clip is used depends on the truck's place on its route:
  three triggers set the value 38611, 8084 or 8089.
- While Bentley or the Guru act, the ordinary guards and the gunships 93450 to 93453 are removed.

### 10.4 `m3_frame_a` 3061, "Frame Team Iceland", worlds 15, 20, 16, 17

| Task | What the player does | Completed by |
|---|---|---|
| 3062 | briefing (3063); Sly and Murray enter the sewer | its script |
| 3064 | steers the raft 93589 through the sewer | trigger 94524 at (16996, 7490, 125) |
| 3066 | Sly lands and goes on | trigger 94527 at (7107, 9827, 125) |
| 3068 | — | script 3069, exit 2957 |
| 3070 | world 16, takes the helmet 93607 without waking anybody | the helmet (class 35, option 1170: task 3070 done) |
| 3074 | goes back | trigger 94530 at (−4083, 2695, 465) |
| 3076 | — | script 3077, exit 2958 |
| 3078 | back to the raft | trigger 94531 at (16684, 7220, 125) |
| 3080 | steers out by another way | trigger 94533 at (7717, −12216, 125) |
| 3082 | — | script 3083, exit 2952 |
| 3084 | Sly hands Murray over to the hangar (3085: Sly climbs on Murray and off again) | use point 94536 at (−5000, −10000, −40), usable by kind 4 |
| 3086 | — | script 3087, exit 2954 |
| 3088 | world 17, Murray's briefing (3089): roll under the lasers, use the charged ball | its script |
| 3091 to 3094 | destroys the four anchors 93574 to 93577, any order | each anchor broken |
| 3095 | the plane 93666 has fallen (3096) | its script |
| 3097 | puts the helmet in place | object 93673 (class 35) at (−621, −515, 167), script 3098 |
| 3099 | leaves (3100) | its script; job exit 2953 |

- In world 16 any of the task events 15, 16, 18 or 22 (a guard hurt, defeated, alarmed, or awake) fails the job with
  script 3072 (message 2358).
- The anchors stand at (−1447, −1051), (734, −1016), (734, 249) and (−1440, 272).
- **Class 83** is the raft, "h_raft": the stick steers, one button rows forward, another back. **Class 35** is an
  object that is carried or put down, with a task on it (option 1277 names its carrying clip).

### 10.5 `m3_hangar_defense` 3101, worlds 15 and 19

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3102, 3104 | Murray | goes in (exit 2956); Bentley and Muggshot talk | their scripts 3103, 3105 |
| 3108 | Murray | hits Muggshot 93683, who holds the door open, **5 times** with what is at hand | the fifth hit |
| 3112, 3116 | — | he withdraws; Bentley starts the traps (3113, 3117) | their scripts |
| 3121 | Bentley | defends with the traps: training | every guard gone after the list has run out |
| 3122 | — | (3123) | its script |
| 3124 | Bentley | defends against guards with explosives | the same |
| 3127, 3129 | — | (3128, 3130) Penelope is asked for help | their scripts |
| 3131 | Penelope | flies the RC chopper 68717 (class 49) and defends the hangar outside | script 3132 to its end |
| 3135 | — | (3136) | its script |

- **3108**: a guard thrown against the door 93694 hurts Muggshot through it; a hit clip of his then takes one from
  the counter, if Murray has health. Door 93694 accepts hits only from guards (class 58), except him. Guards come
  from generator 25351. He cannot be defeated.
- **The traps** are played on a controlled object of class 49, 93738 "h_security_player", with switches 93746 to
  93748 and screens 93752 to 93755. Script 3120 releases guards from a fixed list, each with a pause: 9 in training,
  pauses 1 to 6 s, and 65 in the main part, pauses 1 to 4 s, with a spoken line in between; three kinds of route
  (93770, 93769, and either). When the list has run out, trigger 93773 is switched on, and once no guard is inside,
  it completes the task.
- **How the traps are worked** [D]. The left stick looks at one of two screens: left, or right (beyond 0.5). Up or down
  shows the middle, with no traps. The chosen screen stays until the stick is moved again. Each trap has its own
  button (Triangle, Circle, Cross, Square, in this order) and can be used again after its own time:

  | Screen | Button | Trap | Again after |
  |---|---|---|---:|
  | left | Triangle | fire (101423) | 6 s |
  | | Circle | a ram that pushes (101409) | 4 s |
  | | Cross | a wall of laser beams (101364) | 4 s |
  | | Square | a ram that pushes (101336) | 4 s |
  | right | Triangle | a press (101312) | **7 s** |
  | | Circle | a cage of laser beams (101284) | 4 s |
  | | Cross | electricity (101258) | 4 s |
  | | Square | a pit (101230) | 4 s |

  The time counts from the press and is shown by the screen's symbols 93752 to 93755. The guards come in with **1**
  health, so each hit is final. What is dangerous, by the traps' clips (all kinds do 10):

  | Trap | Clip | Dangerous | Kind |
  |---|---:|---|---|
  | fire | 1.25 s | from 0.1 s | `0x1000` |
  | ram | 0.67 s | from 0.11 s | `0x200` |
  | press | 1.67 s | at 0.2 s | `0x400` |
  | laser cage | 1.00 s | while it plays; its contact part is kind `0x1000` | beams |
  | laser wall | 1.00 s | while it plays | beams |
  | electricity | 0.67 s | while it plays | `0x800` |
  | pit | 1.67 s | the cover is away until 1.5 s [I] | falls |

  On the right-hand way a guard goes on at random by one of two routes (even odds). On the left-hand way he
  passes one of the two rams, 101409 or 101336: the one that is ready, or will be ready sooner. If both are ready he takes
  the side that he did not take last time.
- **Failure in training**: more than 5 guards get through (2495). **In the main part** the plane's stand 93777 takes
  6 + 4·d hits (rounded); at 0 it explodes and the job fails (2493).
- **3131**: hangar health is 200 + 200·d, shown on screen 3133; at 0 script 3134 runs and the job fails. Foes come
  in this order: 2 guards on foot, all of them must go; 2 of a second, heavier kind, the same; 1 tank, the same;
  then a mixed stream with a tank every 15 s or so, each tank waited for, first until no guards remain at a time,
  later while two are still left. The last wait is for no guards. Foes come from the side of the hangar where the
  chopper is not (boxes 93818 and 93819).
  - Cross lowers the cable and grabs, R1 boosts. Alarm 68733 = something is grabbed, 68740 = something has been
    pulled off. Guards need 1 pull, heavy ones 3, tanks (93811, 93815) 10, where a harder boost counts for up to 4.
    The full rule is in [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.2.4.
### 10.6 `m3_semifinals` 3140, Sly's plane, worlds 15 and 21

| Task | What the player does | Completed by |
|---|---|---|
| 3141, 3144 | goes to the hangar (3142), takes off (3145, exit 2959) | their scripts |
| 1807 | shoots down **25** planes | script 3147, alarm 93851 |
| 3152 | (3153) | its script |

- The plane 93166 (template `h_biplane_hero_multi`; planes are class **82**) is the controlled object. The 25
  opponents are placements 93852 to 93876, all in the air from the start. Their health is scaled from 100 % down to
  62.5 % with d.
- Task event **83** = a plane was shot down. It counts only if the shooter is the player's plane or nobody, and only
  while the player's plane has health. After every such event, object 3146 sends the next plane in from a place that
  is away from the player and free of planes within 750 units. Event **84** is a near miss or a similar remark [I].
  Lines come at 10, 3 and 1 left.
- Ammunition (crates 16011) lies under the bridges; running out sets alarm 1922. Trigger 93836 is the barn, only a
  remark.
- Task 1807 has option 1403 (900, 1800), the only task of this episode to have it (section 3).

### 10.7 `m3_wolf` 3202, Bentley then the Guru, world 15

| Task | What the player does | Completed by |
|---|---|---|
| 3204 | briefing (3205) | its script |
| 3208 to 3211 | hits the wolf 93960 with four sleep darts | a dart hit while the wolf has not noticed Bentley and he is close enough |
| 3212 | the Guru gets on the wolf (3216; script 3217 keeps him asleep meanwhile) | task event 26 for class **61**, the wolf |
| 3218 | rides him against the Baron's pilots | **15** defeated (event 16) |
| 3221 | (3222) | its script |

- The job keeps a stalking state, looked at every 0.1 s and shown on screen 3203: too far (3), in range and
  unnoticed (2), noticed (0), hunted (1). "In range" is the box 93961 that rides on the wolf. A dart counts only in
  state 2, and every dart hit makes him notice. In state 0 he turns to state 1 after 5 s, if he is still after
  Bentley, or back to 2 or 3 if not.
- **The wolf** (template `npc_wolf`, class 61) has two kinds [D]. Asleep and hunted he is kind 117912: health
  10,000, and the only hit that counts is the sleep dart (kind `0x80000`, at most one every 0.2 s). For the ride he
  is kind 117913: health 100. While the Guru rides him (guard state 65) a contact part on his front (36983) is
  switched on, so he hurts whatever he runs into (his contact parts of kind `0x8` do **20** and 10); no button
  press is needed for that. The Guru's controls are those of any ridden guard ([guards.md](guards.md) 4d), but the
  wolf cannot be left, never stops, and Square makes his bite 96535 (reach 550). Riding him rumbles the pad when he
  is hit.
- The wolf being defeated fails the job (2826). His health is on screen 3220 during the ride.
- The four gunship and patrol groups are away during the job, and doors 93244 and 93454 are taken away for the ride.

### 10.8 `m3_muggshot` 3225, Bentley, Sly, then Carmelita, worlds 15 and 16

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3226 | Bentley | briefing (3227), enters the hotel | its script |
| 3228 | Bentley | (3230) | its script |
| 3231 | Bentley | insults Muggshot until he agrees to fight | trigger 94574 at (−1367, 2063, 19), script 3232 (10.12), exit 2952 |
| 3233 | Sly | (3234) | its script |
| 3235 | Sly | finds Carmelita 93987 | she notices Sly (task event 18, class 60, with Sly as target) |
| 3238 | Sly | leads her to the square | trigger 94575 at (4351, 3489, 474), half size 1000, counts Sly |
| 1808 | — | (3246) | its script |
| 3247 | Carmelita | defeats Muggshot 93989 | his "defeated" event for group 93683 |
| 3248 | — | (3249) | its script |

For the last fight Carmelita (93988, class **60**) is made the controlled character ([characters.md](characters.md) 13).

**Muggshot 93989** (template `muggshot`, class 64) [D]: health **1,250**, so 50 of her shots; pursuit range 350 near, 500
far. He always sees his target. His attacks, tried in this order ([guards.md](guards.md) 4h):

| Attack | Distance | Angle | Clip | What it does |
|---|---|---|---|---|
| slap 35173 | 0 to 400 (height ±300) | 60° | 1.67 s | hits from 0.42 to 1.0 s; 0.5 s until the next attack |
| guns 101812 | 0 to 2,000 | 60°, clear line | 2.17 s | both guns in turn: shots at 1.17, 1.25, 1.33 and 1.42 s |
| bomb 101810 | 0 to 2,000 | 60° | 1.0 s | throws `muggshot_bomb` at 0.42 s |

- **The slap does 10**, kind `0x2` [D: contact part 101719 of his body, a ball of about 470 round him that is on
  only during those times], scaled as any hit ([characters.md](characters.md) 5a).
- The guns' clip runs at 1 − 0.2·d of its speed (d the difficulty help), so its times get longer, by a quarter at
  most.
- **Guns**: only when she is the first thing in the way, both from the gun and from his own middle. The first two shots
  go 80 to her left and right, the next two straight at the place where she will be in 0.25 s. At 1.8 s the clip goes
  back to its start [I for "start"], so he **goes on shooting** as long as that is still so. A `muggshot_bullet` flies at 4,000 and does
  **1**.
- **Bomb**: 5 + 3·d seconds must have passed since the last. It does **13** within 700.
- After the bomb or the guns there is no wait. A bomb gets a spoken line in 3 of 10 cases (script 3245).
- A hit of **30 or more** always gives him the full reaction, a smaller one goes by his hit table.

### 10.9 `m3_windmill_hack` 3164, Bentley, world 15

| Step | Fly there (task) | Station | Intro | Hack | Lock group |
|---|---|---|---|---|---|
| 1 | 3172 | 93889 at (3193, −8899, 1413) | 3173 | 3176 | 70227 |
| 2 | 3178, 3180 | 93903 at (−6691, −4775, 2035) | 3181 | 3184 | 93902 |
| 3 | 3186, 3188 | 93910 at (1115, −4373, 1873) | 3189 | 3191 | 93909 |
| 4 | 3193, 3195 | 93924 at (−2959, −10736, 1490), the control tower | 3196 | 3198 | 93923 |

- 3170 is the briefing (3171), 3200 the finish (3201: the windmill 93239 breaks, the dyke 93929 bursts).
- A station (template `hack_station`, machine 70225: 1763 unused, 1764 ready, 1765 hacking, 1766 done) names its
  "fly there" task in its option 1990 and completes it when Bentley uses it from the front (use point 68928, script
  74138) [D].
- **The hack** is played in the same world, 25,000 units up. The ship 68931 is a controlled object of class **74**,
  "hack_ship", with full health at each start. The right stick fires, the left moves. Each maze is one of four
  groups that are switched on only for its task. It ends when its lock, class **77** (template `hack_lock` 74219),
  is reached: each lock's own method starts the closing script (3177, 3185, 3192, 3199). If the ship is lost the
  task is tried again from its checkpoint [I]. The rules of ship, keys, gates and lock are in
  [vehicles-and-minigames.md](vehicles-and-minigames.md) 3.1. The ship starts at (5326, 0, 25000); the lock is at
  the other end, (−797, −46).

  | Maze | What stands in the way |
  |---|---|
  | 1 (70227) | a gate that needs two colour locks; slow enemies |
  | 2 (93902) | a gate that needs four (two of colour 76125, two of 76124); four keys, a gravity well, seven turrets |
  | 3 (93909) | gate 115557 needs two; the keys lie behind a gravity well; a dreadnought |
  | 4 (93923) | gate 115514 needs two; two carriers hold the keys; a dreadnought |
### 10.10 `m3_heist` 3259, "OP: Turbo Dominant Eagle", worlds 15 and 21

| Task | What the player does | Completed by |
|---|---|---|
| 3261 | briefing, checkpoint 51592. Option 1417 puts the four gunships in flight | its script |
| 3265, 3268, 3271, 3274 | Sly glides to four gunships 93450 to 93453, any order, and places a tracker on each | use points 94585, 94587, 94589, 94591 riding on them; scripts 3266, 3269, 3272, 3275 |
| 3267, 3270, 3273, 3276 | (one checkpoint after each) | at once |
| 3277 | all four done (3278) | its script |
| 3281 | Murray rows the raft 93589 with a rope tied to the antenna 94140 | see below |
| 3285, 3287 | the second and the third beam, with obstacles in the way | see below |
| 3289 | Sly goes to the hangar | trigger 94605 at (−198, −8104, 11) |
| 3292 | takes off (3293, exit 2959) | its script |
| 3295 | shoots down the Black Baron among 25 planes | the Baron's plane shot down while the player's has health |
| 3298, 3303 | the gunships explode; the fight on the wing begins (3300, 3305) | their scripts |
| 3314 to 3318 | beats the Baron | below |
| 1821 | (2509) | its script; exit 2960 |

- **The gunships.** Until 3277 is done, falling into trigger 94105 fails the job (2508: too close to the ground, the
  trackers break). Trigger 94106, which covers nearly the whole stage, sets one of Sly's values (property 381) to
  4.2 while he is inside; *interpretation:* it makes the glider carry further [I].
- **The antenna.** Each phase needs the raft to cross three triggers in order, at (−1445, −1008), (−785, −236) and
  (218, 626), half size 500 × 1135. Each crossing bends the beam one step further; the third breaks it. Meanwhile
  boats fire at the raft every 2 to 5 s each (script 3283), from the second phase on. The rope runs from the raft to
  a point on the antenna that changes with each phase.
- **The final dogfight** uses 25 placements 94246 to 94270, with health scaled as in 10.6. Planes shot down by
  others are replaced. The Baron's plane is told apart by a flag (property 1584)
  and has health 2,000 (vehicles-and-minigames.md 7.2.3).
- **The Baron** 94130 (`npc_baron`), health **750** (set by his script; the template's 200 is not used):

| Phase (task) | Ends when |
|---|---|
| 1 (3314) | his health falls below 500 |
| 2 (3315) | he stands aside, safe from harm; the pilots sent in are beaten: at most 3 at a time, 9 in all |
| 3 (3316) | his health falls below 250 |
| 4 (3317) | as phase 2 |
| 5 (3318) | he is defeated |

- **His attacks** [D]. Only one is allowed at a time ([guards.md](guards.md) 4h). When its clip ends, the next is drawn
  from a set with two of the first kind, one leap, and 3 quick strikes (2 when the help value 107 is over 0.55, 1 when
  it is over 0.85):

  | Attack | Distance | Clip | Hits | Damage, kind |
  |---|---|---|---|---|
  | strike 96199, 250 forwards | 0 to 500 | 2.0 s | 0.83 to 1.0 s | 10, `0x200` |
  | quick strike 96201, to any side | 0 to 600 | 1.0 s | 0.17 to 0.42 s | 3, `0x100000` |
  | leap 71860, 595 forwards | 0 to 700 | 2.0 s | 1.0 to 1.17 s | 10, `0x400` |

  All for a height within 300. He refuses an attack when the point 46 in front of him isn't over what the player is standing
  on, that is, over the edge of the wing [I for the meaning]. He circles at 100 to 200 and 50 to 250. The template's fourth
  attack 96197 belongs to a mode that is not used here.
- Outside phases 2 and 4 the generator keeps one pilot at a time, without a limit. A pilot beaten outside box 94136
  is thrown off sideways at 4,000. Sly's defeat runs script 3312, a taunt that depends on the phase, and restarts.

### 10.11 `m3_map` 3341

As in episode 4: 3342 at once, 3343 treasure map 94611 (class 153), 3344 at once. Optional.

### 10.12 Talking games

Tasks 2987, 3032 and 3231 are conversations with choices. The script gives control to object 2962 (class **72**,
"cdp_hotel") and puts up a menu with command **0x6C**: a menu line, then pairs of a choice's line and the label the
script goes to when it is chosen (labels are command 0x20). The branches end with 0x21, "go to a label"
([scripts.md](scripts.md) 7.3) [X].

- A menu shows **at most three** choices: the first three of its list that have not been chosen yet in this run of
  the script. They take the buttons with masks 0x80, 0x10 and 0x20, in that order [X] (Square, Triangle and Circle
  by the pad table). So in the two lists of five, where the right one stands last, it appears only after two wrong
  ones.

A wrong choice plays its two or three lines and goes back to the same menu, so a conversation cannot be failed. The
right one leads on:

| Task | Menu | Choices | Leads on |
|---|---|---|---|
| 2987 | 2645 | threat of violence 2651, threat to expose him 2654, logical argument 2657 | **2657** |
| | 2647 | promise to protect him 2659, swear secrecy 2662, compliment 2665 | **2665** |
| | 2649 | refuse 2669, bribe 2672, agree to the favour 2675 | **2675** |
| 3032 | 2373 | intellectual 2377, an impression 2380, political 2382, historical 2384, physical humour 2387 | **2387** |
| 3231 | 2556 | his record 2558, breath 2561, mind 2564, looks 2567, his mother 2574 | **2574** |

A menu with no pairs (2644, 2646, 2648, 2372, 2555) comes just before each first showing; it only sets the menu
line, with no choice to make [X]; what the player sees is open.

### 10.13 The two-player jobs

Both are opened at once by `t3_intro` through 3322 and 3333, have option 1362 (the player's defeat is ignored) and
completion mode 2 (they can be played again), and count for nothing in the story.

**The duel `m3_biplane_multi` 3323**, world 21: 1814 (3328), 3329 (script 3330), 3331. Planes 94392 (Sly, player 1)
and 94393 (Carmelita, player 2).

- The first with **10** points wins. A plane that goes down gives the other a point. The score is looked at 0.25 s
  later, with the same rule for a tie as in 8.1a, and the same announcer.
- The beaten player's view fades; then the plane starts again with full health at whichever of twelve markers
  (94376 to 94387) is farthest from the other plane.
- The ceiling is 15,000 (property 993). Power-ups come from three dispensers: 94388 (747, 1631, 619), 94389
  (−12949, −1581, −146), 94390 (13754, −2144, −146). The planes' health and shots:
  [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.2.3.

**Hacking for two `m3_hack_multi` 3334**, world 22: 1815, 3337 (script 3338), 3339. Ships 93052 (player 1) and
92990 (player 2), template `hack_ship_multi`. They play **together** on one screen, for points on screen 3335.
(Correction: an earlier version took the 20 for lives or points; they are lives.)

- **Ships.** Health **20**, so two hits. They can't hurt each other. **20 lives for both** (screen 3336). A
  destroyed ship costs one and starts again at its dock after **2 s**. At 0 lives it stays away until the board is
  done, then comes back. It is lost when both are down with no life left. Spoken warnings come at 10, 3, 1 and 0.
- **Six boards.** Each has one of five wall plans, drawn so that the same doesn't come again soon; the draw is kept
  in the save. The enemies depend only on the board. Four generators stand in the middle of the sides: 0 left
  (−1550), 1 right, 2 top (1500), 3 bottom.
- **Waves** are written as `generators: number each, kind, seconds between two`. "→ n" waits until n enemies in all
  have been destroyed on this board, "→ all" until every one ordered so far has. A generator with an unfinished
  order waits for it before it takes the next. An order of n is shared out to the generator's five spawn points,
  one enemy at a time each.

  | Board | Time for the bonus | Waves (S slow, E ordinary `hack_enemy`, H with shield, G gunship 92975, L with gravity 92968) |
  |---:|---:|---|
  | 1 | 130 s | 0: 20 S, 5 to 7.5; → 10; 1: 10 S, 5 to 7.5; → 25; 2 3 0 1: 25 S, 3.5 to 5; → all; 0: 20 E, 1 to 3; → 145; 1: 20 E, 1 to 3; → 160; 2 3: 20 E, 1 to 3; → all; 2 3 0 1: 25 E, 3.5 to 5; → 270; 2 3 0 1: 20 E, 1 to 3 |
  | 2 | 110 s | 2 3 0 1: 15 S, 3.5 to 5; → 40; 2 3 0 1: 15 E, 3.5 to 5; → 100; 0 3: 15 E, 1 to 3; → 140; 1 2: 15 E, 1 to 3; → all; 2 3: 60 H, 3 to 5; → 200; 0 1: 15 S, 3 to 4; 0 1: 15 E, 1 to 3; 0 1: 15 H, 3 to 5 |
  | 3 | 140 s | 0 1 2 3: 10 E, 1 to 3; → 30; 0 1 2 3: 20 E, 3.5 to 5; → 100; 0 1 2 3: 20 S, 1 to 3; → all; 0 1: 30 H, 1 to 3; 2 3: 30 S, 3.5 to 5; → 300; 0 1: 30 S, 2.5 to 3; 2 3: 30 H, 1 to 2; → 420; 0 1 2 3: 20 E, 1 to 3; → 500; 0 1 2 3: 30 H, 2 to 3 |
  | 4 | 160 s | 0: 40 S, 1 to 3; 1: 40 E, 2 to 3; → 40; 2 3: 20 S, 2 to 3; → all; 2 3: 40 H, 2; → 160; 0 1: 20 S, 3 to 4; → 230; 2 3: 40 G, 4 to 5; → 280; 0 1: 20 S, 3 to 4; → 350; 2 3: 20 E, 4.5 to 6; 0 1: 20 G, 4 to 5; → all; 0: 40 G, 4 to 5; 1: 40 H, 4 to 5; 2: 40 E, 3.5 to 5; 3: 40 S, 3 to 5 |
  | 5 | 190 s | 2 3: 40 G, 3 to 4; → 40; 0 1: 20 S, 2 to 3; → all; 2 3: 40 H, 2 to 3; 0 1: 40 G, 3 to 4; → all; 2 3: 40 H, 2 to 3; 0 1: 20 E, 3.5 to 5; → all; 0: 30 L, 3.5 to 5; → 415; 2: 15 L, 3.5 to 5; → 430; 1 3: 30 L, 3.5 to 5; 2 0: 30 S, 2 to 3 |
  | 6 | 120 s | the boss 92856 |
- **Leaving a board.** When all are destroyed two gates open, one per ship; each player flies into their own. The
  next board begins when both are in.
- **Bonuses** after each board, added to the common score [I for "common"]:

  | Bonus | Points |
  |---|---|
  | time | 100 × each second left of the bonus time |
  | no death: at least one of the two didn't die | 1,000 × the board's number |
  | neither took a power-up | 1,000 × the board's number |
  | one of the two never fired | 10,000 |
  | otherwise, if either destroyed more than one enemy per four shots | 2,500 |
  | board done / all six done | 500 / 5,000 |

- **Power-ups** appear at one of 16 places on the board, one at a time, at the free place farthest from both ships.
  The pauses are 18 to 20 s on boards 1 and 2, 15 to 18 on 3, 5 to 8 on 4, 6 to 10 on 5; none come on 6. Touching
  one gives a random kind that is allowed on the board:

  | Kind | Effect | Boards |
  |---:|---|---|
  | 0 | shield: shots do nothing for **10 s** (each new start gives 1 s of it) | all |
  | 1 | one more barrel: 1 → 2 → 3 (the middle one, two side by side, or all three); kept until the ship is lost | all, but the third barrel only from 4 on; never with three |
  | 2 | everything on the board takes a hit of kind `0x100` | 4, 5 |
  | 3 | **15 s**: a beam between the two ships; what lies in it is hit | 1, 2 |
  | 4 | **15 s**, both ships: each also fires a shot in the direction the other's gun points | 3, 4 |
  | 5 | **15 s**, both ships: each fires shots of the other's colour, and a partner's shot that reaches it does nothing but light it up | 2, 3, 5 |

  Losing the ship ends them all.
- Shots fly at 2,000. Player 1's colours are 25 and 14259, player 2's 14259 and 25; once the save's episode count
  is above 5, 31 takes the place of 14259 [I for "episode count"].

**Not read:** the points for one destroyed enemy, and what property 1434 of the first ship does (1,250 to 2,500; to
3,500 on board 6).

## 11. Episode 6, China, task by task [D]

Read the same way as sections 9 and 10, from worlds 23 (outside), 24 and 25 (Murray's and Sly's parts of the first
job), 26 (bamboo forest), 27 (the flat), 28 (Tsao's office), 29 (the palace hall) and 30 (the treasure hall).

### 11.1 Order

| Step | Task or job | Opened by |
|---|---|---|
| 1 | `t4_intro` 3380, then `m4_recon` 3381 | episode start |
| 2 | safe-house talk 1 (1834, exit 3440) | 3438 |
| 3 | `m4_get_job` 3449, `m4_van` 3509, the Grapple-Cam purchase, in any order; also `m4_murray_bounce` 3442 | 1834 |
| 4 | `m4_webcam` 3540 | the purchase |
| 5 | safe-house talk 2 (1835, exit 3583) | all of 3506, 3532, 3581 |
| 6 | `m4_stealing_thiefnet` 3584 | 1835 |
| 7 | safe-house talk 3 (1836, exit 3627) | 3622 |
| 8 | `m4_zombies` 3629, `m4_rccar` 3672, `m4_battery` 3684, in any order | 1836 |
| 9 | safe-house talk 4 (1837, exit 3710) | all of 3670, 3683, 3708 |
| 10 | `m4_heist` 3712 | 1837 |
| 11 | `m4_map` 3806 and `t4_complete` 3805 | 1822 |

- The talks work as in episode 4; the follow-up tasks are 3441, 3628 and 3711 (talk 2 has none).
- The purchase works as in episode 5 (10.1): query 3534, job `m4_webcam_purchase` 3536, object 3538, item 13, page 6.
  `m4_webcam` also grants the item each time it begins.
- `m4_murray_bounce` is optional: tasks 3444 to 3448 have no script; three triggers that need no character check,
  at (−6994, 3014, 6041), (1012, 1813, 4971) and (7358, −8520, 5169), complete 3445, 3446 and 3447.

### 11.2 `m4_recon` 3381, Murray, Penelope, Sly, Bentley, the Guru, worlds 24 and 25

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3383, 3384 | Murray | briefing; is told to bounce up to the Panda King | scripts, the last 3386 |
| 3387 | Murray | bounces to the upper ledge | trigger 70149 at (−2001, −50422, 1250), counts 26; script 3388 |
| 3389 | Penelope | takes over the RC car 38546 | script 3390 |
| 3394 to 3400 | Penelope | shoots down seven bamboo clumps 68305 to 68311, any order | each one broken |
| 3401, 3403 | Sly | (3402, 3404) | their scripts |
| 3405 | Sly | reaches Murray, who throws him | trigger 70152 at (−2087, −50338, 1235), counts 24; script 3406 |
| 3407, 3409 | Sly | breaks the two pinwheels 68420, 68425 loose | scripts 3408, 3410 |
| 3411 | Bentley | (3412) | its script |
| 3413, 3415 | Bentley | shoots darts at the fireworks on pinwheels 68436, 68437, any order | scripts 3414, 3416; the second also completes 3418 |
| 3420 | the Guru | (3421) | its script |
| 3422, 3424 | the Guru | rides a guard into each of two rockets, any order | use points 68457 at (3656, −51816, 784), 68479 at (3393, −51343, 765); scripts 3423, 3425 |
| 3426 | the Guru | (3427) | its script |
| 3429 | the Guru | rides the fallen pinwheel up to Sly | trigger 70163 at (−1595, −50500, 1235), counts 29; script 3430, exit 3367 |
| 3432 | Sly | world 25 (3435): fights the Panda King of his memory | — |
| 3437 | Sly | wins | the script's end |
| 3438 | — | leaves (2592) | its script |

- **Bentley's pinwheels** turn faster with each firework he sets off: 2, then 3, then 12 rad/s, rising by 0.2 every
  0.1 s. They come loose after the third [D].
- The clumps accept only damage of kind 0x100 and fall by their machine, 1754 to 1755. A script counts them and
  speaks when two and when one are left.
- **The Panda King** 68304 has health **1,000**, shown on screen 3431. Each time his health drops into a lower
  **fifth** he breaks off and plays a pause. The first pause (below **800**) ends the first round and the second
  (below **600**) the fight, so he is never beaten down to 0. After each, script 3436 puts both back in their places
  and a talk follows, the first one with choices. The menus are 3173 and 3174, as in 10.12. In the first talk any
  of the three choices simply gives a reply
  and the fight goes on; no choice there is wrong. After the second talk the script requests "done" for 3437.
  While Sly is outside the inner area (box 68314, 1,016 × 726) the king keeps to one of two actions chosen by which
  side Sly is on; once Sly is inside, he first changes place and then picks one of three attacks at random, one of
  them twice as often.

- **His attacks** ([guards.md](guards.md) 4h; template `flashback_panda_king`) [D]. He always sees Sly, never waits
  for his turn and has no pause between attacks. Only one attack is allowed at a time; the next is chosen when the
  last one's clip ends. Every attack needs Sly within 20° of his nose. All hits do 10.

  | Where Sly is | Attack | Distance | Time | What it does |
  |---|---|---|---:|---|
  | outside | fireball and leap 68006, 68008 | any | 1.5 s | at 0.67 s one fireball; at 0.75 s he leaps |
  | inside | palms 68000 | 0 to 650 | 2.33 s | hits from 1.67 to 1.87 s, both hands, kind `0x400` |
  | inside | chop 68002 | 0 to 650 | 2.17 s | hits from 1.42 to 1.67 s, kind `0x400` |
  | inside | wheel 68004 | 0 to 650 | 2.44 s | hits from 1.35 to 1.67 s, kind `0x200` |

  - **Leap.** There are three places in a row, **525** apart, across the line from the middle to Sly, 820 above the
    middle's height. He flies to the next one in 0.5 s: with 68008 towards one end of the row, with 68006 towards
    the other, by the side he is on. So he swings to and fro in front of Sly and throws from each place.
  - **Fireball** (`c_fireball_ammo`, class 91): straight, burst radius 55, damage 10, kind `0x100`. It is aimed at
    where Sly is, at a height of 343 − 0.245 × Sly's distance from the origin, kept within −240 to 100. Its speed
    is (s + 1,500) ÷ 2 + d·(s + 3,500) ÷ 6, with s the distance to that point kept within 1,000 to 2,500, and d the
    difficulty help.
  - **When Sly gets inside**, the king first carries out list 68012 (he goes to the middle), then draws his attacks
    from a shuffled set of four, in which the wheel is there twice. The set is shuffled anew for each draw.
  - **When a fifth of his health is lost** he plays clip 67988 (1.5 s, list 68014). At 0.58 s it makes Sly jump
    away from him, to the nearest point of a path round the arena.

### 11.3 `m4_get_job` 3449, Bentley, then Sly, worlds 23 and 29

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3451 | Bentley | enters the palace in disguise | script 3452, exit 3362 |
| 3453 | Bentley | finds General Tsao 68584 | trigger 70173 at (410, 1540, 218), half size 425 × 425 × 250 |
| 3455 | — | talk (3457) | its script, exit 3359 |
| 3458 | Sly | (3459) | its script |
| 3460, 3465, 3476 | Sly | photographs three pairs of guards | the picture counted (below) |
| 3485, 3489 | Sly | enters the hall (3486, exit 3362; 3490) | their scripts |
| 3491 | Sly | goes into the hall proper | trigger 70191 around (1021, 0, 649), counts 24 |
| 3492, 3495, 3498 | Sly | photographs Tsao three times | the picture counted |
| 3501 | Sly | goes back to him | trigger 70194 at (1161, −29, 43) |
| 3503, 3506 | — | talk (3504), finish | their scripts |

| Photo task | Guards | Picture target (class 43) | Extra condition |
|---|---|---|---|
| 3460 | 68589, 68590 near (6732, 11191, 4619) | 68599 at (6921, 11650, 4740) | — |
| 3465 | 68592, 68593 near (132, 8509, 6523) | 68600 at (599, 9443, 6648) | they hold the pose for 5 s, then rest for 3 s, over and over; the target counts only while they pose |
| 3476 | 68595, 68596 near (2857, 525, 2545) | 68601 at (2466, −135, 2687) | a third guard, 68597, walks into the picture; while he is in it the target is marked as blocked (property 1226). He has to be taken out of it first |

- Talking to a pair in disguise makes it walk to its places and pose; only when both stand there is the picture
  target switched on (scripts 3463, 3472, 3483).
- **Failures.** The job fails when the disguise is lost or taken off (task events 77, 30, 81: messages 2999, 3012,
  3013) and when one of the posing guards is defeated (3000).

### 11.4 `m4_van` 3509, Penelope's chopper, Murray, the Panda King, world 23

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3514 | Penelope | (3515); flies the chopper 68717 | its script |
| 3516 | Penelope | drags the van 68698 to the shore at (−8212, 6997, 2398) with the cable | trigger 70198 at (−8414, 7224, 2190), half size 677, counts the van |
| 3519 | — | (3520) | its script |
| 3521 | Murray | breaks the ice off the van, then fights the guards | script 3522 |
| 3523 | — | (3524) | its script |
| 3526 | Penelope | covers Murray, who tows the van | the van reaches the end of path 68788 (script 3527) |
| 3528 | — | (3529) | its script |
| 3530 | the Panda King | from turret 68806 at (−5481, −8160, 2991): destroys the spike traps, covers Murray | script 3531 |
| 3532 | — | (3533) | its script |

- The chopper's flight and cable are in [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.2.4.
- **Dragging (3516).** A marker points at the van while it is not held, and at the shore while it is. Homing
  missiles fly at the chopper: one every **20 s**, never more than two at a time, speed value 1,000. Guards appear at
  the nearest of nine places 68707 to 68715 within range and out of view, at most **two** groups at a time; a place
  whose guard was beaten stays empty for 3,600 s, so for good.
- **Ice (3521).** Four pieces 68759 to 68762 sit on the van. Each change of state counts one, and **eight** are
  needed. Then generator 68773 at (−6156, 5036, 4658) sends guards until the last piece is gone, and the task is done
  when no guard is left near the van (trigger 68772, half size 2,677 × 2,803).
- **Towing (3526).** Murray walks the van's path by himself. A rope pulls only when he is more than **500** from the
  van and ahead of it; the van's gain is 0.05 per unit of excess, at most 50, less a drag of 13 when it stands and 11
  when it rolls, and its speed stays between 0 and 20. Murray's own speed is limited to 200. Screen 3508 shows
  Murray's health; while his "hurt" clip 6434 plays he takes no more damage. Guards come from 68787 at three places
  that change in random order.
- **Spikes (3530).** Four pairs, in order: 68793 and 68795; 68818 and 68819; 68822 and 68823; 68826 and 68827, along
  the path from (−7877, 2) to (−8261, −3724). Murray waits before each pair until both are destroyed, then walks to
  the next. Guards come from 68831 at four places.

- **The turret (3530)** `c_turret` 68806 [D]. Holding R1 fires one shot about every 0.17 s [I for the figure: the
  length of its clip].
  - A shot (`c_turret_bullet`, class 91) flies at 30,000 and does **15** within a radius of 200, or 10 if it hits
    Murray.
  - **It overheats.** A bar goes from 0 to **20**. Every 0.25 s it rises by 2 while R1 is held and falls by 6 while
    it isn't, so 2.5 s of steady fire fill it. When it is full the turret stops. It works again as soon as the bar
    has fallen once: at the next step after R1 is let go, or after 1.5 s if R1 stays pressed.
  - Limits: tilt −0.95 to 0.78 and pan −0.78 to 0.85 rad, field of view 0.15 to 0.7 (options 1094, 1095, 1104 on this
    placement). It can't be hurt here, and Triangle doesn't leave it.
- **Where the towing guards come from** changes with the van's place: four boxes on its way (70202 to 70205) each
  set a new list of allowed places, of 3, 4, 2 and 0.

### 11.5 `m4_webcam` 3540, Sly and Bentley, worlds 23 and 28

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3543 | — | binocular briefing (3544) | its script |
| 3545 | Sly | gets behind the second guard | trigger 70215 at (5538, 5766, 3651), counts any; script 3546 |
| 3548, 3550 | Bentley | steals the first key from guard 68846 | the item taken |
| 3553 | Sly | steals the second from 68847 | the item taken |
| 3554, 3556 | Sly | brings it to Bentley | trigger 70217 at (795, −2506, 2237), counts 24; script 3557 |
| 3558, 3560 | Bentley | opens both padlocks 68896, 68897 of door 68899 | use point 68893 at (12351, 8138, 4181); script 3561, exit 3360 |
| 3562 | Bentley | (3563) | its script |
| 3565 | Bentley | lures a guard onto plate 68915 and puts him to sleep there | trigger 70221 at (1292, 0, 341), a guard on it for **15 s**; script 3567 opens door 68918 |
| 3568 | Bentley | — | its script |
| 3570 | Bentley | the same with plate 68920 | trigger 68921 at (1196, 727, 938), 15 s; script 3572 switches lasers 68922, 68923 off |
| 3573 | Bentley | (3574) | its script |
| 3576 | Bentley | uses the hack station 68927 at (1371, −1475, 646) | script 3577 |
| 3578 | the ship | the hack, group 70227 (vehicles-and-minigames.md 3.1) | its lock, script 3580 |
| 3581 | — | — | its script |

- **The two keys.** The second must follow the first within **6 s**: script 3552 starts the timer as it hands control
  to Sly, script 3555 (after the second theft) stops it, and when it runs out the job fails with message 3451.
- **Failures outside**, during 3543, 3550 and 3553: one of the two guards defeated (3420) or alarmed or awake (3419,
  events 18 and 22); during 3550, one of them hurt by a dart, bomb or blow (3418). After 3418 and 3419 the player
  whose guard it was is put back. Inside, the guard of the current plate being defeated fails the job (3421).

### 11.6 `m4_stealing_thiefnet` 3584, Bentley, then Sly, worlds 23, 29 and 26

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3585, 3587 | Bentley | enters (3586, exit 3362; 3588) | their scripts |
| 3589 | Bentley | uses the station 68927 at (−2373, 1661, −3) | script 3590 |
| 3591 | the ship | hacks; Tsao's likeness 68945 defends the lock | script 3593 |
| 3594 | — | leaves (exit 3359) | its script |
| 3596 | the Guru, Sly | the prayer bell (3597) | its script |
| 3598 | Sly | walks across the air | trigger 70233 at (−9891, −897, 5335), counts 24; script 3600, exit 3361 |
| 1809 | Sly | world 26, talk (3601) | its script |
| 3603 | Sly | fights Tsao 68935 on the tree tops | Tsao beaten |
| 3614, 3617 | — | (3616, 3618) | their scripts |
| 3620 | Sly | fights him on the ground, 68936 | Tsao beaten |
| 3622 | — | (3623) | its script |

- **The likeness** (`hack_prince`, class 75) has health **150**; its shields **30** each (correction: the
  template's 5 is replaced on the placements), its turrets 30. When it hits the
  ship, one of eleven taunts is played.
- **The air path** is 24 pieces in a row. Reaching a piece brings up the next, and the piece four back fades away in
  0.5 s. So the player always has about four behind and one ahead, and cannot wait.
- **Tsao** (class 65, `npc_prince`) has health **60** on the tree tops and **300** on the ground; a value of 20 and
  150 exists for a game state that never occurs in the release build. Damage of one kind (record field 1495 = 4)
  counts half.
- **Tree tops.** Six poles stand in a ring of radius 1,400 around (0, 0), 60° apart. Only a hit while Sly is
  not defeated counts. Tsao starts at the pole farthest from Sly. He throws three times there, then repeats: one
  move, two throws. Each throw
  sends one missile straight at where Sly is. The
  move is normally to a pole 2, 3 or 4 places on, with an attack picture for each. Once his health is **below 75 %**,
  the chance of moving to a neighbouring pole instead is 0.6 − 0.5·d per move. While Sly is hurt or down, Tsao skips
  his throws. Sly's jump is set to reach 6,000 and lands on poles; leaving the ring means falling.
- **Tsao on the ground** has four attacks ([guards.md](guards.md) 4h), tried in this order, and more of them as he
  weakens [D]. Between attacks he waits 0.2 to 0.5 s (the default).

  | Attack | Distance, height | Clip | What it does | Allowed |
  |---|---|---:|---|---|
  | 68939 | 450 to 1,000, −200 to 150 | 1.67 s | at 1.08 s a creature rises from the ground (74723) and goes for Sly | below 75 % |
  | 68941 | 0 to 650, 300 to 1,000 | 1.67 s | at 0.83 s calls a small dragon (74698) | below 50 % |
  | 68942 | 650 to 1,000, −300 to 800 | 1.67 s | the same | below 50 % |
  | 68940 | 0 to 650, −200 to 1,500 | 1.67 s | a blow, dangerous from 0.67 to 1.17 s; 10, kind `0x200` | always |

  - Below 75 % the order is 68939, 68940; below 50 % it is 68939, 68941, 68942, 68940.
  - 68939 is refused while one of his creatures is alive, and otherwise in half of the cases. 68941 is refused in 3
    of 10 cases.
  - **The creature** is a guard with an attack of its own within 300 of Sly (1.28 s). Touching it costs 10, kind
    `0x200`. It is gone after its attack or when it has hit something or is hit. Small hands come out of the ground
    along its way, only for show.
  - **The dragon** is the same kind of thing: attacks within 400 of Sly, one for a height up to 300 and one for a
    Sly above that. Its fire does 10, kind `0x1000`; its body 5, kind `0x200`.
  - **His dodge strikes back**: clip 74776, 1.33 s, dangerous from 0.95 to 1.25 s, 10, kind `0x200`. A hit by it
    throws Sly half as fast again.
- Sly's defeat in either fight runs a taunt and restarts.

### 11.7 `m4_zombies` 3629, the Panda King and Sly, worlds 23 and 27

| Task | What the player does | Completed by |
|---|---|---|
| 3632, 3635, 3637 | the flat (exit 3368): a talk with the mirror (3636), back | their scripts |
| 3640 | hold L1 to load, let go to fire, at the drum 69221 | the drum hit |
| 3642 | two vampires, 69233 and 69234 | both beaten |
| 3644 | the gravestone 69235 with a full pack | it breaks |
| 3646 | four vampires 69240 to 69243 with one pack | all beaten |
| 3648, 3650 | goes to the first cache (as 30) | trigger 70251 at (10185, 7361, 4047) |
| 3651 | Sly brings the fireworks out (3652) | its script |
| 3653 | goes to the second | trigger 70253 at (−8534, −911, 2507) |
| 3655 | covers Sly while he picks the lock | script 3656 |
| 3657, 3659 | (3658); goes to the third | trigger 70255 at (724, −7857, 2082) |
| 3661 | covers Sly again | script 3662 |
| 3663, 3665, 3667 | (3664); goes to the graveyard | trigger 70258 at (8072, 8962, 4798) |
| 3669 | breaks the crypt 69323 at (7400, 8812, 4363) | it breaks |
| 3670 | (3671) every vampire dies | its script |

- **Vampires** (class 61, health 50) hop towards Sly. Each guard phase draws them from one placement and keeps
  a limit alive; every interval it fills up to the limit at one group of places picked at random:

  | Phase | Limit | Every | Places |
  |---|---|---|---|
  | 3655 | 4 | 6 s | three single places |
  | 3661 | 6 | 10 s | groups of four; later mixed with, then only, groups of six; then other groups of six |

  When Sly's script has finished the lock the spawning stops, and the task is done once no vampire is left alive.
- **Loading and firing** [X: `0x001EA3F8` to `0x001EB340`; D for clips and values].
  - **L1 held** loads (correction 2026-12-23: not L2; hints 3502, 3513 to 3515). The count starts at 0 every time. The loading clip 1792 takes 1.2 s and goes round and
    round; it adds one firework at **0.4 s** and one at **0.87 s** of each round, up to **8** (option 1886). So a
    full pack takes about **4.5 s**.
  - **L1 let go** with at least one loaded fires them all: clip 1791, the first at 0.1 s, then at 0.17, 0.23, 0.33,
    0.4, 0.5, 0.57 and 0.67 s. With none loaded nothing happens.
  - **A full pack must be let go within 1 s.** The controller rumbles while it is full. After 1 s it goes off in
    his hands: it is lost, and it bursts at his place (35351: radius 400, damage 10).
  - *Correction:* an earlier version said that the pack holds one, two and then three fireworks. The number is
    always up to
    8. What grows with the caches is the number of **kinds** that are fired in turn: one kind at first, two after
       the first cache, three after the second.
  - A pack of 8 fires the **strong** kinds, damage **50** each; any smaller pack the **weak** ones, **25** each.
    Radius 75, and 55 for player characters. They are homing shots (class 92) that start at 3,000 and go up to
    5,000 to 8,000 by kind. They don't hurt the king.
- **Choosing targets** [X: `0x001EAB40`, `0x001EAA00`, `0x001EAF80`, `0x001EB118`]. This goes on while L1 is held:
  - Up to **4** targets. A new one is added when it is on the screen, near the middle, and at least one of four
    lines from the camera to its edges is free. "Near the middle" goes by the sideways distance only: within 0.4 of
    the middle close by, less with distance (0.4 − 0.00012 × distance), never less than 0.08; the edge of the
    screen is taken as 1 [I for that unit].
  - Guards that are already defeated don't count, nor does what belongs to the king. While enemies are near him,
    breakable things (class 111) don't count either [I for "near": `0x00153290`].
  - With 4 targets taken, a new guard replaces a target that isn't a guard.
  - A target is kept for at least **0.85 s** (option 1888; the placement 30 in world 23 replaces the default 0.5).
    After that it is dropped once it leaves the screen.
  - The meter 35252 shows how near the middle the best target is, the meter 35250 how full the pack is.
- **Who gets what.** Guards come first in the list, then breakables. The fireworks go to the targets in turn, round
  and round; when both sorts are there, a breakable gets only one. With no target each goes to a random spot 750 to
  1,000 away and 1,000 below him.
- **The gravestone and the drum.** The gravestone takes damage only from his fireworks, and only from 50 up: so
  only from a full pack [D].
- **A vampire's attack** [D]: within 450 of Sly (height −200 to 150), 1.0 s long, dangerous all the time, 10, kind
  `0x200`. There is no pause after it.
- While 3669 is current a generator 69322 by the crypt sends vampires without end, and only then can the crypt be
  damaged.
- The ordinary guards are away during the covered phases.

### 11.8 `m4_battery` 3684, Bentley, Sly and Carmelita, world 23

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3685 | Bentley | briefing (3686) | its script |
| 3687 | Bentley | reaches the battery | trigger 70274 at (−5459, 8031, 2886), half size 200 |
| 3688 | **Carmelita** | shoots Sly, who carries the battery, to charge it (3689 to 3696) | 16 hits |
| 3697 | Sly | plugs the battery into socket 69500 at (12553, 3827, 3605), waits, takes it out again | script 3701 |
| 3702 | Sly | plugs it into the van's socket 69501 at (−5645, −7204, 1116) and waits | script 3707 |
| 3708 | — | (3709) | its script |

- **Charging.** The bar 3691 starts at **16** and falls by one for each hit of Carmelita's shock shot. Sly runs by
  himself between fixed points, always to a neighbour of the point he is at, picked at random among those that lead
  away from Carmelita if there is one. When the count is down to **13**, to **6** and to **0** he changes place:

  | Until | Points | Way there |
  |---|---|---|
  | 13 left | 10, round (−6149, 5647) to (−6285, 3614) | script 3694 |
  | 6 left | 13 | script 3695, a long run |
  | 0 left | 7 | script 3696 |

  Hits while he is on a long run count, but the change waits for the run's end.
- **Stabilising.** The socket's machine (69633) goes from 70279 (empty) to 42475 (ready). Hints tell the player to
  wait. Pulling the battery early only gives a hint. Carmelita chases Sly from 3697 on. In 3702 the task is done only
  if Sly is not defeated at the moment the transfer ends.

### 11.9 `m4_rccar` 3672, Murray, then Penelope's car, world 23

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3673 | Murray | (3674) | its script |
| 3675 | Murray | opens the phone box 69333 at (−8611, 4893, 2319): gas, he is carried off | script 3676 |
| 3680 | the RC car | beats the burning fuse to the top | trigger 70266 at (2624, 7068, 5725), before the fuse is there |
| 3683 | — | — | at once |

- **The fuse** is object 69422 of class **152**, on path 69424, a line of 227 points up the mountain. It is started
  when the player gets control and draws a line of powder with a spark at the fuse's place on the path.
- **Its speed adapts.** Let L be the path's length, F the fuse's distance along it, and P the distance along it of
  the point nearest the car [X] (`0x00183FA8`):

  | Where the car is | The fuse |
  |---|---|
  | P < 0.33 L | moves smoothly towards the larger of F + 100 and P + 2,500 |
  | 0.33 L ≤ P < 0.67 L | moves smoothly towards the larger of F + 8 and P + 350 |
  | P ≥ 0.67 L | burns at a fixed speed, 900 · (1 − 0.3·d) |

  While the car's player is held (a scene), it burns at 900. So the fuse stays just ahead of a slow player
  for two thirds of the way; only the last third is a true race. *Interpretation:* the smooth rule's own top speeds
  are 1,200 and 2,000 [I].
- When the fuse reaches the end first, a short scene plays and the job fails with message 3148. Penelope calls to
  hurry whenever the fuse is more than 10,000 ahead of the car.
- **Guards.** 31 gates stand along the way. Driving through one puts one guard behind it, awake and after the car.
  Small dragons that have fallen more than 1,700 behind and are out of view are taken away.

### 11.10 `m4_heist` 3712, "OP: Wedding Crasher", worlds 23, 30, 29

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3713 | — | briefing (2423) | its script |
| 3714 | Sly | world 30: opens the door from the ceiling | use point 70285 at (−6755, −17, 467) |
| 3716 | the RC car | through the vases without touching a sensor, to the security station 70286 at (2953, −274, −471) | the station destroyed |
| 3721 | — | (3722) | its script |
| 3723 to 3752 | the RC car | destroys 30 security vases 69680 to 69709, any order, **in 120 s** | each one broken |
| 3754 | — | (3755) all done | its script |
| 3758 | Murray, Penelope | the trap door | script 3759 |
| 3761, 3763 | Sly | (3762); enters the palace (3764, exit 3362) | their scripts |
| 3766 | Sly | (3767) | its script |
| 3768 | Sly | keeps the vases from falling while the tunnel is blasted | script 3773 |
| 3775 | Bentley | (3776) | its script |
| 3777 | Bentley | lures Carmelita to the palace door with the Grapple-Cam | trigger 70294 at (1000, 918, 3261), half size 600 × 302, counts her (class 60); script 3778 |
| 3781 | Sly | Jing King is freed (3782) | its script |
| 3788 | — | the dragon wakes (3789) | its script |
| 3797 | Sly | fights the dragon 70103 | its health at 0 |
| 1822 | — | (2509) | its script |

- **Vases (3716, 3721 on).** In 3716 the RC car touching any vase's sensor field, or breaking a vase or a paper wall,
  starts script 3719, which fails the job with message 3040. From 3721 on nothing does. The clock 3757 counts down
  from 120 s in steps of 0.5 s; at 0 the job fails with 3116 unless the player is already down.
- **Trap door (3758).** The first guards let in must be beaten; Penelope waits at one lever; when Murray stands at
  the other (trigger 69855 at (1714, 628, −205)) she counts to three, one number a second. The pull must fall in
  the **1.0 s** that opens 0.75 s after "two" begins, a quarter second before "three"; otherwise she counts again.
  Two more guards come in, and the second try follows when **both are beaten**.
- **Tunnel (3768).** The Guru and the Panda King blast **16** times. Each blast makes one of ten vases (69904,
  69907 to
  69915) wobble; Sly has to steady it. The order is fixed: 69904, 69907, 69908, 69909, 69910, 69911, 69912,
  69913, 69914, 69911, 69910, 69908, 69904, 69913, 69914, 69915. A vase that breaks (task event 29) fails the job with
  message 3101. A small second picture shows the tunnel meanwhile.
- **The dragon** has **400** points on screen 3799. Only damage recorded while Sly is not defeated counts, and he
  must be on it. The hit counts on the part 90775 only, and takes the hit's own damage value (124) off the bar,
  with no scaling. Sly's ordinary cane blows do **10** each [D, his contact parts], so it takes 40 of them. It
  changes its movement when the bar passes **70 %** and **30 %**. Fireworks carry Sly up to it. It lifts Penelope
  (script 3796) and squeezes her while Sly is away.

- **How the dragon fights** [D]. Two machines work together: 70107 says where Sly is, 50833 what the dragon does.

  | Sly | State | The dragon |
  |---|---|---|
  | on the ground | 69119 | spits a big fireball, but only when the last one is gone |
  | hanging on a firework | 38124 | does nothing |
  | in the air above it, after letting go | 70114 | nothing |
  | on its back | 70111 | two sweeps of fire in turn, 92481 and 92482 |
  | near its head (70112, or the pole 9735) | 25021 | three kinds of blows, drawn at random with equal odds |
  | thrown off (bar past 70 % or 30 %) | 70109 | shakes: 0.63 s after the clip begins, every hold on its body is off until the clip is over (4.2 s) |

  - **Getting there.** The fireworks `c_rocket_hook` 70113 wait until Sly hangs on one, then fly off at 500, up to
    1,200. After 5 to 6 s (drawn at random; 3 to 4 for 70315 and 4 to 5 for 70318) they burst; he has to let go
    before. If he then is inside the box 70108
    (8,127 × 8,177 × 3,890 about (310, −1384, 10650)) the state is 70114, else he is back on the ground. Landing on
    the body gives the next state by the part he landed on. Leaving the box brings back 69119 and a full set of
    holds.
  - **Big fireball** (70102, class 89): leaves its mouth 2.3 s after the clip begins, flies at **1,500** without
    gravity to where Sly will be in **4 s**, and lives 10 s. Damage 10, radius 200 for Sly.
  - **Sweep**: a clip of 2.3 s. At 1.0, 1.1, 1.2 and 1.33 s a fireball (90776) leaves the mouth level, at 1,200,
    turned **24°, 16°, 8° and 0°** away from the line to Sly; the other sweep comes from the other side. If Sly is
    close to the head (box 90683) they are aimed at a fixed point instead. Each lives 6 s, fades in the last, does
    10, kind `0x1000`, and is gone when it hits.
  - **When Sly is hurt** on the dragon, he loses his hold and script 3800 brings him back.
  - **Near its head** the dragon first turns its head to Sly (1.33 s) and afterwards away again (1.67 s). The part that can be
    hit, 90775, is there only in between: from 1.0 s of the first to 0.5 s of the second [D]. Meanwhile it does one of
    these, each a third of the time:

    | Clip | Length | Dangerous |
    |---:|---:|---|
    | 92497 | 8.67 s | a long breath of fire, 0.33 to 8.5 s |
    | 92498 | 3.0 s | a short one, 0.08 to 2.92 s |
    | 92503 | 2.0 s | a snap at 1.58 to 1.67 s |

    Damage 10; the fire's kind is `0x1000`.

### 11.11 `m4_map` 3806

As in episode 4: 3807 at once, 3808 treasure map 70325 (class 153), 3809 at once. Optional.

### 11.12 Not determined

- Which clips belong to the states of the dragon's machine 50833 is read from their order and their scripts [I].

## 12. Episode 7, the pirates, task by task [D]

Read the same way as sections 9 to 11, from worlds 31 (Blood Bath Bay), 32 (the open sea), 33 (the dive) and 34
(Dagger Island).

### 12.1 Order

| Step | Task or job | Opened by |
|---|---|---|
| 1 | `t5_intro` 3844, then 3846 (script 3847), then `m5_recon` 3848 | episode start |
| 2 | safe-house talk 1 (1838, exit 3905) | 3904 |
| 3 | `m5_love` 3907, `m5_jollyboat` 4038, in any order | 1838 |
| 4 | the Silent Obliteration purchase: query 3985, job 3987 | both 3983 and 4066 |
| 5 | `m5_treasure` 3991 | the purchase |
| 6 | safe-house talk 2 (1839, exit 4069) | 4029 |
| 7 | `m5_squid` 4071, `m5_dive` 4101, `m5_battle` 4120, in any order; also `m5_boat_hunt` 4219 | 1839 |
| 8 | safe-house talk 3 (1840) | all of 4096, 4118, 4141 |
| 9 | `m5_heist` 4145 | 1840 |
| 10 | `t5_complete` 4207 | 1823 |

- The talks work as in episode 4; the follow-up tasks are 3906, 4070 and 4144.
- The purchase works as in episode 5 (10.1): script 3986, object 3989 completed by task event 76, script 3990,
  item **28**, shop page **7**.
- `t5_intro` also opens the optional `m5_map` 4034 and the task 4208 that offers the two-player job (12.10).
- `m5_boat_hunt` has two tasks, 4220 and 4221. Both complete at once, without a script.

### 12.2 `m5_recon` 3848, Sly, world 31

| Task | What the player does | Completed by |
|---|---|---|
| 3852 | binocular briefing | script 2087, from marker 50198 |
| 3853 | goes to Black Spot Pete | trigger 51414 at (−5818, 4891, 1535) |
| 3854, 3856 | hears that he needs a pirate's outfit (3855); briefing (3857) | their scripts |
| 3858 | lures Stone Jake 50187 under the anchor and drops it | script 3862, which gives the first piece |
| 3863 | (3864) | its script |
| 3865 | goes to the peg-leg pirate | trigger 51422 at (−591, 4919, 1713), script 3866 |
| 3867 | steals the peg leg of 50188 | script 3869 |
| 3870, 3872 | (3871, 3873) | their scripts |
| 3874 | climbs to the captain's ship | trigger 51425 at (9233, 4802, 1894), script 3875 |
| 3876 | climbs the mast | trigger 51428 at (9233, 4802, 5078) |
| 3877 | chases Captain Ned 50186 over the rigging | he reaches the end of his path 3880, script 3883 |
| 3885 | catches up with him | trigger 51477 at (−8461, −4729, 171), script 3887 |
| 3888 | — | at once |
| 3889 | goes back to Pete | script 3890 |
| 3892, 3893 | (3894) | at once; its script |
| 3896 | wins the insult contest | script 3902 |
| 3904 | leaves (2592) | its script |

- **Stone Jake (3858).** Whacking a palm tree that has a monkey calls him: if the tree is within **4,500** of him
  and he is not already on his way, he walks to it. The trees near the anchor bring him under it.
  - It is an ordinary noise: made at his own feet (radius 50, height ±25, 1 s), with the tree as the place to look at.
  - **The anchor** 65326 hangs at (−12090, 4199, 61). Lever 65313 at (−11912, 2769, 741) drops it; Bentley's sleep
    dart on the lever does too. The rig 65324 is ready again after 2 to 4 s. The hit is `0x400`, **500**.
  - A guard who comes into box 51418 (half size 1,514 round (−12127, 4150, 105)), and every fall of the anchor,
    makes a noise of radius **3,000** there. It calls the guards to a point **550** from the anchor, on Jake's side
    of it.
  - Being hit by the anchor completes the task at once. Nothing else harms him: his kind (50141) loses no health.
    When Sly hits him he turns on Sly.
  - Trigger 51419, 604 × 294 × 524 round (−12098, 4195, 299), watches only him: when he stands in it Bentley says
    to drop the anchor.
- **Peg leg (3867).** He walks in line with two companions, 50189 and 50190. The first **three** thefts each only
  unscrew the leg a turn; the **fourth** takes it. The job fails with message 4055 if he is defeated or Sly hurts
  him.
  - His companions walk behind him in a chain: the first 500 behind him, the second 400 behind the first. When one is
    beaten the other closes up. When both are gone Bentley says that Sly can go for the screws (line 4060).
  - Only Sly's hits fail the job; his defeat fails it whoever does it.
- **Chase (3877).** Ned runs along list 3880 as a guard who runs away ([guards.md](guards.md) 4a): he waits when
  Sly falls back, and after 7 s has got away (task event 82, message 4051). Once he has reached the end of the path
  Sly
  has **8 s** to reach the last trigger, or it fails with the same message.
  - **Correction: 50252 to 50259 are not barrels but four pairs of triggers, and the 14 buttons don't help Sly.**
    The buttons (50235 to 50248, of the hub's five trap rigs, [interactables.md](interactables.md) 6a) are switched
    off during the task, so only Ned sets the traps off.
  - In each pair one trigger watches Ned, the other Sly. As soon as Ned is in the first **and** Sly in the second,
    the pair's trap falls, if its rig is ready, and Ned calls out. Then the pair is gone until the task starts
    again.

    | Ned's trigger | Sly's trigger | Rig | Load |
    |---|---|---|---|
    | 50255 (6290, 4425, 1561) | 50259 (4894, 4105, 1279) | 62475 | anchor |
    | 50254 (2497, 6045, 1432) | 50258 (1175, 5075, 1088) | 62482 | dinghy |
    | 50253 (−3109, 1748, 820) | 50257 (−3367, 1748, 1038) | 62490 | anchor |
    | 50252 (−4192, −656, 733) | 50256 (−3602, −1889, 190) | 62498 | dinghy |

    Both loads do 20 to Sly, kind `0x400` (100 to guards).
- **Back to Pete (3889).** Trigger 50283 goes on only while Sly wears the pirate's outfit (his property 877 is on
  and outfit object 1880 is in state 1883). Otherwise Pete sends him away (script 3891, message 4161).

**The insult contest (3896)** is played with object 3839 (class 72). Sly and Pete take turns, and every turn is one
insult of **three phrases**: a beginning, a middle and an end.

- The phrases come from three lists: 13 beginnings, 12 middles and 9 ends. A round draws three of each at random,
  never one that was drawn earlier in the contest.
- On his turn Sly is shown the three beginnings, then the three middles, then the three ends, each time in a random
  order, and picks one. Each pick has its own clock of **9 s**, shown on bar 3895.
- A phrase used before in the same round, by either side, still shows. Picking it does not fail at once: Sly
  finishes the insult and then loses, script 3901 (message 4178).
- When a clock runs out he loses at once, script 3900 (message 4190).
- Pete picks at random among the round's phrases that nobody has used, so he never makes a mistake.
- What the phrases are does not matter; there is no strength value.
- A round has just enough phrases for three insults, so in the third turn of a round only one phrase of each kind is
  still unused.
- Order of turns. Round 1: Sly, Pete, Sly. Round 2: Pete, Sly, then Pete. Round 3: Sly, Pete, Sly. So Sly makes
  **five** insults.
- After **four** losses the contest is shortened: it ends after Sly's insult in round 2, his **third**. The count of
  losses goes back to 0 at task event 35.

### 12.3 `m5_love` 3907, Bentley and Penelope, world 31

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 3908 | Bentley | the spectrometer disc is shot to pieces (3909) | its script |
| 3916 to 3922 | the RC car | collects seven pieces, any order | each piece's box broken (below) |
| 3924, 3925 | — | (3926) | at once; its script |
| 3927 | Bentley | goes on | trigger 51494 at (−6886, 1991, 1025), script 3928 |
| 3931 | Bentley | goes on | trigger 51497 at (−12981, 4051, 294), script 3932 |
| 3933 | Penelope | reaches the wall | trigger 51499 at (−13454, −63, 378), counts 31; script 3934 |
| 3935, 3936 | Bentley | bombs the two supports 50446, 50447 of the upper walkway, any order | each support broken; then ramps 51501, 51504 go from 13917 to 13918 |
| 3937 | — | — | at once |
| 3938 | Bentley | goes up | trigger 51507 at (−13006, 1811, 2474), script 3949 (LeFwee) |
| 3950 | Bentley | beats the guards while Penelope works (3951, 3952) | the guards beaten |
| 3953 | both | press two buttons together | trigger 51520 at (−11614, 557, 2314), script 3954 |
| 3955, 3958 | — | (3956); Penelope is blinded and falls (3959) | their scripts |
| 3961 | Bentley | shoots the ring of the bridge with the Grapple-Cam | the ring broken (below); trigger 51524 only gives the hint |
| 3963 | — | (3964) | its script |
| 3966, 3968 to 3981 | the Grapple-Cam | leads Penelope to safety | below |
| 3983 | — | (3984) | its script |

- **Pieces.** The boxes 50344 to 50350 stand at (−2689, 4225, 1906), (2325, 4817, 1804), (241, 8272, 920),
  (−427, 2234, 814), (−704, 3992, 1954), (−2881, 1696, 1442) and (1752, 7324, 1906).
  - Only the car breaks them, by touching them at any speed; its shots do nothing. Its top speed here is **1,050**
    (option 1815) instead of 900.
  - The guards of this part also watch for the car (class 85). They come from the managers
    50336 to 50338 and are there only until the last piece is found. If the car is lost the task is tried again
    from its start.
- **Reminder.** Trigger 51496 at (−7007, −328, 1025) belongs to 3929, which is optional.
- **Supports (3935, 3936).** They stand at (−13800, 67, 109) and (−13869, 2170, 1065) and accept only damage of kind
  0x100.
- **The fight (3950).** Five pirates: 50454, 50483, 50504 (`npc_dingo`) and 50502, 50503 (`ecto_swarmer`), all of
  kind 49859. It is won when trigger 51518, half size 2,012 × 2,857 × 628 round (−12048, 407, 2455), has no guard
  left in it. LeFwee is only in the scene before it. Penelope can't be hurt meanwhile.
- **Double button (3953).** On "three" both must press. The two presses may differ by at most a tolerance that starts
  at **0.25 s** (plus half the difficulty help d) and grows by a factor of **1.25** after each failed try, up to
  **2.0 s**.
  - Bentley presses 50449 with Circle; Penelope presses 50451 by herself, 0.2 s after her last word. The difference
    between the two moments counts, early or late. After a failure she begins to count again when Bentley steps
    into or out of trigger 51520.
- **The bridge ring (3961).** Ring 64585 breaks after **16** hits. It takes only the Grapple-Cam's own shots
  (template 6678, kind `0x100`), and only while the task is current.
- **From here on** the Grapple-Cam's call uses the bird lines 3960 to 3970 instead of its insults, and guards hear
  it only within **1,000**, ±1,000 in height (elsewhere 4,000, ±2,000). The pirates that walk about come from
  manager 50340.
- **Leading Penelope.** She cannot see. A bird call from the Grapple-Cam makes her walk to the camera's place, if it
  is within **3,000** of her and she is not down. The place is that of the moment of the call. A new call replaces
  the old goal. She stops 125 before it. If the place is on the ground she stands on, she goes straight to it, step
  by step; otherwise she walks as usual. Six places have to be passed, each a checkpoint and each counting
  class 57: triggers 51525 (−4748, 580), 51526 (−4578, 4073), 51527 (−2516, 5691), 51528 (1777, 1739), 51529
  (2407, 6083), 51530 (6598, 3834), all near height 1,000. The end is trigger 50342 at (4539, 1407, 1447), counts 31.
- In this part Penelope's health is **three times** its usual value and is shown on screen. It is refilled at the
  start.
- From the blinding on, the job fails with message 3919 when the Grapple-Cam is destroyed (task event 96).

### 12.4 `m5_jollyboat` 4038, Murray rows and Sly shoots, world 31

| Task | What the player does | Completed by |
|---|---|---|
| 4039 | (4040) | its script |
| 4044 to 4047 | shoot off the rudders of four moored ships, any order | each rudder's machine |
| 4049, 4051 | (4050, 4052) | their scripts |
| 4053 to 4058 | ram the armour off six patrol boats and sink them, any order | each boat sunk |
| 4060, 4062 | (4061, 4063) | their scripts |
| 4064 | brings down the mast of the big patrol boat 50787 | the mast's machine |
| 4065, 4066 | (4068) | at once; its script |

- The ships of the first part are 50766 at (−524, −2463), 50194 at (9223, 4800), 50767 at (3150, −1789) and 50768 at
  (8114, −986). A rudder accepts only damage of kind 0x100, the kind of the jolly boat's cannonball (62589).
  - **A rudder breaks at the fifth hit. But once all the patrol boats that guard its ship are sunk, one hit is
    enough** (the hits so far don't matter). Hits count only while the rudder's task is current.

    | Ship | Task | Its guard boats |
    |---|---|---|
    | 50766 | 4044 | 50736, 50737 |
    | 50194 | 4045 | 50740 to 50743 |
    | 50767 | 4046 | 50738, 50739 |
    | 50768 | 4047 | 50744 to 50746 |

- **Ramming.** The bow does 10 of kind `0x200` to what it touches when the boat moves faster than **1,000**. Below
  that it does nothing.
- **A patrol boat** (`p_boat_turret`) sinks at **one** cannonball (kind `0x100`); ramming does nothing to it. The
  armoured kind needs one ram, which only takes the armour off, then one cannonball. Its gunner, a guard of kind
  49859, goes down with it.
- **How a turret shoots** [D]. When the jolly boat comes into its trigger (half size about 4,750 × 4,875 × 500) it
  waits 0.5 s, then tries: if the turret is **in the picture** (a ball of 50 round it) it fires and waits 4 s;
  otherwise it tries again after 1 s. When the boat leaves the trigger it stops.
  - It aims at where the target will be: the target's speed × the ball's flight time, the distance kept between 200
    and 5,000. The ball's gravity is only **−600**. The aim is spread at random (option 522 of its launcher, 0.3;
    the unit was not read).
- The armoured boats 50779 to 50784 come in two groups of three. The armour takes kind **0x200**, the ram; without it
  the boat can be sunk with the cannon.
  - Each group rides on one closed path: clip 50747 of 35.0 s for the first three (50779 to 50781), 50748 of 32.5 s
    for the others.
- **The big patrol boat 50787** follows a path of 92.9 s (clip 50749). Its mast 64175 comes down at the **sixth**
  cannonball. It has three turrets on each side. When the jolly boat comes into one side's trigger, the three open
  up one after the other, 0.67 s apart, in random order, and then go on like the single ones.
- Eleven ordinary patrol boats, 50736 to 50746, are about during the first part.
- The jolly boat 50641 has health **50**. **R1** fires (correction: not R2); held longer, the ball flies farther.
  The ball's damage is 10 and
  its blast value 350 (option 427); a patrol boat's ball (64229) also does 10, with 100.

### 12.5 `m5_treasure` 3991, Sly, then the ship, worlds 31, 32, 34

| Task | What the player does | Completed by |
|---|---|---|
| 3993 | (3994) | its script |
| 3995 | goes to the jolly boat | trigger 51534 at (1252, −4309, 0) |
| 3997 | (3998) | its script |
| 3999 | rows to the ship unseen | trigger 51537 at (8998, −11624, 302) |
| 4001 | (4002) | its script |
| 4003 | removes the three guards on board without a sound | all three defeated |
| 4005 | takes the helm of ship 44092 (4006) | its script |
| 4010 | sails out of the bay | trigger 51541 at (7704, −68631, 1801), exit 3826 |
| 4012, 4014 | world 32 (4013, 4015) | their scripts |
| 4016 | first ship battle, against 50636 | the battle's end (below), script 4019 |
| 4020 | sails to Dagger Island | ship marker 51546 at (103255, −56424), script 4021, exit 3828 |
| 4022 | world 34 (4023): gets the treasure map, item 36 | its script |
| 4024 | starts following it | trigger 46936 at (12540, 2731, 934), counts 24 |
| 4027 | digs up the treasure 46836 (class 153) | the right spot, script 4028 |
| 4029 | LeFwee takes Penelope (4030) | its script |

- **Quiet (3999, 4003).** The guards are 50637 at (9648, −11991, 929), 50638 at (10554, −10303, 780) and 50639 at
  (12200, −9674, 969). If one of them is alarmed or wakes (task events 18 and 22) the job fails with message 4263.
  This is what the Silent Obliteration is for.
- **The way to the ship (3999)** (added 2026-12-23) [D]. Ten spike mines, 50626 to 50635, float at height 22 at
  (1323, −6767), (4074, −6767), (6956, −5872), (4989, −12195), (2041, −9723), (7697, −9003), (5378, −8935),
  (7751, −14518), (1741, −13805) and (−1500, −11026). A touch does **400**, kind `0x100`; the jolly boat has 50, so
  every touch sinks her. Rowing out of the box of
  trigger 50624, round the bay, fails the job too: after a warning two
  shells fall 500 to each side of the boat, from 2,000 up, and the next one on her.
- **Fort (4010).** The keep fires only if Sly fires a cannon of his own ship; if he sails out quietly it never does.
  Trigger 51543, short of the exit, is only for the line that the ship is almost out of range [D] (correction
  2026-12-23: an earlier version had this trigger start the fire).
  - Two guns fire in turn: one shot, 0.75 s, the other shot, 3 s, a pause of 2 s, and again. Before the first shot
    there are 2 s. The keep's balls do **5** here, not their ordinary damage.
- **Ship battle (4016).** It is over at task event **93**. The task then reads the enemy ship's result (property
  1784): **2** (sunk) or **3** (boarded) wins, **1** (got away) fails with message 3794, which scolds Sly for running
  away. The rules of the battle are in [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.5.3. A ship gets away
  when it is more than **60,000** from Sly's.
  - A ship has **two** hull values, one per side. The crew warns when either of Sly's falls below **50 %**, and again,
    naming the side, below **25 %**. It says itself that a hull cannot be mended in battle, only kept from getting
    worse.
  - Holes in the deck are nailed down by swiping at them (hint 3528).
  - A shot along the enemy ship's length, from in front or behind, does triple damage, on both sides.
  - Ship state **5** is "mast down": script 4017 says she can be boarded. State **6** is "boarded".
- **Treasure map (4027).** The general rule is in [gadgets.md](gadgets.md) 6.10.2; the hints follow task events 85
  to 88.

### 12.6 `m5_squid` 4071, the Panda King, then Sly, world 32

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 4074, 4076 | — | the ship finds Crusher (4075); (4077) | their scripts |
| 4078 | Panda King | drives off tentacles in the fog | **6** driven off, script 4079 |
| 4080 | Panda King | (4081) | its script |
| 4082 | Panda King | fights the head 50805 | **1,250** points of damage, script 4083 |
| 4084 | Panda King | (4085) | its script |
| 4086 | Panda King | keeps the ship from rolling over | **40** tentacles driven off, script 4087 |
| 4088 | Panda King | (4089) | its script |
| 4090 | Panda King | fights head and tentacles together | **1,250** points of damage, script 4091 |
| 4092 | Sly | (4093) | its script |
| 4094 | Sly | cuts the tentacles, then shoots the eye, three times | below, script 4095 |
| 4096 | — | the Guru takes over Crusher (4097) | its script |

- Scripts 4079, 4083, 4087 and 4091 complete their task only if the Panda King is not down at that moment.
- **4078.** The first tentacle comes after 12 s, the next ones after a random **8 to 16 s**. Each rises at a random
  bearing **45° to 135°** to the left or right of the ship's heading, at the king's place. After the second hit he
  takes, a hint says that one quick firework stops them, unless he has already driven one off.
  - After a tentacle is driven off the next comes 2 to 4 s later (added 2026-12-23) [D]. The king's place is read again
    every 0.5 s and the tentacle follows it, eased, at up to 500 a second.
- **4082.** The first tarball comes after **5 s**, then one every **0.5 to 2.0 s**, thrown at the king.
- **4086.** The ship has **seven** places on each side, 14 in all. After a start of 2 s, one or two tentacles rise
  every **2 s**, on free places in random order.
  - Each tentacle that has hold of the ship pulls its side down by **8°**. The ship leans toward
    8° × (left count − right count), eased.
  - A lean beyond **25°** rolls her over: the job fails with message 4219. Three more on one side (24°) can be borne,
    four cannot. A warning is spoken at every second time the lean passes 13°.
- **4090.** Tarballs as in 4082, but every **1.5 to 2.5 s**. In between two tentacles take turns, one at 145° to the
  right and one to the left: the second follows **1 s** after the first, the next pair **12 s** later.
- **4094.** Tentacles rise at six places, one every **0.1 to 2.0 s**. Three stages, needing **3**, **4** and **5**
  cut tentacles.
  - From the second stage on the squid also throws tarballs, every **1.0 to 2.5 s**.
  - Once the number is reached, the head comes up and Sly has to hit it with a ship's cannon. A hit leads to the next
    stage, the third hit ends the fight.
  - If the head goes down again first, the **same stage starts over**, with its count at 0.
  - The head is up for **6.0 s**: its machine 50833 plays the transition clip 57836 (6.67 s) once the clip that is
    running has ended, and the hook 57841 in it, at 6.0 s, takes the head away again. A hit in that time counts. The
    tarballs stop while it is up.
  - A tarball that strikes a tentacle does not count as a cut: the tentacle drops the hit.
  - **What counts as a cut** (added 2026-12-23) [D]. Only a tentacle that is fully up counts; a hit while it rises only
    makes a puff. One hit is enough. The stump stays and keeps its place, so with six places the third stage, which
    needs five, leaves at most one free. All stumps go down when the head comes up. The first tentacle comes after
    0.5 s.
  - While the head is up, new tentacles still rise, but cutting them counts for nothing.
  - A hint (4253) is given once if Sly fires a cannon while the head is not up.
  - After the first hit of the head the stage's number goes from 3 to 4, after the second to 5. A head that got away
    leaves the number as it is.
- **A tarball** (50872, class 89) does **10** damage (the class's default amount, set at `0x0014BFB0`) with kind
  `0x200` (the tarball's own option 438; the class's default kind is `0x100`),
  with blast radii of 100 and 50. It flies **1 s for each 2,500** of distance, at least 0.1 s.

### 12.7 `m5_dive` 4101, Dimitri, worlds 32 and 33

| Task | What the player does | Completed by |
|---|---|---|
| 4102 | (4105; opens the shop at page 1; exit 3829) | its script |
| 4107 | starts the dive (4108) | its script |
| 4109 | finds the wreck and brings **6** collars to the basket 50927, one at a time | the sixth in the basket |
| 4112 | catches **2** yellow dart fish | the second caught |
| 4116 | kills **5** hammerhead sharks, 50932 to 50936 | the fifth killed |
| 4118 | (4119) | its script |

- The wreck's trigger 51563 is at (17052, 5592, 1012). **14** collars lie about, 51564 to 51577, so any six will do.
  The first eight or so lie near depth −3,000 to −3,900, three of them near −7,000 to −7,300 and two near −700 and
  −1,650.
- Dimitri carries one collar at a time; the collar is let go when the task ends.
- **Three** fish swim about, 51579 to 51581. Fish and sharks are counted on screen.
- A current at the border (zone 54363) starts script 4106, "turn back".
- Dimitri (27666, class 87) swims as in [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.4. His shot does **25**
  and lives 1.25 s here [D].
- **Leaving the bay** (added 2026-12-23). A second, larger box 54361 lies round the current's zone. Swimming out of the
  small one gives the warning, out of the large one fails the job with message 3676 [D for the boxes and the
  message; I that it is the way out that counts: the warning would come too late otherwise].
- **Collars** [D]. Touching a collar takes it. It counts when Dimitri, carrying it, touches the basket's own part
  54729. The basket shows what is in it.
- **The fish** [D]. Each rides a closed path on a looping clip: 51579 in 30.4 s, 51580 in 26.8 s, 51581 in 27.2 s. In
  front of a fish is a box 800 long, 300 to each side and 200 up and down. When Dimitri comes into it, the fish turns
  round and swims the same path the other way at the same speed. Touching a fish catches it. So one comes from
  behind, or from the side.
- **Things in the water** [D]: a sea mine (65020) does **40** at a touch, kind `0x100`, and is gone. The 43 jellyfish
  54413 react to Dimitri and to his shots; their effect on him was not read.

#### Hammerheads (class 126, `npc_shark`) [X] [D] (added 2026-12-23)

The five to kill (50932 to 50936) differ from the others only by a mark that shows other parts of the model; the
others count for nothing. Script 4117 switches some of those off and on for this task. All of them have health
**40**, so two of Dimitri's shots kill one [I: 2 × 25].

| State | What it does | Goes on when |
|---|---|---|
| patrol | follows its own path clip (57.6 s to 118.3 s a round) | it sees Dimitri, or is hit and lives |
| turning | stops following and turns to the place where Dimitri was | after **0.5 s** |
| charge | swims to that place at **1,200** a second, never in less than 0.5 s | it has arrived |
| return | swims back to where it left the path, at **2,000** a second, never in less than 1.25 s | it has arrived |
| dead | plays its death, sends task event 16 | — |

- **It sees him** in a box in front of it, 2,853 long, 2,853 to each side and 1,608 up and down, if nothing solid is
  between them. Being hit on patrol makes it turn to him wherever he is.
- **The bite** comes in the last 0.5 s of the charge. If Dimitri is then within **1,200**, it aims once more, at
  where he is now, and bites. If not, it finishes the charge without a bite. The bite does **10**.
- **After an attack** it swims its round at up to **four times** the speed for 14 s: it speeds up in the first second,
  stays fast for ten and slows down in the last three. It can attack again in that time.
- A shark that has been hurt swims in another way and, at the end of those 14 s, slows down only to 1.5 times the speed.

### 12.8 `m5_battle` 4120, Sly's ship, world 32

| Task | What the player does | Completed by |
|---|---|---|
| 4121 | (4122) | its script |
| 4123 | beats one ship **by boarding** | the battle's end, task event 93 |
| 4125 | (4126) | its script |
| 4128 | sails to the second group | ship marker 51586 (class 120) at (170698, 209084) |
| 4129, 4131 | (4130); beats **three** ships | the script; event 93 |
| 4133, 4136 | (4134); sails to the third group | the script; ship marker 51589 at (307678, 160298) |
| 4137, 4139 | (4138); beats **four** ships | the script; event 93 |
| 4141 | (4142) | its script |

- **4123** is a lesson in boarding: if the enemy sinks (task event 16 with result 2) the job fails with message 3586,
  which says that he has to be boarded. The later battles accept sinking and boarding alike.
- The three ships of the second group come from bearings 90°, 230° and 180°, the four of the third from 90°, 230°,
  180° and 135°, each number being added to the ship's heading.
- The ships of a group appear with its briefing, 4122, 4130 and 4138.
- Scripts 4124, 4132 and 4140 speak when a ship's mast comes down, that is, when she can be boarded (ship state 5).
  This
  happens only to the **last** ship of a group; the others sink. She sinks too if she is hit again, 3 s later or more.
- These ships never get away, however far Sly sails (vehicles-and-minigames.md 7.5.3).
- **On board** [D] (added 2026-12-23). The rules up to the boarding are in vehicles-and-minigames.md 7.5.3. Then:
  1. A captain appears, one of two kinds at even odds (56246 or 56248), health **80** either way. His health is
     shown. He walks to a fixed point on deck and stays within 250 of the place on the ship's path that is nearest to
     Sly. From the moment Sly is over he always knows where Sly is.
  2. The crew comes from a generator: the first after **2 s**, then one every **5 s**. They too always see Sly. Each
     starts at least 1,000 along the path away from him.
  3. The captain's defeat (task event 16) ends the fight at once, however many of the crew are left.
  4. Sly gets a prize: in the lesson battle (4123) always the same one, 56570 with message 3588, otherwise a random
     treasure, one of six. Then the ship counts as boarded, which gives result 3 and event 93.

### 12.9 `m5_heist` 4145, "OP: Reverse Double-Cross", world 31

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 4146 | — | briefing (2423) | its script |
| 4147 | Sly's ship | beats LeFwee's ship 51028 (4148) | the ship's mast down (ship state 5) |
| 4150 | Sly | boards her; talks on the plank (4152) | the end of the talk |
| 4164 | Murray | (4165) | its script |
| 4167 | Murray | rows to the dock | trigger 51605 at (−4225, −3192, 633), counts the jolly boat; script 4168 |
| 4169 | Sly | (4170) | its script |
| 4171 | Sly | climbs Skull Keep | trigger 51608 at (−10533, −1722, 2290), counts 24 |
| 4172 | — | LeFwee springs his trap (4173) | its script |
| 4176 | — | Crusher takes the ship (4180) | its script |
| 4182 | the Guru, in Crusher | keeps pirates off Bentley | **80** pirates beaten |
| 4184, 4186 | — | (4185); (4187) | their scripts |
| 4200 | Penelope | drives LeFwee back | trigger 51319 at (−1665, −976, 4778), script 4201 |
| 4202 | Penelope | drives him back again | trigger 51320 at (−1665, −1320, 3539), script 4203 |
| 4204 | Penelope | and off the ship | trigger 51321 at (−1763, −1466, 2256) |
| 4205, 1823 | — | (4206), the end of the episode | their scripts |

- **What ends the tasks that have no trigger** [D] (added 2026-12-23): 4147 ends when LeFwee's ship 62681 herself goes
  to ship state 5. Nobody has to board or sink her, and no other ship takes part. 4182 ends with the 80th pirate. The
  three stages of the sword fight end in the triggers, as described below.
- **Ship battle (4147).** If the player's ship is beaten, the job runs script 4149 and restarts from the checkpoint.
- **The plank (4150).** The menus work as in 10.12, with three choices each. As there, the talk cannot be failed:
  two of
  the choices lead back to the menu and one goes on.

  | Menu | Choices | Leads on |
  |---|---|---|
  | 3752 | his creativity 3759, his ship 3762, his crew 3769 | **3759** |
  | 3754 | play it cool 3772, show him up 3775, make fun of his pirate talk 3778 | **3778** |
  | 3756 | skill at hiding her 3781, ability to keep her prisoner 3786, his attractiveness to women 3789 | **3786** |

  The choices 3759, 3775 and 3789 also set alarms 51148, 51165 and 51183. The script holds tests for "all three" and
  "none of the three" and a failure with message 4801, but no step uses them: a leftover.
- **The climb (4171).** The player's place on the way up selects one of nine lists of two to four aiming points; the
  gunners fire at one of the list at random.
- **Crusher (4182).** The two sticks move the two tentacles, L1 and R1 whack (correction 2026-12-23: not L2 and R2). Bentley works on four locks one after
  the other: a lock opens at **20, 40, 60 and 80** beaten pirates. New pirates come faster each time: the
  generator 51033's value 1983, taken as the seconds between two pirates [I], is **2.0**, then **1.6**, **1.4** and
  **1.25**. The part 51040 picks how each
  newcomer comes aboard, one of two ways per side at even odds. At 40 its lists are swapped for lists that hold each
  way twice, so the odds stay even and the player sees no difference [D]. A hit on Bentley (task event 10) stops
  his work until he recovers.
  - **Steering** [D] (added 2026-12-23). Each tentacle has a place from 0 to 1 along its swing and starts at 0.5. The
    left stick moves one, the right stick the other, left and right only. A stick counts from **0.2** on: there it
    moves its tentacle by 0.5 of the whole swing per second, at full deflection by **1.0** per second, evenly in
    between. The place stays where the stick left it. L1 whacks with the left stick's tentacle, R1 with the right
    stick's; a press is remembered for 0.1 s.
  - **The whack** [D]. Its hurting part acts on guards only, with kind `0x400`, and always kills. It is on for only
    0.08 s of a clip of 0.5 s that runs at speed 1.2, from 0.21 to 0.28 s after the start [I that this clip is the
    whack: it is the only one that switches the part on].
  - **The pirates** [D] have health 40, attack Bentley and nobody else, and at most **four** are on board at a time.
    Every defeated pirate counts, whatever beat him.
  - **The work** [D]. Bentley walks to the lock, waits 0.3 s and works in a loop. After a hit he starts over 0.5 s
    later. The hits take his ordinary health. If he is down, the work stops and the job restarts.
  - So the task ends with the 80th pirate, not with Bentley's work: the fourth lock opens at that moment.
- **Sword fight (4200 to 4204).** The moves are below. Penelope has a high and a low attack; the left stick makes
  her jump and duck (hint 3807). LeFwee is **not** beaten by health: each stage is won when he is pushed back into
  its trigger, which counts a guard (class 58 family). Then both are put in their places for the next stage. His
  class (66) has health 1,000 and nothing in these tasks reads it.
  - **Penelope's moves** [D] (combo definitions 35017 to 35035, script module of `penelope`):

    | Input | Move | Kind | Hurts during |
    |---|---|---|---|
    | Square (`0x80`) | attack, taken as the low one [I] | `0x200` | 0.12 to 0.25 of 0.67 |
    | Triangle (`0x10`) | attack, taken as the high one [I] | `0x4` | the same |
    | Cross (`0x40`), or stick up beyond 0.8 | jump, clip 35150 (the stick's sign is [I]) | dodges kind `0x200` | — |
    | Circle (`0x20`), or stick down beyond 0.8 | duck, clip 35148 | dodges kind `0x4` | — |

  - **She tires.** Attacks that follow each other within **1.5 s** are counted. The first four run at full speed;
    then the clips slow down to **0.85** (after the 4th in a row), **0.7** (5th), **0.5** (6th). After the 7th she
    cannot attack for **2 s**. A pause of more than 1.5 s resets it.
  - **LeFwee's moves** [D]. He attacks within 270 with a low swing (clip 47809, kind `0x200`, jump over it) or a
    high one (47811, kind `0x4`, duck). Each hurts from 0.75 to 0.92 s of about 1 s.
  - **His hits take no health from Penelope.** Both swing parts (47787 low, 47783 high) have amount **0** [D], and an
    amount of 0 stays 0 through the scaling (`0x00172268`) [X]. His third part, 47785 with amount 10, is switched on
    by none of his clips [D]. What a hit does is throw her back:
    - the high swing (kind `0x4`): **600** horizontally away from him and **800** upwards (`0x001C33E8`) [X];
    - the low swing (kind `0x200`): the hit's own contact vector (`0x001C3008`) [X], whose size was not worked out;
    - his script then multiplies the horizontal part by **0.7**, down to 0.5 with full help [D]. So the high swing
      throws her at 420 to 300, about 300 to 210 units on level ground [I].
    - On 3 of 10 hits he also says a line (script 4198) [D].
  - **He can be hurt only while he holds one of two guards**, which he takes within 400: guard 47805 (1.25 s) stops
    kind `0x4`, so Square hits him; guard 47807 (1.33 s of clip at speed 0.8) stops kind `0x200`, so Triangle hits
    him. At any other time a hit from Penelope is dropped. An attack on the wrong side is parried and throws her
    back at 1,000, with 500 upwards.
  - **A hit does not push him.** The reaction (`0x0016CB38`) turns him towards the attacker, stops his own movement
    and plays clip 455, which has no travel [X] [D]. The clip is 2.33 s long at speed 1.25, and its events skip and
    repeat parts of it. No script of the fight sets his velocity or his place either [D]. What a hit gives is time:
    he stands still and does not swing.
  - **So he gives ground only to her body** [I]. Left alone he comes on: he wants to be within 200 of her and is content
    up to 250 (options 313 and 314, read at `0x00182068`) [X] [D], and nothing makes him step back. The barrier
    47777 on his body is switched on for the fight and stops player characters, so she cannot walk past him. Walking
    into him moves him towards the stern. How fast is not known. **A build must let her push him**, or no stage can
    be won: the three triggers are the only way on.
  - **He takes a guard after three swings.** With the adaptive difficulty value at 0.8 or more the choice is not
    random.

    | Stage | Swings | Guard |
    |---|---|---|
    | 1 | low only | 47807 |
    | 2 | high only | 47805 |
    | 3 | both, at random | either |

  - When Penelope is beaten, the job restarts from the checkpoint; on every fourth try LeFwee first
    speaks (4194) [D]. His swings cannot beat her, so this is left for other dangers, such as a fall into the sea [I].

### 12.10 `m5_map` 4034 and the two-player job

- `m5_map` is optional and as in episode 4: 4035 at once, 4036 treasure map 51547 (class 153), 4037 at once.
- **`m5_battle_multi` 4209**, world 32: two ships, 51380 (first player) and 51381, fight; 1816, then 4214 with script
  4215, then 4217.
  - A player's defeat does not fail the job (option 1362). It gives the **other** player a point. The first with
    **3** points wins.
  - After each sinking all shots in the air are removed and the battle is set up again, after the short scenes.
  - Property 1533 of both ships is set to **0.9**; its meaning was not read.
  - Pick-ups are laid **35,000** to the side of one of the ships, on the side farther from the other ship. The ship
    with the lower sum of its two hull values gets **two of every three**; with equal sums they alternate, starting
    with a random one.

### 12.11 Not determined

- In the sword fight: how fast LeFwee moves when Penelope walks into him, and how far his low swing throws her.

## 13. Episode 8, Kaine Island, task by task [D]

Same conventions as section 9. The jobs of the island play in worlds 35 (outside), 36 (under water), 37 (the
vault's entrance hall), 38 (the ancestors' halls) and 39 (the inner sanctum). d is the difficulty help.

### 13.1 Order

The episode is a straight line. There are no safe-house talks, no purchases and no optional jobs. The prologue is
in the same worlds and comes first (section 14).

| Step | Job | Worlds | First task | Last task | Exit used at its end |
|---:|---|---|---:|---:|---:|
| 0 | the prologue, `m0_jbintro` 1797, then `t6_intro` 4326 | 35 | 1798 | 1817 | 4236 |
| 1 | `m6_freesly` 4327, Carmelita | 35 | 1841 | 4367 | — |
| 2 | `m6_shark` 4369, the Guru | 35 | 1842 | 4393 | — |
| 3 | `m6_dive` 4396, Dimitri | 36 | 1843 | 4411 | 4238 |
| 4 | `m6_car` 4412, Penelope's car | 35 | 1844 | 4434 | — |
| 5 | `m6_biplane` 4436, Sly's plane | 35 | 1845 | 4475 | 4241 |
| 6 | `m6_gauntlet` 4479, Sly | 38 | 1846 | 4504 | 4241 |
| 7 | `m6_vault` 4505, Murray, then Bentley | 37 | 1847 | 4538 | 4244 |
| 8 | `m6_boss` 4544, Sly, then Carmelita | 39 | 1848 | 1824 | 4245 |
| 9 | `t6_complete` 4568 | 35 | — | — | — |

- Each job's first task is opened by the previous job's last task, and is also the job's resume task (1366).
- `t6_intro` closes itself, so that the island starts at once after the prologue.

### 13.2 `m6_freesly` 4327, "Carmelita to the Rescue", world 35

| Task | What the player does | Completed by |
|---|---|---|
| 1841 | scene: the beast holds Sly | its script |
| 4354 | shoots the land beast 15151 from the boat 15531 | the beast's health at 0 (stage 5) |
| 4367 | Sly is free; his cane falls towards the buoy | script 4368, which requests 1842 |

- **Carmelita** is on the mercenaries' boat 15531 and has **600** health. The job has option 1362, so the ordinary
  defeat rule does not apply; her defeat restarts it with script 4337.
- **The beast** has **2,100** health and accepts only damage of kind 2048 (her shots).

| Stage | Until | What the beast's side does |
|---:|---|---|
| 0 | health 60 % (1,260) or less | mercenaries jump over from the boat (five lists, 4342 to 4346). After 3 s, and then every 0.4 to 2.4 s, the beast grabs one and throws it at her |
| 1 | the wall 15578 is broken | it rams its wall: three blows (15629, 15630, 15631), 0.2 to 0.5 s apart |
| 2 | health 30 % (630) or less | Dr. M shocks it (script 4340). It sends **three** gator crabs from 15602, one every 1.4 to 2.1 s; each goes back into the pool at the end of its path |
| 3 | Carmelita has reached the end of the walkway: machine 15529 in state 15615 and trigger 15613 holding her | the walkway pieces 15529 and 15530 move (script 4358), one list of gators comes (4353), then the electric nodes 15646 to 15650 switch on (4356) |
| 4 | health 0 | it leaps over (4359) and strikes with one of three attacks every 0.2 to 0.8 s |

- **Her shots** (added 2026-12-23) [D]. Each does **25**, before any power-up (characters.md 13), so the beast
  stands 84 plain shots. It loses
  health only while Dr. M is seen on it, that is, during 4354.
- **The mercenaries** (`npc_ape`) stand on the boat on the beast's side of the fight: most have one of two guns, a
  bullet or a missile, each **10**. Those of stage 0 are made to jump over; the beast takes one of them as its
  missile.
  A thrown one flies to the place where Carmelita was, falls there on a clip, and breaks.
- **The beast's blows** do **10** (kind `0x200` or `0x400`); one part does 3. The electric walkway and the
  walls it breaks have kind `0x10000`: 10, 20 or 100, depending on the part [D for the parts; which of them reaches
  her is open].
  Its body throws a character that touches it away at 1,000, and 500 upwards.
- **Stage 3 in order** (4358, 4353, 4356) [D]: the walkway pieces open; one gator crab comes; when its path is
  over, the electric nodes go off
  and, 1.5 s later, five others go on; after 5 s more the last piece moves, and script 4357 starts.
### 13.3 `m6_shark` 4369, "A Deadly Bite", the Guru, world 35

| Task | What the player does | Completed by |
|---|---|---|
| 1842 and the introductions 4381, 4385, 4389 | — | their scripts; 16482 is the checkpoint |
| 4377, 4383, 4387, 4391 | mounts a shark and gathers the pack: **1, 2, 3 and 4** sharks | every shark of the pack ridden once |
| 4379, 4384, 4388, 4392 | leads the pack to the buoy | the pack bites the buoy's chain, object 15548 (task event 29) |
| 4393 | Sly's cane falls | script 4394, which requests 1843 |

- **Setting the sharks on the buoy** (added 2026-12-23) [D]. The Guru jumps off onto the buoy and uses the point
  36947 on it. Its script plays
  his clip on the head of the buoy and ends with the signal 29. Then every shark that follows him, but not the one
  he
  rides, leaves the formation and swims to the nearest free one of **19** biting places on the chain. The lead task
  is
  done at once; the bites are only shown. Sharks already bitten in stay there through the later packs, also after a
  restart.
- **Places.** The buoy 15548 (class 111) is at (15284, −26763, −4081), and trigger 36704 around it, half size
  1,120, shows when the Guru is there. The packs swim in the boxes of triggers 16481 (5267, −28412), 16483 (21649,
  −16557), 16484 (16330, −7867) and 16485 (−11542, −19674), all near height −4,000. These triggers count him (29)
  and make the gather task current again when he comes back.
- **Riding.** The Guru jumps from shark to shark (triangle to call, circle to jump), and cross makes the ridden
  shark leap (hints 4567, 4568). A shark he has ridden stays friendly and follows him in formation. The ridden
  shark itself is not used up by the attack.
- **The area.** Leaving the box of trigger 15728, ±45,000 around (2405, 0), turns the shark round (script 4375).
- **Sea defences** (rewritten 2026-12-23) [D]. From the first shark he mounts, object 4373 keeps putting something into the water
  ahead of the shark, straight on in the direction it swims, at the height of the water. The first comes **2.0 s** after mounting. They stop when he
  gets off.

  | Lead tasks done | One of these, at random: what, how far ahead, wait after it |
  |---:|---|
  | 0 | a single mine, 1,600, 2 s; a pair of mines, 1,400, 2 s |
  | 1 | a pair, 1,400, 2 s; a group of mines, 2,500, 4 s |
  | 2 | a pair, 1,400, 2 s; a group, 2,500, 3 s; an electric rod, 2,500, 3 s |
  | 3 | a group, 2,500, 3 s; a rod, 2,500, 3 s; torpedoes, 2,500, 2 s |

  - Nothing is put down while the shark or the place lies in the box round the buoy (about 3,650 × 3,860) or round the present
    pack (4,360 × 4,350). Then, or when none is free, it tries again after 0.1 s.
  - **Mine**: comes up, waits 5 s, goes down. What touches it takes **40** (kind `0x100`). A **pair** has two of them, 350 to
    each side, and hurts between them too. A **group** is four single mines, one every 0.5 s, at random ones of 11 places
    within about 1,000.
  - **Rod**: comes up, is electric (**20**, kind `0x800`) while its clips play, and goes down 3 s later.
  - **Torpedoes**: seven at once, each in its own direction. They live 4.5 s and do **40**, with a blast of radius 300.
- **Failure.** The job fails when the Guru falls in the water (task event 10 with a class-101 body) or the shark he
  rides is killed (task event 16). A shark has 100 health.

### 13.4 `m6_dive` 4396, "The Dark Current", Dimitri, world 36

| Task | What the player does | Completed by |
|---|---|---|
| 1843, 4398 | learns to swim against the current | script 4401 |
| 4403 | swims on | trigger 16490 at (8384, −60201, 0), counts class 49; script 4404 |
| 4405 | meets Dr. M's sea beast | script 4406 |
| 4408 | fights the beast 15845 (script 4410) | 36 points |
| 4411 | takes the cane back | its script |

- **Dimitri's health** is the difficulty help spread over **200 to 400** when the fight starts.
- **What hurts Dimitri** [D, the contact parts of the templates in world 36]: the beast's body 34 does **40** (kind
  `0x400`), the claws 28012 and 28013 (`m_current_claws`) **50**, the shock-wave bomb 15850 **25** (`0x200`), a
  missile launcher's own body 28232 **20** (`0x200`), a blowfish spike **10** (`0x200`). Dimitri's shot (27729)
  does **25**. The scale that the hit record applies to a player's character is not included.
- **Points.** The beast is beaten at **36** points. It changes its behaviour at **12** and at **24**. Hits on Dr. M
  count only from the shot 27729 and at least **0.2 s** apart. For the body no such rule is in the scripts [D]
  (correction: an earlier version gave it for both).
  - A hit on the body, while the beast is closed, gives **1** point. After **four** of them it opens and sucks the
    water in.
  - While it is open a hit on the exposed Dr. M gives **2** points.
  - A body hit while it opens or sucks still gives its point, but does not count towards the next opening.
  - The first hit on Dr. M ends the opening. So one round gives **6** points, and six rounds are needed at the least
    (added 2026-12-23) [D].
- **The pull.** While it sucks, Dimitri is drawn nearer by 15 per step, and the pull ends when the distance passes
  −100.
- **Attacks.**
  - From the start: bombs 15850, first after 5 s, then every **2.5 to 5 s**.
  - From 12 points: searchlights 15851, every **5 to 15 s**, each lasting at most 15 s.
  - From 24 points: the missile launchers 15852 and 15853 too.

- **One round, step by step** (added 2026-12-23) [D]. The fight's step runs every 1/60 s.
  1. *Normal*: it throws bombs and, from 12 points, uses the spiny balls. The thresholds 12 and 24 are looked at
     only here.
  2. *Opening*, after the fourth body hit: it throws nothing more, and waits until every bomb is gone.
  3. *Sucking*: Dimitri swims instead of aiming (state 2 of vehicles-and-minigames.md 7.4). His distance starts at
     5,000, so without
     strokes from the player it takes 340 steps, **5.7 s**, to pass −100.
  4. *Biting*, if nobody hit Dr. M by then. The clip's signal at 1.67 s ends it, and the beast goes back to normal
     without having lost a point. Its body does 40 whenever he touches it.
  - In the last third there is no waiting for bombs: with four hits it goes to sucking at once.
- **The end** (4410) starts at a hit that brings the points to 36 or more, in the last third, while Dimitri still
  has
  health.
- **Bombs** [D]: at most those in the pool; one appears at the beast's front and flies on one of two paths, each as
  likely as the other. It turns to Dimitri for the first **2.4 s**. Its ring hurts from **2.9 to 3.3 s** after the
  start.
- **"Searchlights"** 15851 [D] are ten balls with spikes round the beast (10 each). They are there only during that
  attack.
- **Missile launchers** [D]: the first try comes 2 to 8 s after they are switched on, the next each 8 to 14 s. A
  shot of
  Dimitri's on a launcher breaks off its attack; its next try is 7 to 10 s later. The launcher itself can't be
  destroyed.
- **The swim in** (4398, 4403) [D]. Dimitri is tied to an object that moves along the tunnel on a clip, at a
  distance of 3,500; he
  steers round it and dodges. The claws open when he comes within about 5,000 and close again when he leaves. His
  own shots
  live 1.75 s in this job (1.25 s elsewhere).
### 13.5 `m6_car` 4412, "Bump-Charge-Jump", Penelope's car, world 35

| Task | What the player does | Completed by |
|---|---|---|
| 1844 | — | its script |
| 4418, 4424, 4429 | on track 1, 2, 3: beats drones and collects their energy | **5** pick-ups, counter 4417 |
| 4421, 4426, 4431 | charges and jumps at the transmitter | triggers 16503 (−15013, −11584, −3194), 16508 (−2826, 25384, −2565), 16513 (22752, 6431, −1973), each counting the car 15063; scripts 4423, 4428, 4433 |
| 4434 | — | script 4435, which requests 1845 |

- **Drones.** Track 1 and 2 have **3** at once, track 3 has **4**. They are cars of the same class (85) and are put
  on the track at equal distances, drive along it, and fade in over 0.5 s.
- **Punch.** L2 (left) and R2 (right; hints 4452 to 4457) fire the punching gloves 38548 and 38559. A glove that touches a drone, at most once per
  **0.25 s**, throws it away from the car: speed **1,000** plus **300** upwards, and a spin of 20.
- **A beaten drone** (task event 16)
  - leaves one pick-up 15882 on the track **1,500** further on than itself;
  - is replaced after **0.1 s** by a new one, at a random distance ahead of the player's car, **2,500 to 7,500** along
    the track (custom property 1852 of the job).
- **Places to avoid.** Each track has a list of stretches, as start and end along the track. A drone or a pick-up
  that would appear inside one is moved to its end.
- **A pick-up** counts one, up to 5, and gives the car **10** health.
  It stays for the 5 s of its clip and is then taken away. Only the car can take it (added 2026-12-23) [D].
- **A punch in detail** [D]: the glove touches during the first **0.05 s** of its clip of 0.17 s. It does no damage
  itself. The
  drone it hits stops steering and shooting at once, and is destroyed **1 s** later, wherever it is then. That is
  what
  gives the pick-up. The direction of the throw is from the glove to the drone, level.
- **A drone's guns** [D]. To the back: while the car is in a box behind the drone (2,317 long, 1,378 to each side),
  it
  winds up for **2 s**, shoots, and repeats. To the front: while the car is in a narrow box ahead (from 124 to
  1,656, 100 to each side), it shoots at once and then every **1 s**. The shots go straight along the barrel at
  **2,000** and live for **1.5 s** (kind `0x100`; the damage isn't set on the disc: 10 [I]).
- **A stuck drone** [D]: every 1 to 2 s, at random, it looks whether it has moved more than 100 since the last look.
  If not, it is destroyed. So it, too, leaves a pick-up and is replaced.
- **The first track's start** [D]: on the first try of 4418 the car is already rolling, at 1,000.
- When a jump task starts the gate opens. The car can only jump and charge there: triggers 16496, 16504 and 16509
  clear flag 1651 of the car while it is inside.
- When the job stops, all drones go back to the pool and the car is removed.

### 13.6 `m6_biplane` 4436, "Danger in the Skies", Sly's plane 16018, world 35

| Task | What the player does | Completed by |
|---|---|---|
| 1845, 4438 | — | scripts; checkpoint 16029 |
| 4441 to 4454 | destroys the **14** turrets, any order | each turret's sensor bank destroyed |
| 4455, 4457 | — | scripts 4456, 4458; checkpoint 16045 |
| 4459 | shoots down **20** shielded bats | counter 16050 at 20 |
| 4461, 4463 | Dr. M's flying beast arrives | scripts 4462, 4464; checkpoint 16073 |
| 4468 | shoots the beast 16022 | its health at 0 |
| 4469, 4471 | Sly jumps off | scripts 4470, 4472; checkpoint 16521 |
| 4474 | glides onto the beast's back | trigger 16524 on the beast, counts class 52, box about 5,600 by 2,800 |
| 4475 | fights for the cane; the vault is opened (scene) | script 4478 |

- **Turrets** (template `m_turret_exterior`) stand at:

| Task | Turret | Position | Task | Turret | Position |
|---:|---:|---|---:|---:|---|
| 4441 | 15994 | −15890, −6350, −1131 | 4448 | 16001 | 11051, −4356, −1622 |
| 4442 | 15995 | −3362, 15800, −1102 | 4449 | 16002 | 12157, −12537, −2321 |
| 4443 | 15996 | 7705, 15820, −1602 | 4450 | 16003 | −1279, −15958, −2233 |
| 4444 | 15997 | −13435, 6920, −879 | 4451 | 16004 | −1952, −10579, −2426 |
| 4445 | 15998 | −13364, −13748, −2686 | 4452 | 16005 | 4715, 4325, −6 |
| 4446 | 15999 | 21856, 9699, −2733 | 4453 | 16006 | −5061, 4105, −906 |
| 4447 | 16000 | −5047, 25577, −2733 | 4454 | 16007 | −5520, −2967, −56 |

  - A turret fires when the plane is **7,000 to 13,000** away and the turret is on screen (sphere of radius 500).
    Between two tries it waits **0.5 to 1.0 s**.
  - It aims where the plane will be in **0.8 s**. The shot flies at **10,000**. If the barrel points nearly at the
    target (cosine at least 0.5) the shot goes exactly to the target, else straight out of the barrel.
  - Its sensor bank 16520 has **120** health. It takes damage only while it is open. The firing animation lasts
    **5.67 s**: the shot leaves at 1.5 s, the bank opens at **1.67 s** and stays open to the end, **4.0 s**. The
    count is kept between openings, but goes back to 120 when the bank is taken out of the
    world.
- **Ammunition.** Crates 16008 to 16011 give ammunition; a taken one comes back after **6 s**.
- **The bats** (class 82, template `m_biplane_enemy`, health 200) come from five places, 16012 to 16016. At any
  time there are as many as are still needed, at most **5**. A new one appears at a place that is out of the
  plane's view, the farthest such place first. Their shield stops bullets: hold L1 to lock on, let go to fire a
  missile. A kill counts if the plane made it, or if nobody did, or if it was a bat that was already falling (task
  event 83). The missiles and the shield are described below.
- **The beast** has **14,000** health with no help and **8,000** with full help. The plane's ammunition is filled
  up at the start, and shots and missiles cost nothing in this fight.

| Health left | The beast |
|---|---|
| 65 % or more | drops one seeker at a time: tries every **4 s**, at most **1** in the air. The first one is dropped to the side, 300 to 500 |
| below 65 % | trails a wall of energy: one piece every **0.25 s** |
| below 50 % | drops seekers in threes: after 2 s, then three tries 1 s apart, a pause of 4 s, and again; at most **3** in the air |
| below 15 % | trails the wall twice, every second piece turned by 90° |

  - Each change removes the seekers and wall pieces that are still there. The beast speeds up to **2.5 times** for
    **4 s** at the first three changes.
  - A seeker opens, sends one projectile (the turrets' shot, damage 40) to where the plane will be in 0.5 s, at **15,000**, and is gone. That
    comes 2.5 s into its clip, which runs at 1/4 speed for a single seeker and at 1/8 for one of three: after
    **10 s** and **20 s** [D; a clip's own speed divides its length, animation.md 4a] (correction: an earlier
    version said 2 s). Only a homing missile breaks it before that. A seeker that a homing missile is on its way to doesn't
    shoot any more: when its time comes it only bursts. Bullets have no effect that a script gives [D].
  - **The wall** takes 8 from the plane (kind `0x200`), at most once every **0.2 s** [D] (correction: that limit was
    given for hits on the beast, where there is none).
- **Missiles** (added 2026-12-23) [D]. Bullets do 25, kind `0x100`; both missiles do 50.
  - **Locking on.** L1 held (hint 4353; correction: not L2) for more than **0.2 s** shows the sight. The first target that is on screen within 0.15
    of
    the middle (both ways, where 1 is the edge) and nearer than **14,000** is taken. It is kept while it is alive,
    in range,
    and within 0.9 of the middle; a loss of up to 0.4 s is forgiven. 0.4 s after it was taken it is locked: a tone
    sounds and the
    sight blinks every 0.1 s.
  - **Letting go** with a lock sends a homing missile (template 35468). A press shorter than 0.2 s sends a straight
    one
    (35477) that lives for 5 s, at most one every 0.5 s. Letting go in between sends nothing.
  - **Cost:** 2 of the plane's ammunition. With fewer than 2 left it doesn't fire; only the empty sound is heard.
  - **What can be a target:** the 20 bats' planes during 4459 and the seekers during 4468. Not the turrets and not
    the beast.
- **A bat's shield** [D]. While it is up a bullet does nothing. A hit by either missile takes it down for **5 s**; a
  further one starts the 5 s again. The missile's own 50 counts as well. So one missile and 6 bullets are enough
  for the 200 health.
  The bullet that would beat it doesn't end it at once: it falls, smoking, and is gone after at most 10 s, or
  when it hits something.
- **How bats fly round the fortress** [D]. A box about it, 18,564 square and reaching from far below to z = 5,750,
  works like a
  Holland barn's box (vehicles-and-minigames.md 7.2.3). A bat that comes in above the box's middle is sent to the
  ring of radius 5,000 at z = 6,931, at the place nearest to a point 10,000 ahead of its nose. One that comes in
  below is sent to the
  ring of radius 8,661 at z = 5,183, at the place nearest to itself. When it leaves it flies by itself again.
- **Three barriers** (16517, 16518, 16519) stand round the rock. For the player's plane, touching one counts as a
  crash (damage kind
  `0x200`) [D]; the ordinary cost of a crash is 16 [I for the same cost here].
- **Missing the beast (4474).** The task has no failure of its own: no height limit, no timer and no script watches
  the glide [D]. The camera zone 16522 and the barrier 16523 are switched on with it.
  - **The sea** (class 101, object 30387) hits him with kind `0x2000`, amount **10**: the defaults of the class
    (`0x00280430`), which this one keeps [X] [D].
  - **The island is closed off** by the barrier 16523, a box about the world's origin, 28,852 square and 43,606 high.
    It stops Sly only, and its contact part has kind `0x4000`, amount **10** [D]. That touching it hurts is [I].
  - **After such a hit** the game looks for the last safe place Sly stood on (`0x001C0538`; interactables.md 4)
    [X]. He starts this task in the air. If he has stood nowhere, the same hit is given again after each reaction until he is
    beaten, and the job restarts at checkpoint **16521**, before the jump (4471) [X for the rule].
  - Whether a safe place from before the flight is still remembered on the first try was not settled. The restart is
    the sensible outcome for a build [I].
- **Failure**: the plane's or Sly's defeat (the ordinary rule).

### 13.7 `m6_gauntlet` 4479, "The Ancestors' Gauntlet", Sly, world 38

Eleven halls, one per ancestor. Each hall ends at a **use point** (class 33): Sly presses circle, and that
completes the task. Every hall but the first has its own entrance as a checkpoint. On the first visit of a hall Sly
says a few words about the ancestor.

| Task | Hall | Checkpoint | Use point that ends it | Obstacles |
|---|---|---|---|---|
| 1846, 4480 | — | 16184 (−28687, 21667, −1968) | — (4481) | — |
| 4482 | entrance | — | 16529 (−28107, 21861, −2167) | — |
| 4483 | Slytunkhamen | 16530 (−28285, 21802, −2276) | 16531 (−24390, 13807, −2183) | two turning floats, 16532 and 16534 |
| 4485 | Sir Galleth | 16535 (−24999, 14156, −2399) | 16536 (−13743, 12783, −2171) | sinking floats 16537; animated jousters (4486) |
| 4487 | Salim | 16538 (−13483, 12154, −2364) | 16539 (−15305, 24928, −2155) | sinking floats 16540; eight turning columns |
| 4489 | Slaigh | 16541 (−15277, 23793, −2336) | 16542 (−21020, 19565, −114) | a swinging rail 16546; eight ledge hammers |
| 4491 | Rioichi | 16557 (−20935, 19841, −259) | 16558 (−10262, 12934, 187) | seven spears to land on, 16561 and 16563 to 16568 |
| 4493 | Henriette | 16576 (−10497, 13293, 48) | 16577 (2179, 13702, −2200) | — |
| 4495 | Tennessee Kid | 16578 (2111, 13072, −2414) | 16579 (9493, 1566, −2148) | sinking floats 16580; three swinging rails 16581 to 16583 |
| 4497 | Thaddeus | 16584 (9392, 2219, −2319) | 16585 (−2113, 2999, 48) | turning floats 16586; four opening hooks; seven ledge hammers, one above the other, 250 apart |
| 4499 | Otto | 16599 (−1696, 2320, −148) | 16600 (7587, 4966, 172) | two opening hooks 16602, 16603 |
| 4501 | Sly's father | 16604 (7356, 5415, 72) | trigger 16605 (16846, −2426, 301), not a use point | laser beams |
| 4504 | — | — | script 2328 | — |

- **Turning columns** (4488): their speeds about the vertical axis are 0.5, −0.8, 1.2 and −1.5 radians per second
  for the parts 16207 to 16210, and 1.5 for 16211 to 16214. They stop when the task stops.
- **The moving obstacles all work alike** (added 2026-12-23) [D]. While their hall's task runs, each waits for its
  own delay and then repeats one cycle for ever. Delay and speed are properties 1968
  and 1969 of the placement; the cycle's length in seconds is the clip's length divided by the speed.

| Obstacle | Cycle at speed 1 | What the cycle does |
|---|---:|---|
| ledge hammer | 4.0 s | swings over from 0 to 0.5 s, rests until 2.0 s, swings back until 2.5 s, rests. It does **10** (kind `0x200`) while it swings [I: the contact part that is switched on then] |
| spear | 5.0 s | Sly can land on its tip (class 37) from 0.42 to 4.33 s; then it is drawn in |
| opening hook | 5.0 s | the hook (class 38) can be caught from 0.5 to 4.5 s |
| swinging rail | 4.0 s | a rail (class 12) on a carrier that swings; it is always there |

| Hall | Obstacles, in the order of the way, with delay (s) and speed |
|---|---|
| Slaigh | rail 16546: 2.0. Lower hammers 16552, 16551, 16550, 16548: 0, 0.25, 0.5, 0.75 at 0.9. Upper hammers 16553 to 16556: 1.0, 1.25, 1.5, 1.75 at 1.1 |
| Rioichi | spears 16561, 16563 to 16568: 0, 2.5, 0, 3.5, 2.0, 0.5, 4.0 at 1.0 |
| Tennessee Kid | rails 16581, 16582, 16583: 2.0 each |
| Thaddeus | hooks 16587, 16589, 16590, 16591: 0, 1.0, 2.0, 3.0. Hammers from the bottom 16592 to 16598: 0, 1.75, 3.5, 1.25, 3.0, 0.75, 2.5 |
| Otto | hooks 16602, 16603: 1.0 and 0 |

  - Seven more spears, 16569 to 16575, beside the way in Rioichi's hall are only for show (speeds 3.2 down to 2.0).
  - **Turning floats** carry four floats in a line, 700 and 1,300 to each side of the middle, on a clip of 6 s
    that runs at 0.28 of its speed, so one turn takes **21.4 s** (correction: an earlier version gave 6 s).
    **Sinking floats** are three, 700 apart, on a clip of 2 s. None of them hurts. Neither kind
    asks where Sly stands [D: no script does]; they go up and down by the clip alone.
- **What hurts in the halls:** the hammers, three fires (10, kind `0x1000`), the barriers around the way (class 97:
  10, kind `0x4000`) and the water. No guard is placed here.
- **Laser slide** (4501). The beams 16218 are rails (class 12). They are ridden like a wire: jump, then circle. At
  first the rails are switched off, and Sly wonders how to get through; script 4502 switches them on. When Sly gets
  on the first one (task event 29) the hint of Bentley's stops. Trigger 16606 at (13633, 2168, 328) makes him thank
  his father.
- No failure rule of its own: the ordinary defeat rule and the checkpoints above.

### 13.8 `m6_vault` 4505, "Stand Your Ground", Murray, then Bentley, world 37

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 1847 | — | Sly goes into the halls alone (4512) | its script |
| 4515 | Murray | beats **17** guards | below |
| 4516 | — | — | script 4517; checkpoint 16367 |
| 4518 | Murray | beats **17** more, from two generators | below |
| 4519 | — | — | script 4520; checkpoint 16367 |
| 4521 | Murray | beats **25** more | below |
| 4523 | Bentley | Dr. M knocks Murray down and holds him | script 4525; checkpoint 16367 |
| 4526, 4527, 4534, 4536 | Bentley | brings a piece of treasure to Dr. M, four times | the treasure put on him (task event 66) |
| 4538 | — | Dr. M leaves for the inner sanctum | script 4542, which requests 1848 |

**Murray's fights**

- A generator is a pool that lets guards in: it checks every **0.1 s** and adds one when fewer than its limit are
  alive. It goes round its guard types in turn and stops when it has let in the number asked for.

| Task | Generator | Guards at once | Number | Types |
|---|---:|---:|---:|---|
| 4515 | 16246 | 4 | 17 | "squat swarmers", 60 health |
| 4518 | 16246 and 16247 | 4 and 1 | 17 together | the same, and gator crabs, 60 health |
| 4521 | 16248 | 6 | 25 | both types in turn |

- Guards come in at one of the four places 16242 to 16245, about 1,650 from the middle, picked at random.
- A fight is over when all of them have been let in and the hall's trigger 16240 (half size 2,040) holds none that
  is still standing. It does not end **while Murray is down**; it is checked again at the next change.
- In the last fight Bentley speaks when **10**, **3** and **1** are left.

- **Health** (corrected 2026-12-23): both templates have 40, but the kind these placements ask for (property 1823)
  raises it to **60** when a guard comes in. All of them always know where
  Murray is (script ID 457).
- **Their attacks** [D]. The first of a list that fits is taken (guards.md 4h); none of them needs a clear line,
  and all have the default 10° to the side and pause of 0.2 to 0.5 s.

| Guard | Attack | Distance | When it hits | Damage |
|---|---|---|---|---|
| squat swarmer | a bomb straight ahead at speed 700 (clip of 1.83 s) | to 650 | leaves at 0.75 s; blast radius 400 | default 10 [I] |
| | twelve sound rings, one every 0.17 s, at speed 800 (clip of 3.0 s) | to 800 | from 0.83 to 2.67 s; radius 50 to 100 | default 10 [I] |
| gator crab | three blows (clip of 2.25 s) | to 600 | 0.83, 1.33 and 1.83 s, each for 0.08 s | 10 |
| | its claw, thrown at speed 2,000 (clip of 1.58 s) | to 800 | leaves at 1.0 s | 10 |

- For both the second attack is only reached when the first doesn't fit, so beyond the first one's distance.
- **What ends each fight, exactly.** The test runs when a body enters or leaves trigger 16240, and in 4521 also at
  every knock-out: guards still to come, plus guards in the box
  that are not knocked out, must be 0, and Murray must not be down. In 4518 both generators share the number 17, so
  together they send no more than that. A guard that
  is thrown out of the box counts as gone.
**Bentley against Dr. M**

- Bentley gets the items 11 and 13. He fetches treasure from the four statues 16236 (−2194, −2182, 760), 16237
  (2139, 2138, 771), 16238 (2126, −2133, 780) and 16239 (−2128, 2126, 780), and puts it on Dr. M 16241 in the
  middle. Each piece can be dropped and taken again. A marker stands on a statue as long as it has a piece.
- After each piece Dr. M shakes it off, except the last.
- **Guards** (elephants, 100 health) come from object 4507. It checks every **1 s** and lets one in when fewer than
  the limit are there; a beaten guard counts as there for another **15 s**. The limit is **0** for the first piece,
  then **2**, **3** and **4**.
- **Second piece (4527).** When Bentley picks it up, two guards come at once and pin him down. He is moved to one
  of four safe places (scripts 4529 to 4532) and has to use the **Grapple-Cam** (hint 4602) to deal with them.
- **The elephants' attacks** (added 2026-12-23) [D]. Near (up to 600, any side, no pause) they have three: 24837
  (hits at 1.17 to 1.37 s of 1.67 s), 24835 (0.83 to 1.03 s of 1.25 s) and
  24833 (0.33 s, hits nothing itself). Each hit does **10**. **Never the same one twice in a row**: when one
  starts, one of the others is drawn for the next time, 24835 with double weight.
  Farther off they shoot (up to 5,000, within 40°, or 60° for the third kind): one shot while moving, one while
  standing, and a third kind that they use only from 5 s after coming in,
  with a pause of 1 to 2 s.
- **What ends each piece's task**: task event 66 while Dr. M's object 16241 really holds a piece. A piece dropped
  elsewhere does nothing.
- While Dr. M is electrified, four beams 16249 to 16252 join him with the hall's corners.

### 13.9 `m6_boss` 4544, "Final Legacy", world 39

| Task | Character | What the player does | Completed by |
|---|---|---|---|
| 1848 | Sly | reaches the inner sanctum over the lasers | script 4547 |
| 4550 | Sly | beats Dr. M in three rounds (script 4551) | the third round |
| 4560 | Carmelita | finishes him (script 4561); checkpoint 9834 | Dr. M defeated (task event 16) |
| 1824 | — | the end | script 4564 |

**A round of 4550** has three parts:

1. **In the air** (script 4553). Dr. M flies round the hall on a ring of radius 2,172 and shoots at Sly from up to
   10,000 away, one shot every 1 to 2 s, speed 800. The laser beams are rails: Sly rides them up towards him and
   hooks onto the hook point on his jet pack (object 9607, task event 29). Dr. M cannot be hurt in this part. He
   then falls and is put in the laser machine in the middle.
2. **The laser** (machine 8948, script 8956). One of the hall's three garage doors opens and machine 8975 brings a
   vehicle in: round 1 door 5103, round 2 door 5101, round 3 door 5054. Dr. M is held inside the machine.
   - The beam comes out of the body 8958, which hangs 553 above him. It is 6,000 long, starts 200 along the body
     and stops at the first thing it meets; its own machine and barriers (class 97) do not count [D].
   - **The body turns towards Sly by itself** [D, X]. Its transform carries a look-at controller (`0x0012F6B8`) whose
     target is object 24: free in pan, ±1.5 rad in tilt, up to 50,000 away, with a smoothing value of 0.05 (taken
     as seconds [I]). So Sly
     aims the beam by where he stands. Each time the body appears it points straight down first.
   - It does **5** damage (kind 4096) in each update to the character (class 51) or breakable (class 111) it
     meets, but only while its end object 8962 is in the world.
   - The body appears after 2 s, turned by half against the last time. **0.3 s after the beam has hit Sly** it goes
     away, and the cycle starts again. As long as it misses him it stays. (An earlier text said "when Sly touches
     it"; the event is the attacker's side of a delivered hit, `0x00240A28`.)
   - Barrier 8953 keeps characters out of the machine while this part runs.
   - The vehicle (class 111) takes **1.5 s** of hits in all. Its script counts the frame time down on every
     accepted hit that has a sender (script event 19, interactables.md 2.1), and drops that hit; when the time is up
     it lets the hit through and ends the part, which frees Dr. M. The count starts afresh with each vehicle.
   - So the player keeps the vehicle between himself and the beam's body [I].
3. **On foot.** Dr. M comes down and fights, and Sly can hurt him.
   - The round ends when his health falls below **70 %**, then below **35 %**, then to **0**. The health is not
     filled up between the rounds; he has **200**.
   - **Balls of the round's element.** He may make 1, 2 or 5 of them (rounds 1, 2, 3). The allowance is filled up
     every **40 s**, the first time 10 s after the part starts in round 1 and at once in rounds 2 and 3, and no
     more than the same number may be out together. When the part ends they are all destroyed.
   - The element is water, then lightning, then fire. His trail attack (Sly within 650) is refused on half of the
     tries, in random order; the smash and the balls (200 to 800 away) are not.
   - A ball flies at 500 along the way its body faces. When it hits Sly it stays on him, stops his run and cuts his
     rise or fall to a quarter, then goes out. A hit of kind 8192 that would take his last health becomes kind 512.
     A ball also goes out when it is hit itself, and, without hurting him, when his property 938 is 1.
   - The trail swing hurts from 0.67 to 0.92 s of a clip of 1.08 s; the smash lands at 1.5 s of one of 2.33 s
     (times [D]; the clips switch the contact parts 9663 and 9661 on and off).
   - **Damage** [D, contact parts]: the trail swing **5** (kind `0x200`), the smash **10** (`0x400`). The fire they
     leave does **5** (`0x1000`), the lightning **5** (`0x800`); in the water round swing and smash leave nothing
     behind. A ball does **10**: water `0x2000`, lightning `0x800`, fire `0x1000`.
   - His plain shot does **10** damage, at speed 1,500 on foot, 800 in the air and 1,100 against Carmelita, with its
     pitch held within ±60°. It is used only when Sly has left the middle of the hall (box 9082, half size 1,484).
   - He cannot be hurt while Sly is down.
   - At the end of a round time runs at 0.3 for 0.5 s.

**How Dr. M chooses on foot** (added 2026-12-23) [D for the lists; the rule is guards.md 4h]. In each round his
script gives him these attack objects, in this
order. The first that fits is taken:

| Order | Attack | Distance | Refused when | Pause afterwards |
|---:|---|---|---|---|
| 1 | shot 9659, clip 9214 (0.67 s, the shot leaves at 0.33 s) | 350 to 4,000, within 45° | Sly is inside box 9082, the middle of the hall. In the fight with Carmelita it is never refused | 1 to 2 s |
| 2 | ball: 9655 in rounds 1 and 2, 9653 in round 3 (1.0 s, the ball appears at 0.25 s) | 200 to 800, any side | the round's allowance is used up, or as many balls are out as the round allows | 0.25 to 0.5 s |
| 3 | trail swing: 9645, 9643, 9641 in rounds 1, 2, 3 | 0 to 650, any side | half of the tries, at random | 0.2 to 0.5 s (default) |
| 4 | smash: 9651, 9649, 9647 | 0 to 650, any side | never | 0.2 to 0.5 s |

- So nearer than 200 he only swings or smashes, about equally often. Between 200 and 650 a ball comes first as long
  as he has one. Between 650 and 800 only a ball is possible,
  and beyond that nothing, unless Sly is outside the middle.
- **In the air** he has the shot 9657 only: 350 to 10,000 away, up to 800 below and 3,000 above him, within 45°, a
  pause of 1 to 2 s. He then keeps 600 to 1,500 and 500 to 2,000 for his two
  distances (options 313 and 314) instead of 300 to 450 and 300 to 600.
- **Against Carmelita** he has only the shot 9659.
**Carmelita (4560)**

- She has **600** health, Dr. M has **24**. A homing missile takes **4**, an ordinary shot **2**. Nothing else
  hurts him, and nothing does while she is down.
- He answers with the third set of shots, and Sly lies helpless and cannot be hurt.

### 13.10 Not determined

- `m6_freesly`: which of the walkway's and the walls' parts can reach her.
- `m6_biplane`: whether in 4474 a safe place from before the flight is still remembered (13.6).
- `m6_boss`: that the hook point 9607 is what Sly hooks onto is read from its class and event [I].

## 14. The prologue, `m0_jbintro` 1797, task by task [D]

This is what a new game starts with: Sly's attempt on the Cooper Vault, in world 35. Its texts teach the first
moves. In the task graph the end of the job opens episode 8 (1817 opens `t6_intro` 4326). On a new game the story
goes on in Venice first: the job ends with exit 4236, to the menu world ([level-flow.md](level-flow.md)). The job
has option 1361 (keep open: it does not close its last task and does not save by itself).

### 14.1 Before the job

| Task | What happens | Completed by |
|---|---|---|
| 4253 | the opening film in the engine: Sly passes three guards, 15096, 15101 and 15106. It can be skipped (script 4262) | its script |
| 4266 `t0_attract_mode` | Sly waits on his perch while the title is shown. Control is with an empty player object, 4267 | the start press; then the screen fades and control goes to Sly |

### 14.2 The job

Positions are world coordinates. "Trigger" is what makes the task current; where a trigger also ends it, this is
said.

| Task | Trigger that starts it | What the player does | Completed by |
|---|---|---|---|
| 1798 | 16374 (−6649, −14273, −2278) | the gang reports by radio, through the binoculars | script 4271 |
| 4272 | — | jumps, climbs the wreck and walks on the wire | Sly on the wire 15174 at (−7957, −9552, −3139), task event 29 |
| 4274 | 16377 (−8152, −6407, −2641) | — | script 4275 |
| 4276 | 16378 (−6476, −3014, −2551) | watches Penelope's helicopter lift three guards away | script 4277 |
| 4278 | 16385 (−7722, 595, −2919) | watches the Guru fell a tree as a bridge | script 4279, machine 15217 to 1765; barrier 15219 goes |
| 4280 | 16389 (−1950, 4160, −3144) | watches the Panda King blow the door 15220 open | script 4281 |
| 1799 | — | Dimitri 15248 is ready in the water | at once (1405) |
| 4285 | 16394 (−1017, 2857, −4846) | breaks the door 15255 with the cane (square) | the door hit, task event 29 |
| 4287 | 16395 (3006, −1450, −5380) | Dimitri shoots the two force fields down | script 4288 |
| 4289 | 16396 (5014, −3964, −5380) | overhears Dr. M and Richards | script 4297 |
| 4290 | 16398 (3814, −4138, −5533) | hides on the lift | script 4291 |
| 4299 | 16406, at height 2,172 | rides up | script 4297, when the lift is up |
| 4300 | 16407, 16408 | leaves the lift | script 4297 |
| 1800 | — | — | script 4301 |
| 4302 | 16410 (3493, −460, 3167) | the alarm: four turrets shoot (below) | the trigger, at once |
| 4304 | 16411 (−619, −89, 2385) | — | script 4305 |
| 4306 | use point 15351 (−660, −140, 2404) | opens the dial lock with the code **1-2-3** | the lock opened |
| 1801 | — | opens the vault; Dr. M comes (4310); checkpoint 16409 | its script |
| 1802 | — | runs away; Bentley leads (4313); checkpoint 15414 | at once |
| 4314 | 16420 (3705, −3397, 2202) | jumps down the shaft after Bentley (4315) | trigger 16421 (3955, −4317, −1767) |
| 4316 | — | swims and runs out of the tunnel | script 4315, when Bentley is at its end |
| 1803 | 16432 (−1991, 5069, −3883) | the beast 15151 takes Bentley; checkpoint 15477 | script 4318 |
| 4319 | — | fights the beast (below) | two hits |
| 4323 | — | throws his cane; the beast takes him instead | script 4324 |
| 1817 | — | — | at once |

- **Wire lesson (4272).** The first hint (792, jump) comes once Sly has left his perch. Trigger 16375 brings hint
  813 (jump, then circle to walk on wires), trigger 16376 Bentley's remark about the climb. From then on hint 813
  is repeated until he is on the wire.
- **Force fields (4287).** Only Dimitri's shots break them. The player can do nothing here but wait. The state of
  both is restored when the task is loaded as done.
- **Turrets (4302).** Four turrets, 15317 to 15320, shoot at Sly, starting 1 s after the alarm. 15317 and 15319
  take turns, and so do 15318 and 15320; in each pair one shot follows the other after **0.4 to 0.8 s**. Each shot
  leads him by a random **0 to 0.3 s**. They stop only when the lock is open: script 4303 is stopped by the lock's
  script. A shot (38264) does **1** damage, with a blast radius of 50, at speed 8,000 [D].
- **Dial lock (4306).** Object 15342, class **80**. Leaving the lock without opening it makes the task available
  again (request 5) and brings the use point back, so it can be tried any number of times. How the lock works:
  vehicles-and-minigames.md 4 and interactables.md 5.
- **Escape (1802 to 4316).** Dr. M's machine shoots after them all the way; the shots follow a fixed animation. The
  triggers 16430, 16427 and 16426 make Bentley go on.
- **Beast (4319).**
  - It is **not** the fight of 13.2. Sly has to hit Dr. M (body 9137 on its back); with the cane [I]. **Two** hits,
    at least **1.0 s** apart, end the task. Task event 15 counts them, not health.
  - The bar 4320 is only for show: it is set to 40 and loses one per hit.
  - The beast's attacks go in threes. Every third is a general one (15491). For the other two it measures the
    distance from Sly to three points on its body and takes the attack that belongs to the **middle** one.
  - A blow throws Sly back (script 4322). The beast's contact parts do **10**, one of them (35993) **3** [D].
- **Failure.** The job has no rule of its own. The ordinary defeat rule applies, with the checkpoint of the current
  part.

## 15. Episode 2, the training in the Hazard Room, world 2, task by task [D]

Seven short jobs in one hall. A lever (use point) starts each, and it can be left at any time. Only `m0_navigate`
and `m0_climb` count for the story ([saving.md](saving.md) 3).

### 15.1 Order and the levers

| Job | Who | Teaches | Station | At | Available after |
|---|---|---|---:|---|---|
| `m0_navigate` 4577 | Sly | camera, waypoints, double jump | 163566 | (5873, −243) | 4573 |
| `m0_climb` 4596 | Sly | spire jump, crawling | 163564 | (5852, −500) | 4573 |
| `m0_ascend` 4607 | Sly | hooks, pipes, wall hooks | 163524 | (5836, −733) | 4575 |
| `m0_npc` 4622 | Sly | guards | 163562 | (5811, −951) | 4575 |
| `m0_spycam` 4669 | Sly | recon photographs | 163560 | (5867, 1398) | 4575 |
| `m0_bentley_npc` 4685 | Bentley | bombs, darts, pickpocket pole | 163558 | (5847, 1648) | 4575 |
| `m0_murray` 4712 | Murray | throwing, juggling, flop | 163556 | (5826, 1895) | 4576 |

- `t0_trainer_intro` 4573 (script 4574): Sly and Bentley talk; the task closes itself.
- **Later groups.** 4575 and 4576 follow 4573, but each closes itself only if a saved flag is set at that moment:
  - 4575: the task `t1_chalktalk1` is complete, the first safe-house talk in Venice;
  - 4576: the task `t2_intro` is complete, the beginning of the Outback.

  So on the first visit only the first two levers work.
- **A lever.** When Sly is in its box a hint shows which training it is. The lever requests state 4 for the job's
  first task. While a job is running all levers are off; they come back when it stops. A lamp shows if the training
  has been done.
- **The door.** `t0_trainer_intial_missions` 4668 needs 4594 and 4605. It closes itself and switches on the way
  out. Trigger 163569 at (5409, 2563, 232) stands before the exit as long as one of the seven first tasks is still
  **available**, and tells the player (message 1018) that there is more to learn; it does not stop him. When none
  is left the marker 163571 at the exit is shown instead (script 4745, which also says so).
- `t0_trainer_complete` 1818 needs all seven jobs.
- **Checking whether a guard notices**: in this section "seen" is task event 18 or 28, "beaten" is task event 16.

### 15.2 `m0_navigate` 4577

The course belongs to body 164071 and is switched by its machine 164083 (164941 on, 164942 off). Checkpoint 164127.

| Task | What the player does | Completed by |
|---|---|---|
| 4579 | finds the marker 164103 with the camera; then clicks L3 three times to see the way to a waypoint | script 4582 |
| 4583 | goes to waypoint 1 | trigger 164125 at (18, 300, −462) |
| 4584, 4586 | goes to waypoint 2, which is out of sight | trigger 164121 at (−1154, −1526, −447) |
| 4587, 4589 | double-jumps onto a roof | trigger 164117 at (−1318, −776, 278) |
| 4590 | looks down at marker 164099, then up at 164101 | script 4591 |
| 4592, 4593 | goes to the two last waypoints, any order | triggers 164113 (−1260, 1230, 352), 164109 (480, −736, 352) |
| 4594 | — | script 4595 |

- Positions are relative to the body 164071. Each waypoint marker has a radius of 1,000.
- **"Found with the camera"** (object 4581): every **0.2 s** the camera's direction is compared with the direction
  to the marker. It must be inside a window, in all **12** times. The count is not cleared by a look away.

| Marker | Up and down, degrees | Left and right, degrees |
|---|---|---|
| 164103 | −25 to 8 | −20 to 20 |
| 164099 | −50 to 5 | −55 to 55 |
| 164101 | −30 to −5 | −55 to 55 |

  During the search the control is with an empty player object 4580, 100 above Sly, so that he stands still.

### 15.3 `m0_climb` 4596 and `m0_ascend` 4607

Both use the body 163607 with machines 163721 and 163723, whose states lift other obstacles out of the floor; the
start is checkpoint 163902. In both the triggers lie on two platforms at x 4,016: y −1,050 and y 1,730, height 704.

| Task | What the player does | Obstacle state | Completed by trigger |
|---|---|---:|---:|
| 4599, 4601 | jumps along the points of a wire (jump, then circle) | 18972 | 163879 |
| 4602, 4604 | crawls through a hole in the wall (circle) | 7991 | 163875 |
| 4605 | — | 164941 | script 4606 |
| 4609 | — | — | at once |
| 4610, 4612 | swings on hooks (jump, then circle) | 9607 | 163870 |
| 4613, 4615 | climbs a pipe (circle) | 8104 | 163866 |
| 4616, 4618 | climbs with wall hooks: circle to hold, stick down, then jump | 124433 | 163862 |
| 4619 | — | 164942 | script 4620 |

- **The points of the wire** (4599, 4601) are **posts** (class 37, object 18972) on top of the group
  `spire_wire_twobulb`, about 78 above its origin, two in each copy (one for each of its modules). Three copies
  stand at (3550, 742, 484), (4010, −12, 484) and (4507, 742, 484) [D].
- **The hole** (4602, 4604) has a crawl space (class 25) at each side: 19748 at (153, 1368, −1775), marker 5142,
  and 19750 at (161, −150, −1768), marker 5144; these are the places before the machine lifts the obstacle [D].
  Rules: [interactables.md](interactables.md) 5c.

No failure rule; while the job runs the floor 163885 is on, so a fall brings Sly back to the checkpoint [I].

### 15.4 `m0_npc` 4622, Sly and guards

Checkpoint 164207 at (4926, 526, 0). The guards are "doberman" guards.

| Task | What the player does | Guard | Fails when |
|---|---|---|---|
| 4624, 4626 | empties a standing guard's pocket from behind (circle) | 164203 | he sees Sly or is beaten (message 948) |
| 4627 | — (a crate falls on the guard and removes him) | | |
| 4629, 4631 | the same with a walking guard | 164201 | the same |
| 4632 | — | | |
| 4634, 4636 | runs away from an attacking guard (hold R1, hint 949) | 164193 | he is beaten (949) |
| 4638 | — | | |
| 4640, 4644 | runs past two guards to a waypoint within **6 s** | 164191, 164189 | the time is up (993) |
| 4645, 4649, 4650 | gets away from both | the same | one is beaten (949) |
| 4651 | — | | |
| 4653, 4655 | takes a guard out: triangle, then square in the air | 164199 | he sees Sly (948) |
| 4656, 4658, 4659 | takes out two walking guards, any order | 164197, 164195 | one sees Sly (948) |
| 4660 | — | | |
| 4662, 4664 | drops a boat on a guard with a button | 164187 | he sees Sly or is hurt by him (946); the boat lands without hitting him (947) |
| 4666 | — | | |

- **Pickpocketing** ends when the last item is taken: the prize 164185 (then 164183) is of class 104 and names the
  task (option 968) and hint number (969) itself. The guards 164203 and 164201 carry three things: kinds 4, 5 and
  3.
- **Running away (4636).** The task is done in one of two ways:
  - the guard enters guard state 19 (he gives up [I]);
  - or script 4648 ends: Sly has pushed the stick more than **0.75** with the sprint on for **100** checks, he is
    not down, and every guard is at least **1,500** away.
- **Running past (4644).** Trigger 164169 at (1237, 474, 262), half size 328. The time is on screen 4642. When he
  gets there both guards are made to notice him.
- **The boat (4664).** The button 157874 is at (1021, 537, −266) on the body 164129. The guard takes no damage from
  anything but the falling boat 157860; a hit by it always counts.

### 15.5 `m0_spycam` 4669

| Task | What the player does | Completed by |
|---|---|---|
| 4671, 4673 | opens the binoculars (R3) | task event 4 |
| 4675 | photographs the chair that hangs from the ceiling (R1, hint 1007) | photo target 164009, distance setting 175, hold 0.2 s |
| 4676, 4678 | — | scripts 4677, 4679 |
| 4680 | opens the binoculars again | task event 4 |
| 4681, 4682 | photographs two walking guards 164043 and 164045, any order | photo targets 164041 and 164039, setting 140, hold 0.2 s |
| 4683 | — | script 4684 |

- Checkpoint 164069. The photo targets are class 43 (options 1302, 1304 and 1308 = the task).
- The job fails with message 1002 when a guard notices Sly or is beaten, until 4683 is current.

### 15.6 `m0_bentley_npc` 4685

Checkpoint 163984 at (4926, 526, 0). Bentley is given item **7** (the sleep darts) in gadget slot 0.

| Task | What the player does | Guard or object | Fails when |
|---|---|---|---|
| 4687, 4689 | drops a bomb on a crate (triangle) | 163912 at (3399, 503, 19) | — |
| 4690, 4692 | bombs a sleeping guard | 163970 | — |
| 4693, 4695 | puts a guard to sleep with a dart (R3, then R1, hint 720), then bombs him | 163968 at (2798, −167) | he sees Bentley (721); he is beaten while awake (725) |
| 4697, 4699 | the same with a walking guard | 163966 | he sees Bentley, or is beaten while awake (721) |
| 4700, 4702 | picks a pocket with the pole (hold L1, hint 708) | 163964 | he sees Bentley (702) or is beaten (717) |
| 4703 | — | | |
| 4705, 4707 | the same with a walking guard | 163962 | the same |
| 4708, 4710 | — | | |

- **Sleep and bomb (4695)** is a loop: if the guard wakes up before the bomb, Bentley is told to shoot again. A
  guard is asleep in guard state **35**. In 4699 a hit in the frame in which he wakes still counts.
- Breaking the crate does not count while Bentley is down.

### 15.7 `m0_murray` 4712

Checkpoint 164374. The pillars accept only damage of kind **0x10000** (thrown things).

| Task | What the player does | Completed by | Fails when |
|---|---|---|---|
| 4714, 4716 | throws rocks (circle to lift, square to throw) at a pillar until it falls | the "three-break" pillar 164295 broken: **three** hits | — |
| 4717, 4719 | punches a big guard 164360 from behind, lifts him and throws him at a pillar | pillar 164291 broken | the guard is beaten or sees Murray (914) |
| 4720 | — | script 4721 | |
| 4722, 4726 | knocks guard 164358 out with a rock, then throws him at a pillar | pillar 164282 broken | the guard is beaten (884) |
| 4727 | — | script 4728 | |
| 4729, 4731 | knocks guard 164354 down, lifts him and shakes him (circle) until his pocket is empty | task event 17, with nothing left on the guard | the guard is beaten or sees Murray (912) |
| 4732 | finishes the guard off | the guard beaten | |
| 4734, 4736 | knocks a small guard into the air (triangle), catches him (circle) and throws him at a pillar | the "three-break" pillar 164259 broken: **three** hits by guards | — |
| 4738 | — | script 4739 | |
| 4740, 4742 | belly-flops on a plate (jump, then square) | the plate 164235 broken: **three** hits | — |
| 4743 | — | script 4744 | |

- **Reminder (4724).** Optional task; Bentley says to pick the guard up while he is out. It opens nothing.
- **Small guards (4736)** come one at a time from object 4737: every 0.2 s it checks, and when the last one is gone
  or beaten it brings a new one in at one of four places, 164340, 164342, 164344 and 164346: at random one of the
  two that are neither the nearest nor the farthest from Murray. Only a thrown guard (class 58) hurts this pillar.
  A guard who is beaten without having hit the pillar brings a reminder of how to do it (897, script 4733).
- The body under each broken pillar falls (`i_falling_platform`).

### 15.8 Not determined

- What an unfinished later training does when its unlocking flag is set while the player is already in the world:
  the flag is read only when 4575 and 4576 become available.

## 16. Episode 3, Venice: three jobs task by task [D]

Section 4.1a holds the other jobs and the details of the lock (2115), the simuldoors, the bomb doors, the lasers
(2314) and the ferris-wheel hook (2268). "At once" is option 1399. A script completes its task when it has run.

### 16.1 `m1_recon` 2085, "Police HQ", Sly, worlds 3 and 7

| Task | What the player does | Becomes current by | Completed by |
|---|---|---|---|
| 2086 | briefing with the binoculars (2087, then 2088: after 120 s a hint about the wires over the canal) | waypoint 121540 at (−2293, −3079, 5), checkpoint 50198 | its script |
| 2089 | reaches the roof of the police station | trigger 140617 at (−7804, 1201, 2116), half size 191 × 188 × 243 | script 2090, exit 2046 to 138289 in world 7 |
| 2091 | talks with Dimitri in his cell (2094, dialog object 2054) | at once | its script |
| 2099 | watches Carmelita's lecture (2098, a loop); checkpoint 138224 | at once | script 2100 |
| 2105 | goes to the key | use point 138235 at (−563, 3155, 149) | becoming current (1405) |
| 2106 | takes the key 138237 | at once | script 2107; the lights start to flicker |
| 2109 | goes to the cell | trigger 138216 at (−189, 7286, 263), half size 349 × 258 × 258 | script 2110 |
| 2111 | uses the cell door | use point 138214 at (−383, 7395, 254), radius 150 | becoming current (1405) |
| 2112 | opens the padlock 138212 and is put on the lock 138208 | at once | script 2113 |
| 2115 | picks the lock | — | event 29 (4.1a) |
| 2116 | frees Dimitri (scene) | at once | script 2119, exit 2045 to 51427 in world 3 |
| 2123 | the chase begins: barriers close, Carmelita 139105 follows | at once | script 2124 |
| 2128 | brings Dimitri to the manhole | trigger 140652 at (−246, 8111, 276), half size 600 × 300 × 250 | script 2129 |
| 2134 | — | at once | becoming current (1405); opens the chalktalk 1825 |

- **Lights** (script 2108, from 2106 on): on for 6 to 8 s, off for 6 to 8 s, again and again. The first time there is a
  wait of 5 s.
- **Being seen.** All of these go back to the checkpoint with script 2101:

  | When | Test | Message |
  |---|---|---|
  | 2105, 2112, 2115 current | task event 18 (alarmed) | 1563, seen by guards |
  | 2109, 2111 current | task event 18 | 1546, stay under the tables |
  | anywhere in world 7 | task event 22 from a guard | 1563 |
  | world 7, every 0.1 s (2104) | Sly in Carmelita's stage, volume 138282 at (845, 4994, 896) | 1563 |
  | the same | Sly in volume 138284 at (−1389, 4994, 154) while the state machine 137822:137838 is in state 887 (lights on) | 1563 |
  | from 2106 on, every 0.1 s (2108), lights on | someone counted in the hall trigger 138218 and Sly **not** in volume 138263 | 1546 |

- Volume **138263** is the space under the tables: x −2146 to 49, y 3412 to 7235, z 19 to 192. The hall 138218 is at
  (−789, 5096, −180), from (−2961, −2305, −50) to (2396, 2068, 1527) around that point.
- Script 2125's lines in the chase (one every 15 to 30 s) are gated by trigger 140653 at (528, 9479, 276).

### 16.2 `m1_follow` 2230, "Octavio Snap", Sly, world 3

| Task | What the player does | Becomes current by | Completed by |
|---|---|---|---|
| 2237 | briefing; Octavio 139555 walks up | waypoint 140735 at (−4867, 8287, 936) | script 2238 |
| 2241 | picture 1 (hint for R3 after 10 s, then for the camera after 50 s) | at once | photo target 140741 at (−6832, 9500, 627), radius 500 |
| 2242 | follows Octavio | at once | script 2243: his message 139577 |
| 2245 | picture 2 | trigger 140745 at (−2964, 232, 752) | photo target 139578 at (−3121, 1550, 293), radius 200 |
| 2247 | follows him | at once | script 2248: message 139583 |
| 2250 | picture 3 | trigger 140752 at (3845, 10885, 752) | photo target 139584 at (5042, 10725, 264), radius 100 |
| 2252 | follows him | at once | script 2253: message 139594 |
| 2256 | picture 4 | trigger 140760 at (10389, −2553, 752) | photo target 139595 at (10340, −2443, 349), radius 150 |
| 2258 | — | at once | script 2259 |
| 2260 | follows him to the ferris wheel | at once | script 2261: message 139616 |
| 2266 | — | at once | script 2267 |
| 2268 | listens from the wheel | see 4.1a | event 29 of hook 139626, script 2269 |
| 2272 | breaks the control box 139643; the wheel 139617 comes loose | at once | script 2273 |
| 2274 | — | at once | script 2275 |

- **Following:** each script gives Octavio a list of route points and waits for the message that the last one sends. The
  task is completed when **he** arrives, wherever Sly is. After it he stays and sings while tar is poured (2233 plays
  one of two clips at random) until the picture is taken.
- The targets of pictures 2 to 4 are in the world only while their task is current. A good picture completes the
  task ([interactables.md](interactables.md) 5a).
- A hint about the gondolas (1340) comes 180 or 300 s into a walk, then every 120 s.
- **Failures** (the job's module, v_macro 59). The first row restarts at the checkpoint (script 2231), the others count as
  a failed job:

  | When | Message |
  |---|---|
  | Octavio is alarmed (event 18), or Sly enters trigger 140753 at (4890, 10716, 238) or 140761 at (10383, −2457, 238), both about 200 around him | 1315, he saw you |
  | he hears something (event 22) and there is a clear line between Sly and him, both measured 100 above their feet | 1322, be quieter |
  | he is beaten (event 16) | 1319, do not attack him |
  | Sly leaves trigger 139556, which **rides on Octavio**: half size 7,500 × 7,133 × 2,000 | 1321, he got too far away |

- The marker 139557 rides 350 above him.

### 16.3 `m1_gauntlet` 2283, "Into the Depths", Sly with Bentley, worlds 3 and 6

| Task | What the player does | Becomes current by | Completed by |
|---|---|---|---|
| 2284 | briefing | waypoint 140788 at (7912, 3361, 1151) | script 2285 |
| 2286 | goes to the entrance | trigger 140789 at (11398, 8091, 360), half size 380 × 380 × 298 | script 2287, exit 2049 to 139698 in world 6 |
| 1810 | arrives; two dog guards | at once | script 2288 |
| 2289 | first double door | trigger 140793 | script 2290 (test 2291) |
| 2293 | second double door | trigger 140795 | script 2294 (test 2291) |
| 2295 | goes on | — | trigger 140796 at (8764, −6701, 348), half size 392 × 445 × 392 |
| 2296 | — | at once | script 2297 |
| 2299 | lines (2300) | trigger 140797 at (3780, −5827, 423), half size 575 × 418 × 440 | becoming current (1405) |
| 2301 | **presses the button** in 140799 at (3278, −5594, 200); guard 140798 stands next to it | — | the use point itself |
| 2302 | Bentley blows up door 140800 | at once | the door broken by his bomb |
| 2304 | sees Octavio 139740 in the tunnel (2310); checkpoint 140801 | at once | script 2305 |
| 2306 | first lasers | trigger 140802 at (2092, −4124, 815) | script 2307, which removes the laser 139736 |
| 2308 | **presses the button** in 140809 at (2707, −1666, 633) for the sliding doors 140803 and 140804 | — | the use point itself |
| 2312 | Bentley blows up door 140808 | at once | the door broken by his bomb |
| 2314 | second lasers | trigger 140810 | 4.1a |
| 2318 | third double door | trigger 140813 | script 2319 (test 2291) |
| 2320 | reaches the computer; checkpoint 140814 | trigger 140815 at (−2170, 1829, 849), half size 1589 × 435 × 760 | script 2321 |
| 2322 | protects Bentley while he hacks | at once | script 2323 |
| 2327 | closing talk | at once | script 2328; the job ends |

- **Bentley** is a computer-controlled partner in world 6: the job sets his options 951 and 858 on and 428 off, and puts
  them back when it ends.
- **Double doors:** leaving the trigger starts script 2292. If the test has not succeeded, the task stops being current,
  and entering again starts it anew.
- **2308's hint** (2309) comes after 5 s inside trigger 139739.
- **2322, the hack:**
  - Generator 139785 brings **one guard at a time**, with at most three alive. The first comes after 1 s, the next
    15 s later, or 0 to 1 s after all are beaten. (Correction: an earlier version said a group.)
  - Guards from placement 145216 go for Bentley. They go for Sly only while he is within 800 of them and within 500 of
    their line to Bentley. Those from 145213 pursue in the ordinary way.
  - Bentley's health is shown on bar 139786. If he is pushed out of trigger 140818 he walks back (2325).
  - The clock is 30 + 15 + 10 + 5 = **60 s**. Then the script waits until trigger 139787 has no guard in it and neither
    Sly nor Bentley is down (938 = 2).

## 17. The end of the game and what opens after it (added 2026-12-23)

Sources: the scripts of world 39, the 101 challenge records of world 0, their script modules [D]; the executable's
routines from `0x002830D0` to `0x00285450` and the menu's from `0x0017AB08` [X]. Not checked in play.

### 17.1 The ending

1. Task 4560 ends (13.9). Task 1824 is current at once and starts script 4564: slow motion at half speed for 1.5 s,
   then the talk between Carmelita and Sly, then Bentley arrives and finds Sly's cane. It has no choice and no way
   to fail; it cannot be lost because nobody has control [D].
2. The script marks 1824 as done. That is the last task of job 4544, so `m6_boss` is complete and saved as such.
3. Task 4568 `t6_complete` is the only successor. It belongs to no job and nothing completes it: an end marker [D].
4. The job's exit 4245 fires: movie `0x14D` (163 s), then `0x12F` (128 s), then world 0, the episode menu. The
   second
   movie is on the menu's list of extra movies as well (17.4). It is the credits, or has them in it [I: it is the
   last thing shown].
5. There is **no epilogue to play** and no separate "finished" flag. "The story is complete" means that every job
   of episode 8 has `is_complete` (level-flow.md 3a).

### 17.2 What the save holds then

- All 55 listed jobs that lead here are complete, coins, items, `episodeBest` 8, and the play time per episode.
- The forced checkpoint still names the start of the last job (task 1848, world 39): nothing clears it at the end.
  So
  choosing episode 8 again would start the boss again [I from level-flow.md 3; not tried].
- Every finished job can be replayed, in any order, and that needs nothing more than the job's own `is_complete`.
  **None of this waits for the end of the story**: each entry below opens as soon as its own condition is met.

### 17.3 Challenges, replays, two-player games (class 170)

World 0 has 101 records. Each episode's worlds carry their own. Option **1429** gives the kind:

| Kind | Records | What it is |
|---:|---:|---|
| 0 (option absent) | 44 | a Master Thief challenge: part of a job under a harder rule |
| 1 | 53 | the replay of a whole job |
| 2 | 4 | a two-player game |

| Option | Meaning |
|---:|---|
| 1428 | the job it belongs to |
| 1430, 1431 | title and description (string IDs) |
| 1432, 1433 | the task it starts at, and the world |
| 1434, 1435 | the task that ends it, and the state that counts: 2 done (the default), 4 current. Without 1434 the job's end counts |
| 1436 | who is played, one bit each: 1 Sly, 2 Bentley, 4 Murray, 8 the Guru, 32 Penelope, 64 Carmelita; 255 the whole gang [I from who plays in those jobs] |
| 1437 | the message when too few were counted |
| 1438 | it can be played in 3-D: Square in the menu starts it that way |
| 1439 | the value it starts with |
| 1443 | lives, 1 if absent |
| 1444, 1445 | an object, and the factor for its health |
| 1446 | the score is shown without a clock or a count |
| 1447 | moves the display up or down, in screen units |
| 1448 | time limit in seconds |
| 1449 | how many are needed |
| 1451 | rule: (event, action, value, message). 1452 and 1453 are the same with an object or a class that the event must come from |
| 1454 | the save variable that opens it |
| 1456, 1457 | its own `high_score` and `is_complete` |

**When it is open** [X] [D]: if it was completed once, or the variable of 1454 is not 0, or there is none.

- A replay or a challenge opens with **its job's** `is_complete`. Exceptions: 2524 with task `t2_chalktalk_2`, 3345
  with `t4_chalktalk_1`, 3815 with `t5_chalktalk_2`, and the **five treasure hunts** all with
  `t5_treasure_complete`, that is, in the middle of episode 7.
- Two players: 2024 (cops and robbers) and 2025 (hacking) have no condition and are open from the start. 2026
  (biplane
  duel) opens when task 3322 has any state but 0, which is when episode 5 has begun, 2027 (ship duel) likewise with
  4208 and episode 7. For these the variable may be set in **any of the three saved games**.

**The running challenge** [X]. It holds one value v from 0 to 1, a rate, lives, and a state.

- **With a time limit T:** v starts at 1 and falls by 1/T per second. The time shown is the time used, (1 − v) × T.
- **With a number N:** v starts at 0; each one counted adds 0.001. The goal is N/1000. Counting goes on past N.
- The clock stands still while the game is paused or changing worlds.

| Action | What it does with its value x |
|---:|---|
| 0 | v = x |
| 1 | rate = x per second |
| 2 | v rises by x × the factor of action 3 |
| 3 | sets that factor, 1 at the start |
| 4, 5 | v = x seconds; v rises by x seconds |
| 6, 7 | v = x counted; v rises by x counted |
| 8 | lives = x |
| 9 | one life less; at 0 it fails with the rule's message |
| 10 | fails at once with the rule's message |
| 11, 12 | ends it now and judges it |

| Event | Raised when |
|---:|---|
| 44 | it starts |
| 45, 46 | v reaches 0; reaches 1 |
| 47, 48 | v reaches the goal; falls below it |
| 49, 50 | v passes the best score; falls below it |
| 51 | a life is lost |
| 52, 53 | failed; too few counted |
| 54, 55, 56 | completed; two-player game over; completed with a new best |
| 57 | cleared away |

The rules used on the disc: time over → fail (message 5700); player beaten (12) → fail (5689, or 5688 with the
halved
health), except in the three endless ones (2524, 3815, 4223), where it ends the run and the count decides; player
hit
(11) → fail (5702); coin (14) or guard beaten (16) → one more.

**How it is judged** [X], when the end task gets the state of 1435, or by action 11 or 12:

1. no lives left → failed;
2. a number was asked for and v is below the goal → failed, with the message of 1437;
3. v is above the saved best → completed with a **new best**, which is saved. So the best time is the most time
   left;
4. otherwise completed.

Completed sets the record's own `is_complete`. Failed or not, the result screen offers Square to replay and
Triangle to
go back.

**No help.** In kinds 0 and 2 the adaptive difficulty value is always 0 (saving.md 3). A replay (kind 1) uses it.

**Progress is set aside while one runs** [X]. The whole progress is copied away. In the running copy the job, task
and
challenge results (`is_complete`, `state`, the counts, times and difficulty values) are cleared; everything else
stays, so **the player keeps the items he owns**. In a two-player game all 67 items are taken away for its duration.
Afterwards the copy comes back and only these are carried over from the run: the coins, the counts of sunk and
captured ships, the hacking high score, the sound, screen and controller settings, and this record's own
`high_score`
and `is_complete`. Then the world it was started from is loaded at point 424.

**A build can do the same with one rule:** play on a throw-away copy of the save, and copy those few values back.

#### The 44 challenges [D]

"State" is the state of the end task that counts. Whatever fails the job in the ordinary way fails the challenge too [X].

| Record | Title | Who | From task to task | Rule |
|---|---|---|---|---|
| 2028 `w1_run_gauntlet` | Tower Scramble | Sly | 2206 to 2208 (state 4) | within **40 s** |
| 2029 `w1_run_chase` | Coin Chase | Sly | 2214 to 2221 (state 4) | **20** coins |
| 2030 `w1_ball_timed` | Air Time | Murray | 2171 to 2184 (state 2) | within **270 s**; time is counted per reservoir, see below |
| 2031 `w1_canal_chase_health` | Canal Chase - Expert Course | Sly | 1804 to 2347 (state 4) | object 2003 starts with **half** its health |
| 2032 `w1_heist_bombing` | Speed Bombing | Bentley | 2442 to 2452 (state 4) | within **55 s** |
| 2033 `w1_heist_canal` | Octavio Canal Challenge | Sly | 2477 to 2486 (state 4) | within **90 s** |
| 2034 `w1_heist_boss` | Octavio's Last Stand | Murray | 2488 to 1819 (state 4) | within **270 s** |
| 2035 `w1_map` | Venice Treasure Hunt | Sly | 2512 to 2514 (state 4) | dig up the treasure, no limit |
| 2516 `w2_recon_gauntlet` | Rock Run | Sly | 2578 to 2591 (state 4) | within **120 s** |
| 2517 `w2_cave_a_enter` | Cave Sprint | Sly | 2815 to 2820 (state 4) | within **60 s**; any hit fails it |
| 2518 `w2_cave_b_escape` | Cave Mayhem | Sly | 2835 to 2838 (state 4) | **12** guards beaten |
| 2519 `w2_dumptruck_tower` | Scaling the Drill | Sly | 2715 to 2717 (state 2) | within **30 s** |
| 2520 `w2_claw_section2` | Quick Claw | Sly | 2641 to 2648 (state 4) | a score, see below |
| 2521 `w2_bar_brawl_timed` | Pressure Brawl | the gang | 2754 to 2756 (state 2) | within **180 s**; each hit on the player costs 5 s |
| 2522 `w2_feed_croc_brawl` | Croc and Coins | Murray | 2786 to 2790 (state 2) | **100** coins |
| 2523 `w2_heist_c` | Carmelita Climb | Sly | 2910 to 2922 (state 4) | within **45 s** |
| 2524 `w2_shaman_guards` | Guard Swappin' | the Guru | 2840 to 2840 (state 2) | **5** guards ridden; different guards in turn, without touching the ground |
| 2526 `w2_map` | Outback Treasure Hunt | Sly | 2930 to 2932 (state 4) | dig up the treasure, no limit |
| 2934 `w3_roster_ascension` | Castle Quick Climb | Sly | 2998 to 2999 (state 4) | within **70 s** |
| 2935 `w3_hangar_defense_brawl` | Muggshot Goon Attack | Murray | 3104 to 3112 (state 4) | **30** guards beaten |
| 2936 `w3_hangar_defense_security` | Security Breach | Bentley | 3122 to 3127 (state 4) | object 3124 starts with **half** its health |
| 2937 `w3_hangar_defense_chopper` | Defend the Hangar | Penelope | 3129 to 3135 (state 4) | object 93688 starts with **half** its health |
| 2938 `w3_semifinals_spree` | Precision Air Duel | Sly | 1807 to 3152 (state 4) | **12** planes; planes with three wings; any other plane costs one of 3 lives |
| 2939 `w3_wolf_ride` | Wolf Rampage | the Guru | 3212 to 3221 (state 4) | object 94488 starts with **half** its health |
| 2940 `w3_muggshot_spree` | One Woman Army | Carmelita | 1808 to 3248 (state 4) | **15** guards beaten |
| 2941 `w3_heist_boss` | Going Out On A Wing | Sly | 3303 to 1821 (state 4) | within **210 s** |
| 2942 `w3_map` | Holland Treasure Hunt | Sly | 3342 to 3344 (state 4) | dig up the treasure, no limit |
| 3345 `w4_murray_bounce_timed` | Big Air in China | Murray | 3444 to 3448 (state 4) | within **120 s**; any hit fails it |
| 3346 `w4_van_turret` | Sharpshooter | Murray | 3528 to 3532 (state 4) | object 26 starts with **half** its health |
| 3347 `w4_stealing_thiefnet_treetop` | Treetop Tangle | Sly | 1809 to 3614 (state 2) | object 24 starts with **half** its health |
| 3348 `w4_stealing_thiefnet_ground` | Tsao Showdown | Sly | 3617 to 3620 (state 2) | object 24 starts with **half** its health |
| 3349 `w4_map` | China Treasure Hunt | Sly | 3807 to 3809 (state 4) | dig up the treasure, no limit |
| 3810 `w5_recon_patch` | Patch Grab | Sly | 3856 to 3858 (state 4) | within **40 s** |
| 3811 `w5_recon_peg_leg` | Stealth Challenge | Sly | 3865 to 3867 (state 2) | within **120 s**; being seen fails it (message 5690) |
| 3812 `w5_jollyboat_armor` | Boat Bash | Murray | 4051 to 4060 (state 4) | within **140 s** |
| 3813 `w5_heist_ascension` | (none) | Sly | 4169 to 4172 (state 4) | within **60 s** |
| 3814 `w5_heist_sword_fight` | Sword Skills | Penelope | 4186 to 4205 (state 4) | any hit fails it |
| 3815 `w5_boat_hunt` | Last Ship Sailing | Sly | 4220 to 4221 (state 4) | **5** ships; no health to pick up |
| 3816 `w5_map` | Pirate Treasure Hunt | Sly | 4035 to 4037 (state 4) | dig up the treasure, no limit |
| 4222 `w6_freesly_battle` | Beauty versus the Beast | Carmelita | 1841 to 4367 (state 4) | within **100 s** |
| 4223 `w6_car_battle` | Road Rage | Penelope | 4429 to 4429 (state 2) | **16** cars |
| 4224 `w6_biplane_boss` | Dr. M Dogfight | Sly | 4463 to 4469 (state 4) | within **120 s** |
| 4225 `w6_gauntlet_timed` | Ultimate Gauntlet | Sly | 4480 to 4504 (state 4) | within **900 s** |
| 4226 `w6_boss_timed` | Battle Against Time | Sly | 1848 to 4550 (state 2) | within **180 s** |

- **2030.** Each of the six reservoirs has its own clock of 45 s (a sixth of 270). When one is destroyed the clock
  is full
  again. The time that counts is the sum of the six.
- **2520.** The score starts full. After each part of the job it is set to what is left of the measure that the claw
  job keeps for Murray's safety (properties 2503 and 2510). The mapping was not read in detail.
- **2524.** The same guard twice in a row counts once. Once Sly has jumped off a guard, landing on the ground ends
  the run. A guard he has left is killed.
- **3813** has no title and no description, and **3814** (the sword fight) is not counted in 17.4. In 3814 LeFwee
  uses both swings from the first stage on. Whether the menu shows these two was not read.

### 17.4 Percentages and extra movies [X]

- **An episode's percentage** = 100 × (its jobs and challenges that are complete) / (all of them), rounded down, but
  1 to 99 as long as at least one and not all are complete. Counted are 1, 2, 9, 9, 9, 9, 8 and 8 jobs in episodes 1
  to 8, and 0, 0, 8, 10, 9, 5, 5 and 5 challenges: 55 jobs and **42** challenges. The optional purchase and treasure
  jobs, the replays and the two-player games don't count.
- **The game's percentage** weighs the episodes with 10, 0, 115, 103, 157, 175, 170 and 140, again held to 1 to 99
  until
  everything is complete. The training episode counts nothing.
- **Extra movies** in the menu, by their place in the movie table (movies.md 2):

  | Movie | Length | Opens |
  |---|---:|---|
  | 0, `0x14F` | 181 s | always |
  | 1, `0x150` | 104 s | **35 %** of the 42 challenges |
  | 2, `0x151` | 746 s | **70 %** of them |
  | 3, `0x130` | 143 s | the game's percentage at **100** |
  | 4, `0x12F` | 128 s | all jobs of episode 8 complete |

- Nothing else opens: no item, outfit or level depends on the challenges or on the end of the story in the routines
  read here. A switch at `0x003448E0`, off by default,
  opens every entry [X] (what sets it was not looked for).

### 17.5 Not determined

- What movies 0 to 3 show, and whether `0x12F` is the credits: their pictures were not looked at.
- Whether choosing episode 8 after the end really starts the boss.
- The exact score of 2520, and whether the menu shows 3813 and 3814.

## 18. The buttons, from the game's own hints (added 2026-12-23) [D]

String 2 defines the symbols in the hints: `&2L&` is **L1**, `&2l&` is **L2**, `&2R&` is **R1**, `&2r&` is **R2**
(capital letter = the upper button). Every shoulder button named in this file was compared with this list. Where a
hint and a job's text differ, the hint is right.

| Who or what | Buttons | Hints |
|---|---|---|
| Sly, Bentley, Murray: run | hold R1 | 949, 978, 983, 1643 |
| paraglider | R1 in the air | 293, 2509 |
| photo, sleep dart (in the binoculars) | R1 | 720, 1007, 5342 |
| gadgets | on L1, L2 and R2, as assigned; L1 is what the jobs' hints name for the pole, the ball and the hat | 64, 310, 708, 1029 |
| the Guru: hide; take over a guard | hold L1; circle | 668, 2241 |
| Carmelita | R1 fires, square kicks, circle jumps high, triangle strafes | 1672 |
| Carmelita, two players | R1 fires, L1 uses a power-up | 5595 |
| Murray's truck | cross forward, square back, R1 flips | 2006 |
| the helicopter of `m3_hangar_defense` | R1 gives the boost | 2470, 2478 |
| the helicopter of `m4_van` | cross attaches the cable, R1 boosts; against the guards cross grabs, R1 throws | 3343, 3321 |
| the toy car of `m4_recon` | cross forward, square back, R1 fires | 3214 |
| the biplane | R1 fires, cross and square change speed, circle rolls | 669 |
| the biplane's missiles | hold L1, let go | 4351, 4353 |
| biplanes, two players | R1 fires, L1 uses a power-up | 5629 |
| gun turrets | R1 fires, right stick zooms | 3145, 3386 |
| the Panda King | hold L1 to load, let go | 3502, 3515, 4205 |
| Dimitri swimming | triangle, circle, cross, square move him up, right, down, left; R1 fires; hold L1 for the power stroke | 3667, 3692, 4464, 4483 |
| Sly's ship | hold L2 to turn left, R2 to turn right | 4333, 4343 |
| ship's and jolly boat's cannon | hold R1 for more range, let go | 3876, 3878 |
| Crusher | a stick for each tentacle, L1 and R1 whack | 3725, 3798 |
| Penelope's car | L2 and R2 punch | 4452 to 4457 |
