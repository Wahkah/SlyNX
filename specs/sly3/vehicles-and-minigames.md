---
id: sly3-behaviour-vehicles-and-minigames
title: Sly 3 vehicles, turrets, hacking, locks and minigames - differences from Sly 2
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 USA (SCUS-97464), all 39 worlds walked; executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338
    used_for: records of classes 68 and 73 to 88 (every depth) with their worlds, groups and option values; option kinds and fields from the option table at 0x32CA80
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly3-Release/hack.cpp, turret.cpp, vehicle.cpp and game/gen (class and option correspondence tables)
    used_for: >-
      the Sly 2 to Sly 3 correspondence of classes and options (rows the reference scores 80 or more), and the
      statement that Sly 3 runs Sly 2's behaviour for these classes; marked [R]
  - kind: executable
    what: >-
      SCUS_974.64 machine code read on 2026-11-18: the function tables of classes 81 to 88 (class table 0x3409E0)
      compared with the plain solid's; their set-up and per-frame routines, the controller reads and the defaults
    used_for: section 7
  - kind: executable
    what: >-
      SCUS_974.64 machine code, second pass 2026-11-18 (hash checked): per-frame control of classes 82, 83, 84, 87
      and 88 (biplane routines 0x141580, 0x142E18, 0x144A50/0x144A70; raft 0x20EE58, 0x20FC58, 0x20F3C0, 0x20FB58;
      jolly boat 0x2100E8; swimmer 0x26C088, 0x26D470, 0x26DAB8; ships 0x216020, 0x216350, 0x219000, 0x219058) and the
      constant records they read (0x317530, 0x317550, 0x328B48 to 0x328BD0, 0x341FF0)
    used_for: sections 7.0.1, 7.2.1, 7.3.1, 7.3.2, 7.4.1, 7.5.1 and the second-pass open list in 7.6
  - kind: executable
    what: >-
      SCUS_974.64 machine code, third pass 2026-11-18 (hash checked): biplane computer flight 0x143E50, 0x144580,
      target choice 0x1448B0, threat choice 0x144640, firing 0x144E40, 0x144A90, 0x142D20; swimmer states 0x26C088
      to 0x26C390, 0x26D1E8, 0x26D450; ships 0x219000, 0x219058, set-up 0x2139D0, record routines 0x2151A0,
      0x215160, 0x215198, 0x217F10, 0x219420, 0x2194C0; option-table entries 1686, 1701 to 1703, 1954 to 1961, 1989,
      2005 at 0x32CA80; constants 0x3200D0 to 0x320110
    used_for: sections 7.2.2, 7.4.2, 7.5.2 and the third-pass open list in 7.6
  - kind: executable
    what: >-
      SCUS_974.64 machine code, fourth pass (hash checked): the ship's routines 0x2139D0 to 0x219500 (hits 0x214370,
      states 0x2159D8, computer steering 0x216680, field of fire 0x217650, broken guns 0x217F68, broadside 0x2183F8,
      shot 0x2185B0, aim point 0x218C00), the battle manager 0x219660 to 0x21A778, projectile set-up 0x14BFB0
    used_for: section 7.5.3
  - kind: executable
    what: >-
      SCUS_974.64 machine code, fourth pass (hash checked): the plane's routines 0x141058 to 0x1479A0 (flight step
      0x141870, states 0x141580, manoeuvres 0x143230 to 0x143AB8, contacts 0x1451C8, camera 0x147498), world
      defaults 0x25ACF8; world options 991 to 994 from the disc
    used_for: section 7.2.5
reviewed_by: pending
date: 2026-11-18
---

# Sly 3 vehicles and minigames

Read [../sly2/vehicles-and-minigames.md](../sly2/vehicles-and-minigames.md) first. Sly 3 keeps Sly 2's turret and
hacking classes (renumbered) and adds new driven machines: biplanes, ships, a raft, a jolly boat, a truck, remote
cars and a swimmer. The reference project carries over Sly 2's turret and hacking code but **does not implement
Sly 3's new machines**; for those this document gives the disc data and observable roles only, and their behaviour
is an open question. Tags as in [guards.md](guards.md). "Kind" is the option's value type and the object field it
writes, read from the option table ([scripts.md](scripts.md)); a value type of `0x2000` plus a class number is shown
as "object of class N" (*interpretation:* a reference that must be of that class [I]); option meanings without a Sly 2 counterpart are open.

## 1. Which job uses what [D] [O]

| Class | Sly 2 class [R] | Groups (records) | Worlds | Role [O] |
|---:|---:|---|---|---|
| 68 | 69 | `c_turret` (1, nested) | `c_ext` | a mounted gun |
| 73 | 71 | `hack_color_lock`, `hack_gravity_well`, `hack_shield…`, `hack_gateway`, `hack_dock` (11 + 2 nested) | `h_ext`, `h_hack`, `c_hall_a`, `c_hall_b` | hacking: fixed pieces (locks, wells, shields) |
| 74 | 72 | `hack_ship` (3), `hack_ship_multi` (1) | the same four | hacking: the player's ship |
| 75 | 73 | `hack_enemy…`, `hack_turret`, `hack_gunship`, `hack_eye_turret`, `hack_mouth_turret`, `hack_prince`, `hack_mp_…` (22) | the same four | hacking: enemies and turrets |
| 76 | 74 | `hack_bullet…`, `hack_ship_bullet`, `hack_mine`, `hack_black_hole` (16) | the same four | hacking: shots and mines |
| 77 | 75 | `hack_lock` (3) | `h_ext`, `c_hall_a`, `c_hall_b` | hacking: the exit lock |
| 78 | 76 | `h_ext_hack`, `c_hall_a_webcam`, `c_hall_b_stealing_thiefnet` (10, nested) | `h_ext`, `c_hall_a`, `c_hall_b` | the terminal that starts a hacking game |
| 79 | — | `o_lock` (2), `v_cell_lock`, `h_truck_lock` | `o_cave_a`, `o_cave_b`, `v_interpol`, `h_ext` | a lock opened by a minigame |
| 80 | — | `h_wall_safe`, `m_vault_controls` (3, nested) | `h_ext`, `m_vault` | a safe's or vault's controls |
| 81 | — | `o_truck_player` (1) | `o_quarry` | the truck the player drives |
| 82 | — | `h_biplane_hero_multi` (2), `h_biplane_enemy`, `m_biplane_hero`, `m_biplane_enemy` | `h_ext`, `h_dogfight`, `m_ext` | biplanes: the player's and enemies |
| 83 | — | `h_raft` (2) | `h_ext`, `h_sewer` | the raft |
| 84 | 77 (low confidence) | `p_jolly_boat` (1) | `p_ext` | the jolly boat |
| 85 | — | `c_rccar` (5), `m_van_suv`, `m_robot_car` | `c_ext`, `c_intro`, `c_tilt_hall`, `p_ext`, `m_ext` | the remote-controlled car and vans |
| 87 | — | `dmitri_swimmer` (2) | `p_dive`, `m_underwater` | Dimitri swimming |
| 88 | — | `p_boat_hero` (4), `p_boat_galleon_medium` (2), `p_boat_deaths_head`, `p_boat_galleon_small_battle`, `p_boat_galleon_medium_standin` | the four pirate worlds | sailing ships: the gang's and enemies |

The `…_multi` and `hack_mp_…` templates and the world `h_hack` belong to the two-player modes [I]. Sly 2's dance
(classes 68 and 121) and combat car have no Sly 3 counterpart on the disc [D].

## 2. Turret (class 68)

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 53 | method (2 args) | 2 | list (67108863, 0) ×1; list (256, 2) ×1 | 53 |
| 27 | method (0 args) | 1 | list () ×1 | 26 |
| 1094 | float pair at +0x1AC | 1 | (-0.78,0.78) ×1 | 1000 |
| 1095 | float pair at +0x1B4 | 1 | (-0.78,0.78) ×1 | 1001 |
| 1103 | bool at +0x1E4 | 1 | 0 ×1 | 1009 |
| 1104 | float pair at +0x1BC | 1 | (0.8,0.8) ×1 | 1010 |

As Sly 2 section 3 [R]: 1094 / 1095 are the tilt and pan limits (±0.78 rad here), 1104 the field-of-view range,
1103 the smoothing flag (0 here) [R for the meanings; D for the values].

## 3. Hacking (classes 73 to 78)

The rules are Sly 2 section 4 [R]. Option tables [D]:

Fixed pieces (73):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 8 | method (2 args) | 6 | list (2310, 76124) ×3; list (2312, -1) ×3 | 8 |
| 53 | method (2 args) | 5 | list (256, 2) ×5 | 53 |
| 13 | setter | 4 | 10000 ×4 | 13 |
| 937 | setter | 4 | 5 ×4 | — |
| 1552 | setter | 4 | 10 ×4 | — |
| 1553 | object of class 28 at +0x198 | 4 | 74150 ×4 | 1366 |
| 1557 | object at +0x1D0 | 4 | -1 ×2; 68931 ×2 | — |
| 1558 | setter | 4 | 3000 ×2; 2500 ×1; 2250 ×1 | — |
| 1559 | float pair at +0x1D8 | 4 | (200,1000) ×2; (0,500) ×1; (0,2000) ×1 | — |
| 39 | setter | 3 | 1 ×3 | 39 |

The ship (74):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 3 | method (2 args) | 12 | list (2319, 0) ×3; list (2317, 0) ×3; list (2318, 0) ×3 | 3 |
| 1563 | method (3 args) | 8 | list (2, 74176, 0) ×4; list (6, 9170, 0) ×4 | 1372 |
| 33 | setter | 4 | 5 ×4 | 33 |
| 34 | setter | 4 | 4 ×4 | 34 |
| 53 | method (2 args) | 4 | list (256, 2) ×4 | 53 |
| 937 | setter | 4 | 100 ×3; 20 ×1 | — |
| 1557 | object at +0x1D0 | 4 | 68931 ×4 | — |
| 1560 | float at +0x1E0 | 4 | 1 ×4 | — |
| 1562 | method (2 args) | 4 | list (74182, 74178) ×4 | 1371 |
| 1564 | type 0xE at +0x304 | 4 | 5702 ×4 | 1374 |
| 8 | method (2 args) | 3 | list (2463, -1) ×1; list (2464, -1) ×1; list (2477, -1) ×1 | 8 |
| 948 | setter | 3 | 74160 ×3 | — |
| 1566 | int at +0x284 | 1 | 16 ×1 | — |

Enemies (75):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 1574 | method (3 args) | 34 | list (3, 000000000000fa44, 0000000000401c45) ×12; list (1, 0000000000007a44, 0000000000000000) ×6; list (2, 0000000000007a44, 0000000000000000) ×6 | 1380 |
| 1569 | method (3 args) | 32 | list (4, 74176, 0) ×17; list (2, 15430, 0) ×10; list (5, 78415, 0) ×3 | 1375 |
| 53 | method (2 args) | 22 | list (256, 2) ×22 | 53 |
| 937 | setter | 22 | 30 ×9; 5 ×5; 100 ×2 | — |
| 1553 | object of class 28 at +0x198 | 22 | 74150 ×22 | 1366 |
| 33 | setter | 14 | 5 ×14 | 33 |
| 1570 | setter | 14 | 1 ×9; 0 ×3; 0.05 ×2 | 1376 |
| 1576 | float at +0x3A0 | 14 | 400 ×4; 750 ×3; 200 ×2 | 1382 |
| 1578 | type 0x9 at +0x3C0 | 14 | (1,-1,0) ×7; (1,-0.5,0) ×4; (1,0,0) ×3 | 1384 |
| 1571 | setter | 12 | 0.5 ×12 | 1377 |
| 5 | method (2 args) | 10 | list (2321, 1144750080) ×5; list (2321, 1147207680) ×5 | 5 |
| 1560 | float at +0x1E0 | 10 | 1 ×8; 0.2 ×1; 0 ×1 | — |
| 1575 | method (3 args) | 10 | list (2, 000000bf0000003f, 0000000000000000) ×9; list (1, c3f548c0c3f54840, 0000000000000000) ×1 | 1381 |
| 1552 | setter | 9 | 10 ×9 | — |
| 1555 | type 0x9 at +0x1B0 | 9 | (0,10,0) ×5; (0,20,0) ×4 | 1369 |
| 1556 | float pair at +0x1C0 | 9 | (0,1000) ×9 | 1370 |

Shots (76):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 13 | setter | 16 | 10000 ×16 | 13 |
| 33 | setter | 16 | 5 ×16 | 33 |
| 1553 | object of class 28 at +0x198 | 16 | 74150 ×16 | 1366 |
| 53 | method (2 args) | 4 | list (256, 2) ×4 | 53 |
| 1557 | object at +0x1D0 | 4 | 68931 ×4 | — |
| 1558 | setter | 3 | 4000 ×3 | — |
| 1559 | float pair at +0x1D8 | 3 | (20,1000) ×3 | — |
| 1587 | float at +0x1F4 | 3 | 0 ×3 | 1389 |

Lock (77):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 1591 | method (3 args) | 3 | list (1, 74225, 0) ×3 | 1392 |
| 1593 | object of class 3 at +0x1FC | 3 | 74224 ×3 | 1394 |

Terminal (78):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 1596 | method (4 args) | 20 | list (74352, 8, 3, 25.0) ×2; list (78455, 8, 3, 25.0) ×2; list (78457, 8, 3, 25.0) ×2 | 1398 |
| 39 | setter | 10 | 1 ×10 | 39 |
| 53 | method (2 args) | 10 | list (256, 2) ×10 | 53 |
| 69 | float at +0x90 | 10 | 500 ×10 | 67 |
| 86 | setter | 10 | 1 ×10 | — |
| 1552 | setter | 10 | 10 ×10 | — |
| 1553 | object of class 28 at +0x198 | 10 | 74148 ×10 | 1366 |
| 1597 | object of class 47 at +0x1F0 | 10 | 74378 ×10 | 1399 |

937 is the hit points option of Sly 3 (as for guards, [guards.md](guards.md)) [I]; 1553 names the hacking game's
controller object (74150 in all four worlds, 74148 on the terminals) [D]. New Sly 3 pieces: colour locks and keys,
gravity wells, black holes, shields, eye and mouth turrets, a prince [D]; their rules are in 3.1.

### 3.1 The hacking rules in Sly 3 [X] [D for the values]

The routines were found and read; the constants are Sly 2's
([../sly2/vehicles-and-minigames.md](../sly2/vehicles-and-minigames.md) section 4) unless given here.

- **Movement.** The ship aims for 1,000 units/s × stick, with a push record of (0, 5) at `0x00321FA0` ((0, 0.1)
  when flag 1565 is set) and a turning record of (25, 0, 0.25) at `0x00321F80`. A hit knocks it back by (300, 50,
  0), limited to 0 to 800 (`0x00321F20`, `0x00321F30`).
- **Shooting.** Deflecting the right stick turns the gun to that heading and fires for as long as it is held.
  Option 1566 snaps the heading to n directions (16 on the two-player ship; not set on Bentley's). A shot flies at
  2,000 units/s.
- **Ship states**: 0 idle, 1 driven, 2 hit, 3 docked, 4 held still, 5 pulled away by gravity, 6 destroyed. It can
  be hit only in 0 and 1. A hit gives state 2 until its clip ends. When health runs out it goes to state 6, and at
  the end of that clip the player counts as beaten.
- **Health and damage.** Default health is 10. Whatever has health deals its option **1552** (10 for nearly
  everything) to what it touches; shots deal 10.

  | Piece | Health |
  |---|---:|
  | the ship | 100, so ten hits |
  | small enemy, slow enemy, shield | 5 |
  | gunship, turret | 30 |
  | gravity ship (`c_hall_a`) | 40 |
  | carrier, dreadnought | 100 |
  | prince | 150 |

  These are the templates' values. **Correction:** some placements set their own, which count [D]:

  | Where | Piece | Health |
  |---|---|---:|
  | `c_hall_b`, round the prince | `hack_shield_prince` | **30** |
  | `c_hall_a`, round the gravity ship 78381 | `hack_shield_gravity_ship` | **25** |
  | `h_hack` (two players), round the boss | `hack_shield_prince` | **90** |
  | `h_hack` | gunship 92975 | **20** |

  The shields on Holland's carriers and dreadnoughts keep 5.
- **How near an enemy comes** (option 1574, state 3 = chase: distance to start, distance to give up) is 2,000 and
  2,500 on the templates, but 2,200 / 2,800 on the carriers and gravity ships, 2,500 / 3,000 on the dreadnought and
  the prince, and 10,000 / 15,000 on the small enemies of `h_hack`. Holland's turrets aim and fire within 1,400 to
  2,500, not the template's 1,000 [D].

- **Sides.** Two pieces with the same option 1557 (68931, the ship, for the ship and its shots) never hurt or pull
  each other.
- **Shots** die on any hacking piece they touch and on walls, except the bouncing kind. A turret's or gunship's
  shot flies at 750 units/s, an eye's or mouth's at 900, each × (1 − 0.3·d), d being the adaptive difficulty value.
- **Gravity wells and black holes.** A piece with option 1558 pulls every piece of another side toward it. The
  acceleration is 1558 × the victim's 1560 × (1 − (distance − inner) ÷ (outer − inner)), the last factor limited to
  0 to 1; inner and outer are option 1559. The sum of all pulls on a piece is limited to 4,500. Gravity well: 3,000
  within (200, 1,000); in maze 3 of Holland (115571) within (20, 500); in maze 2 (115590) 2,500 within (0, 500).
  Black-hole shot: 4,000 within (20, 1,000) on the template and for the turrets, but **2,800 within (10, 300)** for
  the one the ship fires (correction).
- **Colour keys and locks** [D, from their modules]:
  1. Touching a key (74263) hangs it behind the ship. Only one can be carried.
  2. Touching a lock (74248) of the same colour (option 2310: 76124, 76125 or 76126) uses the key up, plays sound
     594 and tells the lock's gate (option 2312).
  3. A gate (74229) opens after as many locks as its option 2320 says.
  4. A key dropped because the ship was lost goes back to where it started. A carrier (115511) holds a key and lets
     it go when it is destroyed.
- **Generators** (78434) release one enemy of the kind in option 2337, wait until it is gone, and release the next
  after a random time (option 2339, default 1.5 to 3 s; Holland's take 2.5 to 4, 3 to 4, 3.5 to 5 or 3.5 to 5.5 s).
  Carriers and the dreadnought also release enemies (option
  2327).
- **The end of a maze: the lock** (class 77). When the ship comes within **50 units** of the lock's marker 74224 it
  docks (state 3). At the end of the docking clip task event **74** is sent, and the clip calls the lock's own
  method, which starts the closing script. The lock needs no input and no code.
- The ship's module also holds two-player tools, all switched off (0) on Bentley's ship: 2316 a shield for 2 s
  (L1), 2317 a mine (R2), 2318 a black hole (L2), 2319 a gun that fires black holes.
## 4. Locks and safes (classes 79, 80) [D]

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 13 | setter | 4 | 4000 ×4 | 13 |
| 1602 | object of class 45 at +0x1D8 | 4 | object/id ×4 | — |
| 1603 | object of class 45 at +0x1DC | 4 | object/id ×4 | — |
| 1604 | type 0xE at +0x1E0 | 4 | d601 ×4 | — |

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 1610 | setter | 9 | 38241 ×3; 38239 ×3; 38231 ×3 | — |

*Interpretation:* 79 is the lock-picking minigame (Venice cell, Outback caves, Holland truck) [I] [O]. Class 80 is
the safe controller with its tumblers: combination, input and states in
[pickpocket-and-pickups.md](pickpocket-and-pickups.md) 6.1 [X].

## 5. Driven machines

None of these has a Sly 2 counterpart [R]. Options 33, 34, 35, 61, 62, 82, 83 are the shared physics options of
Sly 2's solid objects (35 = gravity: (0, 0, −4500) on the truck, −4000 on the jolly boat, −900 on the remote cars)
[R for the meanings; D for the values].

Truck (81):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 1617 | method (3 args) | 4 | list (0, 1134559232, 0000c8c200007042) ×1; list (1, 1134559232, 0000c8c200007042) ×1; list (2, 1134559232, 0000c8c200007042) ×1 | — |
| 33 | setter | 1 | 0 ×1 | 33 |
| 34 | setter | 1 | 0 ×1 | 34 |
| 35 | setter | 1 | (0,0,-4500) ×1 | 35 |
| 82 | setter | 1 | 1000 ×1 | 80 |
| 83 | setter | 1 | 100 ×1 | 81 |
| 937 | setter | 1 | 200 ×1 | — |
| 948 | setter | 1 | object/id ×1 | — |
| 1618 | object of class 45 at +0x1E0 | 1 | object/id ×1 | — |
| 1619 | object of class 45 at +0x240 | 1 | object/id ×1 | — |
| 1620 | object of class 45 at +0x2A0 | 1 | object/id ×1 | — |
| 1621 | object of class 45 at +0x300 | 1 | object/id ×1 | — |
| 1622 | float pair at +0x35C | 1 | (250,2000) ×1 | — |
| 1623 | object of class 45 at +0x364 | 1 | object/id ×1 | — |
| 1624 | float at +0x334 | 1 | 0.9 ×1 | — |
| 1625 | float at +0x32C | 1 | 3500 ×1 | — |

Biplanes (82):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 53 | method (2 args) | 6 | list (256, 2) ×3; list (512, 2) ×3 | 53 |
| 1701 | method (2 args) | 6 | list (37418, -1) ×2; list (37416, 24805) ×2; list (35487, 35510) ×1 | — |
| 1728 | setter | 6 | 35545 ×3; 35542 ×3 | — |
| 33 | setter | 5 | 0 ×5 | 33 |
| 35 | setter | 5 | (0,0,0) ×5 | 35 |
| 36 | float at +0x114 | 5 | 2000 ×5 | 36 |
| 1684 | type 0x1072 at +0x190 | 5 | 0 ×3; 1 ×2 | — |
| 1699 | object of class 133 at +0x240 | 5 | 6701 ×5 | — |
| 1738 | object of class 45 at +0x384 | 4 | 35411 ×3; 37456 ×1 | — |
| 8 | method (2 args) | 3 | list (1823, 24) ×2; list (2011, -1) ×1 | 8 |
| 32 | setter | 3 | 1 ×3 | 32 |
| 61 | float at +0xD4 | 3 | 1 ×3 | 59 |
| 1694 | float at +0x1B8 | 3 | 0.45 ×2; 0.6 ×1 | — |
| 1698 | object of class 8 at +0x23C | 3 | 37426 ×2; 35491 ×1 | — |
| 1702 | float at +0x27C | 3 | 9 ×2; 20 ×1 | — |
| 1703 | float at +0x280 | 3 | 10000 ×3 | — |

Raft (83):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 33 | setter | 2 | 0 ×2 | 33 |
| 34 | setter | 2 | 0 ×2 | 34 |
| 53 | method (2 args) | 2 | list (67108863, 2) ×2 | 53 |
| 61 | float at +0xD4 | 2 | 2 ×2 | 59 |
| 62 | float at +0xD8 | 2 | 0.5 ×2 | 60 |
| 948 | setter | 2 | 35613 ×2 | — |
| 1792 | object of class 45 at +0x200 | 2 | 21014 ×2 | — |

Jolly boat (84):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 33 | setter | 1 | 0 ×1 | 33 |
| 34 | setter | 1 | 0 ×1 | 34 |
| 35 | setter | 1 | (0,0,-4000) ×1 | 35 |
| 53 | method (2 args) | 1 | list (67108863, 2) ×1 | 53 |
| 61 | float at +0xD4 | 1 | 1.5 ×1 | 59 |
| 62 | float at +0xD8 | 1 | 0.5 ×1 | 60 |
| 937 | setter | 1 | 50 ×1 | — |
| 948 | setter | 1 | 7465 ×1 | — |
| 1778 | vector at +0x1A0 | 1 | (0.0001,0.005,0.015) ×1 | — |
| 1779 | float at +0x1B4 | 1 | 0.5 ×1 | — |
| 1783 | float at +0x1C0 | 1 | 25000 ×1 | — |
| 1784 | float at +0x1C4 | 1 | 1.2 ×1 | — |
| 1792 | object of class 45 at +0x200 | 1 | 21014 ×1 | — |
| 1793 | object of class 47 at +0x218 | 1 | 62595 ×1 | — |
| 1794 | object of class 3 at +0x21C | 1 | 35353 ×1 | — |
| 1795 | object at +0x27C | 1 | 62578 ×1 | — |

Remote cars and vans (85):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 1809 | method (3 args) | 28 | list (0, 1101004800, 000070c100002041) ×5; list (1, 1101004800, 000070c100002041) ×5; list (2, 25.0, 000070c100002041) ×5 | — |
| 1831 | setter | 10 | 35487 ×5; 35489 ×5 | — |
| 1832 | setter | 10 | 38616 ×5; 38618 ×5 | — |
| 33 | setter | 7 | 0 ×7 | 33 |
| 34 | setter | 7 | 0 ×7 | 34 |
| 35 | setter | 7 | (0,0,-900) ×6; (0,0,-2000) ×1 | 35 |
| 61 | float at +0xD4 | 7 | 1 ×7 | 59 |
| 82 | setter | 7 | 80 ×6; 260 ×1 | 80 |
| 83 | setter | 7 | 1 ×7 | 81 |
| 1810 | object of class 45 at +0x1E0 | 7 | 34733 ×7 | — |
| 1811 | object of class 45 at +0x240 | 7 | 34731 ×7 | — |
| 1812 | object of class 45 at +0x2A0 | 7 | 34729 ×7 | — |
| 1813 | object of class 45 at +0x300 | 7 | 34727 ×7 | — |
| 1814 | float at +0x334 | 7 | 0.19 ×5; 0.3 ×1; 0.75 ×1 | — |
| 1815 | float at +0x32C | 7 | 900 ×5; 1800 ×1; 1600 ×1 | — |
| 1816 | float at +0x330 | 7 | 900 ×6; 1800 ×1 | — |

Swimmer (87):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 32 | setter | 2 | 1 ×2 | 32 |
| 1919 | object of class 8 at +0x234 | 2 | 27729 ×2 | — |
| 1922 | object of class 133 at +0x240 | 2 | 6701 ×2 | — |
| 1923 | object of class 158 at +0x2C0 | 2 | 27682 ×2 | — |

Ships (88):

| Option | Kind [X] | Uses | Commonest values [D] | Sly 2 option [R] |
|---:|---|---:|---|---:|
| 1989 | method (4 args) | 92 | list (1, 44948, 37194, 44934) ×5; list (1, 44946, 37194, 44934) ×5; list (1, 44944, 37194, 44934) ×5 | — |
| 2005 | method (1 args) | 72 | list (0000fac400803bc4000048c3) ×9; list (0000fac400803b44000048c3) ×9; list (008009c400007ac4000096c3) ×9 | — |
| 1954 | method (1 args) | 18 | list (4) ×9; list (2) ×9 | — |
| 1955 | float at +0x4 | 18 | 750 ×5; 3000 ×5; 1000 ×4 | — |
| 1956 | float at +0x8 | 18 | 10000 ×18 | — |
| 1957 | float at +0x28 | 18 | 0.1 ×9; 0.5 ×9 | — |
| 1958 | type 0xB at +0x1C | 18 | (0.1,0,0.25) ×9; (0.6,0,0.25) ×9 | — |
| 1959 | float at +0x18 | 18 | 0.9 ×10; 1.58 ×4; 0.8 ×4 | — |
| 1960 | type 0xB at +0xC | 18 | (1.4,0,0.1) ×18 | — |
| 1961 | method (0 args) | 18 | list () ×18 | — |
| 2013 | method (1 args) | 16 | list (48) ×8; list (88) ×8 | — |
| 8 | method (2 args) | 15 | list (2157, -1) ×4; list (2156, -1) ×4; list (2160, 44708) ×4 | 8 |
| 2014 | method (1 args) | 10 | list (50623) ×5; list (51594) ×5 | — |
| 53 | method (2 args) | 9 | list (256, 2) ×9 | 53 |
| 1968 | method (2 args) | 9 | list (250, 250) ×4; list (100, 100) ×3; list (200, 200) ×2 | — |
| 1979 | float at +0x220 | 9 | 4500 ×5; 4000 ×4 | — |

*Interpretation* [I]: the truck, biplanes, ships, raft and jolly boat are driven by the player in their jobs; the
remote car (`c_rccar`) is Penelope's; the swimmer is Dimitri's diving form. Which job drives which needs the
task records (missions).

## 6. Open questions

1. The behaviour of the classes in section 5 is read in section 7 as far as listed there; 7.6 names what is left.
2. Whether the two-player hacking modes are reachable from the menus.
3. The meanings of the options marked "—".

## 7. Executable findings: driven machines (classes 81 to 88)

From the machine code of SCUS_974.64 (hash checked), 2026-11-18. Each class's own routines were found by comparing
its function table (from the class table at `0x003409E0`) with that of the plain solid object; the defaults below are
the values a machine's set-up routine writes before its options are read, so a disc option (section 5) overrides
the default at the same field. Field offsets are given only to tie defaults to the options of section 5 [X].
Controller buttons use the 16-bit mask of the dialogue spec: L2 1, R2 2, L1 4, R1 8, Triangle 16, Circle 32,
Cross 64, Square 128, L3 512 [X for the masks used; I for the button names].

#### 7.0.1 How the controller is read (second pass)

All five machines below read the same controller record as the truck: a pointer at object +0x134. In it, +0x0 and
+0x4 are the left stick's x and y, +0x8 the left stick's magnitude, +0xC and +0x10 the right stick, and +0x18 the
held-button mask (masks as in the introduction to section 7) [X]. A shared routine (`0x001A7A80`) answers "was a
button of this mask pressed within the last t seconds", and is how most presses are taken (t = 0.15 s or 0.1 s
below) [X]. A machine may read the controller of the object that drives it rather than its own (noted per
machine) [X].

### 7.1 Truck (81) and remote cars (85)

The two classes share one field layout and one control scheme (set-up `0x00279DD8` and `0x00203C18`; per-frame
control `0x0027A0B0` and `0x00204048`) [X].

| Field | Option (section 5) | Default | Disc values | Meaning [X unless marked] |
|---|---:|---:|---|---|
| +0x32C | 1625 (truck), 1815 (cars) | 1,100 | truck 3,500; cars 900, 1,800, 1,600 | **target speed** forward while Cross is held |
| +0x330 | 1626 (truck), 1816 (cars) | 700 | truck 2,500; cars 900, 1,800 | **target speed** in reverse while Circle or Square is held |
| +0x334 | 1624 (truck), 1814 (cars) | 0.8 | truck 0.9; cars 0.19, 0.3, 0.75 | steering limit in radians |
| +0x338 | 1631 (truck) | 1.5 | truck 10 | grip (below) |
| +0x35C, +0x360 | 1622 (truck) | 250, 2,000 | 250, 2,000 | the range of impact speeds that show the landing effect (below) |
| +0x3C0 | — | 100 | — | look-ahead along the followed curve (computer driving) |

Control, by the machine's mode word (+0x3B0) [X]:

- **Mode 1, driven by the player.** The steering angle eases toward −(stick x) × steering limit, through the
  smoothing record at `0x003292E8`. Cross sets the forward target speed; otherwise Circle or Square sets the
  reverse one; with neither the target is 0, so the machine brakes. On the remote cars, a press of L3 (counted for 0.15 s) plays sound 42 (a horn
  [I]); the truck's routine has no L3 check.
- **Modes 2 and 3, computer driving.** The machine finds the nearest point of its curve (+0x3B8), looks ahead by
  +0x3C0 along it, and steers toward that point by the angle atan2 of its local offset (mirrored in mode 2), wrapped
  to ±π and limited to ± the steering limit.
- **Mode 0** sets steering and target speed to 0, so the machine brakes. The physics runs as in every other mode
  (7.1.1). It is also the mode after loading: the truck's set-up (`0x00279F00`) enters mode 0 itself. Changing the
  mode (`0x0027C860`) starts or stops the engine sounds, notes the time and, for modes 2 and 3, finds the nearest
  curve point. It changes no gravity, velocity or constraint.
- The resulting steering angle is written to the wheel parts; the four wheel objects are options 1618 to 1621
  (truck) and 1810 to 1813 (cars), class 45 [D].
- The cars' engine sound falls off from 150 to 1,000 units (`0x00204E00`) [X]. Option 35 gives the gravity (truck
  −4,500, cars −900 or −2,000) [D].

#### 7.1.1 How the truck's wheels and drive work [X] [D for the values]

Read from the truck's force routine (`0x0027ADC8`) and its wheel routine (`0x0027C2F8`). An earlier pass called
options 1625 and 1626 forces; they are speeds the drive aims for. The remote cars have their own copy of this
routine, which was not compared line by line.

- **Wheels.** Option 1617 gives, for wheel i (0 and 1 in front, 2 and 3 behind), the radius (320) and the travel of
  its suspension (−100 to 60). Each wheel tests for ground along its travel; its compression c is how deep it is
  pressed in, and u is c divided by the length of the travel, limited to 0 to 1.
- **Suspension.** Each wheel on the ground pushes the body along its own up direction, at the wheel, with an
  acceleration of 90·c·u² + 15·v·(0.25·u + 0.75·u²), where v is the speed at which body and ground close. A
  negative result counts as 0. The sum over the wheels is the **load**.
- **Grip.** The horizontal acceleration available to the tyres is grip (option 1631) × load ÷ mass, at most
  **11,250**. With no wheel on the ground it is 0, so nothing the player does has an effect in the air.
- **Steering takes its share first.** The wanted turning rate is the forward speed (at most 1,000) × steering angle
  ÷ wheelbase. The turning rate moves to it as fast as the grip allows, acting at a quarter of the wheelbase. What
  this uses is taken off the grip.
- **Drive takes the rest.** The wanted velocity is the target speed along the truck's heading, with no sideways
  part. The acceleration that would reach it within the frame is limited:
  - speeding up: a curve over r = speed ÷ top speed (0 to 1), option 1628 = (4,000, −500, 0): **4,000 − 500·r**,
    kept inside option 1629 (0 to 8,000). Default curve 2,500 − 1,500·r inside 0 to 2,500;
  - braking or changing direction: option 1630, not set on the disc, default **3,500**;
  - the whole horizontal vector, sideways part included, by the grip that is left. The truck skids when the
    sideways part alone needs more.
- **Wheels as seen.** The front wheels roll with the ground speed ÷ radius. The rear wheels turn at target speed ÷
  radius while they are more than a quarter slower than that (they spin), else with the ground. Option 1635 (0
  here; default 0) adds an extra spin to the rear wheels.
- **Ramming parts.** Two contact parts, one in front and one behind, are switched on only above 600 units/s forward
  or backward. So the truck hurts what it hits only at more than that speed.
- **Landing effect** (option 1623, effect 124903): shown with a camera jolt when a contact's speed lies in option
  1622's range, and only once until the truck has been upright (up direction above 0.5) again.
- **Player rumble.** While Cross, Circle or Square is held, every 0.25 s a weak motor pulse that is stronger the
  slower the truck goes.
- **Triangle** plays option 1643's sound (786, the horn [I]) while held, if the last one ended at least 0.25 s ago.
- Options 1637 to 1642 are the engine, skid and suspension sounds (781 to 785 and 405) [D for the values, I for the
  split]. Option 1632 is the mode, 1633 the curve and 1634 the look-ahead of computer driving. Option 1636 presets
  the target speed.
- The truck's heat, tyres and flip belong to its script, not to the class: [missions.md](missions.md) 9.5.

**The truck before script 2708 starts it (world 9, truck 120533).** Nothing was found that holds it still:

- **Its physics runs.** The force routine never reads the mode: gravity, wheels, grip and the brake all work in mode
  0. The per-frame routine also wakes the truck every frame. [X]
- **It isn't fixed.** The record leaves both constraints (options 33 and 34) at 0, free, and its gravity is (0, 0,
  −4500). Command `0x22` clears its velocity and spin and changes nothing else ([scripts.md](scripts.md) 7.3), so
  hook 120592 has no constraint to free. It only lowers the gravity to −2000 for the jump. [D] [X]
- **No ledge solid.** Under the marker and under all four wheels the only surface near the truck is the level object
  (OID 1). [D]
- **The marker places the body transform, not the root.** The truck's trailing references are (1, 2, 2)
  ([transforms.md](transforms.md) 1). Transform 2 is **600.54 above the root** (−558.79 + 1159.33), and the wheels are
  309 below transform 2. The root lies near the ground (18 above it where the truck is loaded). So with `0x22` the root
  must end up 600.54 **below** the marker, or the truck starts 600 too high. [D] [X]
- **The pose at marker 120590.** Only the marker's heading is used (−28.4°). Its 15° of nose-up pitch, which
  follows the ramp, is dropped [X]. The ramp's surface is at about 3050 and 3070 under the front wheels, and their
  hubs are at about 3070. So the front wheels start about 320 deep, far beyond their travel. The rear wheels are past
  the ramp's lower edge, with the cliff face 1,450 to 1,600 below them. [D]
- **When it starts.** Both `0x22` commands run in the same frame. The first camera key lasts 7 s and the second waits
  for it, but the script goes on as soon as the second one *starts*. So hook 120592 comes **7.0 s** after the
  placing, not after a further 2.3 s ([scripts.md](scripts.md) 7.3, `0x45`). [X] [D]
- **`0x22` never snaps the truck to the ground.** The scripts give 120590 and 120604 with the ground flag 0, and the
  handler changes nothing in the pose for a vehicle. The body transform is the point that counts, for both. [X] [D]
- **The pose at marker 120604 is right as it stands** [D]. The marker is at (42, 1187, **−49**). The floor below it is at
  **−701** (object 121710; −684 with 121711, which takes its place later in the episode). The root lands at −650, and the
  wheels' lowest points at −683: 18 above the floor. The copy as loaded has its root at −684. If the truck ends up
  deep in the ground here, the marker's height or the surface under it was read wrongly. Above the floor at this
  point lie only the water (class 101, about −565), parts of drill 120587, and barrier 120637 (class 97, top at
  −157). That barrier stops class 51 only (option 512) and enters the world with task 2709, so it is no ground for the truck.
- **So the two markers don't share a fault.** At 120590 the depth of 320 is real: the marker hangs over the outer edge of
  the ramp. Under its middle is not the ramp but the cliff's outer face, which falls away at 64° (2516 under the
  body, 1542 at the rear wheels). Only the front wheels are over the ramp's surface. [D]
- **Where the truck is during these 7 s doesn't matter for what follows**: hook 120599 sets its position, rotation,
  velocity and spin afresh. Only the camera shot from 7.0 s to the cut shows it coming over the edge. [D]
- **Open:** what the truck does in those 7 s in the original. A wheel's push grows with its depth without a limit
  (only u stops at 1), so this pose is pushed up hard, and it has no support behind. The code gives no reason for it to
  stay. Until it has been watched in the original, keeping the truck at the marker until 120592 is a stand-in [I].
### 7.2 Biplanes (82)

Set-up `0x00141058` writes these defaults (angles in radians: exactly 15°, 30°, 65° and 70°) [X]; the flight model
is in 7.2.5.

| Field | Default | Option and disc values [D] |
|---|---:|---|
| +0x19C | 1,800 | — |
| +0x1A0 | 1.6 | — |
| +0x1A4 | 0.7 | — |
| +0x1A8 | 10,000 | — |
| +0x1AC | 1.22173 (70°) | — |
| +0x1B0 | 1.13446 (65°) | — |
| +0x1B4 | 0.261799 (15°) | — |
| +0x1B8 | 0.523599 (30°) | 1694: 0.45, 0.6 |
| +0x1BC | 2 | — |
| +0x1C8, +0x1D4 | 0.8, 0.6 | — |
| +0x1F0, +0x1F4 | 0.25, 4,000 | — |
| +0x27C | 10 | 1702: 9, 20 |
| +0x280 | 15,000 | 1703: 10,000 |

#### 7.2.1 Per-frame control (second pass)

The biplane's per-frame routine dispatches on a control mode at +0x198 [X]:

| Mode | Routine | What it is |
|---:|---|---|
| 0 | `0x00142E18` | flown by the player |
| 1 | `0x00143E50` | flown by the computer: picks a target, aims with the projectile-aim predictor and fires [X for the calls; I for the role] |
| 2 | `0x00144580` | flies toward a point (formation or path following) [X for the calls; I for the role] |

Player flight (mode 0) [X unless marked]:

- **Throttle.** The forward speed command (+0x400) is the cruise speed at +0x19C (default **1,800**). Holding
  **Cross** multiplies it by +0x1A0 (default **1.6**, so 2,880) and holding **Square** by +0x1A4 (default **0.7**,
  so 1,260), each only when its enable flag (+0x3CC for Cross, +0x3D0 for Square) is set.
- **Stick.** The left stick is read; when another plane has taken over the steering (+0x4BC, 7.2.5), that player's
  right stick is read instead. Each axis is multiplied by a control-authority factor (0 to 1; 1
  except in manoeuvres, 7.2.5), and an axis below **0.2** in
  magnitude counts as 0.
- **Bank and heading.** Stick x sets the bank command to x × +0x1B0 (default **65°**) and moves the heading target
  to the current heading − x × +0x1B8 (default **30°**; option 1694 sets 0.45 or 0.6 rad on the disc).
- **Pitch.** Stick y sets the pitch target to the current pitch + y × +0x1B4 (default **15°**), limited to
  ±+0x1AC (default **70°**).
- **Set turns.** While a manoeuvre runs (7.2.5) the plane's speed and spin are set directly, by a formula with the
  start time at +0x2C8, the angle at +0x2D0 and the duration at +0x2D4 (first read as a take-off; corrected).
- **Guns.** Holding **R1** plays gun animation 9 through the plane's gun objects (+0x22C/+0x230) while a shot is
  available; releasing it stops the animation [X for the button and calls; I for "fire"].

#### 7.2.2 Computer flight and shots (third pass)

The control mode at +0x198 is option 1686 (an enumeration) [X]. In modes 1 and 2 the speed command and the bank,
heading and pitch targets are set by the computer; the same flight step as mode 0 then applies them [X].

**Mode 1, computer pilot.** It keeps a sub-mode at +0x394 and two picks, refreshed on timers [X]:

- **Chase target** (+0x3B8), re-chosen every **0.5 s**: among all biplanes of another side (side at +0x194), the
  one with the lowest score wins. The score is the distance, plus a penalty when the plane lies outside a cone of
  ±+0x1B8 (default 30°) around the nose: (1 − u)·**500** + u·**3,000**, with u = (bearing − cone)/(π − cone); the
  current target gets **−1,000** and a player-flown plane (mode 0) **−750** (constants at `0x320108`, `0x32010C`)
  [X]. *Interpretation:* the computer prefers what is ahead of it, keeps its target and goes for the player [I].
- **Threat** (+0x3C4), re-chosen every **0.25 s**: the nearest plane of another side that is player-flown or has
  this plane as its target (optionally only inside the zone object at +0x3C0); the current threat gets **−500**.
  The threat is dropped after **2.5 s** without one [X].
- **Sub-modes** [X]: 0, cruise (speed = cruise speed +0x19C); 1, chase, entered when there is a chase target;
  2, evade, entered when a threat has been on the plane for more than **1 s**, left when it is gone (back to 1 or 0).
- **Chase** [X]: at random intervals the plane re-aims at the target's predicted position, with the lead time and
  the next re-aim delay drawn from **0.25–1.5 s** (target flown by the player) or **0.25–0.5 s** (otherwise), and an
  aim offset of **−1,500** (player target) or **+4,500** along the target's axis (records at `0x3200D0` to
  `0x3200F0`). Heading and pitch targets point at the aim point, pitch limited to ±+0x1AC (70°). The speed blends
  from the cruise speed toward the fast speed (cruise × +0x1A0) as the distance grows, by distance × 0.0001 limited
  to 0..1 [X].
- **Evade** [X]: every **2 s** (1 s with probability 1/3) the plane picks one of 8 random manoeuvres: the heading
  target turns by ±0.6 × the turn step (+0x1B8) or stays, the pitch target is set to +70°, −70° or 0, and the speed
  is drawn between the slow (× +0x1A4) and fast (× +0x1A0) speeds, each only when that speed is enabled.
- **Avoidance** [X]: every 0.25 s, if another plane lies inside this plane's avoidance shape (+0x388), the pitch
  target is set to ±70° away from it. Below the world's minimum flying height or above its maximum (world record
  at `0x475480` + 19,992 to 20,004) the steepest dive or climb is limited (7.2.5).
- The bank target is the heading error, limited to ±+0x1B0 (65°) [X].

**Mode 2, fly to a point** (`0x00144580`) [X]: heading and pitch toward the point at +0x3A0 (pitch limited to
70°), bank = heading error limited to 65°; the speed is left as it is; the plane fires as below.

**Shots (all modes)** [X] (corrected in 7.2.3: a gun entry names a muzzle, not a projectile):

- **Guns.** Option 1701 adds gun entries (up to the count at +0x274, 12 bytes each from +0x244): a projectile
  template object and an optional effect object (disc: (37418, −1), (37416, 24805), (35487, 35510)) [D for the
  values]. Successive shots use the entries in turn.
- **A shot** takes a copy of the entry's template, places it at the nose and launches it with velocity = the
  plane's forward axis × +0x280 (default **15,000**; option 1703 sets **10,000** on the disc) plus the plane's own
  velocity; the shooter is recorded as the projectile's launcher. Damage is the projectile's own and is not traced
  here.
- **Rate.** The next shot may come 1 / +0x27C seconds later (default **10** shots per second; option 1702 sets
  **9** or **20**).
- **Player** (mode 0): holding R1 fires while ammunition remains (an object counter, decremented per shot unless
  +0x290 is set); with none, an empty sound plays at most every **0.5 s** and alarm 1922 is raised on +0x20C.
- **Computer**: fires in bursts. When a burst window ends, the next starts **0.5–1.5 s** later and lasts a further
  **1.5–2 s**; inside a window it fires only while its target is inside its firing zone (+0x3C0, +0x294) and on
  screen, checked every 0.25 s [X; I for "on screen"].

#### 7.2.3 Health, shots and damage of the Holland planes [D]

- **Gun entries** (option 1701): the first object is a class-3 marker, the **muzzle** the shot leaves from; the
  second is its muzzle effect. The projectile template is option **1698**. The player's plane has no 1698 on the
  disc: its script sets template, muzzles, reload and extras when it enters the world.
- **Damage** is the projectile's option 439:

  | Plane | Health | Projectile | Damage | Lives for |
  |---|---:|---|---:|---:|
  | Sly's, story (property 2483 = 0) | 100 | `h_bullet_hero` 95692 | 25 | 1 s |
  | the same plane, two-player (2483 = 1) | 200 | `h_bullet_hero_multi` 95873 | 25 | 1 s |
  | opponent 95883 | 200 | `h_bullet_enemy` 37428 | 5 | 2 s |
  | the Black Baron's (option 1752 true) | 2,000 | the same | 5 | 2 s |

  So an ordinary opponent falls to 8 hits (5 at the lowest scaled health, 62.5 %), the Baron's plane to 80, and Sly
  to 20.
- Opponents take only kinds `0x100` and `0x200`; Sly's plane the same.
- The two-player plane also carries special shots, each used from a pick-up [I]: heat seeker (damage 100, blast
  400), nuke (20, blast 2,000), override (20), scatter, "toonami", and a mine (blast 600). None is available in the
  story.

**How computer planes get past the barns, the windmills and the bridges** [D]. Each has a box around it. A computer plane
that comes in is sent to a point (mode 2 of 7.2.2) and gets a present speed between its slow and its fast speed. When
it leaves the box it goes back to mode 1.

| Building | Box, half size | Which planes | The point |
|---|---|---|---|
| barn | 5,735 × 4,110, about 3,700 high | all | the place on a ring round the roof (radius 5,000) that is nearest to a point 10,000 ahead of its nose |
| windmill | 3,000 × 1,750 × 3,000 | all | where its line leaves the box. The line is straight ahead, or square to the side away from the mill if the mill is less than 26.6° off the nose |
| bridge, over it | 4,501 × 6,000, about 4,100 high | those with the next point less than 90° off the nose | the nearest place on a line over the bridge |
| bridge, under it | 10,000 × 5,000, about 7,000 high | those with the bridge less than 0.25 (14°) off the nose | the nearest place on a short upright line in the opening |

The box under the bridge is the only one that doesn't put a plane back to mode 1.

**Ammunition crates**: 6 s after one is taken, a new one fades in at the same place [D].

#### 7.2.4 The RC chopper 68717 (class 49), Holland's hangar defence [D]

A plain solid object without gravity whose whole behaviour is its script (`rc_chopper` module 0). Values in world
units and seconds.

- **Flying.** The left stick, beyond 0.3, sets the heading (relative to the camera) at once. The chopper always
  accelerates along its heading, up to a speed limit; it needs no throttle. The limit is the first of five speeds,
  2,000, × the stick's magnitude (0.4 to 1); it takes 0.3 s to reach it. Speed is lost at (speed ÷ 0.3 s) sideways
  and by at most 1,000 a second forwards. Height is held automatically: the vertical speed is the difference from
  3,100 (3,000 by default), limited to ±400.
- **Boost (R1)**, at most every 0.5 s. The boost step (0 at rest) goes up by one, and the speed jumps at once to
  that step's speed: 2,500, 3,500, 4,000, 4,500. The boost ends, step 0, 2 s after the last accepted press.
  - With nothing on the cable a press is accepted only at step 0, so he gets 2,500 and no more.
  - With a load, a press is accepted only once the last step has given a pull (below). So the step climbs 1, 2, 3,
    4 over successive pulls made within 2 s of each other.
  - If the chopper is moving backwards at the press, that is, has just turned round, the step becomes 1, the speed
    0.3 × 2,500, and the next press is accepted at once.
- **Lowering the cable (Cross)**, only when nothing is held and the hook is not already out. The hook leaves from
  161 below the chopper, with 0.6 of the chopper's speed forwards and 4,800 downwards, and lives 1.5 s. It grabs
  within 400 units: a guard (class 58) that still has health and is not already being carried off, or a tank's grip
  point (92371). Alarm **68733** is set on the director script.
- **How many pulls**: a guard needs 1; one of the heavier kind (script ID 391 = 1) needs **3**; a tank needs
  **10**. The number left is shown on the screen above.
- **The cable as a spring.** Let s be the distance of the chopper from the point straight above the held object
  (measured along the line of sight to the camera). The chopper is pulled back toward it with an acceleration of
  0.01625·s², at half strength when
  it grabs, rising to full over half a second.
- **A pull** counts when the chopper is boosting, s is **above 800**, and it has just reached the end of its swing
  (it was moving away and now comes back). It takes off the **current boost step** (1 to 4), not 1.
- **When none is left** the object is thrown up past the chopper, off to the side at 800 to 2,000, and a guard gets
  the list that finishes him. Alarm **68740** is set; script 3132 counts it.
- **Losing hold**: something solid between chopper and load that rises more than 800 above the load (looked at
  every 0.1 s), or the load being gone. Alarm 68737.
- **Health 15.** Every accepted hit takes its amount; while the short hurt clip plays no further hit counts. At 0
  it explodes.
#### 7.2.5 The flight model (fourth pass)

Everything here is from the plane's own routines (`0x141058` to `0x1479A0`) [X], with the disc's option values [D].
Angles in radians unless marked. A positive pitch is nose down, a positive heading is to the left, a positive bank
rolls to the right.

**The flight step** (`0x141870`), every physics step of dt seconds:

1. The plane's **bank, pitch and heading** are read from its body as three separate angles.
2. Each is moved toward its target, always the shorter way round. The turning speed is the full rate as long as the
   target is far; within the last part of the way it falls evenly to 0, which takes 1 s.

   | Angle | Option | Full rate, default | Slows down within |
   |---|---:|---:|---|
   | bank | 1695 | 2.0 a second | 1.0 |
   | pitch | 1696 | 0.8 | 0.4 |
   | heading | 1697 | 0.6 (two-player plane: 0.75) | 0.3 (0.375) |

   The record is (full rate, slowest rate 0, slowing time 1 s); "within" is half the full rate times the slowing
   time.
3. The three angles are put together again. The plane's spin is set to exactly what brings it there in this step.
4. The wanted velocity is the speed command along the **new** nose. The velocity changes toward it by at most
   option 1690 = **10,000** a second each second. So a plane at 1,800 slides for a moment only; there is no lift,
   no drag and no gravity.

- **Braking tightens the turn**: while the player holds Square the heading's full rate is **1.5** times as large
  (0.9). Cross has no such effect; at the higher speed the turn is simply wider.
- The heading target is always the present heading plus the stick's share of 1694. At a full stick (0.6 in the
  story, 0.45 for opponents) it is far enough off for the full rate, so the plane turns at 0.6 a second, 34°.
- The pitch target is at most 15° (1693) away, which is inside the slowing part: a full stick pitches the plane at
  about 0.65 a second, 37°.
- The bank changes only the look, not the turn: bank and heading each follow the stick on their own.

**Corrections to 7.2.1**:

- What was read as a "gunner" (+0x4BC) is the two-player **override** pick-up: for **6 s** the plane that was hit
  is steered with the right stick of the player who shot it. During that time its own Cross, Square and manoeuvres
  do nothing.
- What was read as a "take-off" (+0x2C8 to +0x2D4) is the clock of the **manoeuvres** below. There is no take-off.

**Manoeuvres** (state +0x2B8; only for a plane flown by a player). A press counts for 0.25 s.

| State | How | What it does |
|---:|---|---|
| 1, 2 | **Circle**, with the stick to the left (1) or right (2), or let go (a random side) | a full roll with a leap to that side |
| 3 | **Circle** with the stick toward nose up | half a loop upwards, then half a roll: the plane flies back the way it came, higher |
| 4 | **Circle** with the stick toward nose down | half a roll, then half a loop downwards: back the way it came, lower |
| 5 | **Triangle** | a full loop |

- After Circle the game watches the stick for up to **0.2 s**. A stick beyond 0.1 decides at once by its larger
  direction. With no stick in that time the side is drawn, and the roll has no leap.
- **The leap**: once, at the start, sideways and level, 2,353 × the stick's deflection (0 at 0.1, all of it at
  0.8). At the end of the roll the velocity is set back to the speed command along the nose.
- States 3 to 5 begin by levelling the wings (phase 0). Each phase turns about one axis. Its spin rises evenly to
  the middle of the phase and falls evenly to 0, so that the angle comes out exactly:

  | Phase | Turn | Time |
  |---|---|---|
  | level the wings | minus the present bank | 0.6 s × bank ÷ 65° |
  | roll, states 1 and 2 | 2π | 0.85 s |
  | half roll, states 3 and 4 | π: state 3 to the side the plane is banked to, state 4 to the side of the levelling | 0.64 s |
  | half loop, states 3 and 4 | π, plus or minus the present pitch | 1.25 s for π |
  | full loop, state 5 | 2π less the present pitch | 5.0 s for 2π |

- During a manoeuvre the speed command is the cruise speed, the stick does nothing and the flight step rests. Guns
  still fire.
- **Handing back**: after 60 % of the half loop of state 4, and after 80 % of the full loop, the stick, Cross and
  Square work again. The stick's share grows evenly from 0 to all by the end of the phase, and the flight step runs
  again, with the pitch taken directly from the mix of manoeuvre and stick.
- A manoeuvre gives no protection from shots [X, none is tested].

**The edge of the sky** (options of the world):

| Option | Meaning | Default | h_dogfight | m_ext |
|---:|---|---:|---:|---:|
| 991 | heights where a computer plane stops diving: wholly, begins to | 500, 3,000 | 1,600, 4,000 | 500, 1,000 |
| 992 | heights where it stops climbing: begins to, wholly | 4,000, 5,000 | 4,500, 5,500 | 4,500, 8,000 |
| 993 | radius for computer planes, radius for the player | 15,000, 18,000 | 16,000, 25,000 | 20,000, 35,000 |
| 994 | ceiling for the player | 6,000 | 7,500 (15,000 in the two-player duel 3323) | 11,000 |

- **Too far out, the player** (level distance from the world's origin): the plane goes to state 2 and the picture
  fades out (option 1754). When it is dark the plane is put back: on the nearest point of the curve 1931 if the
  world has one, else **1,000 inside** the radius at its own bearing and at the middle height. It then faces the
  middle of the area (the origin, halfway between the first height of 992 and the second of 991). Meanwhile nothing
  can hurt it.
- **Too far out, a computer plane** (distance in all three directions): it steers for that same middle at the fast
  speed until it is inside again.
- **Too high**: an arrow (animation 1930) and a sound (option 1726, every 1 s) warn when the plane would be above
  the ceiling within **3 s**. Above it the plane **stalls** (state 3):
  1. speed 0, wings level, nose up 49° (0.7 × 70°), for 0.5 s or until it is so;
  2. the stall clip 1722, or 1 s without one;
  3. nose down 42° at the fast speed until it is below the ceiling. If that course would leave the radius within
     2,000, it also turns round.

  The stick does nothing in a stall.
- Between a computer plane's two heights the steepest dive or climb allowed shrinks evenly from 70° to level.

**Running into things** (`0x1451C8`):

- A hit counts as **square** when the cosine between the nose and the surface is below −0.7, that is, within about
  45°. A shallower touch only scrapes: sparks (option 1729), smoke and a rumble. A player's plane that a scrape has
  slowed below **750** has crashed all the same.
- **The player**, crash into the world: while option 1715 is true it costs option 1711 = **16** health; otherwise
  the plane is destroyed. The dogfight tasks of h_dogfight and those of `m6_biplane` set 1715 to true when they
  begin, unless their property 1854 is already true (task event 37 sets it).
- With 1715 true and health left, the picture then fades (option 1714) and the plane is put back as when it is too
  far out. Until then it cannot be hurt.
- **An ordinary opponent** (1684 = 1) is destroyed by any touch. The **Baron's** plane (option 1752) loses 16 only,
  and only by a square hit; it is then thrown back at 4,000 (option 1710) if it still touches, does not steer for
  0.25 s (1709), and flies at **500** (1713) in the free direction nearest to its nose, until it is on course or 5
  s have passed. A direction is free when nothing is within 1,500.
- **Two planes**, in the story: the player loses option 1712 = **13**, an ordinary opponent is destroyed, the
  Baron's loses nothing. In the two-player game the healthier plane is left with 1 health and the other is
  destroyed; with equal health both are [I for the setting that tells the two apart, `0x0036DBE0` = 2]. A plane
  whose shield (option 1769) is up takes nothing, and the one that touches it is destroyed.

**The camera** (`0x147498`):

- It sits at an offset in the plane's own axes (forward, left, up) that follows the stick. The values between are
  mixed evenly:

  | Stick | nose up | middle | nose down |
  |---|---|---|---|
  | left | −725, 225, 250 | −650, 375, 100 | −725, 225, −100 |
  | middle | −800, 0, 400 | −650, 0, 220 | −800, 0, −300 |
  | right | −725, −225, 250 | −650, −375, 100 | −725, −225, −100 |

- Cross moves it 150 back, Square 200 forward (options 1718, 1719).
- The offset is drawn to its place by a damped spring: acceleration = k × distance − c × speed, with k = 20 and c =
  6 while the plane is near the middle of the picture (within 0.25), k = 8 and c = 4 when it is beyond 0.5.
- It looks at the point as far ahead of the nose as a shot flies in 1 s (option 1703: 10,000), which is where the
  shots meet. In states 3 to 5 it turns with the plane, until the stick is handed back; otherwise it stays upright.
### 7.3 Raft (83) and jolly boat (84)

The jolly boat's function table reuses three of the raft's routines (`0x0020EDE0`, `0x0020F798`, `0x0020F7D8`) and
has its own set-up, placement and per-frame routines [X].

- Raft set-up `0x0020ED28` defaults: +0x1B0 1, +0x1B4 3, +0x1B8 20, +0x1BC 1, +0x1C0 6,000, +0x1C4 2.5 [X].
- Jolly boat set-up `0x0020FEF0` defaults: +0x220 0.4, +0x22C 0.5, +0x240 600, +0x250 600, +0x254 2,600, +0x274 1,000,
  +0x2A0 −270, +0x2B0 1.25, +0x2B4 2 [X]. Its disc options 1778 to 1784 (section 5) sit at +0x1A0 to +0x1C4.
- Raft only: unless its state word (+0x1CC) is 0 or 1, a press of L3 (0.15 s) plays sound 42 (per-frame routine
  `0x0020EE58`) [X].

#### 7.3.1 Raft per-frame control (second pass)

- **Paddle direction** [X]: the raft's own heading is the angle (atan2) of its forward axis. When the rider's
  left-stick magnitude (+0x8) is above **0.5**, the wanted heading is computed from the stick and that heading by
  the shared routine `0x00168108` (*interpretation:* the stick direction relative to the camera, as for running
  [I]); otherwise it is the current heading. It is stored at +0x204. The difference (wanted − current, wrapped to
  ±π) beyond **0.15 rad** to one side or the other selects the left or right stroke animation, otherwise straight.
- **Strokes** [X]: **Cross** pressed within **0.15 s** requests a forward stroke (flag +0x208); **Square** within
  0.15 s requests a backward stroke (flag +0x20C). With neither, the raft's sideways speed beyond ±**150** picks
  the drift animation. The animation for each (stroke, side) pair comes from the 3 × 3 table at `0x00348040`.
- **Forces** (the raft's physics hook, `0x0020F3C0`, applied after gravity; only in raft state 2 at +0x1CC) [X]:
  a forward stroke accelerates the raft along its local +X by +0x1C0 (default **6,000**) for one physics step; a
  backward stroke by −6,000. Each step the raft is also turned about world +Z toward the wanted heading (+0x204)
  with the rate at +0x1C4 (default **2.5**) and a smoothing time of **0.25 s**.
- **Tether** [X]: if two tether objects are set (+0x1D8, +0x1DC) and are farther apart than +0x1E0, the raft is
  pulled along the line between them (7.3.1a; correction: the value given here before, +0x1E4 × (1 − +0x1E0 / d) +
  +0x1E8 / d, is to be multiplied by the distance d) [X; I for "tether"].
- **Path controllers** [X]: setting the raft's position or rotation also moves the controllers at +0x1D0 and
  +0x1D4, so scripted paths can carry it.

#### 7.3.1a Raft and jolly boat in the water [X] [D]

Both have a water rule of their own (`0x0020EEF0`), in place of the ordinary solids' rule. It works on
accelerations, once per physics step for the water (class 101) the boat touches.

- **How deep it is**, f: an upright line in the boat's own axes, from 100 below its origin to 100 above it, is cut
  with the water. f is the share of the line that is in the water, 0 to 1. At f = 0 nothing below happens.
- **Lift**: against gravity, gravity × f × option 61 of the boat × option 61 of the water (1 when not set [I]). The
  raft has 61 = 2.0, so it rests at f = 0.5, with its origin at the water's surface. The jolly boat has 1.5: f =
  0.67, its origin about 33 under the surface.
- **Righting**: it is turned toward the water surface's upright by **20** rad/s² (field +0x1B8, option 1782) × the
  sine of the tilt; from 90° on by the full 20. The steering's own turn comes on top.
- **Turning is damped** by (1 + q × w) × w, w the turning speed in rad/s: q (option 1779) is 3 by default, so for
  the raft, and 0.5 for the jolly boat. The 1 is option 1781.
- **Moving is damped along each of its own axes** by k × v², v being the speed **relative to the water's current**
  along that axis:

  | | forward | sideways | up and down |
  |---|---:|---:|---:|
  | raft (default) | 0.001 | 0.01 | 0.025 |
  | jolly boat (option 1778) | 0.0001 | 0.005 | 0.015 |

  So they glide a long way forward and hardly drift sideways. A second set for damping in proportion to v (option
  1780, 0.6 each) is read only when the relative speed is 0, so it has no effect.
- Righting and damping are not scaled with f.
- Option 62, the ordinary damping in water, isn't read by this rule, though both carry it.
- **A stroke's gain** in speed is the stroke's acceleration × one physics step, because it lasts for one step: at
  1/60 s that is 100 for the default 6,000, **150** for the raft in Holland (its placement in h_ext sets option
  1783 to **9,000**), and about 417 for the jolly boat (25,000). A press gives one stroke; the clip has no
  influence on it.
- **Steering**: the turning speed wanted is that of the ordinary smoothing (at most option 1784: raft 2.5, jolly
  boat 1.2 rad/s; time 0.25 s), and it is approached by at most 1.25 × 1784 ÷ 0.25 rad/s², so 12.5 and 6.
- **The rope in Holland**: the same placement sets the tether to length 750 (1789), 0.005 (1790) and 300 (1791).
  Beyond 750 the raft is pulled by **300 + 0.005 × (d − 750)** units/s², from the first tied point (1787) toward
  the second (1788). Within 750 the rope does nothing.
- A boat in the surface (0 < f < 1) on nearly level water makes a wake; its size is a quarter of the sum of the
  boat's length and width.

#### 7.3.2 Jolly boat per-frame control (second pass)

The jolly boat runs the raft's per-frame routine first (so its paddling, steering and horn are the raft's) and
then its own cannon routine `0x002100E8` [X]:

- **Cannon cycle** on **R1** (button bit 0x8), state at +0x210 [X]:
  - 0, idle: pressing R1 starts charging (state 1).
  - 1, charging: the charge grows from +0x240 as t·(+0x244 + t·+0x248) with the held time t, limited to
    +0x250 … +0x254 (defaults 600 … **2,600**); releasing R1, or reaching the upper limit, fires (state 2).
  - 2, fire: a projectile is taken from the ammunition template (+0x224), placed at the launch point (+0x21C,
    option 1794), given a ballistic velocity toward the aimed point with the parameter +0x220 (default 0.4), and
    launched; the time is noted (+0x234) and the boat enters state 3.
  - 3, cooldown: back to idle after +0x22C (default **0.5 s**).
- *Interpretation:* the charge is the shot's range in units [I].

### 7.4 Swimmer (87)

Set-up `0x0026BE28` defaults: turn limits ±1.5708 (+0x1E4, +0x1E8), −1.17 and −1.04 (+0x1EC, +0x1F0) and 1.17, 1.04
(+0x1FC, +0x204), 100 (+0x21C, +0x224), 3 (+0x22C), 1.3 (+0x208), 2 (+0x1B4, +0x200), 1 (+0x20C, +0x210, +0x230) and
0.5 (+0x214, +0x218) [X]. The per-frame routine `0x0026C088` reads three buttons: L3, Triangle and Cross; Triangle and
Cross each start a stroke routine with the value at +0x1E0 [X] (*interpretation:* surfacing or diving and the swim
stroke [I]).

#### 7.4.1 Per-frame control (second pass)

The swimmer's per-frame routine dispatches on a state at +0x190 (1 to 5, table `0x00328B00`) [X]. In every state
except 0 and 5, L3 plays sound 42.

- **Aim (state 1, routine `0x0026D470`)** [X]: with the stick magnitude above **0.2**, the aim pan and tilt
  (+0x260, +0x264) move by stick × (−2 × frame step), limited by the record at `0x00328B48` (±**0.8** rad, then
  200 and 60), at a fixed range of **4,000**. **Circle** and **Square** start the moves of records `0x00328BB0`
  (0, −1, 0) and `0x00328BD0` (0, 0, −1); the records at `0x00328BA0` and `0x00328BC0` hold the opposite directions.
- **Swim (state 2)** [X]: **Triangle** starts the move of record `0x00328B80` (+1, 0, 0) when the tilt (+0x1E0) is
  negative, and **Cross** the move of record `0x00328B90` (−1, 0, 0) when the tilt is positive, each with its own
  animation (+0x280, +0x284). *Interpretation:* a stroke that pushes the swimmer back toward level [I].
- **Steering (routine `0x0026DAB8`)** [X]: the stick is scaled by the pan and tilt rates (+0x1EC, default −1.17;
  +0x1F0, default −1.04, adjusted between the limits set up at +0x1FC and +0x204) and normalised. The actual turn
  rates (+0x1F4, +0x1F8) chase those targets with a turn acceleration of at most **12 rad/s²**; the pan (+0x1DC)
  and tilt (+0x1E0) integrate the rates, the pan wraps, and the tilt is limited to ±+0x1E4 (default **±π/2**).
  With no controller in charge it instead turns to look at its target object.

#### 7.4.2 Direction moves and states 3 to 5 (third pass)

The records at `0x328B80` to `0x328BD0` are unit vectors: +X, −X, +Y, −Y, +Z, −Z [X].

- **A stroke** (state 2): Triangle (when the tilt is below 0) or Cross (when above 0) stores the record +X or −X as
  the push direction (+0x1A0) and adds 1 to a push amount u (+0x19C) if u is below 0.5; it plays the stroke clip
  (+0x280 or +0x284) and switches to state 3 [X].
- **The push** [X]: every physics step u falls by 2 per second (kept within 0..1), and while u > 0 the swimmer is
  pushed along the push direction (turned into world space) with strength
  2,250 × (1 − 0.5·cos(π·u)) × +0x230 (× +0x22C when +0x228 is set); so 3,375 at u = 1, falling to 1,125 as u
  reaches 0. A positive push direction counts as "moving forward" for the animation.
- **State 3** [X]: after **0.5 s** the swimmer is moved to the point stored at +0x1C0 and state 4 starts.
  *Interpretation:* the point is a clear spot found by the routine at `0x0026D340`, which tests 400 units above the
  swimmer and then 10 below [I].
- **State 4** [X]: as state 1 (aim and steer), while animation 1009 plays on +0x2C0; when it ends, back to state 1.
- **State 5** [X]: no controller input at all (no aim, no steering, no L3 sound); only the passive updates run.

### 7.5 Ships (88)

Set-up `0x002139D0` defaults include 0.2618 (15°) at +0x3FC, 0.03491 (2°) and 0.13963 (8°) at +0x3F0 and +0x3F4,
20,000 and 7,500 at +0x428 and +0x42C, 30,000 at +0x3D0, 4,000 at +0x220 (option 1979: 4,500 and 4,000 on the disc),
a ladder of factors 0.3 to 1.55 at +0x1E0 to +0x210, and 100, 200, 200, 400 at +0x508 to +0x514 [X]. None of the
ship's own routines reads the controller directly [X]; *interpretation:* the ships are steered through scripts and
the per-ship gun records (options 1954 to 1961, 1989, 2005) rather than a stick mapping [I].

#### 7.5.1 Per-frame control (second pass)

Correction to 7.5: the ships do read a controller, through the shared press routine of 7.0.1 [X]. A ship is
steered with its own controller in state 2 and with the controller of the object at +0x1D0 in state 4 [X]. Its
main state is at +0x1B0 and a sub-state at +0x1B8 [X].

- **Rudder** [X]: **L2** gives +1 and **R2** −1 (both held: 0). The rudder angle (+0x22C) eases toward that input
  times the ship record's turn value (record pointer at +0x1DC, field +0x18) through a smoothing record; when the
  input opposes the current swing, the easing is **2.5×** faster.
- **Turning and speed** [X]: in the steering states the turn rate (+0x228) is speed × sin(rudder) / +0x220 (option
  1979: 4,500 or 4,000 on the disc; default 4,000). The forward speed (+0x224) is the ship record's speed (field
  +4) times a throttle factor from `0x00219058`, or eased toward a target when +0x550 is set. In state 5 the speed
  eases to 0; state 7 fades the ship out (sunk). *Interpretation:* a bicycle-style model with +0x220 as the ship's
  length [I].
- **Starting a battle and the chart** [X] (corrected in the fourth pass; this was read as "boarding" before): while
  sailing freely, another ship within option 1992 can be challenged with **Circle**, and one within option 1993
  starts
  the battle by itself; the rules are in 7.5.3. A press of Triangle, Cross, Square, L3 or R3 (mask 0x6D0) while
  +0x448 is set opens the **sea chart** (state 3): the picture at +0x448 is shown with the ship and up to three
  waypoints on it, and a further press of any of these or of Circle closes it.
- **Heading** [X]: `0x00219000` computes the ship's heading as atan2 of its forward axis, normalised to ±π.

#### 7.5.2 Throttle, sailing records and the "gun" options (third pass)

Correction to 7.5: options 1954 to 1961 are not guns. They build **per-state sailing records** [X]:

- 1954 (one argument, the state number) starts a record (44 bytes, up to 4 per ship from +0x1D4, count +0x1D8); 1961
  closes it. On the disc each ship has two records, for states **4** and **2** [D].
- 1955 to 1960 fill the open record: +0x4 the **speed** (1955: 750, 3,000, 1,000), +0x8 a distance (1956: 10,000),
  +0x18 the **rudder turn value** read by the steering of 7.5.1 (1959: 0.9, 1.58, 0.8), +0x1C and +0xC two easing
  records (1958: (0.1, 0, 0.25) or (0.6, 0, 0.25); 1960: (1.4, 0, 0.1)), +0x28 a factor (1957: 0.1 or 0.5) [D for
  the values, X for the fields].
- When the ship changes state, the record whose state number matches becomes current (+0x1DC) [X].

**Throttle** [X]: the forward speed is the current record's speed × a factor. The factor is read from a ladder of
13 values set up at +0x1E0 (**0.3, 0.5, 0.743, 0.9, 1.1, 1.2, 1.55, 1.5, 1.45, 1.4, 1.35, 1.3, 1.3**), indexed by
|a| / π × 12 with linear interpolation, where a is the ship's heading minus (a world angle at `0x47A2C8` + π),
wrapped to ±π. With the mode field at +0x1C0 equal to 4 with |a| ≥ π/2 the factor is fixed at 0.5 instead. *Interpretation:*
the world angle is the wind, and the ladder is a sailing polar: slowest heading into the wind (0.3), fastest across
it (1.55 at 90°), 1.3 running before it [I].

**Options 1989 and 2005** [X]:

- 1989 (four arguments) appends an entry (two objects and a value, 28 bytes) to list n (first argument; up to 6
  entries per list, lists of 168 bytes from +0x270). On the disc n = 1 with objects such as 44948 and 37194 [D].
  They are the ship's **guns**: n is the side (0 left, 1 right), then come the gun, its muzzle and its machine
  (7.5.3).
- 2005 (one vector) appends a point (up to 8, from +0x470); the points are passed with the nearest object of a
  given class to a routine at `0x0014B590` [X]. Disc points include (−2,000, −750, −200) [D]. *Interpretation:*
  attachment or spawn points on the hull [I].

#### 7.5.3 Ship battles (fourth pass)

Everything here is from the ship's own routines (`0x2139D0` to `0x21A800`) [X], with the option values of the disc
[D]. "Left" is the ship's +y side, list 0; "right" is list 1.

**The fleet on the disc**

| Ship | Hull per side | Guns per side | Lost guns (1983) | Reload, s | Sinks at |
|---|---:|---:|---:|---|---|
| Sly's, 44092 | 250 | 6 | 3 | 10 to 20 | either side at 0 |
| Sly's, two-player | 400 | 6 | 3 | 10 to 20 | the same |
| galleon 44989, kind 891 or 49766 | 100 | 5 | 3 | 10 to 20 | the same |
| galleon 44989, kind 49762 | 200 | 5 | 3 | 10 to 20 | the same |
| galleon 44989, kind 49763 | 150 | 5 | 3 | 8 to 16 | the same |
| small galleon 56995 (the same kinds, without 49766) | as above | 6 | 4 | as above | the same |
| LeFwee's, 62681 | 200 | 5 | 4 | 10 to 20 | the same |

- The kind is property 1823. The enemy of 4016 is of kind 891, those of `m5_battle` of kind 49766. A galleon
  without a kind draws one, with chances 5 : 2 : 3 for 891, 49762 and 49763.
- The kind also sets the ship's **side** (property 1426): 891 is 2, 49762 is 3, 49763 is 4, 49766 is 5. Ships of
  the same side do not aim at each other; ships of different kinds do.

**Hull**

- A ship has, for each side, a hull value, its maximum (option 1968) and a **gun value**. All start at the maximum.
- When either hull value is 0 the ship is beaten, whatever the other one is.
- Only hits from another ship count, or from something that belongs to a ship. Hits on the sails and masts are
  passed on to the hull; a mast has no value of its own.

**A hit by a cannonball**

- A ball (24957, class 89) sets no damage of its own, so it does the projectile's default, **10**, kind `0x100`.
- The side it takes is judged by the ball's **direction of flight** relative to the ship:
  - within **15°** of the ship's long axis, from in front or from behind: **both** sides. A computer ship then
    takes **three** times the damage on each side, the player's ship **twice**;
  - otherwise the side the ball flies in from: once the damage, on that side only.
- The same amount comes off the gun value of that side, or of both.
- A ship of the computer hit by another ship of the computer takes a **quarter**, rounded down.
- A hit that is not a projectile takes the side on which it lies and leaves the gun value alone.
- So a galleon of 100 falls to **10** broadside hits on one side or to **4** raking ones, and Sly's ship to 25 or
  13.

**Guns lost.** Each time the gun value of a side changes, the number of broken guns on that side becomes the whole
part of (share of the maximum that is lost) ÷ (half ÷ n), at most n; n is option 1983, and the half is option 1984,
default 0.5. For Sly's ship: one gun for every **sixth** of the hull, three at half. Which gun breaks is random. If
the value rises again guns come back.

**Leaks on Sly's ship.** Each ball that hits it in battle opens a hole in the deck on the side of the last hit (a
random side when it was both) [D].

- While there is a hole the ship takes **1** damage every **0.2 s** on that side; the two-player ships **2**.
- There is only one hole at a time: a new hit moves it. Swiping at it closes it. It counts swipes at least 0.25 s
  apart.

**When the hull is gone**

- **The player's ship** sinks: state 7, result 2, task event 12.
- **A computer ship** is put out of action, not sunk, when it is **the last opponent left** in the battle: state
  **5**, mast down, both hull values 1, task event 15. For **3 s** nothing can hit it. After that any hit sinks it.
- **Any other computer ship** sinks: state 7, result 2, task event 16.
- An ordinary hit gives task event 15 for a computer ship and 10 for the player's.

**Boarding.** Sly steps on the deck of a ship in state 5 (trigger 45030). Both ships go to state 6. Sly's ship is
placed at one of eight points round the other, 2 of its lengths (4,000) away, the nearest that is in open water; if
none is, 4 and then 8 lengths. Then the captain has to be beaten, and the crew gives up [D]. The ship then has
result **3** and goes.

**Results** (property 1784): 0 still in the battle, **1 got away**, 2 sunk, 3 boarded.

**Got away.** A computer ship that is farther than **60,000** from Sly's ship at any moment while the battle runs
gets result 1 and fades out. This is what "running away" means for the player: he has to stay within 60,000. Ships
of side **5** (kind 49766, all of `m5_battle`) are left out of this rule and never get away.

**Beginning and end of a battle**

- A script starts a battle with the player's ship, a list of others, at most **5** ships in all, and a flag. Task
  event 91.
- **While sailing freely** (state 2) a ship starts one itself: at once within option 1993 of another ship
  (**6,500** for Sly's), and with **Circle** within option 1992 (**17,000**), when the prompt is shown. All ships
  in the camera's view join.
- In both cases all ships that take part go to state 4, and **every other ship is hidden**.
- The battle is over when no opponent has result 0: task event 92, then, after the result screens, **93**. With the
  flag set the screens are left out and 93 comes at once. It comes even if all of them got away, so a task that
  only waits for 93 has to look at the results, as 4016 does.
- **Result screens**, one per opponent, 1 s each; then the player confirms. The coins are drawn from option 2008
  for a sunk ship and from option 2009 for a boarded one:

  | Kind | Sunk | Boarded |
  |---|---|---|
  | 891, 49766 | 100 to 200 | 200 to 400 |
  | 49762 | 200 to 400 | 400 to 800 |
  | 49763 | 150 to 300 | 300 to 600 |

  A ship that got away gives nothing. The time on the screens is real time; the game is paused.
- After a battle the player's ship is in state 2 again.

**Broadside**

- All guns of a side that are ready fire together. Sly fires by pressing **Circle** at any gun of that side (use
  point 44938); the shot follows after the short move of the script, **0.25 s** [D].
- The gun that was used fires first, the others follow in random order, **0.1 s** apart (option 1981).
- **Reload** (option 1998): the first gun gets the longest time of the range, the last one the shortest, the others
  evenly in between.
- Guns are ready only in state 4 (and 1). Outside a battle they are put away.

**Aim.** The player's broadside picks its target itself.

- *Which.* Of the aim points (objects of ID 49761, one on each ship) that lie on that side and within **55°** of
  square abeam, the one with the lowest sum of the angle off abeam and **1°** for every 1,000 of distance. An aim
  point that is not on a ship counts 20° more. If there is none the guns fire straight out.
- *Where.* Each gun aims at a different part of the target: the foremost gun at the end of the target that lies on
  the same hand, the hindmost at the other, in proportion to the gun's place on its own ship.
- *How far a gun turns.* **2°** one way and **8°** the other, depending on whether the target lies ahead or astern
  (option 1987; 1° and 4° in two-player).
- *Range* (option 1982): **40,000** for Sly's ship, **30,000** for the others. A target farther off is aimed at,
  but the balls fall short at that range.
- *Flight time* (option 1986): t = a + b × distance, in seconds. Sly's and LeFwee's ships: a **0.35**, b
  **0.00005**; the galleons: **0.5** and **0.00006**. The ball falls at **8,000** a second squared, and its
  starting velocity is the one that brings it to the aim point in exactly that time. The aim point is where the
  target will be by then if it goes on moving and turning as it does.

**How a computer ship fires.** In state 4, from **5 s** after the battle began, in every frame and for each side
that has a gun ready: among the ships still in the battle that are on this side of it, in range, and not of its own
side, it takes the nearest one that lies inside its field of fire, and gives a broadside. The field of fire is a
narrow sector abeam: it is the area that guns along the whole hull can reach with a turn of 2°, plus the target's
length at full range.

**How a computer ship steers.** Its target is the nearest ship with a player that is not of its side. It has five
modes:

| Mode | What it does | Leaves it |
|---:|---|---|
| 0 | follows its patrol path (option 2007) | to 2 when a player's ship is closer than **that ship's** option 1992 |
| 1 | goes to the nearest point of its path | to 0 when it is one ship length from it; to 2 as in 0 |
| 2 | goes straight for the target, round obstacles | to 3 in a battle within **three quarters** of its range; to 1 without a target; to 4 outside its sea area |
| 3 | keeps the target abeam: steers 90° to one side of it | to 2 beyond its range; to 4 outside its area; to 1 without a target |
| 4 | comes back into its sea area (option 1977) | to 2 when inside |

- *Which side in mode 3*: random at first and again after each broadside from that side; after **45 s** without one
  it takes the other side.
- *Keeping clear*: another computer ship pushes its wanted course away when the gap between the two is less than
  about **three** ship lengths, the more the nearer it is. If the pushed course would leave the area it is bent
  along the edge.
- *Rudder*: it steers with the rudder toward the wanted heading by the error in heading, limited to the turn value
  of 7.5.2. In mode 4 the limit and the easing are **5** times as large, in mode 0 **10** times; while it has to
  avoid another ship they are 1.5 times or more, growing with the push.
- *Speed*: as in 7.5.2. In mode 4 with a heading error of **90°** or more the factor is fixed at 0.5.
- The galleons use a slower ladder while they are free: 0.3, 0.5, 0.6, 0.65, 0.7, 0.73, 0.75, 0.75, 0.725, 0.7,
  0.675, 0.65, 0.65. In battle they use the one of 7.5.2. Sly's ship always has 0.6, 0.7, 0.8, 0.9, 1.1, 1.2, 1.55,
  1.5, 1.45, 1.4, 1.35, 1.2, 1.2 [D].
- *Turning* (all ships): the rate is speed × sin(rudder) ÷ length. In battle the speed in this formula is the
  record's full speed, whatever the wind; while sailing freely it is that times the wind factor, but at most 1. The
  wind angle is property 996 of the world; the scripts set it to π [D].

**Flotsam in battle** (script 44232, treasure 44111) [D]. While Sly's ship is in battle a chest appears about every
10 s, ahead of the ship within ±0.6 rad, at the first multiple of 5,000 (at most ten) that is out of the camera's
view. If the ship is damaged it repairs, otherwise it gives coins.

- **Repair**: a random 75 to 100 points. They first go to the weaker side until both are equal; the rest is halved.
  The gun values rise by the same, so guns come back.
- **Coins**: 5 to 10.

**Two-player pick-ups.** The first shot of a ship in battle that hits a pick-up (57275) gives it one of five
effects, dealt like cards: each comes once before any comes again. An effect replaces the one before.

| Number | Effect | Lasts |
|---:|---|---|
| 62 | turns 1.75 times as fast | 60 s |
| 63 | takes half damage | 60 s |
| 64 | mends the weaker side by a fifth of its maximum | at once |
| 65 | reload times 6 to 12 s (option 1999); running reloads are changed too | 60 s |
| 66 | range 1.5 times | 60 s |

**States** (+0x1B0): 0 and 1 set by scripts (1: guns ready, no steering), 2 sailing, 3 the sea chart is open, 4
battle, 5 mast down, 6 boarding, 7 gone.

### 7.6 Still open after this pass

- The swimmer: its per-frame physics are spread over many routines not traced here. (The boats' water rule is in
  7.3.1a.)
- The meaning of most defaulted fields in 7.2 to 7.5.
- The camera of each machine in each job. (Which job drives which machine is in missions.md, job by job.)

Still open after the second pass (7.0.1 to 7.5.1):

- what the swimmer's direction records move (stroke, roll or dodge) and the meaning of states 3 to 5;
- (settled: the stroke is an acceleration for one step, 7.3.1a.)

Still open after the third pass (7.2.2, 7.4.2, 7.5.2):

- what the ship's point option 2005 drives, and the distance (+0x8) of the sailing records;
- the clear-spot rule of the swimmer's state 3 in detail.
