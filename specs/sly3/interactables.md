---
id: sly3-behaviour-interactables
title: Sly 3 breakables, barriers, water, use points and trigger shapes - differences from Sly 2
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 USA (SCUS-97464), all 39 worlds walked; executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338
    used_for: records of the interactable classes (every depth) and their option values; the search for a jump target at the
      addresses given in section 5b, and climbing, ropes, posts and crawling in 5c [X]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly3-Release/breakable.cpp, barrier.cpp, water.cpp, interact.cpp, climb.cpp, jt.cpp, trigger.cpp, hide.cpp and game/gen (class and option correspondence tables)
    used_for: >-
      the Sly 2 to Sly 3 correspondence of classes and options (rows the reference scores 80 or more), and the
      statement that Sly 3 runs Sly 2's behaviour for these classes; marked [R]
reviewed_by: pending
date: 2026-11-18
---

# Sly 3 interactables

Read [../sly2/interactables.md](../sly2/interactables.md) first; behaviour carries over [R]. Contact triggers and
bouncers (Sly 2's pads) are in [alarms-sensors.md](alarms-sensors.md). Tags as in [guards.md](guards.md).

## 1. Classes [D]

| Sly 3 class | Sly 2 class | Role | Records (top + nested), worlds |
|---:|---:|---|---|
| 111 | 98 | reactive props and breakables (`crate_small`, `barrel`, …) | 375 + 40, 36 |
| 97 | 86 | barriers (block listed classes) | 153 + 295, 38 |
| 101 | 89 | water | 36 + 3, 17 |
| 21 | 24 | trigger shapes | 348 + 184, 34 |
| 22 | 25 | trigger shapes (second kind) | none on the disc |
| 33 | 35 | use points (interact here) | 48 + 38, 26 |
| 34 | 36 | carry-use points | 142 nested, 34 |
| 35 | 37 | treasure stands | 3 + 6, 5 |
| 25 | 27 | crawl hooks and hiding spots (`o_minecart_hide`, `hide_table`, `c_crawl_tree`) | 16 + 87, 18 |
| 37 | 39 [R] | moving set pieces with an attach point (`c_dragon_giant`, `c_rail_arch`, `o_cave_active_grinder`) [D for the groups] | 42 + 104, 22 |
| 38 | 40 [R] | hooks (`wall_hook`, `hook`, also on `npc_doctor_m`) | 3 + 39, 20 |

Sly 2's class 38 counterpart (Sly 3 class 36) does not occur on the disc [D].

## 2. Reactive props and breakables (class 111)

| Option | Uses | Worlds | Commonest values | Sly 2 option [R] |
|---:|---:|---:|---|---:|
| 1132 | 625 | 36 | 4748 ×363; 33402 ×45; 18119 ×20 | 1034 |
| 1128 | 595 | 36 | list (-1) ×569; list (1766) ×8; list (49748) ×4 | 1030 |
| 1140 | 364 | 36 | list (-1) ×253; list (18972) ×11; list (30549) ×7 | 1042 |
| 53 | 354 | 35 | list (33620350, 2) ×195; list (67108863, 0) ×64; list (33554814, 2) ×20 | 53 |
| 13 | 324 | 36 | 4000 ×167; 5000 ×49; 6000 ×30 | 13 |
| 1141 | 301 | 32 | list (17341) ×41; list (17318) ×35; list (27515) ×11 | 1043 |
| 1125 | 171 | 30 | list (0, 0) ×58; list (58, 1) ×48; list (0, 1) ×17 | 1025 |
| 1135 | 165 | 31 | list (-1) ×162; list (11) ×3 | 1037 |
| 1142 | 158 | 29 | list (24483) ×21; list (18115) ×19; list (30541) ×8 | 1044 |
| 1138 | 144 | 32 | list (17318) ×36; list (30543) ×8; list (18818) ×7 | 1040 |
| 1137 | 82 | 16 | 94731 ×5; 33030 ×4; 44545 ×4 | 1039 |
| 1139 | 65 | 22 | list (18115) ×23; list (30541) ×8; list (153857) ×3 | 1041 |
| 1130 | 64 | 25 | list (-1) ×54; list (2) ×4; list (3) ×3 | — |
| 50 | 57 | 22 | 85 ×49; 50 ×8 | 50 |
| 1131 | 55 | 22 | 19308 ×21; 18809 ×16; 18811 ×7 | 1033 |
| 49 | 49 | 20 | object/id ×49 | 49 |
| 1134 | 32 | 15 | list (9) ×32 | 1036 |
| 8 | 29 | 12 | list (2147, -1) ×4; list (2494, -1) ×3; list (2618, 122231) ×2 | 8 |
| 1136 | 28 | 10 | 14581 ×11; -1 ×8; 50139 ×4 | 1038 |
| 63 | 24 | 17 | 2 ×24 | — |
| 1133 | 21 | 13 | list (0) ×21 | 1035 |
| 27 | 17 | 13 | list () ×17 | 26 |
| 3 | 12 | 4 | list (2249, 0) ×7; list (2619, 0) ×2; list (2515, 1) ×1 | 3 |
| 1129 | 9 | 5 | list () ×9 | 1031 |

1128 to 1143 are Sly 2's 1030 to 1045: the event list, hit reactions, pieces and rewards of Sly 2 section 3 [R];
13 is the activation radius (4,000 on 167, 5,000 on 49) [D].

### 2.1 Stages, hits and breaking (class 111) [X]

This corrects the [R] reading above for the options checked here.

- **Stages.** Each **1128** starts a new stage, a 16-byte entry in the list at +0x144 (count +0x140, at most 32;
  `0x001E5B00`). The entry holds:
  - the stage's **key**, the 1128 argument: a name used by script method 248, or −1;
  - a **hit count** (default 1; **1130** sets it for the stage being built, `0x001E5BC8`);
  - the stage's items: the options that follow, up to the next 1128 (1131, 1132, 1136, 1137 and others,
    `0x001E5F60`).

  The current stage index is +0x13C (0 after loading). Script ID **248** (stream 1146, `0x001E50B0`) jumps to the
  stage named by its key, or to the first stage with 1754 or the last with 1755. The items of the stages passed
  through are played on the way.
- **Which hits count.** A hit message (handler `0x001E4EE8`) carries the sender, the contact flags and a kind. It
  is accepted (`0x001E4FC8`) only when all of these hold:
  - the prop is not broken yet;
  - the flags have **bit 2**. The flags are the OR of the receiver's option-53 bytes for the contact's kind bits,
    as in Sly 2 (characters.md of Sly 2, "Contact bytes"). **The bytes don't start at zero:** the class's init
    (`0x001E4C68`) sets every kind to **2** (a hit), then kinds `0x80001` (bits 0 and 19) to 0, and the option-53
    records are applied on top. So a prop with no option 53 (1,706 of 5,216 on the disc [D]) accepts every kind but
    those two (Sly 2's class 98 does the same with 8). Added 2026-12-22;
  - either the class list (**1125**, (class, flag) pairs at +0x130 / +0x134) is empty, or the sender is not the prop
    itself and passes the class test for a listed class ([object-stream.md](object-stream.md) 3.1). A listed 0
    matches any sender; (0, 0) is the commonest 1125 record [D]. Added 2026-12-22.

  Scripts set option 53 through **script ID 127** (Sly 2's is 125): the option map gives 127 for class 111 and for
  every other class with option 53 [D]. Added 2026-12-22.

  1125 also lets bodies of a listed class react on plain contact (`0x001E53D8`).
- **Applying an accepted hit** (`0x001E5070` stores the sender at +0x14C and the kind at +0x150, then
  `0x001E5508` runs):
  1. The hit is classified into script ID 1110 (+0x148):
     - 14 when the sender is player 0's object;
     - 8 for kinds `0x100`, `0x10000` or `0x20000`, a class-59 sender, or a class-89 body fired by the player;
     - otherwise 0.
  2. **Script event 19** is raised on the prop. **If its handler sets 1110 to an odd value, the hit is dropped.**
  3. The transition items are played (`0x001E57A0`), plus a hit effect unless the sender is a guard (58).
  4. **The stage's hit counter** (+0x138) goes up. When it reaches the stage's count, the stage advances and the
     counter resets. A stage with a count of 0 or less never advances.
  5. **Moving past the last stage breaks the prop.** **Script event 5** is raised on it, and **task event 13** is
     broadcast. A broken prop accepts no more hits.
- **Example: `v_tar_pipe` (v_gauntlet, template 145604)** [D]:
  - three 1128 stages (keys 16470, −1, −1), none with 1130, so **three accepted hits** break it;
  - no 1125;
  - option 53 = **(0x3FFFFFF, 0)** (which clears the default bytes) then **(256, 2)**: only contacts of kind
    **`0x100`** (thrown and fired objects, Sly 2's meaning [R]) get bit 2.

  So melee attacks do not count. Each hit moves the pipe through its damage stages, and the third breaks it.
  m1_heist's six bomb pipes (missions.md, m1_heist) also drop every hit while their task is not available.

## 3. Barriers (class 97)

| Option | Uses | Worlds | Commonest values | Sly 2 option [R] |
|---:|---:|---:|---|---:|
| 512 | 502 | 38 | list (58) ×149; list (50) ×85; list (88) ×59 | 456 |
| 27 | 231 | 38 | list () ×231 | 26 |
| 53 | 84 | 35 | list (67108863, 2) ×34; list (64520193, 0) ×34; list (256, 2) ×8 | 53 |
| 510 | 50 | 18 | list (24) ×16; list (68698) ×8; list (50623) ×5 | — |
| 513 | 48 | 20 | 1 ×33; 0 ×15 | 458 |
| 65 | 10 | 5 | 1 ×10 | 63 |
| 33 | 7 | 6 | 0 ×7 | 33 |
| 39 | 6 | 4 | 1 ×6 | 39 |
| 91 | 6 | 6 | 1 ×6 | — |
| 13 | 4 | 2 | 200000 ×4 | 13 |
| 35 | 4 | 4 | (0,0,-800) ×4 | 35 |
| 82 | 4 | 4 | 100 ×4 | 80 |
| 34 | 3 | 2 | 0 ×3 | 34 |
| 63 | 2 | 2 | 2 ×2 | — |

512 is Sly 2's 456: a class that the barrier stops, one occurrence per class (58 guards on 149, 50, 88, …) [D] [R];
513 (Sly 2 458) a flag; 510 names objects [D].

## 4. Water (class 101)

| Option | Uses | Worlds | Commonest values | Sly 2 option [R] |
|---:|---:|---:|---|---:|
| 930 | 29 | 14 | 21014 ×24; object/id ×1; object/id ×1 | — |
| 932 | 27 | 13 | 21010 ×27 | — |
| 931 | 23 | 12 | 20996 ×22; object/id ×1 | — |
| 929 | 18 | 1 | list (99853, 0000c8430000000000000000) ×1; list (99851, 0000fa430000000000000000) ×1; list (99849, 0000fa430000000000000000) ×1 | — |
| 926 | 5 | 3 | 10 ×4; 2 ×1 | — |
| 925 | 4 | 2 | 8192 ×4 | 877 |
| 935 | 2 | 1 | 51385 ×1; 51384 ×1 | — |
| 13 | 1 | 1 | 5500 ×1 | 13 |
| 27 | 1 | 1 | list () ×1 | 26 |
| 927 | 1 | 1 | 1 ×1 | — |

Sly 3's water options are new numbers (925 is Sly 2's 877 [R]); 929 lists current points (an object and a vector,
18 entries in one world) [D]; 930 to 932 name the splash and spray effects [I]. Behaviour: Sly 2 section 7 [R].

**Falling into water** [X]:

- Water hits a character that is falling or has fallen into it (`0x001C40E0`). Kind, amount and one more flag come
  from the water: options **925** (kind), **926** (amount), 927. The class defaults are kind **`0x2000`** and
  amount **10** (`0x00280430`). So a fall costs an ordinary hit, not a life.
- Kinds `0x2000` and `0x4000` give reactions 3 and 5, or 11 and 12 when the health is gone (`0x001C3998`,
  `0x001C3A10`). While he is in one of them, more of the same is ignored for some of the states (`0x001C3EC8`).
- **After the reaction he returns to a safe place** (`0x001C0538`). The game keeps a list of places he stood on safely
  and takes the one with the lowest cost (`0x001C0B70`). The cost is at least 2,000 for a place without floor or
  without head room, at least 1,500 for one with something missing around it, and up to 1,000 for others standing near; the
  largest of these counts.
  - If a jump there takes 1.25 s or less, he jumps. Otherwise he is put there.
  - The entry used is taken off the list.
  - **With an empty list** he is hit again: the same kind, amount 10, until he is beaten.
- **Falling out of the level** works the same way, through **deadly ground**: contact parts of kind **`0x4000`**, amount
  10, on the ground body itself (object 1 of o_quarry, o_cave_a, o_cave_b, o_cave_murray, c_ext, c_flashback, m_vault
  and m_gauntlet) [D], or a water object under the level. In v_canal that is water object 30387 at z = −1000 [D].
  He loses 10 health and returns to a safe place.
- **No lowest height was found** in the character's code. A search of the code for large negative constants gave no
  such test, but not every constant was followed. A port that loses the player below a level without water or
  deadly ground needs its own limit [I]. Command `0x69` puts the player back at the nearest mission waypoint
  (scripts.md 7.3) [I].

## 5. Use points (class 33)

| Option | Uses | Worlds | Commonest values | Sly 2 option [R] |
|---:|---:|---:|---|---:|
| 1163 | 62 | 24 | 50 ×21; 100 ×12; 150 ×11 | 1069 |
| 1164 | 47 | 18 | 2060 ×9; 62463 ×8; 44936 ×6 | 1070 |
| 1170 | 26 | 10 | list (2405, 4) ×1; list (2111, -1) ×1; list (2105, -1) ×1 | 1076 |
| 1178 | 23 | 11 | 1 ×8; 7 ×8; 4 ×3 | — |
| 1168 | 18 | 11 | class 51 ×14; 52 ×2; 53 ×2 | 1074 |
| 1175 | 13 | 7 | 0 ×10; -1 ×3 | — |
| 27 | 12 | 9 | list () ×12 | 26 |
| 1167 | 4 | 4 | 25 ×3; 29 ×1 | 1073 |
| 1162 | 1 | 1 | 24 ×1 | — |

1163 (Sly 2 1069) is the reach (50, 100, 150); 1164 (1070) the script that is started; 1167, 1168 and 1178 say who may
use it; 1170 (1076) is **not** an animation list; see below.

**Reach, and which one answers** (rewritten 2026-12-23) [X: `0x001B61A0`, `0x001B5E18`, `0x001A21B0`, `0x001B67C0`,
`0x001B5170`; constants 250 and 1,000 at `0x00345700`]. The rule is Sly 2's
([../sly2/interactables.md](../sly2/interactables.md) 9, "how near, and which one answers"), with new option numbers.
Every frame the game makes a list for the character being played:

1. **Who is looked at.** The things that this character can use in what he is doing now: use points (33), carry-use points
   (34), loot stands (35), and the other targets of Circle, such as pipes, hooks, spires, crawl spaces and safes. A thing is left out if
   - it is farther away than its own option 13;
   - it is the thing he is using or holding now;
   - **its set of characters doesn't have him** (below);
   - it is a loot stand that is closed (script ID 1200 true).
2. **The distance** is measured in space from the character's own position to the place of the thing. **The height counts
   like the other two directions; there is no height window**, and no test of which way he faces.
3. **The number that is compared.** For classes 33, 34 and 35 it is distance − (reach − 100), where the reach is option
   **1163, or 200** without it. For the other targets it is the plain distance, with small changes of their own.
4. Whatever is above 1,000 is dropped. The best **four** are kept: the higher **priority** first (option **1175**, 1 when
   not set for a use point, −1 for a carry-use point), then the smaller number.
5. Those four are sorted by the number **alone**. **Circle takes the first one it can do something with, up to 250.**

So a use point answers within **1163 + 150**, the edge included: 200 for 50, 250 for 100, 300 for 150, 350 without the option.
Between two points in reach the one with the smaller distance − 1163 answers.

**The set of characters** is a number with one bit each: **1 Sly, 2 Bentley, 4 Murray** [X: `0x001A2008`, `0x001A1FF0`].

| Option | Meaning | On the disc |
|---:|---|---|
| 1167 | an object: adds that character's own bits | 25 on 3, 29 on 1 |
| 1168 | a class: 52 Sly, 53 Murray, 54 Bentley, **51 everyone** | use points: 51 on 14, 52 and 53 on 2 each; carry-use points: 53 on all |
| 1178 | the whole set as a number | 1, 7, 4 and others |

- A use point with none of them is for **everyone** (`0x001A1E58`). A carry-use point starts with Murray.
- Several of them add up, but 1178 and class 51 replace what was there.
- *Correction:* the "3300 to 3500" given for 1168 earlier were these classes, 51 to 53, misread.

**The mark and the prompt.** A target with priority 1 gets the Circle mark; one with 0 or −1 can be used all the same.
Option 1176 is the prompt. Only the first target's prompt is shown, and only within a plain distance of 250. No use point
on the disc has one [D].

*Corrections to earlier versions of this section:* the routine `0x001A21B0` belongs to classes 33, 34 and 35 alike, so
the reach of 1163 does count for a point such as 138208; and the height question is settled. The test `0x001A2198`
is only a script's question "may he use it?" and takes no part in the choice.

- **Use = event 5.** The use routine raises script event 5 on the point (step 4 of the list below), and the point's
  module handles it.
- Command `0x12` runs the same use routine without any of these tests.

**Use point 138208 (v_interpol)** [D] [X]:

- It names module 0 of its group `v_interpol_recon`. On event 5 that module calls method 247 of object **138191**
  with **the user** (script ID 555 of the point: stream option 1162, the field +0x11C that the use routine fills).
- 138191 is the **cell lock**: class 79,
  group `v_cell_lock`, placed by placement 138191.
- Class 79's method 247 (stream option 1600, handler `0x0010F9F8` → `0x001CAF30`) **starts the lock minigame**. It
  stores the user at +0x1F0, puts the lock in state 1 (`0x001CAC30`), and gives **player 0's control to the lock**
  (`0x001F4B00(game, 0, lock)`).
- Raising event 5 on the point alone does nothing useful when +0x11C is empty. The user must be stored first,
  which the use routine `0x001A20F8` does.
- In the disc's scene, command script 2113 makes Sly use the point. It runs command `0x12` 138208, which activates
  a class-33 object with the run's character ([scripts.md](scripts.md) 7.3).

**The cell lock (class 79): a tumbler-lock minigame** [X] [D for the v_interpol objects]:

- **Parts** (lookup table `0x00345860`, 9 records bound at post-load by `0x001C8970`):
  - meshes 1866 and 1867 (+0x190, +0x194);
  - state machine 1872 (+0x198), whose instance is kept at +0x1C0;
  - command scripts 1868, 1869, 1870 and 1871 (flag `0x500`) for states 1 to 4 (+0x1A0 to +0x1AC);
  - two more parts, 1873 and 1874 (+0x254, +0x258).
- In v_interpol the scripts live in group `lock_sequences`:
  - 1868 (state 1): plays a camera / animation;
  - 1869 (state 2): quit;
  - 1870 (state 3): starts the solving view, then waits about 5,000 s, i.e. for the rest of the minigame;
  - 1871 (state 4): solved. It sets the character's interaction object to 5929 for 0.5 s, waits 0.4 s, then runs
    command `0x15` −1, a hook on the script itself.
- **Start** (script method 247, `0x001CAF30`, called by use point 138208's module):
  - stores the user at +0x1F0;
  - sets state 1;
  - gives player 0's control to the lock.
- **States** (+0x1B4; the update `0x001C9D70` steps them every frame). On entering a state the lock runs that
  state's script with the user (`0x001CAC30` → `0x00225EE8`), after stopping the previous state's script.

| State | Meaning | Leaves when |
|---:|---|---|
| −1 / 0 | idle | the start method sets 1 |
| 1 | intro | its script ends (`0x00226190`) → 3 |
| 3 | **playing** | quit: if quitting is allowed (+0x1D0, 1 at load) and the controller's button `0x10` is pressed (`0x001A7A80(player, 0, 0x10)`; *Triangle* [I]) → 2. **Solved:** when no tumbler is moving (+0x1C4 = 0), or one has been moving for more than 0.4 s (+0x1D4), and **all three tumblers** (+0x20C, +0x210, +0x214) have values 5 or 6 (`0x001CAFC8`) → 4. Otherwise the tumbler update runs (`0x001C9F00`) |
| 2 | quit | its script ends → control goes back to the user (`0x001F4B00(game, player +0x130, user +0x1F0)`) |
| 4 | **solved** | its script ends → control goes back to the user, as for 2 |
| 5 | done | — |

- Losing control (`0x001CAAC0`) sets state 0 from states below 4, and state 5 from 4 or 5.
- **The dial** (update `0x001CA400`) [X]. One turn is **100 marks** (0.0628 rad each). +0x1C4 is the dial's phase:

  | Phase | Meaning |
  |---:|---|
  | −1 | not being played |
  | 0 | the stick is not fully deflected (magnitude below 1.0): the dial's speed eases to 0 |
  | 1 | the stick is fully deflected: the dial follows it |
  | 2 | resetting |

  - In phase 1 the change of the stick's angle is taken with a dead zone of 0.1 rad, limited to 5 rad/s, and
    smoothed into the dial's speed (record `0x00323820`: 100, 20, 0.25). **Turning the stick round turns the
    dial.** The dial's angle (+0x200) is not wrapped to one turn, so it counts how far the dial has gone each way.
  - In phase 2, after 0.25 s, the dial eases back to exactly 0 (record `0x00323810`: 10, 0, 0.25). The first
    tumbler then takes value 0, the other two −1, and phase 0 follows.
- **The combination is 85, 20, 75 for every lock** (`0x001CAF70`, called at load). The only other caller is an
  option that no record on the disc uses [D].
- **What the player must do** [X]: turn one way to 85, back the other way to 20, then the first way again to 75,
  turning back within 4 marks of each number. The mirror image (starting the other way) is accepted too.
- **Tumbler values** (+0x20C + 4i, one step per frame, `0x001CA078`). A tumbler's gate is its number with a sign:
  the first and third tumblers share one sign, the second has the other, and all three are reversed when the player
  starts the other way. "Up" and "down" are the directions in which the dial's angle grows and falls. A step needs
  the angle to **cross** the limit between two frames.

  | Value | Meaning | Next |
  |---:|---|---|
  | −1 | not reached yet | set by the tumbler before it |
  | 0 | first tumbler, direction not chosen | up past (number − 8) → 3; down past −(number − 8) → 4 |
  | 1 | waiting, will be reached going up | up past (gate − 8) → 3 |
  | 2 | waiting, will be reached going down | down past (gate + 8) → 4 |
  | 3 | near, going up | up past (gate − 4) → **5**, and the next tumbler gets 2 |
  | 4 | near, going down | down past (gate + 4) → **6**, and the next tumbler gets 1 |
  | 5 | **set** | up past (gate + 4), too far → full reset |
  | 6 | **set** | down past (gate − 4), too far → full reset |

  - The "too far" reset applies to the last tumbler, and to any other only while the tumbler two places on is still
    −1. In effect the most recently set number can be overshot, an older one cannot.
  - While the first tumbler is at 3 or 4, turning back through 0 also resets everything (`0x001CA70C`).
- **Solved** when all three are 5 or 6 and either the stick has been let go (phase 0) or 0.4 s have passed since
  the last was set (+0x1D4). Then state 4 starts.
- **Feedback** [X]: the small motor runs at 1 − distance / 8 marks once the current tumbler is at 3 or above.
  Within 8 marks effect 1602 shows; within 4 marks the large motor runs and effect 1603 shows. Sound option 1604
  (470) clicks every 1/25 of a turn, with a fall-off from 1,000 to 6,000.
- **Completion** [D] [X]. This settles the earlier open question of what raises event 5 on the lock:
  1. The solved script 1871 has a module of its own (`lock_sequences` module 1). Its last command, the hook with
     −1, only sets a flag there.
  2. When the script ends, the module calls method 1869 of its owner, object 113853, which undoes the camera. If
     the flag is set it also raises event 5 on 113853. A script that is cut short therefore does not count.
  3. 113853's own module passes event 5 on to its owner, the lock. (113853 is nested in the lock's body at
     `0x0018F568` [D].)
  4. The shared handler broadcasts task event 29 with the lock, and the task's module requests "done" (missions.md
     4.1a).

  No stand-in is needed: raise event 5 on the lock when script 1871 has run to its end.
- **Other parts of `lock_sequences`** [D]: 1870 (playing) starts method 2495 with the user and calls 1869 at its
  end. 113853 has four settings per placed lock: 2496 a script to run, 2497 whether the user is attached to the
  lock, 2498 whether the shared overlay 88053 is used, 2499 whether the user first walks to point 113859.

  | Lock | 2496 | 2497 | 2498 | 2499 |
  |---|---:|---:|---:|---:|
  | v_interpol 138191 | 2114 | — | 1 | 0 |
  | o_cave_a 121003, at (6665, −78, 1176) | — | — | 1 | — |
  | group `h_truck_lock` | 3057 | 1 | 1 | 0 |

  The Outback lock is started by use point 121479 at (6683, −81, 1250).
**Option 1170: a task request when the point is used** [X]. It is a load-time method with two arguments, (task,
state). Its handler (`0x0010C530` → `0x001A20C0`) appends the pair to the use point's list (count +0x16C, pairs
from +0x170, at most 4; `0x001858D0`), so one point can carry up to four pairs. When the point is **used**
(`0x001A20F8`), the game does the following in order:

1. stores the user at +0x11C;
2. runs `0x0025D3F8` with the point's +0x128 / +0x12C;
3. applies the pairs through `0x00185908`. Each pair's task is found by OID and gets an ordinary (checked) request
   for the state (`0x00189078`), with the point as the requester;
4. raises script event 5 on the point;
5. starts the point's command script (option 1164, +0x124) with the user, when one is set (`0x00225EE8`).

The loot stand (`0x0014EB40`) and the carry-use point (`0x001A22A8`) run the same five steps, and then do their own
part.

State −1 in a request means "make current", as in Sly 2 [R]. So use point 138235's (2105, −1) asks for **task 2105
`t1_recon_go_to_key` to become current** when Sly uses the point. That task's 1405 then marks it done at once
(missions.md 4). Disc values include (2405, 4), (2111, −1) and (2105, −1).

## 5a. Photo targets (class 43)

Class 43 is Sly 2's **photo target** (Sly 2 class 46). Its record layout and defaults match Sly 2's
field for field, so the picture-taking rules are Sly 2's (reference photo helper) [X for the options and
defaults; R for the behaviour]. 13 bodies on the disc, in the groups `v_ext_follow`, `i_trainer_spycam` and
`c_ext_get_job` [D].

**Options** (load-time setup `0x0024D4B8` / `0x0024D4F8`) [X]:

| Option | Sly 2 | Field | Default | Meaning |
|---:|---:|---|---|---|
| 1302 | 1195 | +0xD0 | 75 | **radius**: the view test, a sphere of this radius that must be inside the camera's planes |
| 1303 | 1196 | +0xD4 | 0, which means the radius | **size**: the world length that must fill the frame |
| 1304 | 1197 | +0xD8 | 0.25 | **tolerance** of the size match |
| 1308 | 1201 | +0xDC | — | the **task** that a good picture requests state 2 on |
| 1305 | 1198 | +0xE4 | −1 | the target's title (a string ID, shown when the picture is taken) |
| 1306 | 1199 | +0xE8 | −2, which means the title | the title shown in the target list; −1 means not listed |
| 1307 | 1200 | +0xEC | −1 | a dialogue line played when the picture is accepted |
| 1309 | — | +0xF0 | — | a linked object (class 120) |
| 1310 | — | +0xF4 | 5,000 | its radius |
| 1311 | 1204 | method `0x0024D6B0` | | "picture taken" query |
| 1312 | — | +0xFC | 0 | "not yet": when set, a good picture only shows a message |
| 1313 | 1206 | +0x100 | −1 | the message shown in that case |

Target 140741 (v_ext): radius 500, size 300, tolerance 0.3, not listed, task 2241 [D].

**Targets added by their task's module** [D] [X]. Target 139578 (task 2245 `t1_follow_take_picture2`) carries
option 27, so it is removed at the start. It is brought in by **2245's own module** (v_macro module 63 in v_ext):

- On event 22 it adds the target to the world, on event 23 it takes it out, and on event 24, when the task's new
  state is 2, it stops command script 2233 (method 583).
- Script ID 41 is stream option 26: script method `0x00100A88`: **add to the world**.
- Script ID 42 is stream option 27's script method `0x00100B80`: **remove from the world**.
- Event 22 is raised when the task **becomes current** (section 4 of missions.md); event 23 when it **stops being
  current**.
- So 139578 is in the world exactly while 2245 is the current task, and at state 2 script 2233 is stopped. No
  1416 switch, command or linked object is involved.

**Sly 3 photo constants** [X: the pick routine `0x0024C478` and the update `0x0024CCB0`, which are Sly 2's
`0x00202540` / `0x00202D38` in the reference's function map]:

- **Minimum distance:** the starting minimum is the float at `0x00327170`, which is the largest float. So there
  is **no distance limit**: the nearest eligible, unblocked target wins.
- The eye point is raised by 20, as in Sly 2.
- **Screen mapping:** x × 320 + 320 and y × −240 + 240, so Sly 3's canvas is **640 × 480**. Sly 2 used 246.4.
- **Centring:** 128 and 1/128, unchanged.
- **Size divisor:** 1/120 (0.008333), unchanged.
- The hint timeout of 5 s is unchanged.
- The horizontal field of view comes from the camera's view planes (camera.md), not from a photo constant.

**Taking a picture** [R, Sly 2's helper; constants as above]:

- **The camera.** It is the character's binocucom photo mode.
  - Script command **`0x46` opens the binocucom** on a character with a scripted view (handler `0x002284D4`). It
    takes an object of class 50, a point looked up by OID, vectors and floats, then calls `0x001BDA88` on a class-51
    character with flag 1.
  - Command `0x6E` closes the binocucom of the run's character (`0x001BDB50`).
  - Command `0x47` takes no arguments (`0x0022B7F0`).
  - In free play the binocucom opens with **R3** (Sly 2's rule [R]), on the character the player controls.
  - Script 2238 uses `0x46` with (24, 25, …, 139568, 139555, −1): the binocucom view on character 24 (Sly) looking
    at the lion 139555. It collects up to 16 class-43 targets, and lists up to 5 by their list
  titles.
- **Eligible target:** in the world, its linked object (1309) not in the world, and its task (1308) **available
  (state 1)**.
- **Picking the target.** Of the eligible targets inside the camera's view planes (sphere = radius) and within
  draw distance, the one with the smallest **horizontal camera-to-target distance** is chosen, provided it is not
  blocked: four rays test the line of sight. There is **no distance limit**. The search starts from the largest
  float, in both games: Sly 2's `0x002A8550` = `0x7F7FFFFF`, Sly 3's `0x00327170` = `0x7F7FFFFF` [X].
- **Framing.** On Sly 3's 640 × 480 screen (Sly 2: 640 × 492.8), with the reticle at the screen's centre:
  - **centring** = clamp(1 − (d − 128) / 128, 0, 1), where d is the target's screen distance from the reticle.
    Full centring means within 128 units;
  - **size** = the screen length of (target, target + camera up × size) ÷ 120. Above 1 it is folded to 2 − size,
    so too close also counts as too small.
  - The picture is good when centring = 1 and size ≥ 1 − tolerance. With 140741's 0.3, the target's 300 units
    must span **84 to 156 screen units** (0.7 to 1.3 of 120).
- **Prompt states:**
  - 2: no target;
  - 4: target, not centred;
  - 5 / 6: centred, too small or too big;
  - 7: ready;
  - 8: shutter;
  - 9: accepted;
  - 0 / 1 / 10: open and close.
- **The shutter.** The photo action button (mask 0xA, or 0xFA in state 7) enters state 8. State 8 freezes the
  game clock (clock factor 0) while the flash plays. Then the result is judged: good and not "not yet" → 9;
  otherwise a hint message (per case, from the prompt screen's +0x110 to +0x120 strings) and back to the matching
  state.
- **A good picture → the task.** Leaving state 9:
  - the dialogue (1307) plays and the title overlay shows;
  - **task 1308 gets a checked request for state 2** (Sly 2's `0x002036E8`), with the target as the requester;
  - task event 10 is broadcast.

  When no listed target is still pending, the binocucom closes by itself.
- For 2241: when it becomes current its event 22 starts script 2233 and the 50 s timer. The picture of 140741
  requests 2241 → 2 (1 → 2 is allowed). Its event 24 at state 2 stops 2233.

**Task options 1416 and 1417** ([missions.md](missions.md) 3) [D for the layouts; R for the use]:

- **1416, object switch** (Sly 2 1287 plus a fifth value, always 0): (object, list of task states, owner (−1
  none), world (−1 any), 0). On every state change of the task, the object is added to the world when the new
  state is in the list and removed otherwise. For example, 2241's entries bring in target 140741 and objects
  139571, 139572 and 139574 for the states they list.
- **1417, state-machine goal** (Sly 2 1288 plus a seventh value, always 0): (task state, object, state machine,
  goal state, instant flag, world, 0). When the task enters that state, the state machine on the object is driven
  to the goal (snapped while restoring). For example, 2116's four entries set state machine 4935 on 137605 to
  13758 in states 0 and 1, and to 13759 in states 2 and 3.

## 5b. What Circle catches in the air [X]

One search (`0x001BBCA8`) serves every character. It runs when **Circle** (`0x20`) is pressed on a frame in which the
character is in the air and not already flying to a target (`0x001B9020`). The press is used up only if a target is
found.

| Mask bit | Target | Class | Extra limits and cost |
|---|---|---:|---|
| `0x1` | hook | 38 | within 1,000; a cost of its own; reach 200 for Sly; no change of the vertical speed |
| `0x2` | climbing pipe | 10 | within 1,000; +1,250 |
| `0x8` | ledge | 11 | cost × 1.25, +500 |
| `0x10` | wall | 32 | cost × 1.25, +500 |
| `0x20` | swing | 36 (not on the disc) | −250 |
| `0x200` | walkable rope, nearest point | 12 | none |
| `0x400` | post or spire top | 37 | −250 |
| `0x800` | Murray, ready to throw | — | Murray holds him (state 16); not more than 650 below; −500 |
| `0x1000` | mount point | 122 | no rider yet; −250 |

| Character | Mask | User bit |
|---|---|---:|
| Sly | `0x2EFF` (`0x2EFB` in one game mode, not identified) | 1 |
| Bentley | `0x2880` | 2 |
| Murray | `0x21F8` | 4 |
| the Guru | `0x3080` | 8 |
| the Panda King | `0x2080` | 16 |
| Penelope | `0x2080` | 32 |

The bits `0x40`, `0x80`, `0x100` and `0x2000` were not needed for the table and are not read. A target can name the
users it allows (default: all) and a greatest height above the character (default: none).

**The rule**, for posts, ropes, mount points and Murray:

1. **Relaunch.** The new vertical speed is the larger of the present one and 700 + 0.5 × the present one, the second
   never above **700** (`0x001BB4E8`). So 989 stays 989; 0 gives 700; −400 gives 500.
2. **Flight time T**: the time at which he comes *down* to the target's height under his gravity (**−2,275**), the
   target moving on with its own vertical speed. If he cannot get that high there is no T and no target.
3. **Path.** Horizontally a cubic in time from his present position and velocity to the target's position and
   velocity (`0x001BB228`). The target's position is led by its velocity × the smaller of 0.15 s and T.
4. **Cost** = ½ × T × (size of the horizontal acceleration at the start + size of it at the end). It must be
   **below 2,500** before the extras of the table are added.
5. **Clear path** (`0x001BB918`): the path is checked in steps of 0.1 s. Something solid in the way rejects the
   target, unless it is within **100** of the end.
6. The target with the **lowest cost** after the extras wins. For Sly the target he has just left costs 1,000 more.

**In flight** (`0x001B9C48`) the target is followed and the path worked out again on every frame. He gives up, and
falls as in an ordinary jump, when the cost of the rest of the path goes above **10,000**, or when the target
vanishes or gets another rider (`0x001BD6C8`).

**Caught without Circle:** objects of class **100**. He must be falling, within 600 horizontally and on course for
it (his nearest approach at most 100, or 25 in the strict case), with a cost below 1,500.

## 5c. On a pipe, a rope, a post, and crawling [X]

What happens after the flight of 5b, for Sly (added 2026-12-23). Read in the executable: pipe `0x001BEE70` to
`0x001BFAD0`, rope, post and crawl `0x001B27D8`, `0x001B30E8`, `0x001B4430`; clips and their speeds from Sly's
group [D]. "Push" is how far the stick is out, 0 to 1. The jump kinds are Sly 2's
([../sly2/characters.md](../sly2/characters.md) 1.2).

**Pipe (class 10)**

- **Catching.** There is no catching distance: the flight ends at its computed time, at a point **50** out from the
  pipe's line, at the place along the pipe nearest his body, but at least 100 from the pipe's start and 35 from its
  end.
- **From the ground**: Circle takes the best target within **250** (section 5). For Sly the cane reaches out first;
  then he climbs.
- **Where he is.** The point between his hands lies on the pipe's line. What is left of the difference at the catch
  is only seen, and eases away in about half a second [R].
- **Side.** Option **889** is a direction in the pipe's own space: the side he hangs on, carried along the bends.
  Without it any side square to the pipe serves. The stick doesn't move him round the pipe.
- **Speed**: clips 765 (slow) and 766 (fast) blended by the push, **225 to 400** per second [D], the same up and
  down; downward the clips run backward. He starts above a push of **0.35** and stops below **0.25**. The push is
  measured along the pipe as it looks on the screen; he reverses when that part passes **0.7** the other way.
- **Ends** of an open pipe: he stops with the hands **35** from one end or **100** from the other, slowing over 0.2
  s. He does **not** get up onto a roof, and he does not step off at the bottom when his feet reach the floor. A
  closed pipe goes round.
- **Turning over**: on a pipe steeper than 30° (z part of its direction above 0.5) he always ends head up, with a
  turn (clip 764) if needed. On a flatter one he turns to face the way he climbs.
- **Leaving**: only **Cross** (pressed within the last 0.25 s, not while the grip clip runs): jump kind 2, vertical
  speed **700 × option 888** (1 without it), no sideways speed of its own; the stick then steers as in any jump.
  Square and Circle do not let go. If the pipe leaves the world he falls.

**Rope (class 12)**

- His feet are on the line, from the nearest place. Stick along the rope: start above 0.35, stop below 0.25,
  reverse past 0.7. He turns to face the way he walks. The stick across the rope does nothing, and the run button
  is not read.
- Clips 195 (still), 196 (slow, **43** per second) and 197 (fast, **731**), blended by the push [D]; the speed
  eases in 0.25 s, by at most 2,000 per second.
- At an open end he stops **50** before it and does not fall off. A closed rope goes round.
- **Cross** (within 0.1 s): jump kind 1, at full height unless option 911 (a factor, not on the disc) says
  otherwise. There is no button to drop off. If the rope leaves the world he falls.
- **Sliding rope**, option **912** = 1: no walking. Gravity along the rope × option **914** speeds him up to at
  most option **913**. At an open end he falls. Clips 287, 288, 289.

**Post (class 37)**: his feet are held on the point, also when it moves. He faces where the stick points, at once
each frame; the stick never steps him off. **Cross** (within 0.1 s): jump kind 1, vertical speed × option **901**.
Clip 194. If the post leaves the world he falls.

**Crawl (class 25)**

- Circle within **250** of it. Clip 1711 (0.33 s) while he turns to the x direction of its marker (option 1289),
  event 5 on the crawl space; then he is put on the marker.
- Stick up and down: forward and back at up to **250** per second (clips 1717, 1719). Stick sideways **turns** him:
  the sideways speed of the clips (up to 200) ÷ 55, so up to 3.6 radians per second [D]. The body follows the floor
  at three points.
- It ends by itself when nothing is within **200** above his feet **and** there is room to stand: clip 1712 (0.33
  s), event 6. No button ends it.

**Options of the targets.** Each target class has the same block of settings under its own numbers:

| Meaning | Pipe 10 | Ledge 11 | Post 37 | Rope 12 | Hook 38 | Without it |
|---|---:|---:|---:|---:|---:|---|
| camera zone (object) [R] | 893 | 859 | 902 | 916 | 1111 | none |
| **greatest height of the character above it** | 895 | 861 | 904 | 918 | 1113 | no limit |
| **not a place to be put back to** | 896 | 862 | 905 | 919 | 1114 | 0: it is one |
| priority on the ground (section 5; −1 on the disc) | 897 | 863 | 906 | 920 | 1115 | 0 [I] |
| prompt text | 898 | 864 | 907 | 921 | 1116 | none |
| group: only the nearest of a group is offered | 899 | — | 908 | 922 | 1117 | none |
| **user set** (bits of 5b) | 900 | — | 909 | — | 1118 | pipe 1 (Sly); others 255 |

- "Not a place to be put back to" (`0x001B5A90`): while he is on a target, the game notes it as the safe place to
  which he returns after a fall. With the option at 1 it is not noted. It does **not** switch the target off; no
  option of the block does. A target is off when it is out of the world.
- Pipe only: 888 jump factor, 889 side, 890 and 891 the sounds of gripping and leaving. Post only: 901. Rope only:
  911 to 914 (913 is 1,000 and 914 is 1 without the option).
- Class 122 has none of these: only 27 (43 records) and 8 (1) [D].

## 6. Other classes

**Trigger shapes (class 21)**, 348 top-level and 184 nested bodies. Options (after the 54-byte header) [D], with value
types [X]. The correspondence to Sly 2's trigger-volume options 432 to 443 (Sly 2
[interactables.md](../sly2/interactables.md) 5) is by shape and values [I], except 478 [R]:

| Option | Kind [X] | Bodies | Values [D] | Sly 2 | Meaning |
|---:|---|---:|---|---:|---|
| 27 | method, no arguments | 79 | — | 26 | removed at start |
| 478 | bool at +0x244 | 22 | 1 | 443 [R] | tracking: keep the ordered set of members inside (+0x23C count, +0x240 array). With it set, the trigger raises **script event 9** whenever the set changes, either way, and once more with an empty set when it leaves the world. Script ID 586 (stream option 479) reads the set [X: `0x0015D510`, `0x0015CD50`, `0x0015D6A0`] |
| 480 | method, one argument (repeats) | 136 | object IDs: 24 (Sly) ×45, others | 432 | an object that counts |
| 483 | method, one argument (repeats) | 144 | class IDs: 52 (Sly) ×49, 58 (guards) ×32, 60 ×13, 53 ×13 | 433 | a class that counts |
| 486 | float | 7 | 0, 1.0, 15.0 | 434 | hold time [I] |
| 487 | bool | 77 | 1 | 436 or 438 | open |
| 488 | method, 4 arguments | 7 | (flag, object, object, object) | 439 | state-machine goals on enter / leave |
| 489 | method, 2 arguments | 108 | (task, state), e.g. (4644, 4) | 440 | task-state requests on enter |
| 490 | method, 3 arguments | 82 | (script, alarm, alarm), e.g. (2213, 139505, −1), (2434, 50523, 50523) | — | **alarms on enter / leave** [X]: stored as triples (count +0x1FC, 12-byte entries from +0x200; `0x00106760` → `0x0015C688`). The enter / leave routine `0x0015BFF8` finds the script (class 135): on enter it adds the first alarm to the script's alarm set (`0x002261A0`, at most 16, no duplicates) unless −1; on leave, a second alarm equal to the first is removed (`0x002261F0`), so the alarm is held only while inside, and any other value except −1 is added. On enter the same routine then starts 491's script and applies the 489 pairs |
| 491 | command script (class 135) at +0x70 | 37 | script IDs | 441 | script started on enter |

**A trigger removed while occupied** [X]. When it leaves the world (`0x0015CD50`), its state is set back to "empty"
(`0x0015BEF8`), and that runs the ordinary leave steps (`0x0015BF90`): **script event 6**, **task event 30** with the
trigger as the object (`0x001C86B8`), then the leave alarms of 490 and the leave goals of 488. With 478 set, event 9 with
an empty set comes first.

- It happens only if the trigger was occupied, once, and at once, inside the removal.
- The object is already marked as out of the world when the events are raised.
- Who was inside does not matter. An object that is itself removed no longer counts as inside, so the trigger's next
  test finds it gone and leaves in the ordinary way (`0x0015D2F0`).
- When a pool copy is taken into use, its triggers start again from "empty" (`0x0015D2A8`), also with a leave if they
  were occupied.

Behaviour: Sly 2 section 5 [R]. Hiding spots (25), class 37 and the hooks (38): layouts in
[classes/paths-and-volumes.md](classes/paths-and-volumes.md); behaviour Sly 2 sections 4 and 5 [R]. Thrown objects
use the carry class 113 ([gadgets.md](gadgets.md)).

## 6a. The trap rigs of the hubs [D]

Every hub has places where the player lets a trap fall or snap onto the guards: 30 rigs in all, in Venice, Holland, China, the
pirate island, a Holland hangar (19), the bar of the Outback and the training room. No job needs most of them; they are there all the time. Each is made of three
kinds of copies, tied together by custom property **2072**, which holds the OID of the rig's middle.

- **The middle**, `deathtrap_rig`: class 2, no shape. It keeps one of three states and passes it on to the part 50249
  (a state machine) of everything tied to it:

  | State | Meaning |
  |---|---|
  | 50260 | ready |
  | 67578 | set off |
  | 50250 | switched off (methods 2186, off; 2187, ready again) |

  When it is set off, all parts go to 67578. Property **2188** is a range of seconds, and if its upper end is above 0 the rig is ready again
  after a random time in it: (2, 4) for trap doors. With (0, 0) the trap itself reports back (method 2185).
- **Buttons**, `deathtrap_button` (up to three per rig), in most places one high up and two at the street. A button sets the rig off
  only while it is ready, in two ways:
  - **Pressing it**: its use point 36947 runs script 62463: the character presses the button, and 0.15 s later it counts.
  - **Shooting it with Bentley's sleep dart**: only kind `0x80000` is accepted (option 53), and only while the rig is ready. The dart
    is the group `bentley_dart`, 684.
- **The traps:**

  | Group | Where | What it does | Hit |
  |---|---|---|---|
  | `v_`, `h_`, `p_deathtrap_dropper` | Venice 6, Holland 3, pirates 5, training 1 | drops the thing in its property 2197 | below |
  | `v_deathtrap_trapdoor` | Venice 5 | the lid opens; who stands on it falls; ready again after 2 to 4 s | none |
  | `c_deathtrap_spikes` | China 7 | spikes come up | `0x200`, 10, fatal flag set |
  | `o_deathtrap_firestove` | the bar | throws burning coal (`o_deathtrap_firestove_coal`) | the blast's own |
  | `p_deathtrap_big_anchor` with `p_deathtrap_lever` | pirates, recon job | the great anchor swings down | `0x400`, 500 |

- **How a dropper works.** The load hangs still. When the rig is set off, the holding clip (0.5 s) ends in the release: the load falls with
  gravity −4000. The time to the ground is worked out when the world starts, from the height h over the mark on the street: **√(2h ÷ 4000)** s. After
  this time the load is stopped and broken. Then the clip for "ready" hangs a new load, and as it appears the rig becomes ready.

  | Load | Hit |
  |---|---|
  | crate `v_deathtrap_drop_box`, boat `v_deathtrap_drop_boat` | `0x400`, 100 |
  | plane `h_deathtrap_biplane` | `0x400`, 10, fatal flag set |
  | dinghy `p_deathtrap_drop_dinghy` | `0x400`, 20; its module makes it 100 for guards (class 58) |

- The outlines (class 13) around the traps keep walking guards off them [I].

## 6b. Flagpole bouncers (`v_flagpole_bouncer`, Venice) [D]

A flag pole that throws the character to a fixed next place. The hold 61865 is a class-37 object. When a character takes hold of it, the
player's stick and buttons are blocked and clip 30862 plays (0.5 s). At 0.42 s the character **jumps to the target**, method 835
with 0.75 s for the flight. The target is the object in property 2179 nearest to the pole; without one it is 400 above the pole. Letting go gives the
controls back. Five in v_ext have targets: 139442 to 139445 (option 904 = 650) and 153861.

The poles with a spike at the street (`v_spire_pole_kicker`) set their upper hold to the height of the water or the ground under them when they
appear. Taking hold only bends the pole.

## 7. Open questions

1. Options 1130 and the water options 926, 927, 935.
2. Whether class 22 exists only in code.
3. Every [R] rule needs checking in play.
