---
id: sly2-behaviour-prologue
title: Sly 2 prologue (Cairo museum) - the job, task by task
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; row 0 walked 2026-12-22: job 1671 and tasks 1582
      to 1713 with their script modules in `jb_intro_macro`, the sequences they start, and the volumes named below
      (packages `jb_intro_rig`, `jb_intro_rooftops`, `jb_getaway_van`, `jb_elevator_power_switch`)
    used_for: every task, object, position, number and completion route below, unless marked otherwise [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp, spliceglue.cpp
    used_for: what the task events and script methods mean; marked [R]
reviewed_by: pending
date: 2026-12-22
---

# Sly 2 prologue (Cairo museum)

Tags as in [missions.md](missions.md). **Unless a line says otherwise it is [D].** The shared conventions are those of
[episode-3.md](episode-3.md) 1. The player is always Sly; the world is row 0. Not checked in play.

**The scripts and sequences were compared with this file a second time**, and so were the pairs "object ID (position)", which a program compared with the records.
The route of task 1696 and the van chase were worked out earlier in [missions.md](missions.md) 4.1; they agree with
this reading.

## 1. The job `m0_intro` (1671): Cairo Museum Break-in

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 1583 `t0_security_shutdown` | climbs to the security station; its switch, spot 80398, r 20, on 150360 | sequence 1674 |
| 1679 `t0_wire_work` | goes to the ropes: volume 150221 (11785, −993, 1381) | sequence 1640, on a replay at once |
| 1680 `t0_murray_help` | runs the ropes to Murray: volume 150462 (18657, −1029, 1777) starts sequence 1682 | the end of 1682 |
| 1684 `t0_clockwerk_room` | gets into the exhibit: volume 150595 (13365, 5703, 1700) | sequence 1685 |
| 1689 `t0_chase_hallway_start` | – (option 1272) | sequence 1690 |
| 1696 `t0_chase_hallway_complete` | runs down the hallway from Carmelita: volume 150620 (−7861, 15682, 2235) | sequence 1697 |
| 1699 `t0_rooftop_start` | – ; volume 150001 (−12993, 15475, 1483), where 1697 leaves him | sequence 1700 |
| 1703 `t0_cop_car_chase2` | runs over the roofs: volume 150778 (−13852, 14893, 1554) | sequence 1704, after the van's first leg |
| 1705 `t0_cop_car_chase3` | volume 150726 (−18084, 10749, 1596) | sequence 1706, the same way |
| 1707 `t0_cop_car_chase4` | volume 150695 (−22148, 6983, 1512) | sequence 1708, the same way |
| 1709 `t0_van_rescue_attempt` | volume 150660 (−26225, 4238, 1412) | the van arriving in volume 150658 (−26554, 3324, 24) |
| 1711 `t0_van_escape` | jumps into the van: volume 118395 in it, Sly only | leaving through exit 150652 (−27331, −49, 124), which sets it to 3 (option 788) after sequence 1712 |

- **Before the job:** 1664, 1668 and 1582 `t0_attract_mode` belong to the title demonstration. A new game starts at 1583
  ([level-flow.md](level-flow.md) 4).
- **Checkpoints** (option 1274): 1583 at 150524 (5592, −4843, 496); 1689 at 150528 (10806, 7527, 2137); 1699 at 150526 (−12941, 15495, 1290).
  No other task has one, so a death anywhere before the hallway goes back to the foyer.
- **A death on the ropes undoes the security station.** The restart sets the checkpoint task 1583 to available and makes it current [R]. The
  tasks after it (1679, 1680) then lose what they need and go back to 0 [R]. The world is loaded again, so the switch and the grids are
  back too: the player does 1583 again, with hint 712 instead of the talk, then 1679 (hint 711, done at once) and 1680.
  Deaths in the hallway and on the roofs go back to 1689 and 1699 in the same way.
- **Failure:** the job handles only event 16, Sly's death: it restarts. No detection rule, no fail screen, no exit rule and
  no abandon icon.

### 1.1 The security station (1583 and sequence 1674)

1. Volume 150310 (4600, −937, 1261) starts sequence 1674, which waits until the switch has been used (sequence 1675).
2. Bentley, in the basement, then rewires in three rounds. It is a scene: the player gives no input. (The command 646 between
   the parts compares a story value that is always 0 with 4, so it never jumps; [sequence-commands.md](sequence-commands.md).)
3. The two laser grids 33472 (5083, −1, 1242) and 26782 (5083, 581, 1242) are then opened. Volume 150308 (5168, −644, 1205) ends the scene when Sly is in it.
4. On the way out, volume 150312 (5106, 438, 1247) shows Bentley and volume 150314 (5106, 1000, 1247) hides him again.

- On a replay the opening talk 1633 is replaced by hint 712, "Find the elevator."

### 1.2 With Murray (sequence 1682)

The whole sequence is one task.

1. Volume 150458 (18836, −241, 1669): Murray appears when Sly gets there.
2. Murray lands, through volume 150460 (18773, 205, 2682). If Sly stands in volume 150438 (18778, 191, 1817) then, he is moved to (18851, −253, 1451).
   The talk begins once Sly stands on the ground and is in 150438 (±550, ±550, ±400).
3. Murray pries up barrier 150480 by himself. It goes on when Sly is in volume 150464 (17619, 1434, 1570).
4. Murray throws a thing out of the way and says he can't use the rope; hint 711, "Jump + Circle to run along ropes."

### 1.3 The chases

- **Carmelita** (12710) follows a list of points in both chases (hallway 1693, 33 points; rooftops 1702, 26 points) and shoots at Sly on
  the way. She calls one of five lines, 6 to 10 s apart, while he is moving faster than 175.
- **Hallway.** Volume 150498 (7680, 7899, 2360): Murray joins and runs with Sly. Volume 150633 (1435, 9370, 1865): Bentley joins. In 150620 both
  leave him; he jumps through the window 146102 (−11817, 15672, 1731).
- **Rooftops.** Sly runs ahead of the van. Each volume above starts the van's next leg, so **the van never leaves him behind**, and the
  task is done when its first clip ends. The clips and lengths are in missions.md 4.1. Six police cars drive the
  streets on clips of their own.
- The van opens its door on arrival; two barriers, 150648 and 150650, for Sly only, are taken away in 1710 and 1712.
- When Sly is in, sequence 1712 closes the door, stops Carmelita and drives off.

**What can hold it up:** only three places the player must go to (150458, 150438, 150464) and standing on the ground once. The rest is timed
or done by Murray: his fall is a 2 s clip that carries him through 150460. A build in which that clip does not move him through the volume,
or in which he cannot finish lifting 150480, would hang there. A wait that is over does not come back.

- Sequence 1697 has a branch that would end the whole job after the hallway. It tests an operation that always gives 0 in the
  retail game ([scripts.md](scripts.md), operation 104), so it is never taken.

## 2. Open questions

- None left from the disc. The order of events after a death [R] needs checking in play.
