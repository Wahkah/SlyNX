---
id: sly3-behaviour-guards
title: Sly 3 guards and swarming creatures - differences from Sly 2
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 USA (SCUS-97464), all 39 worlds walked; executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338
    used_for: where guard-family templates sit and their option values (every record, every depth); the pocket tables at the addresses given;
      the hit routine at 0x251C08, the ridden-guard code at 0x1F5AE0 to 0x1F6494 and 0x257D78, and the dodge-deck
      code at 0x257A70 to 0x257CB0, the noises at 0x152E88, 0x1735B8 to 0x173E44 and 0x256CF8, the patrol route at 0x2561C0, the jump to a caught target at 0x1B9020 to 0x1BD6C8 [X]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly3-Release/guard.cpp, guard3.cpp, guardstart.cpp, detect.cpp, ainoise.cpp, aipursuit.cpp, aihit.cpp, pocket.cpp and game/gen (class and option correspondence tables)
    used_for: >-
      the Sly 2 to Sly 3 correspondence of classes and options (rows the reference scores 80 or more), and the
      statement that Sly 3 runs Sly 2's behaviour for these classes; marked [R]
reviewed_by: pending
date: 2026-11-18
---

# Sly 3 guards and swarming creatures

Read [../sly2/guards.md](../sly2/guards.md) first: Sly 3 keeps Sly 2's behaviour engine (job stack, detector, noises,
action objects, pockets) [R]. This file gives what differs and the Sly 3 numbers. Tags: [D] disc, [X] executable
data at an address (after the SHA-256 check of [disc.md](disc.md) 1), [R] reference behaviour, [I] inferred. Option
numbers are Sly 3 stream option IDs ([object-stream.md](object-stream.md) 1); the "Sly 2 option" column gives the
option of ../sly2/guards.md whose meaning carries over [R].

## 1. Classes and templates

| Sly 3 class | Sly 2 class | Role | Records [D] |
|---:|---:|---|---|
| 58 | 56 (guards) and 57 (swarmers) | **every guard and swarming creature**: Sly 3 has no separate swarmer class | 65 templates in 28 worlds |
| 59, 60 | 59, 63 | Dimitri and Carmelita (the guard family's loader; [characters.md](characters.md)) | 6, 10 |
| 61 to 67 | 61 to 67 | bosses and story characters on the same engine | 2 to 4 each |

Templates by group (the species is the group, as in Sly 2) [D]:

| Episode | Groups (worlds) |
|---|---|
| prologue, Venice | `doberman_guard` (i_trainer, v_ext, v_gauntlet), `ecto_swarmer` (6 worlds), `endo_swarmer` (v_ext, v_gauntlet), `npc_ape` (v_ext, v_interpol, o_quarry, m_ext) |
| Outback | `npc_dingo` (10 worlds, also the pirate worlds), `npc_kangaroo` (6), `npc_mask` (4), `o_croc`, `o_scorpion` |
| Holland | `npc_ram_guard`, `npc_pig_swarmer` (3), `npc_bunny_swarmer` (2), `npc_belgium`, `npc_iceland` (h_hotel) |
| China | `npc_tiger_guard` (3), `npc_monkey_swarmer`, `squat_swarmer` (also m_vault), `npc_small_dragon` (2), `flashback_panda_king` (c_flashback, c_apt), `c_forest_dragon`, `c_underground_zombies` |
| pirates | `npc_hound_guard` (2), `npc_croc` |
| Kaine Island | `npc_elephant_guard` (2), `npc_gator_crab` (2), `npc_mutant_shark` |

How the live guards are made from the templates (placements, spawners) is Sly 2's rule [R]
([classes/placement.md](classes/placement.md)).

## 2. Options on the templates

All class-58 records, at every depth [D] (values: the three commonest; "list" = a typed argument list, shown as its
first words read as integers):

| Option | Uses | Worlds | Commonest values | Sly 2 option [R] |
|---:|---:|---:|---|---:|
| 267 | 1698 | 28 | list (1, 451, 0) ×58; list (17, 1998, 0) ×57; list (18, 8888, 0) ×53 | 243 |
| 53 | 307 | 26 | list (13107200, 2) ×38; list (2097152, 10) ×38; list (327752, 32) ×36 | 53 |
| 271 | 280 | 22 | list (262144, 24874, 0) ×47; list (1024, 24874, 0) ×46; list (8192, 8810, 0) ×36 | 248 |
| 8 | 75 | 26 | list (1823, 13792) ×43; list (2057, -1) ×17; list (1823, 42034) ×4 | 8 |
| 269 | 70 | 20 | list (1024, 8830, 0) ×37; list (2048, 8808, 0) ×31; list (32768, 25221, 0) ×2 | — |
| 372 | 68 | 20 | list (0, 3, 1, 1, 1, 67108863) ×28; list (1, 3, 1, 1, 1, 67108863) ×28; list (0, 2, 1, 1, 1, 67108863) ×6 | — |
| 33 | 67 | 28 | 0 ×67 | 33 |
| 255 | 66 | 28 | 9444 ×37; 36101 ×15; object/id ×4 | 226 |
| 937 | 65 | 28 | 40 ×42; 100 ×12; 70 ×4 | — |
| 348 | 64 | 27 | 1 ×64 | 332 |
| 61 | 63 | 28 | 0.5 ×52; 1 ×10; 0.001 ×1 | 59 |
| 64 | 59 | 27 | 1 ×59 | — |
| 270 | 59 | 22 | list (262144, 24872, 0) ×48; list (65536, 24868, 0) ×8; list (65536, 145005, 0) ×3 | 247 |
| 35 | 55 | 24 | (0,0,-3000) ×55 | 35 |
| 264 | 55 | 27 | 0 ×39; 1 ×12; 2 ×4 | — |
| 332 | 53 | 24 | 9143 ×37; 8701 ×11; 36099 ×4 | 315 |
| 277 | 52 | 25 | 8891 ×52 | 259 |
| 344 | 51 | 23 | 8695 ×41; 46672 ×10 | 327 |
| 319 | 49 | 23 | 8377 ×49 | 304 |
| 320 | 49 | 23 | 8375 ×49 | 305 |
| 347 | 49 | 22 | 17119 ×49 | 331 |
| 62 | 48 | 25 | 1 ×48 | 60 |
| 321 | 47 | 23 | 8479 ×47 | 306 |
| 367 | 47 | 22 | 24818 ×47 | — |
| 368 | 47 | 22 | 0 ×46; 3 ×1 | — |
| 329 | 43 | 21 | 0 ×43 | 312 |
| 315 | 37 | 20 | (300,1200) ×37 | 298 |
| 268 | 29 | 20 | list (13, 8940, 8938, 8944, 8942) ×27; list (13, 8940, 25227, 8944, 8942) ×2 | 244 |
| 337 | 24 | 16 | 1 ×24 | 320 |
| 309 | 21 | 15 | 700 ×11; 900 ×6; 100 ×3 | 293 |
| 310 | 21 | 15 | 1000 ×15; 101 ×3; 1100 ×2 | — |
| 32 | 20 | 6 | 1 ×20 | 32 |
| 49 | 17 | 10 | object/id ×13; 4 ×4 | 49 |
| 265 | 16 | 6 | list (71860) ×2; list (68008) ×2; list (68006) ×2 | 233 |
| 338 | 16 | 14 | 1 ×16 | 321 |
| 298 | 8 | 8 | 0 ×8 | 280 |

Meanings that the values confirm [D] [I]:

- **937 = maximum hit points** [X]. Its setter `0x001F43F8` stores the value at actor +368 (the maximum), then
  clamps the current hit points (+364) to the range 0 … maximum. Setting the option does not refill the current value.
  The power meter is the next pair (+372 current, +376 maximum; [gadgets.md](gadgets.md) 2). Values on class 58: 40
  on 42 templates, 100 on 12, 70 on 4, and **99,999,999** on the 4 `npc_mask` templates [D]. Other classes [D]:
  1,000 on `flashback_panda_king` (class 58, nested), `v_lion_boss` (62) and `npc_le_fwee` (66); 10,000 on
  `npc_wolf` (61); 1,250 Muggshot (64); 600 Carmelita (60); 360 the Panda King (59); 60 on class 53. No code
  treats a large value specially [I: not searched]. 99,999,999 is out of reach of ordinary hits, so those
  characters cannot be beaten by damage and are ended by script [I]. The bosses' 1,000 is a large pool, with
  scripted phases deciding the fight [I].
- **309 / 310 = near / far pursuit range**: 700 / 1,000 on most guards, as Sly 2's 292 / 293 (the reference's table
  pairs 309 with 293; the values say 309 is the near range) [D] [I].
- **332 = view volume** (Sly 2 315), 333 the second volume (316); 344 the home object (327); 319, 320, 321 the two
  helpers and the pocket object (304, 305, 306); 347 Murray's grab point (331); 329 the sight flags (312), 330 / 331
  always / never sees (313 / 314); 337 / 338 strike without turn-taking / attack off screen (320 / 321); 315 the shot
  range, 300 … 1,200 as in Sly 2 (298); 313 / 314 the circling distances (296 / 297); 349 no surprise knock-out
  (333). [R for the pairing, D for the values]
- **Turn-taking** (337, 338, 399 and the clip values 75 and 74): the rule, and what differs in Sly 3, are in
  [../sly2/guards.md](../sly2/guards.md) 6.1a.
- **267** is the animation table (Sly 2 243); 268, 270 and 271 are the other animation entries (244, 247, 248) [R],
  and 269 has the same list shape, probably Sly 2's 246 [I].
- 35 = gravity (0, 0, −3000) on 55 templates, as Sly 2's boar and pelican guards. [D]
- 372 is the dodge deck (4c). 367, 368, 376 to 379, 948: new options without a Sly 2 counterpart; meanings open.

## 3. Pockets [X]

Same record layout as Sly 2 (`s32` fewest coins, `s32` most coins, `f32` prize chance, six `s32` weight and `s32`
prize ID pairs; 60 bytes), with a zero record first:

| Table | Virtual address | Records 1 to 5 |
|---|---|---|
| other givers | `0x346BA8` | 4 … 8 coins, chance 0.2, weights 30, 30, 15, 15, 5, 5 |
| guards | `0x346DC8` | 6 … 12 coins, chance 0.4, same weights |

Prize IDs are 1258 to 1284 (Sly 2: 1114 to 1143). Record 1 of the guard table holds prizes 1263, 1262, 1260, 1259,
1266, 1265; of the other table 1261, 1262, 1258, 1259, 1264, 1265. **Row = episode − 2** [X: the routine at `0x001F1A30` adds 60 × the current episode to the table's address minus
120; an episode of −1 counts as 3]: Venice (3) uses record 1 … the pirates (7) record 5; the training world (2) and
Kaine Island (8) land on the empty records 0 and 6 (no coins, no prize). Givers whose pocket kind is 1 or 2 use the
guard table, all others the first table [X]. The filling rule is Sly 2's [R].

## 4. Everything else

Sight (the detector), hiding, noises and their templates, alarms, patrol, pursuit, action objects, shots, hits and
knock-out follow Sly 2 sections 3 to 7 [R]. **Noise templates are class 139** [D] [X]. The reference's correspondence pairs Sly 2's class 117 with Sly 3's
140 (medium confidence), but no class-140 record exists on the disc. Class 139 (491 records in all 39 worlds, 7
top-level, 484 nested in groups such as `bentley_dart`, `booty` and `ninja_ball`) carries the template options
1184 to 1188. Those options write fields +0x44 to +0x54, as the template class's fields do [X]. Read in order
against Sly 2's 1090 to 1094 (Sly 2 [guards.md](../sly2/guards.md) 4.3) [I from the order and the values]:

| Option | Kind [X] | Values [D] | Meaning (Sly 2 option) |
|---:|---|---|---|
| 1184 | | 0 ×454 | perception: 0 heard within a radius (1090) |
| 1185 | float at +0x44 | 1,000 ×129, 1,500 ×108, 300 ×107 | radius (1091) |
| 1186 | float pair at +0x48 | (−250, 250) ×88, (−340, 300) ×36, (−2,000, 2,000) ×35 | height range (1092) |
| 1187 | float at +0x50 | 0 ×124, 0.25 ×107, 0.1 ×107 | lifetime in seconds (1093) |
| 1188 | value type `0x103E` at +0x54 | 2 ×214, 3 ×129, 4 ×40 | kind (1094) |

Option **1189** (script ID **226** on the template) is the "make a noise here" method: a place and an owner. It returns the
running noise (run-time class 183; wrapper `0x0010C5D8`) [X], Sly 2's 1095 [R]. Defaults when an option is absent: heard,
radius 1,500, height range −200 … 500, lifetime 0.25 s, kind 0 (`0x00173710`) [X]. The reach grows over a noise's
life with the same three numbers as in Sly 2 (0.15, 1.1, −0.25 at `0x00321160`) [X].

### 4.1 The fixed noises [X]

Every world has these seven templates. They are made by the program at `0x00173C18`, so no world file holds them. The IDs
are Sly 2's plus 87. The uses are found from the places that take each template [X for the place; R for what the place is,
by Sly 2's counterpart].

| Object ID | Radius | Lifetime | Other | Made by | Sly 2 |
|---:|---:|---:|---|---|---:|
| **793** | 1,500 | 0.25 s | | an object breaking (not when a guard broke it), entering a hiding spot, Murray's flop landing and his picking something up, his ball landing with a bounce of more than 850, most hits on a guard; a held guard once a second, as kind 3 | 706 |
| **794** | 1,500 | permanent | seen, not heard | a thing a guard should look at | 707 |
| **795** | 750 | 0.25 s | | a hit that throws a guard into the air | 708 |
| **796** | 2,500 | 0.35 s | | a projectile ending, a thrown object landing (kind 1 [R]) | 709 |
| **797** | **1,500** | 0.5 s | | a guard's alarm, made as kind 4 | 710 (4,000) |
| **798** | 1,500 | permanent | kind 3 | not identified | 711 |
| **799** | 1,000 | 0.25 s | | a hit on a crew member; medicine | 712 |

- **A guard's alarm is much quieter than in Sly 2:** 1,500 instead of 4,000.
- A guard can name an alarm of its own: option **299** (script ID 426), a noise template. It is used instead of 797
  (`0x00256CF8`), again at most once a second and as kind 4 [X]. `npc_wolf` carries a template of kind 4 with radius
  3,000, height ±2,500 and 0.5 s [D].
- A script makes one of the first two with script ID **985** on the world object (stream 987, `0x0010AB00`): 0 for 793 or 1
  for 794, a place, an owner [X].

### 4.2 The noise of a moving crew member [X]

Each crew member has a noise template of his own inside his package: object **770** (Sly 2's 684). Values [D]: heard, kind 3,
radius **1,000**, lifetime 0 (it lasts one frame), height −340 … 300 for Sly and −250 … 250 for Bentley, Murray, the Guru,
the Panda King and Penelope.

There is **no noise per footstep**. Each frame (`0x00152E88`):

1. **Would anyone hear it?** The noise is tried out at the member's place and taken away again. If a guard would take it, or
   another listener reaches it, the *earshot* value rises by 2 a second, up to 1. If not, it falls by 4 a second. It is set
   to 0 while the binocucom is open [R] or while a guard is in one of two states (17 and 49, not identified).
2. **Earshot is on** from the moment the value reaches 1 until it is back at 0. A script holding the member turns it off [I].
3. **Is he noisy?** Only in some states: running, and the states listed below. While earshot is on and he is noisy, the *noise*
   value rises by 4 a second; otherwise it falls by 4 a second. A pause sets it to 0.
4. While the noise value is 1, the noise is **made every frame**, with him as its owner.

So a member who runs within earshot is heard after 0.5 + 0.25 = **0.75 s**, and one who walks slowly or sneaks is not heard.

| Member | Noisy in state [X] | Meaning |
|---|---|---|
| Sly | 2, 6, 7 | running, fighting near a target, dodging [I: Sly 2's 1, 5 and 6, one higher] |
| Murray | 1; 13; 5 in its sub-state 2; 10 once its phase is not 0 | running; Sly 2's charge (12) [I]; the others not identified |
| Bentley | 1, 5 to 7, 15 | moving; the others not identified |
| the Guru, the Panda King | 1 | moving [I] |
| Penelope | 1, 4 | moving [I]; 4 not identified |

Test vectors, crew member at distance 900 and the same height, an idle guard with no minimum kind:

| Time running | Earshot | Noise value | Heard |
|---:|---:|---:|---|
| 0.4 s | 0.8, off | 0 | no |
| 0.6 s | 1, on | 0.4 | no |
| 0.75 s | 1, on | 1 | yes |

### 4.3 A guard's own route [X] [D]

Option **291** (script ID **418**) names the guard's patrol route: a command list (class 134, 4a), Sly 2's 273 [I from the use].
44 records carry it, and scripts set it while playing. Setting a different list while he patrols ends the walk under
way, and he starts on the new list (`0x002561C0`); null takes the route away. A list that names itself by a label and a jump
(738, 739) goes round for ever.

## 4a. Guard command lists (class 134) and command `0x62` [X] [D]

**Command `0x62`** (object, list), handler `0x00228A8C`, calls `0x00198540`. It
takes or creates the guard's AI job of kind 200 (`0x002387A8` on the AI at +0x29C), and sends it message
{5, list} (`0x0019A2D0`). If the command's flag bit `0x100` is set, the runner keeps the guard and the list at
+0xFC / +0x100. `0x63` is the second kind (`0x001985A8`); its list may be −1.

**A command list is a class-134 object** (Sly 2's class 113; 2,376 bodies). Each stream option appends one command
when the object loads. The handlers (`0x00107E38` to `0x00108870`) call builders that append these kinds [X]:

| Option | Kind | Arguments | Sly 2 command (options-by-class 2.2) [R] |
|---:|---:|---|---|
| 729 | 0 | object | set the context object |
| 730 | 1 | range | how long the list runs before a pause |
| 731 | 2 | range | how long the guard then stands |
| 732 | 3 | object, number | look at the object |
| 733 | 4 | object | send a message to the object |
| 734 | 5 | seconds, object | wait (Sly 3 adds an object) |
| 735 | 6 | path, direction, face object, value, flag | follow a path (builder `0x001973B8`) |
| 736 | 7 | object, speed, …, flag | go to the object at the speed (disc: 40) |
| 737 | 8 | object | play the clip |
| 738 / 739 | 9 / 10 | number | label / jump to the label |
| 740 | 13 | object, flag, value | use an object (a ladder, rail or similar) |
| 741 / 742 | 11 / 12 | — | lock / unlock |
| **743** | **14** | clip, flags | play an animation and wait for its end |
| **746** | **15** | script, alarm | **set the numbered alarm on a script** |
| 744 / 745 | 17 / 18 | one value | new in Sly 3 (not established) |

Commands 5, 6, 7, 13 and 14 hold the list until they are done (time, arrival, use, animation) [R]. Pathing,
speeds and the arrival test are Sly 2's guard movement [R]; they are not re-traced here.

**The lion in m1_follow** [D]. Script 2243 gives lion 139555 the list **2244**, then waits on alarm 139577
(`0x0E`). List 2244 is:

1. 743 (140742, 0): play clip 140742;
2. 735 (140743, 1, −1, −1, 0): walk path 140743 forwards, facing along it;
3. **746 (2243, 139577): set alarm 139577 on script 2243**;
4. 743 (451, 0): play clip 451, the idle.

So **the list itself sets the alarm when the lion reaches the path's end**. Script 2243 then goes on: it starts
2246 and requests task 2242 → 2.

**What interrupts a list** [X: `0x0019A2D0`, `0x0019A780`, `0x0019A948`, `0x0019AD90`]. A guard does one thing at a time:
patrol, look into a noise, pursue, react to a hit, or carry out a list. Starting one ends the other.

- **Seeing or hearing the player does not interrupt a list.** The change to pursuit is made from patrol, noises and
  waiting, never from a list. So the guard ignores the player until the list is over, unless he is hit. He doesn't
  dodge a coming blow either: the dodge (4c) is not allowed from a list.
- **A hit ends the list for good.** The reaction (dodge, stagger, knock-down, defeat) takes its place, and the list is not
  kept anywhere: he never goes back to it, not even to a part that was not reached. Its remaining steps, alarms on
  scripts (746) included, don't happen. A script that needs him to go on gives him the list again.
- **After the reaction**, and also when a list runs out, he chooses anew: pursue, if he has a target he knows of;
  otherwise look into a noise; otherwise patrol. After a reaction to a hit with neither, he looks round at the place where
  he stands before he patrols.
- Command `0x63` ends a list early, but only if it is the one the guard is carrying out now (or any, with −1).
- His patrol route is a list too, but it is kept apart (+0x324), so he does return to that.

**A guard who runs away along a list** [X: `0x00163968`, defaults `0x002508D8`; no option on the disc changes
them]. Script ID **485** (list, pursuer) gives him a list that he follows only while the pursuer keeps up. Two jobs
use it: the canal chase in Venice (2218) and Ned (3880).

- He **runs** while the pursuer is within **1,300** of him on the flat and within ±**500** in height. Otherwise he
  **stops and turns to the pursuer**. He begins like this.
- He runs on, from where he stopped, when the pursuer is within **600** and ±**300** in height.
- After **7 s** of standing he has got away: **task event 82** is raised and the running ends. The time starts anew
  with each stop.
- His running clips are played at a speed that follows the distance: with x = distance ÷ 1,300 it is
  2.35 − 0.67·x + 0.02·x², kept between **1.75** and **2.15**. So he is fastest when the pursuer is close.
- The jobs fail on event 82 with their own message.

## 4b. Knocked-out guards leave the world [D] [R] [X]

A knocked-out guard **removes itself from the world at the end of its knock-out clip**, through an animation event
rather than a timer or a flag:

- Animation event **kind 8**, "remove an object", has the payload (object ID, fade time). The reference's dispatch
  is `0x00138270`, which calls `0x0025D740`, the same add / remove routine that command `0x39` uses. Kind 7 adds.
  The object is found **near the clip's owner**, so a pooled guard removes **its own instance**, not the first
  copy with that ID [R]. With a fade time above 0 the guard fades out and is then removed; with 0 it is removed at
  once.
- **Disc check, v_gauntlet** (`ecto_swarmer`, template 56250). Clips that end in removing 56250 itself, with the
  event time and fade:

  | Clip | Length | Event time | Fade |
  |---:|---:|---:|---:|
  | 56542 | 1.0 s | end | 0 |
  | 56544 | 2.33 s | 0.92 s | 0.4 |
  | 56546 | 1.5 s | 1.17 s | 0.3 |
  | 56550 | 1.75 s | 1.42 s | 0.5 |
  | 56552 | 1.0 s | 0.92 s | 0 |
  | 56554 | 2.0 s | 1.67 s | 0.6 |
  | 56556 | 1.0 s | 1.0 s | 0 |
  | 51423 | 1.58 s | 0.42 s | 0.4 |
  | 25217 | 1.0 s | end | 0 |
  | 9170 | 2.33 s | 0.92 s | 0.4 |

  These are the knock-out and defeat clips [I for which clip plays for which hit].
- **Triggers then lose the guard.** A trigger counts only members that are in the world (`0x001C8610`: byte +0x2F
  bit 0, and the object on the world's root list `0x00479278`), and the member scan (`0x0015D2F0`) also tests the
  shape. So when the guard leaves the world, the next scan drops it, and event 9 follows. The scan itself has no
  knocked-out test: a knocked-out guard **still counts until its clip removes it**.
- A port must run the clip's kind-8 event on the guard's own instance. A guard that stays in the world after its
  knock-out keeps triggers such as v_gauntlet's 139753 occupied (missions.md 4.1a, lasers 2).

## 4c. The guard hit routine, its masks and the dodge decks [X]

One routine, `0x00251C08`, receives a hit for all of the guard family (classes 58 to 67). It gets the hit record of class 196: kind (+0x20), amount (+0x24), reaction bits (+0x50, script ID 1495).

**Reaction bits**, set from the target's option 53 for the kind before the routine runs, or by a script on event 12:

| Bit | Reaction |
|---|---|
| 2 | special kinds only (sleep, launch and similar) |
| 4 | small hit: the clip of option 277 plays over the current action; task event 15 is broadcast |
| 8 | the ordinary reaction (state 5); its job broadcasts task event 15 as it starts (`0x0016D058`) |
| `0x20` | the big reaction (state 6); its job broadcasts 15 as it starts (`0x0016D0E0`) |
| `0x10` | defeat (state 7); its job broadcasts 16 (`0x00232C38`) |

**Order of the tests:**

1. No bit of `0x3E` set: ignored. Also ignored: a hit while the guard is carried or busy (+0x35C, +0x180, state 59),
   and a class-89 body that the guard itself fired.
2. The state masks, below.
3. With script ID 481 (+0x4C8) true, kinds `0x2000` and `0x4000` go to a separate reaction.
4. With script ID **389** (+0x2C4) true, the **amount becomes 0**. The reaction still happens.
5. Special kinds: `0x80000` lowers a separate counter (+0x1028; the sleep dart [I from the reference's older build]);
   `0x200000` with bit 2 lowers health but never below 5 and launches the guard; `0x400000` and `0x800000` set
   guard modes 14 and 12.
6. Health (940) falls by the amount. At 0 or less the reaction is defeat. Otherwise the strongest bit left decides:
   `0x20`, then 8, then 4. A direction test can raise a hit to `0x20`, and a guard with no clip for the big reaction
   falls back to 8.

The adaptive difficulty value ([saving.md](saving.md) 3) plays no part in the damage.

**State masks.** While a guard is already reacting, a hit is swallowed unless its kind shares a bit with the mask of
that state:

| Guard state | Field | Option (script ID) | Default | Kinds let through by the default |
|---|---|---|---|---|
| 5, ordinary reaction | +0x370 | 272 (399) | `0x0020F800` | `0x200000` and `0x800` to `0x8000` |
| 6, big reaction | +0x374 | 273 (400) | `0x0229FF7E` | everything except `0x1`, `0x80`, `0x20000`, `0x40000`, `0x100000`, `0x400000`, `0x800000`, `0x1000000` |
| 7, defeated | +0x378 | 274 (401) | `0x0000F800` | `0x800` to `0x8000` |

- In states 5 and 7 a second hit is also swallowed when the hit that started the reaction already matched the mask:
  one follow-up per reaction.
- State 5's mask is skipped for a hit with bit `0x10`. All three are skipped for a hit from a class-85 or class-86
  character.
- On the disc only option 272 is ever set, twice, to 6144 (`0x1800`); 273 and 274 never are [D]. Every other guard
  has the defaults, which the start-up code around `0x002508F8` writes.

**Dodge decks (option 372, script ID 499).** This settles the open option 372.

- Arguments: attack index (0 or 1), two weights at difficulty 0, two weights at difficulty 1, and a mask of kinds.
  A guard keeps up to 8 decks (+0x11E8).
- The weights are blended by the adaptive difficulty value, and fill a shuffled 32-card deck (`0x00257B80`);
  `0x00257CB0` deals the next card. A card is 0 (do nothing) or 1 (dodge).
- A card is dealt when an attack's warning trigger gains a guard (`0x0027F6A0`, `0x00257A70`), unless the guard is in
  state 5, 6, 7 or 35. Card 1 sends AI message 19. *Interpretation:* message 19 is the dodge; the boss's effect
  `xps_lion_dodge` supports it [I].
- The common value (3, 1), (1, 1) means a 25 % chance rising to 50 % with difficulty. The Venice boss uses (1, 0) in
  the tar, never dodging, and (0, 1) outside it, always dodging ([missions.md](missions.md) 4.1a).

## 4d. A guard the Guru rides [X]

A ridden guard is in guard state **65**. The job for it (`0x001F5AE0` to `0x001F6494`) starts with task event 26 and
ends with task event 27. Its input comes from the rider's pad; buttons are tested with a repeat time of 0.15 s.

**Kinds of mount** (option 368, script ID 495, +0x11CC) [D for the values]: 0 for nearly every guard and swarmer,
**1** for the wolf (`npc_wolf`), **3** for the shark (`npc_mutant_shark`). No template uses 2.

| Input | Effect |
|---|---|
| left stick | the guard turns towards the stick's direction, seen from the camera (`0x00257D78`). Centred: he keeps his heading |
| nothing | **he runs on all the time.** Only a kind-2 mount would stop when the stick is centred |
| Triangle (`0x10`) | the Guru gets off. Not on a kind-1 mount: **the wolf cannot be left** |
| Cross (`0x40`) | the guard jumps, if he has an animation for state 65 with state 21 and has stood on something within the last 0.1 s [I for the ground test] |
| Square (`0x80`) | the guard makes the attack named by option 369 (script ID 496), if it is set and he is not attacking already |

- The kind-3 mount steers by rate: the stick's sideways part sets a turning speed.
- A bounce pad (event 8) throws the mounted guard as it throws a player.
- **Running into a wall hurts him** (`0x001F6300`). It counts when a surface he touches is steep (the height part
  of its normal is at most 0.7) and he faces it nearly head-on: the cosine between his heading and the normal is
  below −0.7 − 0.2 × f, kept within −0.9 to −0.7, where f is the adaptive difficulty value ([saving.md](saving.md)
  3). He then takes a hit of kind `0x200` with amount **10** from himself (`0x001F60E8`).
- When the rider is gone he runs on in state 65 until something ends it. So a test for state 65 is also true for a
  guard who has just been left [I].

### 4d.1 Getting on

**There is no fixed distance or angle.** The Guru jumps, and while he is in the air a press of **Circle** (`0x20`)
looks for a mount point he can reach by a smooth curve. The rule is the general one of
[interactables.md](interactables.md) 5b; this is what it means for him.

- **What he can catch** [X]: only mount points (his mask is `0x3080`, his user bit 8).
- **A mount point** is an object of class **122** inside the guard's template, nearly always with ID **24818** [D].
  A creature without one cannot be ridden. The guard may be awake, alerted or unaware: no state is tested. It must
  not have a rider already.

  | Creature | Mount point in its frame | Creature | Mount point in its frame |
  |---|---|---|---|
  | wolf | −81, −42, 7 | doberman | 39, 1, 52 |
  | kangaroo | −55, 0, −72 | hound | −24, 0, 48 |
  | shark | 11, 3, 54 | ram | 62, 53, −20 |
  | tiger | 17, −56, 10 | elephant | −29, 1, −87 |
  | dingo | −35, 1, −91 | gator-crab | −37, 6, −83 |

  The positions are in the frame of the part they hang on. The small swarmers (rabbit, monkey, pig, squat, ecto,
  endo) and the hopping vampire have one too [D].
- **Circle must be pressed in the air**, on that very frame: an earlier press is not remembered. A press that finds
  nothing does nothing, so he may press again in the same jump.
- **How far he reaches** follows from the cost rule. For a guard standing still, with T the flight time
  ([interactables.md](interactables.md) 5b), he reaches a horizontal distance of:
  - (2,500 × T) ÷ 6, if he has no horizontal speed;
  - (2,500 + 3 × v) × T ÷ 6, if he moves straight at the mount point with speed v.

  Worked out from the rule for v = 515, by the angle between his movement and the direction to the mount point [I]:

  | Moment of the press (mount point below him, his vertical speed) | T | No speed | 0° | 45° | 90° | 135° | 180° |
  |---|---:|---:|---:|---:|---:|---:|---:|
  | just after take-off (0, 989) | 0.869 | 362 | 586 | 476 | 278 | 166 | 138 |
  | rising (150, 560) | 0.784 | 326 | 528 | 429 | 251 | 150 | 124 |
  | at the top (215, 0) | 0.840 | 350 | 566 | 460 | 269 | 161 | 133 |
  | falling (150, −544) | 0.597 | 248 | 402 | 327 | 191 | 114 | 95 |
  | about to land (0, −989) | 0.181 | 75 | 121 | 98 | 57 | 34 | 28 |

  A guard walking towards him is caught from farther, one walking away from nearer. A build may use the table as a
  check, not as the rule.
- **On arrival**, when T is over, he sits on the mount point and task event 26 follows (state 65 above) [X].
- **From guard to guard.** Triangle gets him off with an ordinary jump (`0x0022D318`), so Circle in that jump takes
  him to the next guard. Circle does nothing while he rides.

## 4e. Pools: who owns a guard copy, and when it is free [X] [D]

A guard group is a **pool**: a group with N instances gives N rows (five for the dingoes, group 46470, and three for
the kangaroos, group 119107, in `o_ext`). A placement (class 8) owns a row only while it holds it.

**How free a row is** (`0x001FB620`), from least to most:

| Score | The row |
|---:|---|
| 0 | is locked (method 1209) |
| 1 | is in the world, with its root in the running update list |
| 2 | is in the world, but not in that list |
| 3 | has all its objects out of the world |
| 4 | belongs to no placement |

- A request always takes the row with the highest score (`0x001FBA28`).
- **825** (a spawn, `0x001FBE30`) needs a score of at least **2**. If there is none it returns nothing.
  It also returns nothing unless the group has exactly one root object. On equal scores the last row examined wins.
- **1207** (`0x001FBF08`) returns the placement's current copy if it has one. Otherwise a score of **1** is enough, so
  it can take a visible, unlocked guard away from another placement.
- A row that is taken from another placement is first detached from it (`0x001FB710`).
- A placement of mode 1 that already has a row uses only that row again, and only from score 3 up.
- **1211** (`0x001FC0E0`) gives the row back: the copy leaves the world and the row scores 4. 1210 only unlocks.
- A guard that is knocked out and has left the world (4b) scores 3. **He is free without any call.**

**The hub spawners** (class 141). Objects **46466** and **15726** in `o_ext` are spawners, not placements:

| Option | Meaning | 46466 | 15726 |
|---:|---|---|---|
| 1499 | guards at once | 2 | 3 |
| 1500 | the placements it takes them from | 133596 (dingo) | 119107 (kangaroo), 122885 (dingo) |
| 1504 | range | 5,000 | 4,000 |
| 1497, 1498 | where they appear (paths, points) | | |

- It gives new guards one at a time, at least 1 s apart (`0x001992D8`).
- It lets a guard go when he is out of the world, when his route object is, or when he has not been relevant for 8 s
  (`0x001995B8`). A guard who dies frees his slot (`0x00199F80`).
- It lets **all** of them go while the player's current object is a safe house (class 69).
- **When the spawner itself leaves the world it lets every guard go** (`0x0019A030` → `0x00199118`): each copy is
  removed from the world and its row given back (`0x001FC118`, `0x001FC0E0`). So the rows score 4 at once.

**So in `m2_feed_croc`** (missions.md 9.9) the job's module calls method **42** (remove) on 46466, 15726, 46839 and
120937 when the job starts. That empties both pools, and generator 120977 can take the copies through its placements
135810 to 135818. When the job stops, method 41 puts the spawners back and they fill up again. A port that only
stops the spawners' updates, or only hides the guards without giving the rows back, leaves the generator with
nothing. [D for the calls; I for the link from method 42 to the spawner's own leave-world code, which was not followed
through every step or checked in play]

- Every 1983 seconds the generator counts its members that are in the world and not in state 7. If there are fewer
  than 1981 it goes round its placements with 825 until one gives a copy.
- Not examined: the mode-1 placements of the same groups (120941, 120942, 120982, 120201 to 120208).

## 4f. The disguise and the password [X]

**How a guard judges somebody he sees** (`0x002544E0`). His detector sees a disguised Sly as before. What changes is
the answer to "who is this":

| Answer | Meaning | What the guard does |
|---:|---|---|
| 0 | belongs here | leaves him alone |
| **1** | **a stranger in uniform** | asks for the password |
| 2 | an enemy | chases and attacks |
| 3 | a target of a listed class (+0x3CC) | as 2 |

Sly gets 0 or 1 instead of 2 only when all of these hold:

1. He wears a costume **made for this episode** (`0x00156D48`): the number on the costume part (+0xEC) equals the
   world's episode number, or is −1. By their texts, 38 works in Venice, 39 in China and 40 in Blood Bath Bay [D].
2. The guard's script ID **509** (+0x11B8) is false. A script sets it to make a guard see through the disguise.
3. Nobody is after him already: the count behind his +0x1160 is 0 [I for its meaning].

Then the guard's script ID **493** (stream option 366, +0x11C0) decides:

| 493 | Uses [D] | Rule |
|---:|---:|---|
| −1 | 8 | always 0: never asks |
| 0 | all others | 1 until he has accepted the password, then 0 for good (until the guard is reset) |
| 1 | 7: six in c_ext, one in v_ext | as 0, but he forgets it when he no longer has Sly in his detector, and asks again |

"Accepted" is a value on the guard (+0x11BC), cleared when the guard is reset. A guard who has accepted greets Sly
with a line when he sees him, at most every 5 s (not with 493 = 1).

**The password** (AI job 231, `0x0018B700`; step routine `0x0018BB20`). It starts by itself when a guard's answer
is 1, if Sly stands on something [I] and is not already talking to a guard. Sly is held in his states 21 and 22.

| Step | What happens | Next |
|---:|---|---|
| 0 | 0.1 s | 1 |
| 1, 2 | the guard hails him, and says the password. One of the episode's passwords is chosen (8 each in Venice and China) | when each line ends |
| 3 | the four buttons are shown, one every 0.33 s | 4 |
| 4 | the display closes; presses already count | 5 |
| 5 | Sly repeats the four buttons. The first may take 1.5 s, each next one **0.75 s** after the one before | all four right, or one wrong: 6. Too slow: 12 |
| 6 | 0.5 s | right: 7. Wrong: 9 |
| 7 | Sly says the password | 8 |
| **8** | the guard accepts him (+0x11BC = 1) and answers | end: **task event 80** |
| 9, **10** | Sly says it wrong; the guard answers | end: **task event 81** |
| 11 | broken off, for example by a hit | end: no event |
| **12** | the guard answers that he was too slow | end: **task event 81** |

- **Task event 80** therefore means "this guard has accepted the password". 80 and 81 carry the **guard** as their
  object.
- **After 81 the game takes the costume off** (`0x0018BEC4`). The guard now sees plain Sly.
- **Venice's passwords** (`0x321AA0`: the line, then four pad bits; `0x10` triangle, `0x20` circle, `0x40` cross,
  `0x80` square). The first two are (634: `0x80`, `0x40`, `0x80`, `0x80`) and (635: `0x20`, `0x20`, `0x40`,
  `0x40`). China's start at `0x321B40`, Blood Bath Bay's at `0x321BE0`.

## 4g. What a guard watches: script IDs 407 to 411 [X]

A guard has a view zone (class 15) with a list of up to 32 **watched objects**. Each entry has a priority and a state,
0 = not seen. The IDs work on the guard and on the zone alike.

| ID | Arguments | Effect |
|---:|---|---|
| 407 | class, priority | watch every object of the class (`0x0016FE30`); at most 8 classes |
| 408 | class | stop watching that class |
| **409** | object, priority | **watch this object** (`0x00170018`): it leaves the "never watch" list, joins the "always watch" list (at most 8), and gets an entry with the priority and state 0 |
| 410 | object | the opposite: off the "always" list, onto the "never watch" list, entry removed (`0x001701B0`) |
| 411 | — | empties all of it: classes, both lists, entries (`0x00170328`). On a guard also the lists "never a target" (412) and "enemy" of classes |

- When it is set up a guard watches **class 51** (the crew) with priority **4** and **class 86** with priority **5**
  (`0x00250F08`). An object on either list is left out of the class rule.
- An entry's state changes by the ordinary sight test. A change raises script event 31 on the zone, and task event 18 for
  "seen" or 19 for the others, with the guard as its object.
- **The guard's target** is chosen among the seen ones (`0x00253FB0`): first how hostile he is to it (`0x002544E0`: a
  class on his "enemy" list, room for 2, ranks above everyone else; one on the list of 412 is no target), then the
  **higher priority**, then the smaller distance.
- Watching alone does not make him an enemy of the object.
- Uses [D]: three. The queue of guards in c_ext runs 411, then 409 with the wanted object and priority 0, then sets
  457: he watches nothing else. The placement 68716 (c_ext) runs 409 with object 68717 and priority 3.
- 39 on a guard is the general method: scripts.md 5.1.

## 4h. Attack objects (class 142) and how a guard chooses one [X] [D for the values]

They are the action objects of [../sly2/guards.md](../sly2/guards.md) 6.1, with new option numbers. A guard has up to 8:
option 265, script ID 392 to add one, 393 to empty the list. 500 of them are on the disc.

| Option | Meaning | Default |
|---:|---|---|
| 397 | level distance to the target, from and to | 0 to 300 |
| 398 | height of the target above the guard, from and to | −5,000 to 5,000 |
| 399 | seconds before the next attack, drawn from this range when this one ends | 0.2 to 0.5 |
| 400 (degrees), 401 (radians) | how far the target may be to the side of the guard's nose | 10° |
| 402 | true: the guard goes on with what he is doing, for example running, and the attack plays on top | false |
| 403 | true: needs a clear line to the target | false |
| 404 | with 403: only something nearer than this blocks the line | no limit |
| 405 | open (62 attacks set it, most of them shots) | false |
| 407 (script ID 522) | false: not to be chosen now | true |
| 408 | the clip he plays, or a state machine whose states are alternative clips | — |

**Choosing** (`0x001A3BA8`). A guard near his target looks as follows:

1. No choice while an attack is playing, before the time of 399 is over, or while it isn't his turn (turn-taking,
   section 2).
2. Distance and height are divided by the guard's size.
3. The attacks are tried **in the order of the list**. The first that passes is taken. There is no draw: scripts that want
   chance allow one attack at a time with ID 522.
4. The angle to the side counts in full from a distance of **200** on; nearer, it is multiplied by distance ÷ 200. So a
   target that touches him is always "in front".
5. Last, the guard's own script is asked (event 27, with the attack's ID); false refuses it.
6. If none passes, he looks again after **0.25 s**.

An attack is over when its clip is over. What it hits, and when, is in the clip: it switches contact parts on and off.

**Thrown attacks of the swarmers in episodes 1 and 2** (`ecto_swarmer`, attacks 56506 and 56508) [D] [X]. The shot leaves
at a **script event (kind 12)** of the clip, not at events 13 and 14. Those only show (13) and hide (14) the piece in his
hand ([animation.md](animation.md) 2.3). Both clips take 2.0 s.

| Attack | Distance | Clip | Shots leave at | Projectile (class 89) | Speed |
|---|---|---:|---|---|---:|
| 56506 | 0 to 600 | 56531 | 0.83, 1.08, 1.33 and 1.58 s | `knife_ammo` | 1,700 |
| 56508 | 0 to 800 | 56529 | 0.83 s | `ground_flower_throw_ammo` | 700 |

- Each shot takes a free copy from the guard's pool (placements 56476, 24955); with none free, nothing is thrown. It
  starts at a marker on his hand (56474, 25063), with the marker's direction, and flies along the marker's own forward
  axis. It isn't aimed: only the guard's own turning points it at the target.
- **Knife**: no gravity (option 35 is 0), so it flies straight. It bursts at the first thing it touches, with a radius
  of 5. On world geometry it leaves a knife behind (`knife_in_ground`).
- **Flower**: falls with the default gravity. It sticks to what it lands on (rule 429 = 1 below), flickers, and bursts **2 s**
  after it was thrown.
- Neither sets a damage, so each burst does the default: **10**, kind `0x100`, once to each victim.

**The guards' guns** [D]. The pools on the guards (placement 8398 of `bullet_doberman`, `bullet_tiger`,
`bullet_hounddog` and `bullet`) replace their template's values: speed **10,000** (not 6,000), damage **5** (not
10), burst radius 5 for player characters and 100 for everything else.

**Projectiles of class 89 to 92 in general** [X: `0x0014BFB0`, `0x0014C4D8`, `0x0014C890`, `0x0014CBB8`, `0x0014CE20`]:

| Option | Meaning | Default |
|---:|---|---|
| 427 | burst radius for everything **except** the player characters (class 51) | 200 |
| 428 | burst radius for the player characters | 200 |
| 429 | 0: bursts at the first touch (a quarter of a second later if that is another projectile). 1: sticks to what it touches and waits for its time. It never sticks to a character or a guard (class 50), a carried object (113), another projectile, loot (116) or a turret (68) | 0 |
| 437 | the effect shown at the burst | none |
| 438, 439 | damage kind and amount | `0x100`, 10 |

- The burst reaches everything whose contact shape is inside the radius, except the projectile itself. The amount doesn't fall
  with the distance. The push goes away from the centre and upwards.
- Script ID 543 sets the time to the burst in seconds.


## 5. Test vectors [D]

- 65 class-58 records in 28 worlds; v_ext holds four templates (`doberman_guard`, `endo_swarmer`, `ecto_swarmer`,
  `npc_ape`).
- Option 937 values: 40 ×42, 100 ×12, 70 ×4.
- `0x346E04` (guard pocket record 1): (6, 12, 0.4, 30, 1263, 30, 1262, 15, 1260, 15, 1259, 5, 1266, 5, 1265).

## 6. Open questions

1. The meanings of the new options (367, 376 to 379, 948) and the roles of 264 and 255.
2. What makes noise 798, and the crew's unnamed noisy states (4.2).
3. Which pocket record each world uses.
4. Every [R] rule needs checking in the running game.
