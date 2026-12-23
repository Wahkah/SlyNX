---
id: sly3-behaviour-options-by-class
title: Sly 3 options by class - option table, meanings gathered from the behaviour specs, the options each class uses
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 USA (SCUS-97464), all 39 worlds; every object body at every depth, the components of effects and the
      option blocks of placements; executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338
    used_for: the option lists of every class (section 3); the option table at 0x32CA80 (value types, fields) [X]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly3-Release/game/gen (class and option correspondence tables)
    used_for: the Sly 2 option numbers given in section 2 where the other specs cite them; marked [R]
reviewed_by: pending
date: 2026-11-19
---

# Sly 3 options by class

Read [../sly2/options-by-class.md](../sly2/options-by-class.md) first: options apply in order after the class
defaults, a later option of the same ID overwrites an earlier one (except list-adding options), and option lists
also occur inside placement records. Encoding: [object-stream.md](object-stream.md) 1; script access and the class
map: [scripts.md](scripts.md) 5. Tags as in [guards.md](guards.md).

## 1. How options apply

- **Option table** [X]: 40-byte entries at `0x0032CA80 + 40 × ID`. Word 0 is the value type, word 1 the flags, and
  word 6 the field written (flag `0x80` set) or, for a method (flag `0x400`), the argument count; words 5 and 7 are
  setter routines. A value type of `0x2000` plus a class number is a reference to an object of that class (for
  example `0x2087` a command script, `0x2082` an animation clip, `0x209E` a screen object) [X for the types, I for
  the reading as a class constraint].
- **Script access**: through the class map at `0x002ED518`; script IDs from 1,816 up are custom properties
  ([scripts.md](scripts.md) 5) [X] [R].
- **Placement blocks** apply options to the placed copy's objects, as in Sly 2 [R]; a placement's own OID names its
  copy's root ([scripts.md](scripts.md) 5) [X].
- **Option sets** of the world (fog, shadow, grading, clear colour) are not object options; they are listed in
  [rendering.md](rendering.md) 6 and [world-file.md](world-file.md) 3.7.

## 2. Meanings of the commonly needed options

Gathered from the other Sly 3 specs; each keeps its source's tag. Options not listed have no established meaning.

| Option | Classes | Meaning | Spec |
|---|---|---|---|
| 13 | most solids, emitters | activation radius (values such as 3,000, 4,000, 6,000, 10,000) | Sly 2 clock-and-loop |
| 27 | almost all | removed when the level starts (Sly 2's 26) [R] | object-stream.md |
| 32 to 35, 61, 62 | solids | physics settings; 35 = gravity vector | vehicles-and-minigames.md 5 |
| 202 to 245 | 7 volume, 14 camera zone | volume priority; camera-zone settings (section 2.1) | 2.1 |
| 159 to 166 | 4 light | kind, colour (HSV), strength, cone, fall-off, light selection, bake, shadow weight | rendering.md 2.1 |
| 249 to 252 | 17 | (open; on the characters' parts) | — |
| 267 to 271, 309, 310, 937 | 58 guards | animations; near and far pursuit ranges; **937 maximum hit points** (also on 49 to 67, 73 to 84) | guards.md |
| 390, 395, 396 | 15 detector | spotlight gun reference; view volumes | alarms-sensors.md 3 |
| 414 | 132 state machine | (Sly 2's 370) [R]; a list of (object, −1, 0) entries on 334 machines [D] | — |
| 459 to 472 | 93 contact trigger, 94 | press kind, re-arm time, … | alarms-sensors.md 4 |
| 478 to 491 | 21 trigger shape | tracking, objects and classes that count, goals, task requests, script started | interactables.md 6 |
| 496 to 499 | 94 bouncer | target object, bounce clip, launch factor (1.0), arc factor (0.75) | alarms-sensors.md 5 |
| 501 to 508 | 96 laser | look and parts; 508 one beam per occurrence | alarms-sensors.md 2 |
| 552 to 597 | 191, 192 effect components | particle emission, motion, drawing [I] | Sly 2 effects |
| 609 to 644 | 27, 30, 31 emitters | emission and launch; 617 / 670 the position kind | classes/effects-logic-ui.md 1 |
| 858 to 922 | 10 to 12 pipe, ledge, rope; 37 post | how Sly may catch and use them [X] | interactables.md 5c |
| 1105 to 1124 | 38 hook | the same block at 1111 to 1118; the others not read | interactables.md 5c |
| 834 to 841 | 24 exit | arrival point, wipe, arming, redirect, delay, fire, task pairs | level-flow.md 4.2 |
| 843 to 848 | 40 arrival point | extra IDs 424 / 425, goals, task pairs, placements, arrival script | level-flow.md 5.2 |
| 937 | actors | maximum hit points [X] | guards.md 2 |
| 954 to 979 | pickups, loot | effects, ground time (964), loot kinds (970), treasure at sea | pickpocket-and-pickups.md |
| 1094 to 1104 | 68 turret | tilt and pan limits, field of view, smoothing | vehicles-and-minigames.md 2 |
| 1128 to 1143 | 111 breakables | events, hit reactions, pieces, rewards | interactables.md 2 |
| 1163 to 1170 | 33 use point | reach, the script it starts, who may use it | interactables.md 5 |
| 1184 to 1189 | 139 noise template | perception, radius, height range, lifetime, kind; 1189 make a noise | guards.md 4 |
| 1197 to 1209 | 113 to 115 gadget objects | effect object, bomb radius, capture part | gadgets.md 3 |
| 1210 to 1243 | 158 to 167 screens | priority, pause, idle limit, ten arguments | user-interface.md 1.3 |
| 1257 to 1268 | 116 loot, treasure | treasure definitions | pickpocket-and-pickups.md 5 |
| 1315 to 1326 | 9 path | path settings (Sly 2's 1208 to 1219) [R] | — |
| 1381, 1390 | 168 job | exit fired at the end; … | level-flow.md 4.4 |
| 1391 to 1427 | 169 task | 1400 checkpoint, 1406 exit fired when current; … | level-flow.md 5.3 |
| 1516 to 1518 | 69 safe house | state machine, action, selectable states | safehouse-and-shop.md 1 |
| 1552 to 1597 | 73 to 78 hacking | hacking pieces, ship, enemies, shots, lock, terminal | vehicles-and-minigames.md 3 |
| 1657 to 1683 | 148 combo definition | buttons, window (0.35 s default), clips, speed factors, abilities | characters.md 5 |
| 1894 | 125 compass | needle object | pickpocket-and-pickups.md 6 |
| 1901 to 1906, 1911 | 153 treasure map, 127 | trail points, clues, pace length, steps screen, script; marker factory | pickpocket-and-pickups.md 7 |

### 2.1 Camera zones (class 14) and volumes (class 7)

Sly 3's camera zone is class 14 (Sly 2's class 15; behaviour: Sly 2 [camera.md](../sly2/camera.md) 3) [R].
Correspondence: the reference's table where it scores 80 or more [R]. Otherwise it is matched here by value type and
field, read from both executables' option tables [X]: Sly 2's at `0x002AC880` in SCUS_973.16 (SHA-256
a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73), Sly 3's at `0x0032CA80`. The 18 options 205 to
221 write the same fields of the same sub-block (+0x4 to +0x88) as Sly 2's 178 to 194, one for one.

| Sly 3 | Kind [X] | Sly 2 | Meaning (Sly 2 camera.md) | On the disc [D] |
|---:|---|---:|---|---|
| 202 | int at +0xD4 (class 7) | 175 | **volume priority** (the highest wins among the volumes the player is in) | 5 volumes: 5, 1, 0, 10 |
| 203, 204 | | 176, 177 | focus class; (method) | 1 each |
| 205 | float, block +0x4 | 178 | distance behind the focus | 614 |
| 206 / 208 / 210 | vector, block +0x10 / +0x20 / +0x30 | 179 / 181 / 183 | **the zone's curves**: x, y and z offset as quadratics (c0, c1, c2) of the distance | 47 / 64 / 523 |
| 207 / 209 / 211 | float pair, block +0x40 / +0x48 / +0x50 | 180 / 182 / 184 | limits of those three quadratics [I from the pairing] | 0 / 0 / 0 |
| 212, 213 | float | 185, 186 | screen offset x, y | 34, 607 |
| 214 | float | 187 | focus point between base (0) and adjusted (1) | 376 |
| 215, 216 | float | 188, 189 | passive-turn gain; turn rate toward the samples | 222, 11 |
| 217, 218 | | 190, 191 | focus-point coefficient scale | 7, 36 |
| 219, 220 | float | 192, 193 | spring / damping scales | 145, 146 |
| 221 | float pair | 194 | tilt limits | 372 |
| 222 | float at +0x128 | 195 | cylindrical angle change limit | 2 |
| 223 | bool at +0x11C | 196 | coefficients are cylindrical | 9 |
| 224 | value type `0x100E` at +0x12C | 197 | allowed behaviour bits | 589 |
| **225** | int at +0x124 | **200** | **view-stack priority base** (the zone's priority) | 513 |
| 226 | bool at +0x120 | 198 [R] | return toward the sample after the player stops | 204 |
| 227 | value type `0x100A` at +0x134 | 202 [R] | (Sly 2's 202, undocumented there) | never |
| 228 to 239 | sub-block +0x0 to +0x2C: four triples (bool, float, float) | 198 / 199, 203 to 206 [R, medium] | **return-toward-sample settings**: Sly 2 had two (flag, time, strength) returns, Sly 3 four. 228 / 231 are the first two triples' flags (1 ×121; 1 ×54, 0 ×4), 229 / 230 and 232 / 233 their time and strength (Sly 2's 203 / 204 and 205 / 206) | 121, 50, 72, 58, 29, 20; 236, 237, 239 once each |
| 240 to 245 | +0x138 to +0x160 | 207 to 212 | cut on switch; field of view; no obstruction avoidance; look-toward object; lead quadratic and its limits | 15, 480, 43, 38, 49, 2 |

- **Switching mode: no option.** Sly 2's 214 (value type `0x100F`, field +0x13C, values −1 follow / 0 off / 1 on) has
  no Sly 3 counterpart: no Sly 3 option has value type `0x100F`, and the reference finds none [X] [R]. Every Sly 3
  zone therefore starts in Sly 2's default mode, following the player's position. On and off is world membership:
  a zone in the world is on; scripts (`0x38` / `0x39`), task switches (1416), option 27 and option sets add or
  remove it ([camera.md](camera.md) 3) [X].
- **Winding and plane sense** [D] [X for the rule's origin]: as in Sly 1 and Sly 2, a surface's normal is
  normalise((p1 − p0) × (p2 − p0)) from its three corners in stored order, and it points **out of the volume**.
  Check: the signed volume Σ p0 · (p1 × p2) / 6 is **positive for every zone and volume tested**: all 160 class-14
  bodies and 8 class-7 bodies of v_ext, h_ext, c_ext and m_ext. The tree's positive child is on the normal's side;
  a point is inside when the walk from node 0 ends at a missing negative child (Sly 1 [collision.md](../sly1/collision.md)
  2 and 5) [R for Sly 3].
- **The zone's attached object**: when a zone holds a nested object, it is the camera's path curve, as in Sly 2 [R].

## 3. Which options each class uses on the disc [D]

Each entry is `ID (bodies)`: the number of bodies of that class whose own option list holds the ID (an ID can
repeat in a list, so counts can exceed the class's bodies). `[pN]` adds N option blocks inside placement records
whose target has that class. Counts are over every depth: bodies nested in solids, placements, zones, groupers
and state machines, and the components of effects (classes 191 and 192). The group name after each class is its
commonest owner ([object-stream.md](object-stream.md) 3).

Totals: 147 classes carry options; 1,719 class/option pairs; 972 distinct option IDs, the highest 2,043; 581,582 option occurrences, 2,440 of them in placement blocks.

The paths (9 to 13), the volume (7), the zone (14) and the state machine (132) were parsed field by field (their
option list follows variable data: points, collision mesh and tree, or nested objects); every body of them ends
exactly after its list. Bodies with an empty list: volume 20 of 25, paths 2,673 of 2,711 (class 9), 15 of 119 (10),
3 of 14 (11), 147 of 186 (12), 215 of 222 (13), zones 5 of 624, state machines 2,512 of 2,846.

Classes whose bodies carry no options on the disc: 16, 20, 29, 39, 72, 117, 121, 123, 128, 143. The placement
class 8 has only its blocks, counted under their target classes.

| Class | Options used on the disc: ID (bodies) [placement blocks] |
|---|---|
| 2 `h_macro` | 3 (22) [p4], 4 (22) [p7], 5 (11) [p80], 7 (7) [p15], 8 (22) [p517], 10 (11) [p18], 13 [p86], 26 [p1], 27 (9) [p393] |
| 3 `p_boat_hero` | 27 (123) |
| 4 `o_ext` | 27 (111), 159 (2348), 160 (2348), 161 (2348), 162 (2348), 163 (2158), 164 (2342), 165 (2368), 166 (28) |
| 5 `c_macro` | 167 (4), 168 (16), 172 (6), 175 (22), 176 (25), 181 (13), 183 (20), 184 (8), 185 (8), 186 (8), 187 (8), 188 (4) |
| 6 `jt` | 172 (270), 194 (414), 195 (270) |
| 7 | 202 (5) |
| 9 | 13 (3), 27 (38), 1315 (37), 1316 (37), 1317 (1), 1318 (3), 1319 (4), 1321 (38), 1324 (38), 1326 (38) |
| 10 | 888 (14), 889 (93), 890 (40), 891 (40), 893 (3), 895 (13), 896 (3), 897 (2), 900 (3) |
| 11 | 858 (7), 859 (8), 861 (2), 862 (5), 864 (1) |
| 12 | 27 (10), 912 (22), 913 (13), 914 (13), 918 (3), 919 (12), 920 (4) |
| 13 | 27 (7) |
| 14 | 27 (182), 203 (1), 204 (1), 205 (614), 206 (47), 208 (64), 210 (523), 212 (34), 213 (607), 214 (376), 215 (222), 216 (11), 217 (7), 218 (36), 219 (145), 220 (146), 221 (372), 222 (2), 223 (9), 224 (589), 225 (513), 226 (204), 228 (121), 229 (50), 230 (72), 231 (58), 232 (29), 233 (20), 236 (1), 237 (1), 239 (1), 240 (15), 241 (480), 242 (43), 243 (38), 244 (49), 245 (2) |
| 15 `spotlight_shooter` | 390 (5), 395 (5), 396 (5) |
| 17 `carmelita` | 27 (6), 249 (120), 250 (57), 251 (5), 252 (10) |
| 18 `adjust_hand_bentley` | 1613 (65) |
| 19 `carmelita` | 5 (13), 8 (2), 13 (45), 27 (43) |
| 21 `m_ext_jbintro_escape` | 13 (2), 27 (115), 478 (40), 480 (221) [p13], 483 (261) [p2], 486 (10), 487 (94), 488 (20), 489 (123), 490 (82), 491 (39) |
| 23 `jt` | 27 (150), 1775 (150), 1777 (150) |
| 24 `c_macro` | 834 (76), 835 (461) |
| 25 `o_minecart_hide` | 27 (3), 1289 (103), 1294 [p28], 1296 (83) |
| 27 `jt` | 13 (417), 27 (175), 609 (543), 611 (82), 616 (11), 617 (314), 619 (278), 620 (278), 621 (10), 624 (36), 625 (395), 628 (75), 629 (507), 630 (543), 631 (312), 632 (543), 633 (543), 634 (36), 635 (36), 636 (528), 638 (239), 639 (543), 640 (21), 641 (190), 642 (543), 643 (1), 644 (1), 645 (1), 649 (1), 657 (278), 658 (2), 659 (157), 660 (542), 661 (2), 662 (165), 663 (542), 664 (101), 665 (168), 666 (218), 667 (60) |
| 30 `c_intro_recon` | 681 (2), 682 (2), 683 (2), 684 (2), 686 (2), 687 (2) |
| 31 `guard_trap` | 13 (24), 670 (10), 672 (10), 673 (10), 677 (16), 680 (2), 681 (74), 682 (100), 683 (8), 684 (100), 686 (31), 688 (1), 689 (100), 690 (12), 691 (1), 692 (115), 693 (100), 694 (5), 696 (100), 697 (25), 698 (100), 699 (1), 700 (1), 704 (1), 712 (67), 714 (11), 715 (99), 718 (99), 719 (2), 721 (2), 722 (65), 723 (37), 724 (37), 725 (37), 726 (36), 727 (36) |
| 33 `m_gauntlet_gauntlet` | 27 (12), 1162 (1), 1163 (62) [p1], 1164 (47), 1167 (4), 1168 (18), 1170 (26) [p3], 1175 (13), 1178 (23) [p7] |
| 34 `crate_small` | 27 (100), 1163 (142), 1168 (142), 1179 (142), 1180 (142), 1181 (14), 1182 (5) |
| 35 `v_blimp_anchor` | 14 (1), 27 (2), 1164 [p2], 1168 (8), 1170 (2) [p2], 1175 (9), 1178 (1), 1272 (7), 1275 (2) [p1], 1277 (7), 1280 (2) |
| 37 `c_dragon_giant` | 10 (3), 14 (14), 27 (8), 901 (8), 904 (6) [p4], 905 (4), 906 (3) |
| 38 `wall_hook` | 27 (5), 1105 (20), 1107 (40), 1108 (40), 1110 (5) [p35], 1111 (1) [p9], 1113 (6) [p29], 1114 (6) [p4], 1119 (2) [p2], 1120 (5), 1121 [p2], 1122 [p2], 1123 (2), 1124 (3) |
| 40 `c_intro_recon` | 843 (17), 845 (16), 847 (1), 848 (17) |
| 41 `jt` | 27 (348), 110 (1019), 111 (53) |
| 42 `jt` | 27 (126), 1153 (15), 1154 (4), 1155 (134), 1156 (134), 1157 (134), 1158 (104) |
| 43 `v_ext_follow` | 27 (6), 1302 (13), 1303 (1), 1304 (7), 1305 (6), 1306 (13), 1307 (2), 1308 (13), 1313 (2) |
| 44 `v_lion_boss` | 27 (3) |
| 45 `jt` | 13 (2607), 27 (957), 539 (7047), 541 (23), 542 (4685) |
| 46 `npc_wolf` | 27 (1), 1807 (1), 1808 (1) |
| 47 `jt` | 3 (37), 4 (23), 5 (125) [p2], 7 (4), 8 (123) [p33], 9 (2), 10 (15), 13 (455), 15 (2), 27 (4718) [p10], 31 (195), 32 (867), 33 (34) [p1], 34 (17) [p1], 35 (8), 37 (32), 39 (23), 40 (2) [p1], 45 (14) [p1], 46 [p2], 52 (5), 53 (80) [p51], 61 (4), 62 (3), 63 (62), 64 (2), 65 (55), 69 (15), 78 (13) [p6], 82 (22), 83 (22), 86 (101) [p67], 91 (42), 92 (1) |
| 48 `i_trainer` | 32 (120), 64 (68) |
| 49 `o_macro` | 5 (4), 8 (3), 27 (7), 33 (2), 35 (2), 53 (4), 86 (1), 937 (3), 948 (1), 950 [p1] |
| 50 `panda_king_torso` | 32 (5), 255 (5) |
| 51 | 33 [p1], 764 [p3] |
| 52 `jt` | 32 (36), 33 (36), 35 (36), 53 (72), 61 (36), 62 (36), 254 (36), 797 (36), 812 (504), 820 (36), 948 (36) |
| 53 `murray` | 32 (31), 33 (31), 35 (31), 45 (62), 53 (62), 61 (31), 62 (31), 254 (31), 255 (31), 762 (31), 763 (31), 812 (403), 937 (31), 948 (31) |
| 54 `bentley` | 32 (34), 33 (34), 35 (34), 53 (68), 61 (34), 62 (34), 254 (34), 255 (34), 762 (34), 763 (34), 797 (34), 812 (442), 830 (34), 831 (34), 832 (34), 948 (34) |
| 55 `shaman` | 32 (9), 33 (9), 35 (9), 48 (27), 61 (9), 62 (9), 254 (9), 255 (9), 762 (9), 763 (9), 797 (9), 812 (117), 948 (9) |
| 56 `panda_king` | 32 (6), 33 (6), 35 (6), 48 (18), 53 (6), 61 (6), 62 (6), 254 (6), 255 (6), 762 (6), 763 (6), 797 (6), 812 (78), 948 (6), 1881 (6), 1882 (6), 1886 (6), 1888 [p1] |
| 57 `penelope` | 32 (8), 33 (8), 35 (8), 48 (24), 53 (8), 61 (8), 62 (8), 254 (8), 255 (8), 762 (8), 763 (8), 797 (8), 812 (104) |
| 58 `npc_dingo` | 3 (1), 8 (75) [p176], 10 (4), 13 (4) [p1], 32 (20), 33 (67), 35 (55), 49 (17), 53 (307) [p1], 61 (63), 62 (48), 64 (59), 69 (4), 82 (5), 83 (2) [p12], 253 (2), 254 (2), 255 (66), 262 (2), 264 (55), 265 (16), 267 (1698), 268 (29), 269 (70), 270 (59), 271 (280), 277 (52), 285 [p6], 288 [p2], 291 [p44], 292 [p23], 293 [p23], 294 (4) [p16], 298 (8) [p8], 301 (2), 309 (21), 310 (21), 313 (5), 314 (5), 315 (37), 319 (49), 320 (49), 321 (47) [p2], 322 (6) [p66], 323 [p15], 324 [p5], 325 [p4], 329 (43), 330 (4) [p15], 331 (1) [p7], 332 (53) [p1], 333 (5), 337 (24) [p3], 338 (16) [p2], 344 (51), 346 (1) [p1], 347 (49), 348 (64), 349 (4), 355 [p19], 366 [p15], 367 (47), 368 (47), 369 (3), 372 (68), 374 (2), 375 (2), 376 (4), 377 (4), 378 (4), 379 (4), 937 (65), 948 (4), 950 (2) |
| 59 `dimitri` | 8 (6) [p2], 32 (6), 33 (6), 35 (6), 45 [p5], 53 (6), 61 (6), 62 (6), 64 (6), 255 (6), 267 (60), 309 (6), 310 (6), 313 (6), 314 (6), 345 (6), 346 (6), 937 (6) |
| 60 `carmelita` | 8 (20) [p2], 32 (10), 33 (10), 35 (10), 45 (10), 48 (10), 49 (10), 53 (50), 61 (10), 62 (10), 64 (10), 255 (10), 262 (10), 267 (370), 268 (10), 269 (20), 277 (10), 309 (10), 310 (10), 319 (10), 320 (10), 321 (10), 332 (10), 337 (10), 338 (10), 344 (10), 346 (10), 349 (10), 380 (10), 937 (10), 948 (10), 1540 (10), 1541 (10), 1542 (10), 1543 (10), 1544 (10), 1545 (10), 1547 (10) |
| 61 `npc_wolf` | 8 (1) [p1], 13 [p6], 33 (2), 35 (2), 45 (1), 48 (2), 53 (11), 61 (2), 62 (2), 64 (2), 253 (1), 254 (1), 255 (2), 264 (2), 265 (1), 267 (36), 271 (5), 277 (2), 291 [p1], 298 [p6], 303 (1), 309 (2), 310 (2), 313 (1), 314 (1), 319 (1), 320 (1), 322 (1), 329 (1), 331 [p6], 332 (1), 337 (1), 338 (2), 344 (2), 347 (1), 348 (1), 349 (2), 367 (1), 368 (1), 374 (1), 375 (1), 937 (2) |
| 62 `v_lion_boss` | 8 (3) [p1], 33 (3), 35 (3), 53 (9), 61 (3), 62 (3), 64 (3), 83 (3), 255 (3), 262 (3), 264 (3), 267 (84), 268 (3), 269 (6), 270 (3), 271 (15), 277 (3), 294 [p1], 329 (3), 332 (3), 344 (3), 347 (3), 348 (3), 349 (3), 355 [p1], 372 (6), 937 (3), 948 [p1] |
| 63 `npc_baron` | 8 (3), 32 (6), 33 (3), 35 (3), 53 (6), 61 (3), 62 (3), 64 (3), 253 (3), 255 (3), 264 (3), 267 (69), 268 (3), 269 (3), 277 (3), 294 (3), 319 (3), 320 (3), 329 (3), 332 (3), 338 (3), 344 (3), 347 (3), 348 (3), 349 (3), 355 (3), 372 (6), 937 (3) |
| 64 `muggshot` | 8 (3), 33 (3), 49 (3), 53 (9), 61 (3), 255 (3), 265 (9), 267 (36), 268 (3), 277 (3), 309 (3), 310 (3), 332 (3), 337 (3), 338 (3), 344 (3), 345 (3), 348 (3), 349 (3), 937 (3) |
| 65 `npc_prince` | 8 (3), 32 (3), 33 (3), 35 (3), 53 (24), 61 (3), 62 (3), 64 (3), 255 (3), 264 (3), 267 (96), 268 (3), 269 (6), 270 (3), 271 (21), 277 (3), 309 (3), 310 (3), 313 (3), 314 (3), 315 (3), 319 (3), 320 (3), 322 (3), 329 (3), 332 (3), 338 (3), 344 (3), 347 (3), 348 (3), 372 (6), 937 (3) |
| 66 `npc_le_fwee` | 8 (2) [p2], 33 (2), 35 (2), 53 (6), 61 (2), 62 (2), 64 (2), 83 (2), 255 (2), 262 (2), 264 (2), 267 (60), 268 (2), 269 (4), 270 (2), 271 (14), 272 (2), 277 (2), 309 (2), 310 (2), 313 (2), 314 (2), 315 (2), 319 (2), 320 (2), 322 [p1], 329 (2), 332 (2), 337 (2), 344 (2), 347 (2), 348 (2), 372 (4), 937 (2) |
| 67 `npc_doctor_m` | 8 (4) [p2], 32 (20), 33 (4), 35 (4), 53 (36), 61 (4), 62 (4), 64 (4), 255 (4), 264 (4), 267 (68), 268 (4), 269 (12), 277 (4), 313 (4), 314 (4), 315 (4), 319 (4), 320 (4), 322 [p1], 329 (4), 330 [p1], 331 [p1], 332 (4), 338 (4), 344 (4), 348 (4), 349 (4), 355 [p1], 937 (4), 948 [p1], 950 [p1] |
| 68 `c_turret` | 27 (1), 53 (2), 1094 (1) [p1], 1095 (1) [p1], 1103 (1), 1104 (1) [p1] |
| 69 `safe_house` | 8 (18) [p10], 13 (6), 1516 (6), 1517 (6) [p15], 1518 (6) |
| 70 `v_macro` | 40 (5) |
| 71 `v_apt_disguise` | 1255 (5) |
| 73 `hack_color_lock` | 8 (6), 13 (4), 39 (3), 53 (5), 937 (4), 1552 (4), 1553 (4), 1557 (4), 1558 (4), 1559 (4) |
| 74 `hack_ship` | 3 (12), 8 (3) [p6], 27 [p2], 33 (4), 34 (4), 53 (4), 937 (4), 948 (3) [p1], 1557 (4), 1560 (4), 1562 (4), 1563 (8), 1564 (4), 1566 (1), 1567 [p2] |
| 75 `hack_turret` | 3 (5) [p4], 5 (10), 8 (6) [p4], 33 (14) [p1], 53 (22), 86 [p4], 937 (22) [p1], 1552 (9), 1553 (22), 1555 (9), 1556 (9), 1558 (3), 1559 (3), 1560 (10), 1569 (32), 1570 (14), 1571 (12), 1572 [p4], 1574 (34) [p10], 1575 (10), 1576 (14) [p2], 1577 (3), 1578 (14), 1579 (3), 1580 (3) |
| 76 `hack_bullet` | 13 (16), 33 (16), 53 (4), 1553 (16), 1557 (4), 1558 (3), 1559 (3), 1587 (3) |
| 77 `hack_lock` | 1591 (3), 1593 (3) |
| 78 `h_ext_hack` | 39 (10), 53 (10), 69 (10), 86 (10), 1552 (10), 1553 (10), 1596 (20), 1597 (10) |
| 79 `o_lock` | 13 (4), 1602 (4), 1603 (4), 1604 (4) |
| 80 `h_wall_safe` | 1606 [p6], 1608 [p6], 1610 (9) |
| 81 `o_truck_player` | 33 (1), 34 (1), 35 (1), 82 (1), 83 (1), 937 (1), 948 (1), 1617 (4), 1618 (1), 1619 (1), 1620 (1), 1621 (1), 1622 (1), 1623 (1), 1624 (1), 1625 (1), 1626 (1), 1628 (1), 1629 (1), 1631 (1), 1634 (1), 1637 (1), 1638 (1), 1639 (1), 1640 (1), 1641 (1), 1642 (1), 1643 (1) |
| 82 `h_biplane_hero_multi` | 3 (2) [p3], 8 (3) [p4], 27 [p1], 32 (3), 33 (5), 35 (5), 36 (5), 53 (6), 61 (3), 937 (2), 948 (1) [p4], 1684 (5) [p3], 1685 [p65], 1686 (2) [p3], 1687 (1) [p1], 1688 (1) [p1], 1689 (1) [p1], 1694 (3), 1698 (3), 1699 (5), 1701 (6), 1702 (3) [p1], 1703 (3), 1705 (2), 1706 (2), 1707 (2), 1711 (3), 1712 [p1], 1714 (3), 1717 (1) [p1], 1720 (1), 1721 (1), 1722 (3), 1723 (3), 1724 (3), 1725 (3), 1726 (3), 1728 (6), 1729 (3), 1730 (3), 1732 (2), 1736 (3), 1737 (3), 1738 (4), 1739 (3), 1743 (3), 1744 (3), 1745 (3), 1746 (3), 1747 (3), 1748 (3), 1749 (3), 1750 (3), 1751 (3), 1752 [p1], 1754 (3), 1755 [p2], 1757 [p2], 1761 [p2], 1769 (2), 1771 [p8], 1773 [p8] |
| 83 `h_raft` | 27 [p1], 33 (2), 34 (2), 53 (2), 61 (2), 62 (2), 948 (2), 1783 [p1], 1789 [p1], 1790 [p1], 1791 [p1], 1792 (2) |
| 84 `p_jolly_boat` | 27 [p1], 33 (1), 34 (1), 35 (1), 53 (1), 61 (1), 62 (1), 937 (1), 948 (1), 1778 (1), 1779 (1), 1783 (1), 1784 (1), 1792 (1), 1793 (1), 1794 (1), 1795 (1), 1796 (1), 1797 (1), 1798 (1), 1800 (1), 1801 (1), 1802 (1), 1803 (1) |
| 85 `c_rccar` | 27 [p1], 32 (5), 33 (7), 34 (7), 35 (7) [p1], 53 (6), 61 (7), 82 (7), 83 (7), 948 (5), 1809 (28), 1810 (7), 1811 (7), 1812 (7), 1813 (7), 1814 (7) [p2], 1815 (7) [p2], 1816 (7), 1817 (7), 1818 (7), 1819 (7), 1820 (7), 1825 [p1], 1828 (5) [p1], 1831 (10), 1832 (10), 1833 (5), 1835 (5), 1836 (7), 1837 (5), 1838 [p1], 1839 [p1], 1843 [p1], 1844 [p1] |
| 86 `bentley_webcam` | 32 (34), 1864 (34), 1865 (34), 1866 (34), 1867 (34), 1868 (34), 1869 (34), 1870 (34), 1871 (34), 1872 (34), 1873 (34), 1874 (34), 1875 (34), 1877 (612), 1879 (170), 1880 (34) |
| 87 `dmitri_swimmer` | 32 (2), 937 [p1], 1919 (2), 1922 (2), 1923 (2), 1924 [p1], 1925 [p1], 1926 [p1] |
| 88 `p_boat_hero` | 3 (4) [p1], 4 (8) [p2], 8 (15) [p18], 45 [p1], 53 (9), 61 (5), 62 (5), 83 (1), 86 [p3], 91 (4), 93 (8), 1954 (18), 1955 (18), 1956 (18), 1957 (18), 1958 (18), 1959 (18), 1960 (18), 1961 (18), 1962 (4) [p2], 1968 (9) [p2], 1974 (4), 1977 [p13], 1978 (4) [p2], 1979 (9), 1980 (8), 1982 (4), 1983 (7), 1985 (8), 1986 (3), 1987 [p2], 1989 (92), 1990 (8), 1992 (4), 1993 (4), 1994 (4), 2001 [p4], 2002 [p1], 2003 (4), 2004 (4), 2005 (72), 2006 (5) [p8], 2011 (4), 2012 (3), 2013 (16), 2014 (10), 2015 (8), 2016 (8) |
| 89 `bentley_webcam` | 13 (26), 27 (58), 33 (21), 34 (15), 35 (46), 53 (5), 61 (8), 82 (2), 83 (1), 91 (1), 427 (92), 428 (56), 429 (80), 430 (7), 431 (20), 437 (96), 438 (48), 439 (62), 440 (7), 441 (3) |
| 90 `chi_ammo` | 13 (9), 32 (5), 35 (16), 53 (4), 61 (1), 82 (6), 427 (6), 428 (6), 429 (6), 437 (16), 438 (6), 439 (16), 443 (6), 448 (6), 450 (3), 452 (11), 453 (5) |
| 91 `bullet_webcam` | 13 (102), 32 (102), 35 (1), 39 (35), 53 (94), 61 (6), 427 (73), 428 (66), 430 (71), 431 (44), 435 (1), 437 (154), 438 (30), 439 (147), 441 (40), 449 (35), 452 (151), 455 (151) |
| 92 `carmelita_missile_playable_charged` | 7 (1) [p15], 8 (1) [p15], 13 (69), 32 (58), 35 (1), 53 (16), 61 (1), 82 (1), 83 (1), 84 (1), 427 (69), 428 (64), 429 (2), 430 (16), 435 (67), 437 (68), 438 (17), 439 (68), 440 (1), 441 (51), 449 (50), 450 (1), 452 (68), 453 (1), 456 (1) [p1], 457 (68) [p1] |
| 93 `wrench_ammo` | 8 (5), 13 (9), 27 (2), 31 (3), 32 (1), 33 (11), 34 (12), 35 (5), 37 (5), 53 (4), 61 (1), 86 (1), 459 (21), 460 (1), 464 (16), 468 (13), 469 (1), 472 (5) |
| 94 `bouncer` | 13 (19), 63 (5), 65 (3), 467 (1), 469 (1), 496 [p106], 497 (18), 498 [p2] |
| 96 `m_gauntlet` | 13 (45), 27 (2), 44 (1), 500 (4), 501 (87), 503 (84), 504 (17), 505 (78), 506 (63), 507 (1), 508 (342) |
| 97 `jt` | 13 (4), 27 (231), 33 (7), 34 (3), 35 (4), 39 (6), 53 (84), 63 (2), 65 (10), 82 (4), 91 (6), 510 (50), 512 (502), 513 (48) |
| 98 `p_at_sea` | 512 (31) |
| 101 `o_ext` | 13 (1), 27 (1), 925 (4), 926 (5), 927 (1), 929 (18), 930 (29), 931 (23), 932 (27), 935 (2) |
| 103 `coin` | 13 (39), 32 (39), 49 (39), 954 (39), 955 (39), 956 (39), 957 (39), 958 (39), 959 (39), 964 (39) |
| 104 `i_prize_trainer` | 13 (3), 32 (1), 45 [p1], 49 (3), 954 (4), 955 (1), 956 (1), 957 (1), 958 (1), 963 [p9], 968 [p9], 969 [p5] |
| 105 `medicine` | 13 (39), 32 (39), 49 (39), 954 (39), 955 (39), 956 (39), 957 (39), 958 (39), 959 (39) |
| 106 `pickpocket_item` | 32 (27), 954 (27), 955 (27), 970 (810), 971 (810), 972 (810) |
| 107 `h_biplane_ammo_crate` | 13 (2), 954 (2), 976 (2) |
| 108 `p_treasure_at_sea` | 13 (1), 954 (1), 978 (1), 979 (1) |
| 109 `mini_bat` | 13 (1), 49 (1), 50 (1), 51 (1), 53 (1), 1057 (4), 1059 [p2], 1060 (1), 1061 (1), 1062 (1), 1063 (1), 1064 (1) |
| 110 `o_sky_dome` | 32 (10) |
| 111 `crate_small` | 3 (12), 5 (2), 8 (29), 13 (324), 27 (17), 32 (2), 35 (2), 37 (7), 39 (2), 49 (49), 50 (57), 51 (8), 53 (354) [p2], 61 (1), 63 (24), 65 (6), 1125 (171), 1128 (595), 1129 (9), 1130 (64), 1131 (55), 1132 (625), 1133 (21), 1134 (32), 1135 (165), 1136 (28), 1137 (82), 1138 (144), 1139 (65), 1140 (364), 1141 (301), 1142 (158), 1143 (1) |
| 112 `pickpocket_item_dispenser` | 3 (27), 32 (27), 45 [p3] |
| 113 `bentley_webcam_tossable` | 32 (68), 33 [p1], 34 [p1], 1197 (68), 1199 (34) [p1] |
| 114 `bentley_mine` | 32 (34), 53 (34), 1197 (34), 1203 (34) |
| 115 `guard_trap` | 32 (34), 53 (34), 1197 (34), 1209 (34) |
| 116 `booty` | 13 (39), 32 (39), 53 (39), 61 (39), 62 (39), 1257 (351), 1258 (351), 1259 (390), 1260 (351), 1262 (39), 1266 (39), 1267 (312), 1268 (234) |
| 118 `jt` | 27 (756), 1470 (760), 1471 (88), 1473 (88) |
| 119 `bentley_webcam` | 27 (38), 1477 (38) |
| 120 `mission_waypoint` | 5 (1), 8 (92) [p8], 27 [p4], 32 (35), 1483 (15), 1484 (1) [p2], 1486 (71) [p4], 1487 [p2], 1488 (71), 1489 (70), 1490 (70), 1491 (70), 1492 (7) [p2], 1493 (15) [p2], 1494 [p2], 1495 [p1] |
| 122 `jt` | 8 (1), 27 (43) |
| 124 `bentley_webcam` | 27 (34), 39 (34) |
| 125 `compass` | 32 (36), 1894 (36) |
| 126 `npc_shark` | 3 (1), 86 (1), 1936 (1), 1937 (1), 1953 (1) |
| 127 `treasure_map_dot_factory` | 1911 (12) |
| 129 `hack_ship_multi` | 27 (2), 69 (2), 2031 (2), 2032 (2), 2033 (3) |
| 130 `jt` | 5 (3), 113 (244), 115 (13018) [p3], 116 (28), 117 (28), 118 (14760) |
| 132 | 414 (334) |
| 133 `bentley_webcam` | 3 (57), 4 (84), 5 (34), 8 (256), 9 (28), 10 (59), 515 (16), 516 (2), 517 (9), 519 (1), 521 (13), 522 (15) |
| 134 `o_macro` | 10 (10), 729 (440), 732 (567), 733 (290), 734 (895), 735 (604), 736 (1420), 738 (245), 739 (63), 740 (924), 743 (1354), 746 (219) |
| 135 `c_macro` | 3 (4) [p1], 4 (8), 5 (52), 8 (8), 27 (16), 758 (188) |
| 136 `jt` | 1033 (83), 1035 (83), 1036 (83), 1037 (83), 1039 (64), 1040 (64), 1041 (19), 1042 (19) |
| 137 `p_dive` | 1047 (5), 1048 (42), 1051 (42), 1052 (42), 1053 (42), 1054 (42), 1055 (6) |
| 138 `h_macro` | 27 (863), 1074 (863), 1075 (863), 1076 (863), 1077 (863), 1078 (863), 1079 (863), 1080 (863) |
| 139 `bentley_dart` | 1184 (454), 1185 (491), 1186 (167), 1187 (491), 1188 (455) |
| 141 `v_ext_disguise` | 27 (17), 1496 (12), 1497 (500), 1498 (43), 1499 (40), 1500 (54), 1501 (1), 1504 (13), 1505 (2), 1506 (64), 1507 (1), 1508 (1), 1509 (1), 1510 (24) |
| 142 `npc_dingo` | 397 (455), 398 (439) [p1], 399 (198), 400 (229), 401 (9), 402 (67), 403 (112) [p1], 405 (62), 406 (30), 407 (37), 408 (500) |
| 144 `v_macro` | 1550 (5), 1551 (140) |
| 145 `o_ext_pz` | 1614 (1934), 1615 (3852), 1616 (16) |
| 147 `h_macro` | 4 (8), 5 (16), 27 (14) |
| 148 `jt` | 1657 (551), 1658 (233), 1659 (1082), 1660 (17), 1662 (631), 1665 (26), 1666 (195), 1667 (729), 1670 (108), 1671 (108), 1673 (959), 1676 (761), 1679 (604), 1680 (180), 1681 (180), 1682 (108), 1683 (432) |
| 149 `npc_doctor_m` | 1652 (50), 1653 (18), 1654 (29), 1655 (20), 1656 (19) |
| 150 `jt` | 524 (36), 525 (101), 526 (315), 527 (957), 529 (956), 530 (180), 531 (2116) |
| 151 `jt` | 536 (38), 537 (38) |
| 152 `c_ext_rccar` | 1847 (1), 1848 (1), 1849 (1), 1850 (1), 1851 (1), 1852 (1), 1853 (1), 1855 (1), 1856 (1), 1857 (1) |
| 153 `v_ext_treasure_map` | 1901 (6), 1902 (6), 1903 (6), 1904 (47), 1905 (47), 1906 (6) |
| 154 `p_at_sea_rig` | 1512 (230), 1513 (1), 1514 (2) |
| 156 `v_ext_rig` | 2029 (44), 2030 (10) |
| 157 `all_wayback` | 1246 (15), 1247 (15), 1248 (15), 1249 (6) |
| 158 `stock_swf` | 1210 (1333), 1211 (1872), 1212 (884), 1213 (236), 1214 (78), 1225 (6), 1236 (45) |
| 159 `h_macro` | 1211 (91), 1242 (33), 1243 (671) |
| 160 `h_macro` | 1211 (44) |
| 161 `stock_swf` | 1210 (39), 1211 (39), 1225 (39), 1226 (39), 1227 (39), 1237 (39), 1238 (39), 1239 (39), 1240 (39), 1241 (39) |
| 162 `episode_chooser` | 1211 (1), 1212 (1) |
| 163 `jt` | 1211 (174), 1236 (16) |
| 164 `h_macro` | 1211 (13), 1214 (13) |
| 165 `h_macro` | 1211 (8), 2043 (32) |
| 166 `p_boat_hero` | 1211 (6), 2023 (2) |
| 167 `stock_swf` | 1210 (39), 1211 (39), 1214 (39) |
| 168 `h_macro` | 7 (5), 1361 (5), 1362 (30), 1363 (4), 1364 (440), 1365 (440), 1366 (40), 1367 (62), 1368 (37), 1369 (17), 1370 (329), 1371 (357), 1372 (22), 1379 (34), 1380 (418), 1381 (155), 1385 (21), 1386 (21), 1387 (440), 1388 (440), 1389 (440), 1390 (440) |
| 169 `c_macro` | 1391 (5137), 1392 (1103), 1398 (45), 1399 (3010), 1400 (2136), 1401 (2136), 1402 (2136), 1403 (8), 1404 (46), 1405 (514), 1406 (104), 1407 (321), 1408 (3563), 1416 (5391), 1417 (2513), 1423 (5519), 1424 (5519), 1425 (5519), 1426 (5519), 1427 (5519) |
| 170 `h_macro` | 1428 (853), 1429 (534), 1430 (848), 1431 (848), 1432 (853), 1433 (853), 1434 (319), 1435 (319), 1436 (319), 1437 (59), 1438 (418), 1439 (8), 1443 (9), 1444 (60), 1445 (60), 1446 (8), 1447 (30), 1448 (141), 1449 (68), 1451 (464), 1452 (14), 1453 (5), 1454 (777), 1456 (853), 1457 (853) |
| 191 | 552 (7538), 553 (7644), 554 (2792), 555 (260), 556 (436), 557 (1602), 558 (11982), 560 (11926), 561 (11926), 562 (3), 563 (241), 564 (14670), 566 (197), 567 (15057), 569 (15264), 570 (14701), 571 (15264), 572 (15264), 573 (655), 575 (15155), 576 (14588), 577 (15264), 578 (2668), 579 (11313), 580 (15265), 581 (15265), 582 (11840), 584 (15293), 585 (2596), 586 (2713), 587 (5632), 588 (704), 590 (265), 591 (8649), 592 (9086), 593 (2751) |
| 192 | 552 (2234), 553 (361), 554 (1514), 556 (235), 557 (105), 558 (2321), 560 (2316), 561 (2316), 564 (2447), 565 (14), 567 (2359), 569 (2449), 570 (2403), 571 (2455), 572 (2444), 575 (2451), 576 (2337), 577 (2450), 578 (567), 579 (1182), 580 (2449), 581 (2264), 594 (2434), 596 (2466), 597 (86), 598 (2448), 603 (29) |

## 4. Test vectors [D]

- Most used options: those of the effect components (class 191): 584 (15,293 bodies), 580 and 581 (15,265),
  569, 571, 572 and 577 (15,264).
- Task records (class 169): 1423 to 1427 on all 5,519 task bodies; 1391 on 5,137; 1416 on 5,391.
- Exits (class 24): 835 on 461 of 503 bodies, 834 on 76.
- Lights (class 4): 159 to 162 on all 2,348 bodies.

## 5. Open questions

1. The meanings of most class-specific options not in section 2.
2. Whether the `0x2000` + class value types are enforced when an option is set.
