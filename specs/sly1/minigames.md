---
id: sly1-behaviour-minigames
title: Sly 1 minigame and boss levels
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      SCUS-97198 (USA) disc image sha256 b7d46b478efd1455f2142c00a0c81c3cf900bf46a72d0808e6d8bc477d25f49a; executable
      SCUS_971.98 sha256 d4ba3ce30047ffb2a825ef13d37a48c4df63aa57977157a194f66bd0b859796c; all 46 decompressed worlds
    used_for: >-
      which worlds hold which vehicle, turret, rhythm, boss and helper classes (counted through proxies); which
      worlds have no player character; option values on those objects; the task masks of the world table
  - kind: reference-project
    what: >-
      ProjectCane @ f77825d6 (2026-10-22), Sly1-Release: tank, rog (remote vehicle game), turret, puffer, suv, lgn,
      jetpack, rythm, mgv, clkwork, boss, spaprops (option meanings)
    used_for: >-
      goals, win and lose conditions, timers, counts, speeds and difficulty ranges; read for behaviour and
      described in our own words; marked [R]
  - kind: observation
    what: general knowledge of the game as played
    used_for: statements marked [O]
date: 2026-12-23
---

# Minigame and boss levels

Tags as in [gameplay-overview.md](gameplay-overview.md): **[D]** disc data, **[O]** observable, **[R]** reference
behaviour to be confirmed, **[I]** inferred. World numbers are indices of the world table ([disc.md](disc.md) 5);
class numbers are those of [object-stream.md](object-stream.md) section 6. Names chosen here for the classes are
descriptive; the class number is the identifier.

## 1. Which worlds

The world table marks the minigame jobs with a task mask of `0x2` (key only, no vault and no timed run)
([level-flow.md](level-flow.md) 1). [D] With the bosses and episode 5:

| World | Name | Kind | Distinctive objects [D] | Player character (class 7) present [D] |
|---:|---|---|---|---|
| 9 | Treasure in the Depths | underwater remote-vehicle defence | 21 remote vehicle ×1; 66, 67, 68, 69 ×1 each; 95 game controller ×2 | no |
| 15 | Murray's Big Gamble | turret defence | 22 turret ×1; 14 companion ×1 | yes |
| 16 | At the Dog Track | vehicle race | 25 vehicle ×5 (one playable); 14 companion | yes |
| 25 | Piranha Lake | creature-shooting under a timer | 24 player creature ×1; 15 food creature ×1; 72 target ×1; 68 ×1 | yes |
| 27 | A Ghastly Voyage | armoured-vehicle level | 20 armoured vehicle ×1 | yes |
| 28 | Down Home Cooking | arena with spawned enemies | 17, 18 guard variants; 104 spawner ×1 | yes |
| 29 | A Deadly Dance (boss) | rhythm duel | 19 boss ×1; 28 rhythm controller ×1; 144 rhythm sequences ×4 | yes |
| 34 | The King of the Hill | turret defence | 22 turret ×1; 14 companion | yes |
| 35 | Rapid Fire Assault | armoured-vehicle level | 20 armoured vehicle ×1 | yes |
| 37 | A Desperate Race | vehicle race | 25 vehicle ×5 (one playable); 14 companion | yes |
| 39 | A Hazardous Path | gun-platform level | 26 gun platform ×1 | yes |
| 40 | Burning Rubber | vehicle chase | 25 vehicle ×1 (playable) | no |
| 42 | Bentley Comes Through | small remote vehicle collecting codes | 29 small vehicle ×1 | no |
| 43 | A Temporary Truce | turret defence | 22 turret ×1 | yes |
| 45 | A Strange Reunion (final boss) | jet-pack flight against the final boss | 27 jet pack ×1; 74 final boss ×1; 75 its damage part ×1 | yes |

The armoured vehicle (class 20) also stands in the hubs of episodes 3 and 4 (worlds 22 and 31). [D] Bosses of
episodes 1, 2 and 4 (worlds 11, 20, 38) are fought on foot with the normal moves (guards spec). [O]

Common rules [R]:

- When the player character is absent, the playable vehicle is the player object. Vehicles take charms like the
  player: a charm absorbs a hit and the vehicle flashes for 2 s; pickups are collected automatically within a radius
  (150 units for the armoured vehicle, 200 for race vehicles, 300 for turrets).
- Losing restarts the minigame through the checkpoint rules of [level-flow.md](level-flow.md) 4; every loss also
  feeds the difficulty adjustment ("easy" to "hard" ranges below move towards "easy" after failures).
- Winning a key-only level gives its key ([level-flow.md](level-flow.md) 1).

## 2. Boss health

The boss health bar, per episode [R]:

| Episode | Phases | Hits per phase | Total | Health shown full at start |
|---:|---:|---:|---:|---|
| 1 (world 11) | 4 | 1 | 4 | no (fills in) |
| 2 (world 20) | 3 | 1 | 3 | yes |
| 3 (world 29) | 4 | 1 | 4 | yes |
| 4 (world 38) | 5 | 10 | 50 | no |
| 5 (world 45) | 4 | 5 | 20 in stage A, refilled to 20 for stage B; stage C sets 4 × 4 = 16 (section 11) | no |

Each hit removes one; when a phase's hits run out the next phase starts with full hits; the bar shows
(remaining full phases × hits per phase + hits left) / total. After a hit the bar flashes for 0.5 s and shakes for
0.75 s. [R] In world 29 the hits are the four cane hits of section 8.5, not the rhythm turns.

What counts as a hit in the other fights on foot ([guards.md](guards.md) 8.1 to 8.3) [X] [D]:

| World | One health is lost when | Fight won by |
|---:|---|---|
| 11 | the cane hits the boss while he is deflated | the 4th such hit |
| 20 | a floor's lamps are all lit (8, 8, 6), never by hitting him | the 3rd floor |
| 38 | an absorbed cane hit; after 10 of them one more hit stuns him and costs no health | the hit after the 50th |

Winning marks the world finished and saves the game at once, before the closing dialogue.

## 3. World 9: remote vehicle under water

[X] unless marked: the rules were read in the executable from 0x1A3C40 to 0x1A7AA0 and agree with the reference.

**The aim**: chests drop into an arena; destroy **40** of them before a crab carries even one away. The counter shows
chests destroyed / 40.

| Object | Class | On the disc [D] |
|---|---:|---|
| the player's vehicle | 21 | OID 1422; replaces the player character for the whole world |
| crab | 66 | OID 1469, one record, cloned by the game |
| chest | 67 | OID 1489, one record, cloned by the game |
| crab hole with a door | 68 | OID 1439, seven, OID 1438 and 1454 to 1459 for their placements |
| prize holder with the key inside | 69 | OID 1461; its key is a class 89 object |
| referee | 95 | OID 1499 while the key is not owned, OID 1500 once it is; the other is removed at load |

(Correction: the earlier text called class 68 a treasure container. It is the hole the crabs come out of and carry
chests into. The controllers' class is 95.)

### 3.1 Controls and movement

- **Left stick drives** relative to the camera: speed asked for = stick deflection × **2600** units/s (option 804
  [D]; 2000 by default), in the stick's direction. The heading follows only while the deflection is above 0.3.
  Friction with the floor (20) brings the vehicle to that speed almost at once. It turns its body toward the
  heading at up to 20 rad/s, slowing over the last 0.3 s. [R for the constants]
- **Right stick aims and fires.** The turret turns toward the stick (camera-relative, only while deflection is
  above 0.8) at up to 30 rad/s, slowing over the last 0.2 s. While the deflection is **0.8 or more** the guns fire;
  there is no fire button.
- **Guns** [D]: the firing clip is 10 frames long and loops; one gun fires at frame 0, the other at frame 5, so 12
  shots a second in all. A shot flies straight at 9000 units/s for up to 5 s.
- The vehicle **cannot be hurt** and no life can be lost here. Chests and crabs only push it sideways, and it cannot
  push a chest. [R]

### 3.2 Chests

- A chest appears at a height of 3000 above a random place and falls; it moves only vertically. The place is in a
  ring round (−400, 0): distance from 700 plus its own radius to 1500, at a random angle, with the y part
  multiplied by 1.46. Up to 8 places are tried, until one is clear of the vehicle, the crabs and the other chests;
  if none is, it is tried again on the next update. [R for the ring; D for centre and 700]
- **Hits**: it takes **4** (option 806 = 4 [D]; 8 by default). A shot counts only if 0.2 s have passed since the last
  change, so the fastest kill takes 0.6 s. For every 1.0 s without a counted shot it **recovers one hit**. A carried
  chest cannot be hit.
- When it is destroyed, the count goes up by one and the crab that was after it picks another chest or wanders.

### 3.3 Crabs

| State | What it does | Until |
|---|---|---|
| 1 comes out | the hole's door opens; the crab walks from the hole to the point in front of it | within 10 units: 3 if a chest is free, else 2. The door closes |
| 2 wanders | walks to a random point (within 2300 of the origin, y × 1.46); a new one every 1.0 to 2.5 s or when within 50 | a chest without a crab falls (it takes the nearest wandering crab) or it touches a chest |
| 3 fetches | walks to its chest | it touches a chest, any chest: it takes that one |
| 4 grabs | stands still for the grab clip (OID 670, 20 frames [D]) | then it picks the **nearest free hole**: 5; none free: 2 |
| 5 carries | walks backward to the point in front of the hole | within 10 units: 6. The door opens |
| 6 leaves | walks backward into the hole | within 10 units: **the chest is lost** |
| 7, 8 celebrates, sulks | after a loss, after a win | the end |
| 9 dies | explodes, removed on the next update | |

- **One shot kills a crab** in any state but 0, 9 and 10. A carried chest drops where it is and is free again, for
  the nearest wandering crab first. **In state 6 the chest is destroyed with the crab and counts as destroyed.**
- **Walking**: if its heading is more than 0.0524 rad (3°) off the way to the target it turns on the spot;
  otherwise it moves at full speed. A way that would cross the circle of radius 700 at the centre is bent around
  it. [R]
- If a crab touches a chest that belongs to another crab, it takes it over, and the other one looks for a new chest.

### 3.4 How it gets harder

With p = destroyed / 40, each quantity goes from its first to its last value as p goes 0 to 1: evenly, except crab
speed, which follows 2p − p². They are worked out again at each destroyed chest. Counts are cut to whole numbers.

| Quantity | Normal, first → last [D] | With full help [D] | Repeat (OID 1500) [D] |
|---|---|---|---|
| chests at once | 2.25 → 4.5 | 1.0 → 2.5 | 2.25 → 4.5 |
| crabs at once | 2.0 → 4.5 | 1.0 → 2.5 | 2.25 → 4.75 |
| seconds between chests | 0.2–0.3 → 0.1–0.2 | the same | the same |
| seconds between crabs | 0.4–0.5 → 0.25–0.33 | 1.0–1.5 → 0.5–1.0 | as normal |
| crab speed, units/s | 650 → 800 | 400 → 550 | 650 → 800 |
| crab turning, rad/s | 4 → 5 | 2.5 → 4 | 4 → 5 |

- (Correction: the earlier table gave the program's defaults, which the disc replaces.)
- The **help** column is mixed in by the square of the difficulty help h (option 803 = (0, 0, 1)): value =
  normal + h² × (full help − normal), read once when the world loads. The repeat controller uses no help.
- A new chest or crab is started when its time is up and the number out is below the limit. When one leaves while the
  number was at the limit, or the limit rises, the time starts again at a random value in the range. All chests, also
  those still falling, count toward the limit. The game stops making chests when 40 have been made. A crab comes from
  a random free hole.

### 3.5 Start, win and loss

1. **Descend**: the vehicle comes down on clip OID 666 (180 frames [D]); no control.
2. **Instructions**: dialogue OID 827, unless this world's first dialogue has been played before. Nothing spawns.
3. **Play**: the counter is shown.
4. **Win** (40 destroyed, none lost): dialogue OID 829, all crabs sulk, the difficulty help is reset to 0.
   - First time: when the dialogue has ended the prize holder bursts and the **key flies to the vehicle** at once
     (the game would first play a clip OID 691, but the disc has none [D]), at up to 3000 units/s, and is collected
     on contact. 3 s later the vehicle leaves.
   - Key already owned: the vehicle leaves when the dialogue has ended and at least 5 s have passed.
   - Leaving: clip OID 667 (180 frames [D]) lifts the vehicle, and the world's **default exit** (OID 1417) is
     triggered.
5. **Loss** (the first chest lost): dialogue OID 830; crabs that carry nothing celebrate; the difficulty help rises
   as for a death, but no life is taken. When the dialogue has ended the "Try again?" question comes up (ID 26):
   **Yes restarts the world** from step 1, with a count of 0; No makes the vehicle leave as after a win, without
   the key. [R for the answers]

- The world has one life token (OID 1356). [D]

## 4. Turret levels (worlds 15, 34, 43)

**Summary.** The player aims and fires a fixed turret (class 22, OID 8) and cannot move. In worlds 15 and 34 he
covers a companion (class 14, OID 7) who walks to the level's key by himself; in world 43 he covers the player
character, who runs a chain of jump guides by himself. There is no timer, no score and no health bar: the protected
character dies from one hit unless a charm is left. None of the three worlds has a checkpoint (class 56), so a loss
always starts the level from its beginning. [D]

| World | Protected | Won when | Exit |
|---:|---|---|---|
| 15 Murray's Big Gamble | companion | he takes the key OID 1890 and his celebration ends | OID 2186 (default) to world 13 |
| 34 The King of the Hill | companion | he takes the key OID 1937 and his celebration ends | OID 1600 (default) to world 31 |
| 43 A Temporary Truce | player character | the last guide's label 1996, plus 1.0 s; there is no key | OID 1997 to world 44 |

### 4.1 The turret (class 22)

[X] 0x1E5378 to 0x1E5EB0, unless marked.

- **Taking control.** In worlds 15 and 34 the player character jumps onto the turret at the end of a guide; a volume
  there makes the turret the active object, a boarding clip of 60 frames plays, and the character is replaced by a
  seated copy. [D] World 43 takes control by script at once and hides the turret. [D] While manned: the camera's
  greatest zoom is **100** times, the binocular view with its reticle is on, and the camera sits at the turret's own
  anchor point (OID 53). On leaving, the zoom limit returns to **10**. (Correction: the earlier text had the two zoom
  limits the wrong way round.)
- **Aim.** The left stick moves the aim point on the screen by 0.4 of half the screen's width or height per update
  at full deflection (24 per second × the time step), measured from where the camera looks now; the camera then
  swings after it with a spring of 20 and a damping of 7. [X 0x14A190, 0x261C8C] A steady full deflection therefore
  turns the view at about 0.8 rad/s across and 0.6 rad/s up or down without zoom, and proportionally slower when
  zoomed in. [I] "Turrets: Up = Aim Down/Up" in the options reverses the vertical direction (bit 0x400 of the
  settings).
- **Limits**, from the turret's own heading: ±1.5 rad across, ±0.7 rad up and down by default (options 1045, 1044).
  World 15: ±1.7 across. World 34: ±1.0 across. World 43: −1.0 to +0.7 up and down. [D]
- **Zoom is automatic**: the player has no zoom button here. A script names an object to watch, with a radius and a
  fraction (script method 674: object, fraction, radius; a radius of −1 means the object's own). The view narrows
  until a sphere of that radius around the object would fill that fraction of the view, but never so far that the
  object leaves the picture: when it is off to the side the view stays wide enough to show it. It does not turn the
  camera. So the zoom tells the player where the danger is. Zooming in follows the four-value smoothing (physics.md
  4) with (0.2, 0, 0.5, 1.0) × (1 + 3·d), d being the zoom still to go on a scale of 0 to 1; widening to keep the
  object in view uses (0.25, 0, 0.75, 2.25). The zoom holds still while the reticle is on a target. [X 0x261C40,
  0x261C50, 0x249EA0] [R]
- **What the ray hits.** Each update a ray goes from the reticle's screen point, from 10 to 80000 units deep. It
  ignores the turret, its shots, and anything set to ignore them. The launcher turns so that a shot from its muzzle
  goes to the point hit. The reticle shows *target* on a guard or on one of the objects listed by the turret
  (option 1043, at most 16), *friend* on the companion or the player character, else neutral. The colour changes
  nothing about the shot.
- **Firing.** **Square or Cross, on the press**; holding does not repeat. A shot leaves at once and the firing
  clip lasts 20 frames at double speed, so at most **one shot per 1/6 s**; presses during the clip are lost. The pad
  rumbles. The launcher holds 16 shots that are reused: a 17th cannot leave while 16 are still flying. There is no
  ammunition count. [D]
- **The shot.** Worlds 15 and 34: 70000 units/s, explodes on the first touch, blast radius 50. World 43: starts at
  40000 units/s and speeds up by 1500 units/s² to at most 45000, explodes on touch, and passes through the player
  character. [D] A guard dies from one shot unless said otherwise below.
- **Camera follows the protected character** instead of the stick while option 1067 of the turret is on; the
  scripts use this before the action starts and after it ends.

### 4.2 The companion (class 14, worlds 15 and 34)

[X] 0x190000 to 0x1907D8, unless marked.

- **Walking.** His route is one long animation clip that moves him; he does not search for a way. Pausing for danger
  suspends the clip, and he goes on from where he stood. [R] He cannot attack.
- **Fear.** When he touches a "flee" volume, its script gives him a guard to fear (at most 4 at a time) and a
  marker. If that guard is alive in the world he runs to the marker, turns to its heading and waits there
  until every feared guard is **dead or removed**; then he returns to his route. If the guard is already dead when he
  arrives he walks on without stopping. So shooting early saves time, and nothing goes on while a feared guard
  lives. An obstacle can be feared in the same way (world 34).
- **Damage.** Any one hit counts in full; there is no health value:

  | Hit | Result |
  |---|---|
  | by an enemy, with a charm left | stunned (clip OID 365, 176 frames; 363, 131 frames, for a crush); leaving the stun uses up **one charm** |
  | by an enemy, no charm left | he dies |
  | **by the turret's own shot** | **he dies, whatever charms are left** |

  Hits are ignored while he is already stunned or dying, and while the hands-off count is above 0
  (player-moves.md 7).
- **Death**: clip OID 364, with the loss at frame 200; for a crush clip 362, with the loss at frame 110. The loss
  is an ordinary player death: one life is taken and the world starts again; with no life left it is game over. [D]
  [R]
- While he is stunned or dying he collects nothing, and up to 8 living guards play their taunt. [R]
- **Pickups.** Coins, charms and the key fly to him, not to the turret, within **300** units. A charm he collects is
  the player's charm, and the charm display follows him. [R]
- **The key.** On collecting it he plays the celebration clip OID 239 (833 frames, 13.9 s), turning to the camera; at
  frame 779 it triggers the level's **default exit**. [D]

### 4.3 World 15, "Murray's Big Gamble"

[D] unless marked.

**Start.** The default warp 2108 starts guide 1974 (run, then jump to the turret at (4685, 651, 1457)). Arriving from
the map uses warp 2121: the player character is put on pipe 2069, guide 2122 takes him to the briefing, dialogue
2130 plays if it has not yet been played, and guide 1974 follows. On taking the turret: letterbox off after 0.5 s;
after 1.0 s the camera follows, and zooms to, the gate.

**Opening move.** The companion stands at (5624, −6868, 267) behind the gate OID 2056 (6121, −6818, 375). Nothing
happens until the player **shoots the gate**. It breaks, the companion starts his route clip 2062 (3180 frames), the
music rises and the stick takes over from the camera. At volume 1601 (11601, −5425, 1390) his route stops while the
lift OID 1603 carries him (clip 1602, 120 frames); then route clip 2095 (3000 frames) leads to the key.

**Encounters.** The companion's own touch triggers every step. Each encounter has up to three volumes along his
way: one adds the guard to the world, one gives him the guard to fear and the marker to run to. A third volume is
touched by the guard itself and makes it attack.

| Added by | Guard | Feared from | Marker | | Added by | Guard | Feared from | Marker |
|---:|---:|---:|---:|---|---:|---:|---:|---:|
| 1574 | 1538 | 1537 | 1446 | | 1583, 4.0 s | 1555 R | 1554 | 1455 |
| 1575 | 1540 | 1539 | 1447 | | 1533 removes it 0.5 s later | 1534 (obstacle) | 1556 | 1456 |
| 1576 | 1542 | 1541 | 1448 | | 1586 | 1558 | 1557 | 1457 |
| 1577 | 1544 | 1543 | 1449 | | door 1588, 1589 | 1560, 1561 | 1559 | 1458 |
| 1578 | 1546 | 1545 | 1450 | | door 1591 | 1563 | 1562 | 1459 |
| 1579 | 1548 R | 1547 | 1451 | | door 1593 | 1565 | 1564 | 1460 |
| 1580, 3.0 s | 1370 R | 1549 | 1452 | | door 1595 | 1567 | 1566 | 1461 |
| 1581 | 1551 R | 1550 | 1453 | | 1596 | 1569 | 1568 | 1462 |
| 1582, 2.05 s | 1553 R | 1552 | 1454 | | 1597 | 1571 | 1570 | 1463 |
| | | | | | 1598 | 1573 | 1572 | 1464 |

"R" marks rocket guards; numbers are the OIDs of the proxies. A time is the delay before the guard acts. Doors are
opened by volumes 1584, 1587 (two doors), 1590, 1592 and 1594 and closed again by 1622 to 1627; a door adds its
guards as it opens and removes those left over once it has closed.

- **Club guards**: 14 (class 10, OID 1636). One shot kills. They see nothing until scripted, chase the companion and
  strike from up to 500 units; the club hurts (a crush) in frames 30 to 37 of the 69-frame attack clip.
- **Rocket guards**: 5 in use (class 9, OID 1371). One shot kills. They fire homing missiles every 1.0 to 1.5 s at up
  to 1500 units; the one at 1370 (23142, 1875, 3986) has no range limit, and the missiles it holds at the start need
  only 0.5 s to arrive. A sixth, behind proxy 1686, is never added by a script.
- **Zoom**: to the feared guard (fraction 0.11, radius 50) when the companion starts to wait, and back to
  the companion (0.13, 50) when he walks on.
- The explosive barrels (OID 1440, bomb 1441, blast 2000) can be shot to kill guards near them.

**End.** The key OID 1890 lies at (12515, 4992, 2448). Volume 1535 (12338, 5150, 2268), always present, triggers
exit 1536 to the same place when the companion touches it; that is how the level ends when the key is already owned.

Warps 2106 to 2123, with companion positions 2107 to 2124, put the companion further along his route. No object or
script uses them; a port can ignore them. [I]

### 4.4 World 34, "The King of the Hill"

[D] unless marked. The pattern is that of 4.3; only the differences follow.

**Start.** Default warp 1405 → guide 1406 to the turret at (−3116, 33, 870). From the map: warp 1403 → guide 1404 →
dialogue 1546 if not yet played, else guide 1406. Nothing has to be shot first: 2.0 s after the turret is taken the
companion leaves (774, −743, −97) on route clip 2020 (1740 frames).

**Lifts.** Seven platforms (OID 1578) carry him between levels. Each runs clip 1580: 360 frames at speed 1.8 (3.33
s), and "up" from frame 150 to frame 210. A platform starts when he steps on it, and when it is up it sends him on:

| Platform (proxy) | Sends him on with |
|---|---|
| 1596 (1306, 4265) | route clip 1597 (240 frames) |
| 1594 (4140, 3703) | route clip 1595 (360 frames) |
| 1593 (6076, 614) | marker 1374, the platform 1592; waits until that one is at rest |
| 1592 (6325, 313) | marker 1373, the platform 1590; waits until that one is at rest |
| 1590 (6587, 59) | route clip 1591 (840 frames) |
| 1577 (12775, 3657) | route clip 1402 (540 frames) |
| 1589 (11282, 1962) | nothing; it brings up rocket guard 1625 |

**Guards.**

| Added by | Guard | Feared from | Marker | | Added by | Guard | Feared from | Marker |
|---:|---:|---:|---:|---|---:|---:|---:|---:|
| 1630 | 1602 | 1601 | 1375 | | 1636 | 1615 | 1614 | 1381 |
| 1631 | 1604, 1605 | 1603 | 1376 | | 1637 | 1617 | 1616 | 1382 |
| 1632 | 1607 | 1606 | 1377 | | 1638 | 1619 | 1618 | 1383 |
| 1633 | 1609 | 1608 | 1378 | | 1639 | 1621 | 1620 | 1384 |
| 1634 | 1611 | 1610 | 1379 | | 1640 | 1623 | 1622 | 1385 |
| 1635 | 1613 | 1612 | 1380 | | 1641 | 1625 R | 1624 | 1386 |

- The 12 guards other than the rocket guard (class 10, OID 1409) attack the companion from any distance up to 80000,
  once within 7° of facing him. One shot kills. With h the difficulty help, they run with clip 1673 at 187.5 units/s ×
  clamp(2.5 − 0.7·h, 1.8, 2.5), so 469 down to 338, and at 281 while chasing (clip 1677, speed 1.5). The attack is
  clip 1674: 140 frames at speed clamp(2.25 − h, 1.25, 2.25), with the sword (1668) dangerous from frame 130 to the
  end.
- The rocket guards run with clip 1734 at 750 units/s × clamp(1 − 0.2·h, 0.8, 1).
- Rocket guard 1625 comes up on lift 1589, may fire after 3.0 s and leaves the world after 8.0 s, dead or not.
- **The bomb thrower** 1408 (8934, −1198, 2727; added by volume 1629) breaks the wall OID 1488 (7259, −989, 2608)
  1.6 s after it first starts to chase, and the companion runs to marker 1372. It rolls bombs along the floor at
  1800 units/s with no difficulty help, down to 1000 with full help. A bomb's fuse is **5.0 s** (property 1181, set on
  the placement; the bomb's own record says 4.0). It keeps 12 bombs, which are reused.

**Two blocked passages.** The companion waits, as if afraid, until the player clears the way:

| Volume | Waits at | For | Shoot | Bomb |
|---:|---:|---:|---|---:|
| 1626 (3909, 1872, 259) | 1388 | 1627 | zone 1665 (3747, 1993, 377) | 1567 |
| 1655 (9472, −1497, 2802) | 1387 | 1656 | zone 1664 (9623, −1121, 3044) | 1553 |

The two zones are barriers (class 52) that react to shots (option 345 = 60, the missiles). A shot touching one sets
its bomb free: it drops for 0.5 s, its fuse burns for 2.8 s, it explodes, and the obstacle collapses: 1627 is gone
at frame 70 of clip 1569 (120 frames), 1656 at frame 40 of clip 1565 (82 frames). The barrier 1663, far below his
route (z = −2893), kills him at once if he ever falls that far.

**Last stand.** At volume 1598 (15630, 2015, 3538) the companion runs to marker 1371 and an alarm (OID 1393)
starts. **Ten rocket guards** come, one at a time: the first after 2.5 s, each next one 0.8 to 1.5 s after the
death of the last. Each appears at a random one of six places (1394 to 1399) and must reach a volume there (1657 to
1662) before it fires. They fire homing missiles at 1500 units/s, one every 4 s, at up to 10000 units, aimed 30
above the companion. After the tenth death the alarm stops, and 0.5 s later he speaks and walks on.

**End.** The key OID 1937 is at (16155, 2056, 3884). If the player already owns it, volume 1599 (16183, 2015, 3538)
is present instead and triggers the exit 1600 at the companion's touch.

### 4.5 World 43, "A Temporary Truce"

[D] unless marked.

**Start.** From the map: warp 1659, guide 1660, dialogue 1455, the film clip 1430, then warp 1432. A new try after
a loss starts at the default warp 1428, straight at the turret. Control is taken at once; the player character
cannot be hurt for the first 1.5 s, then **he can**, also during his guides (their option 1130 is 0).

**How it advances.** One rule drives the level. A step sets *how many* enemies must fall and *which guide comes
next*. Every counted guard's death, and every flying bomb's end (0.8 s after it bursts, however it ends), adds 1;
when the number is reached the count returns to 0, the next guide starts, and the view zooms to the player
character (fraction 0.4, radius 150). In between he stands and waits at the end of his guide.

| Guide | On its way | Needed to go on | Next |
|---:|---|---|---:|
| 1688 | label 2001: guard 1694 after 0.6 s. Label 2002: 1694 gives up, guard 1692 is added | nothing: label 2003 | 1969 |
| 1969 | label 1991: guard 1992 after 1.2 s | that guard | 1988 |
| 1988 | label 1989: guard 1990 after 0.3 s | that guard | 1987 |
| 1987 | label 1981: flying bomb 1404 after 0.6 s, on curve 1403, 8 to 12 s | that bomb | 1985 |
| 1985 | label 1981: flying bomb 1399 after 0.5 s, on curve 1398, 11 to 16 s | that bomb | 1979 |
| 1979 | | lock 1876 | 1977 |
| 1977 | guard 1978 at its start | lock 1888 | 1975 |
| 1975 | guard 1976 at its start | lock 1887 | 1972 |
| 1972 | guard 1973 at its start | lock 1886 | 1974 |
| 1974 | guard 2000 at its start | lock 1885 | 1993 |
| 1993 | label 1998: all guards give up. Label 1999: hands off, letterbox, camera follows | label 1996, 1.0 s: exit | — |

- **Side branch.** If guard 1692 is still alive when it reaches volume 1695 (−869, 1835, 0), the gate 1696 bursts
  and the player character takes guide 1697 instead: its label 1970 adds guard 1971; when that is dead, guide 1968
  leads back to 1969. The gate cannot be shot open.
- **Locks** (OID 1877) take **10** shots with no difficulty help, down to **6** with full help. A lock shot open
  before he arrives lets him pass without waiting; the hits stay. The guards of these steps are not counted: he
  goes on when the lock breaks, whether they live or not.
- **Guards** (class 10, OID 2010, nine). They always see the player character, run at him and hurt him by touch
  (damage kind 2). Guards 1973, 1976, 1978 and 2000 run at **880 units/s** (clip 2018). The others run at 935 without
  difficulty help, down to 655 with full help (clip 2019: 550 × 1.7 × (1 − 0.3·h)). Shots to kill: **3** with difficulty help under 0.6, **2** under 0.9, else **1**; a hit that
  does not kill throws the guard up at 200 to 700 units/s and leaves 0.6 to 0 of its forward speed (first figure
  without help). A guard that has hurt the player character dies 0.1 s later, and is counted if its death counts.
- **Flying bombs** (class 36) follow their curve so that they arrive exactly after the time above (first figure
  without help). One shot destroys them. In the last 2.5 s they swoop; within 300 units of the player character, or
  at the end of the time, they explode and hurt him. [R]
- **Loss.** The player character's ordinary damage rules apply: a hit uses a charm; without one he dies, a life is
  taken, and the world starts again at warp 1428.

## 5. Vehicle race and chase (worlds 16, 37, 40)

### 5.1 The vehicle (class 25)

The rules were read in the executable from 0x1D7440 to 0x1DB478. [X] Option 281 marks the playable vehicle (worlds
16 and 37: one of five; world 40: the only one). [D]

| Option | Meaning | Default | World 40 [D] |
|---:|---|---:|---:|
| 1080, 1081 | front, rear wheel radius | 50 | 84, 94 |
| 1082 | top speed, units/s | 3000 | set by scripts |
| 1083 | greatest sideways distance from the track's middle, for automatic driving | 1300 | — |
| 1092 | game: 0 race, 1 chase | 0 | 1 |
| 1097 | tyre grip | 2.0 | 7.0 |
| 1090 | who drives: 0 stopped, 1 automatic, 2 the player (script 598) | 0 | set by scripts |

(Correction: 1300 is not the suspension's travel.)

**Controls.** The left stick, relative to the camera, gives the direction to go and the speed: top speed ×
deflection. There is no throttle, brake or reverse: with the stick released the speed asked for is 0. **Square**
strikes in a chase and boosts in a race.

**Forces, each update:**

1. **Suspension.** Each wheel looks for ground between its highest point (a marker on the body) and its rest
   position. With u = how far it is pushed in (0 to 1), it pushes the body along that line, at the contact point,
   with an acceleration of 90 × u² × (distance pushed in) + 15 × (0.25·u + 0.75·u²) × (speed at which ground and
   body close). Negative results count as 0.
2. **Grip.** The greatest acceleration the tyres can give is grip × (sum of the wheels' suspension accelerations), at
   most **11250** units/s². In the air it is 0: no steering and no drive.
3. **Steering.** The front wheels turn toward half the angle between nose and wanted direction, at most ±0.7 rad,
   at up to 8 rad/s (closing in 0.25 s). The turning rate asked for is steering angle × (forward speed, at most
   2500) / wheelbase, plus 7 × steering angle × (speed asked for / top speed) × (1 − forward speed / top speed);
   the second part lets it turn while slow. The grip limits how fast the rate changes (lever: the front wheels'
   distance from the centre), and the grip used for this is not left for step 4.
4. **Drive.** The forward speed asked for is reduced while the nose points elsewhere: × (0.5 + cosine of the angle to
   the wanted direction), limited to 0.5 to 1. The sideways speed asked for is 0. The horizontal acceleration that
   closes both gaps is applied, limited to the grip that is left. So braking and side slip end at the grip limit too.
   The drive force also pitches and rolls the body a little (its lever is 10 units).
5. **Tipped over.** When the body's up axis has been more than 60° from vertical for 1 s, a spring turns it upright
   again (spring 30, damping 3).

**Automatic driving** aims at the point 850 units further along the track curve, moved sideways to the racing line.
Its speed is the lower of the top speed and the speed the grip allows in the bend ahead: the square root of (750 /
the angle the track turns in the next 750 units) × grip × gravity.

**Damage.** The vehicle **cannot be hurt**: it ignores every kind of damage. [X 0x192488]

### 5.2 Race (worlds 16, 37)

**Summary.** Five vehicles, **three laps**. If the player finishes first, the companion walks to the level key and
the level ends; if any opponent finishes first the race is lost, but it goes on until the player has finished too.
Losing costs no life. The lap count, 3, is set on every vehicle (option 1093). [D] [X]

| | World 16 At the Dog Track | World 37 A Desperate Race |
|---|---|---|
| Player's vehicle; the four opponents | OID 1483; 1930 | OID 1570; 1887 |
| Track curve, racing line | 1471, 1688 | 1875, 1583 |
| Check volumes, in order | 1465, 1464, 1463 | 1561, 1560, 1559 |
| Slippery ground (option 1088) | none | volumes 1558, 1557, 1556: grip 0.5, speed limit 5000 |
| Dialogue: before the race, won, lost | 1481, 1473, 1477 | 1566, 1577, 1580 |
| After winning: track, volume where it stops | 1680, 1681 | 1595, 1591 |
| Key, exit | 1500 at (−7177, 2523, 557), exit 1495 to world 13 | 1605 at (−4477, 3951, 273), exit 1592 to world 31 |

All are [D]. The vehicles keep the default grip (2.0) and top speed (3000), and fall at 4000 units/s².

**Course of the level** (machine OID 1068) [D]:

1. **1069, arrival**: a clip of 120 frames with the player character, then the dialogue; the dialogue's end asks
   for 1070.
2. **1070 → 1071, start clip** (180 frames, 3.0 s). At its beginning every vehicle goes back to where it was
   placed, at rest, is reset (lap 1, no boost, the first check volume counted as passed) and is stopped; the
   player's vehicle becomes the active object and the player character leaves the world. The start lights (OID 1490
   in world 16, 1599 in world 37) have an upper and a lower lamp, each made of two objects of which one is shown.
   At first 1492 and 1493 are shown; at frames 75, 120 and 165, 1491 and 1493; at frames 90 and 135 and at the end,
   1491 and 1494 (world 37: 1601, 1602; 1600, 1602; 1600, 1603). At the **end** of the clip the opponents drive by
   themselves (option 598 = 1) and the player gets control (598 = 2).
3. **1071, the race.** The first vehicle to finish decides: the player → 1074; an opponent → **1072**, in which the
   race simply goes on. When the player then finishes → 1073. [X 0x1D9488]
4. **1073, lost**: the vehicle stops; dialogue; then the "Try again?" question. **Yes** → 1076 → 1070: the race
   starts over from step 2, without a reload and without the dialogue. **No** → 1077: the world's default exit. [R]
   for the answers.
5. **1074, won**: dialogue; the player's vehicle drives by itself at a top speed of 1500 along another track to the
   volume where it stops. If the key is already owned the exit is triggered there. Otherwise the companion
   (class 14, OID 7; see 4.2) appears, walks a clip of 60 frames to the key, collects it, celebrates, and the exit
   follows.

The pause menu offers "restart race" while the machine is at 1071 or 1072; it counts as a loss for the difficulty and
goes to 1070. [R]

**Laps and places** [X 0x1D9488, 0x1DA090]:

- A check volume counts only if the one before it was the last to count; so volumes cannot be skipped, and driving
  backward gains nothing. Counting the **first** volume again completes a lap. With the volumes above a lap is
  second, third, then first.
- Places: by lap, then by last volume counted, then by distance along the track (the shorter way round). The player's
  place is worked out at most every 0.5 s.
- The displays for laps, place and boosts show only at 1071 and 1072.

**Boost pickups** (class 91, OID 1373) [X 0x1491A0] [D]:

- Seven in each world. Each has its own list of 2 or 3 markers (the table below) and lies at one of them. Every 1.0
  to 1.2 s a pickup that is gone picks a marker of its list at random; if a sphere of 200 units there is **out of
  the camera's sight** (up to 15000 units away), it appears at it; otherwise it tries again later. At the start all
  are gone, so they appear in the first seconds.
- Any vehicle takes a pickup when its body touches a sphere of 100 units, 200 above the pickup. **Only the
  player's vehicle gains a boost** (at most 99); an opponent just makes the pickup disappear.

| World | Markers of each pickup |
|---:|---|
| 16 | 1368–1370; 1377–1379; 1381–1383; 1385–1386; 1388–1390; 1392–1394; 1396–1398 |
| 37 | 1377–1378; 1379–1381; 1383–1385; 1386–1388; 1389–1391; 1392–1394; 1395–1396 |

**Boost** (Square) [X 0x1D9E7C, 0x1D92F0]:

- Needs a boost in store and more than **0.75 s** since the last one; else a refusal sound plays and nothing is used.
  Opponents never boost.
- It lasts **1.25 s**. With s going from 0 to 1 in that time:

  | Effect | Value |
  |---|---|
  | speed asked for: the top speed (not the stick's share of it) × | 1.35 − 0.35·s² |
  | grip × | 1.5 − 0.5·s² |
  | forward acceleration that is always allowed, units/s² | 9000 − 9000·s² |

- A new boost during an old one restarts the time; the effects do not add up.

**Smooth acceleration, in a race only.** After step 4 of 5.1 the forward acceleration is limited: when gaining speed,
to what three-value smoothing (4000, 0, 2.0) (physics.md 4) gives for the gap between the present and wanted speed,
or to the boost's allowance if that is greater; when losing speed, to that of (2000, 0, 1.0).
So with a gap of 3000 units/s the vehicle gains about 3500 units/s² at first. [X 0x275448, 0x275458]

**Opponents' pace** [X 0x1D8578]. Opponents do not look at the player's place. (Correction: the earlier text said
they do.) Each has a pace factor b, which multiplies its top speed; above 1 it multiplies the grip by b² too.

- Progress p = ((its own lap − 1) × 3 + number of its last volume, 0 to 2) × 0.1, limited to 0 to 1. So a race goes
  from 0 to 0.8.
- Every 1.5 to 2.5 s (random) a new goal is set: a quadratic in p, limited to a range, plus a random −0.05 to
  +0.05. b moves toward the goal by at most **0.05 per second**, closing in 0.25 s. (The reference has 0.5 per
  second; the executable holds 0.05 [X 0x275490].) At the reset b starts at the "start" value below.
- The quadratic and the range are set at the vehicle's reset, by mixing two sets with the difficulty help h: set A
  (options 1099, 1100) at h = 0 and set B (1101, 1102) at h = 1, in proportion between. Both upper limits are 2.0,
  and the p² terms are 0.

| Opponent | A: start, slope, lowest | B: start, slope, lowest |
|---|---|---|
| World 16, first | 1.3, −2.0, 0.92 | 1.1, −2.0, 0.65 |
| second | 1.4, −2.5, 0.98 | 1.25, −2.0, 0.75 |
| third | 1.4, −2.0, 0.98 | 1.2, −2.0, 0.7 |
| fourth | 1.35, −2.5, 0.95 | 1.15, −2.0, 0.65 |
| World 37, first | 1.4, −4.0, 0.925 | 1.2, −4.0, 0.55 |
| second | 1.4, −2.5, 0.95 | 1.2, −4.0, 0.6 |
| third | 1.4, −1.75, 0.975 | 1.2, −3.0, 0.65 |
| fourth | 1.4, −1.5, 1.0 | 1.2, −2.0, 0.7 |

  The order is that of the records. In plain words: the opponents pull ahead at the start and settle to just
  under the player's top speed within the first lap; difficulty help makes them slower.

**Opponents' line** [X 0x1D8850 to 0x1D8AC4]: they drive automatically as in 5.1. The sideways offset moves toward
the racing line at up to 1125 units/s (closing in 0.1 s) and stays within ±1300 (option 1083). A vehicle ahead on
the track blocks a strip of 1000 − 0.5 × distance (at most 625) on each side of itself; the offset goes to the
nearest free place.

**Difficulty.** A win resets the difficulty help as collecting a key does. After a loss the help rises as for a
death, scaled by progress p (0.6 once the player has finished). It rises only if the player was in one of the last
three places, or has already lost at the same place or a better one since the last win; so a loss that improves on
all earlier ones does not make the next race easier. [X 0x1D9338] [R]

### 5.3 Chase (world 40, "Burning Rubber")

**Summary.** An arena into which computer chips fall. The player's vehicle (OID 1465) and four guards collect them;
the first side to **60** wins.

**Chips** (class 37, OID 1062) [D]:

- A launcher (OID 1423) throws a chip from the point (0, 0, 4000) to a random point of the path zone OID 1573,
  evenly by area. It starts at 43° above the horizontal, with the speed that lands it on that point under its
  gravity of 2500 units/s², and spins at 0 to 3 rad/s. [R for the throw]
- One is thrown at most every **0.5 s**, while fewer than **6** are in the world. A chip stays until it is collected.
- A round has **147** chips, so one side always reaches 60.
- **Collecting is touching**: a chip breaks when the player's vehicle (its body or a wheel) or a guard touches it.
  One broken by the vehicle counts for the player, any other for the guards. Neither count moves once one is at 60.
  [X 0x1DAF08]
- Two barriers (OID 1368, 1369) keep the vehicle and the chips inside the arena.

**Guards** (class 10, OID 1575 in the proxies OID 1487 to 1490) [D]:

- During the round each one hunts chips instead of the player, wherever they are (its detection is forced on). It
  takes the nearest chip, judged by where both will be in 0.35 s; the distance to its present target counts as
  about 0.71 of its length, so it does not keep changing its mind. [R]
- They run with the clip OID **1584** at 1000 units/s × clamp(1.1 − 0.45·h, 0, 1), h the difficulty help: **1000**
  without help (up to h = 0.22), down to **650** with full help. (Correction: an earlier version named clip 1591, the
  same clip without the difficulty factor. The placements replace it.)
- They do not attack the vehicle. An ordinary bump only pushes them. [R]

**Strike** (Square) [X]:

- The machine OID 1066 goes to 1157: for **20 frames** the solid object OID 1067 is in the world, fixed to the
  vehicle [D]; then it is ready again. Pressing Square during a strike lets it hit the same things once more.
- The object's box in the vehicle's axes is x −85 … 315 (forward), y −151 … 154, z −34 … 122, measured from the
  vehicle's origin. The vehicle's own body is x −264 … 263, y −211 … 214, so the strike reaches 52 past its front and
  not past its sides. [D]
- What it touches (each thing once per strike, up to 8) gets a velocity of 2000 forward and 2000 up in the vehicle's
  directions plus half the vehicle's velocity, and a spin of 0.002 rad/s per unit/s about the matching sideways axis.
- A guard struck is also **stunned** (state 16, clip OID 1590, 120 frames [D]) and tumbles, then goes on. Nothing
  in this world kills them. [I]

**Winning and losing** [X 0x1DA090]: tested on every update while the machine OID 1068 is at, or going to, 1071.
The player's count is tested first, so a tie at 60 is a win. A loss raises the difficulty help as a death does; no
life is taken. There is no time limit.

**Course of the level** (machine OID 1068) [D]:

| State | Reached by | What happens |
|---|---|---|
| 1069 | arriving from the map (warp OID 1404) | goes on to 1403 at once: the vehicle drives itself at 300 units/s along the curve OID 1484 and stops in the volume OID 1479; after 30 frames the dialogue OID 1472 plays |
| 1403 | the dialogue's end; or arriving in any other way, also after a retry (warp OID 1402) | goes on to 1071 with a clip of 90 frames: the vehicle drives itself at 2000 along the curve OID 1480, the guards start, the chips start to fall. At its end the player drives, top speed **3000**, and the dialogue OID 1470 plays |
| 1071 | the clip's end | the round |
| 1074 | the player has 60 | the vehicle stops, chips and guards' hunt end, the dialogue OID 1462 plays. At its end: hands off, the vehicle drives itself at 2000 along the curve OID 1405, opens the way at the volume OID 1492 and leaves by the exit OID 1683 to world 41, by its map. **No key** |
| 1073 | the guards have 60 | the vehicle stops, chips and guards' hunt end, the dialogue OID 1467 plays, then "Try again?" (ID 26) |

- **Yes** restarts the world: both counts 0, 147 chips, from state 1403. **No** leaves for The Hideout, as leaving
  any world of this episode does. [R] (level-flow.md section 2)
- Two counters show the player's and the guards' chips during the whole level.

## 6. World 25: shooting under a timer ("Piranha Lake")

[R] unless marked. A figure marked [X] was also found in the executable's constants.

**Summary.** The player drives a vehicle that swims and crawls, swallows small creatures and spits them back as fire, to
light **25** targets in **120 s**.

### 6.1 Course [D]

| Step | What happens |
|---|---|
| Start | The player character arrives at (−3257, 86, 5) and may walk about. The level's machine (OID 1009) is at 1010; no timer runs |
| Getting in | He touches the volume OID 1439 on the vehicle (OID 1435, class 24, at (−2810, −48, −143)). The volume leaves the world, his figure on the vehicle (OID 1448) replaces him, and the machine goes to 1011 |
| 1011, the game | The timer of 120 s starts, and three counters show: creatures held, targets lit and total, time [R] |
| 1012, won | Clip 1402 (1 frame) starts clip 1403 (60 frames); a camera clip (1399, 2.0 s) shows the way. The vehicle can now go up to the landing |
| Getting out | The vehicle touches the volume OID 1502 (3343, 796, 296; half size 250 × 300 × 300). The player character is put back and jumps to the point OID 1475 (3658, 637, 365), without control for 0.4 s. After 0.5 s the barrier 1503 closes the way back |
| End | The key OID 1515 is at (3686, 583, 455). The exit 1612 (3796, 600, 517) leads to world 22. It is there only if the level's main goal was already done; otherwise the key ends the level ([level-flow.md](level-flow.md)) |
| 1013, lost | The question "Try again?" (ID 25). Yes (1076): exit 1400, the same world again. No (1077): exit 1401, world 22 |

- **Losing** happens only when the timer runs out before the last target is lit. The difficulty help then rises as after
  a death, by 1 − 0.8 × (targets lit ÷ 25) of the full step.
- Nothing in the world hurts the vehicle. [I]

### 6.2 Driving

- The left stick gives direction (seen from the camera) and strength. The push is strength × **4000** units/s² [X].
  The drag makes the top speed **2000** units/s on the ground and **2200** in water [X].
- The push falls while the vehicle still has to turn: × clamp(3 − 2·d − d², 0, 1), d the angle left in radians. So up to
  0.73 rad it is full, and from 1 rad on it is 0.
- In the air the push fades: × clamp(1.2 − 1.2·t ÷ 0.25, 0, 1), t the seconds since it last touched ground or water.
- It turns towards the wanted heading at up to 7 rad/s, and stands on the mean slope of four points under it (each
  tested from 50 above to 60 below; a slope steeper than normal z = 0.7 is ignored).
- Contacts have elasticity 0.2 and friction 0.1. Gravity is −2000, buoyancy 4 and water resistance 2 (options 129, 134,
  135) [D].

### 6.3 Creatures (class 15, OID 1477)

- There are **12** [D]. One is in the water at the start; the other 11 wait outside the world.
- **Arrival.** During the game, at most every **0.5 s**, one of those outside comes back from a free nest. There are six
  nests (class 68, OID 1379), at a height of 418 [D]. The nest opens, and the creature flies out with clip 1480 (85
  frames, about 3750 units/s forward) [D], toward the nearest point of the path zone OID 1407. It is stunned until it
  is in the water; then the nest closes and is free again.
- **In the water** it swims at 500 units/s (clip 1483) [D] between random points of the zone at least 500 apart.
- **It flees**: when the vehicle comes within **1100** (level distance) it swims directly away, until the vehicle is
  more than **2000** away. While fleeing (clip 1482, also 500 units/s) its clip speed is set each frame from the distance s: clamp(1.8 − 0.00025·s,
  1.1, 1.6) without difficulty help, clamp(1.4 − 0.005·s, 0.9, 1.2) with full help, in between for help between. So it
  swims 550 to 800 units/s, or 450 to 600 with full help.
- **Eating.** A creature whose position is inside the vehicle's mouth volume (OID 989: about 210 long, 200 wide and 200
  high, centred 103 in front of the vehicle's origin) [D] is swallowed. The vehicle holds at most **5**; one eaten above
  that is lost. Each one eaten delays the next arrival to 0.5 s later.

### 6.4 Fire and targets

- **Cross or Square** spits, if a creature is held and the shooting machine (OID 985) is at rest (987). It costs one
  creature, whether or not it hits.
- **The target is chosen for the player** while the fire is out (state 988): among the unlit targets within **0.7 rad**
  of the vehicle's heading, the one nearest to the vehicle's natural fire point, at most **250** away [X]. Both are
  judged with their movement over the next 0.25 s [X]. The vehicle turns to it and the jet bends to it.
- It is lit **0.25 s** after the shot. The last one stops the timer and wins.
- Targets (class 72, OID 1409) [D], x, y, z: (3188, 1887, −159), (−718, 646, −142), (1391, 542, −153), (1927, −936,
  −154), (2464, −1465, −109), (3568, 3935, −179), (3725, 3070, −162), (3794, 2185, −164), (3223, −4157, −184), (3593,
  −3319, −184), (3705, −2475, −174), (2165, −2940, −198), (1578, −2321, −184), (986, −2743, −200), (1399, −416, −152),
  (−26, −1930, −160), (−741, −908, −151), (3185, −1919, −133), (2033, 2832, −160), (1337, 2831, −191), (831, 2266,
  −166), (151, 1594, −147), (−147, 1079, −148), (2460, 1605, −111), (1919, 1042, −163).

## 7. Armoured vehicle (worlds 27, 35; parked in 22, 31)

[R] unless marked.

### 7.1 Driving, firing, damage

- The vehicle is class 20, OID 9. Option 1029 lets the driver get out with Cross. It is set only in worlds 22 and 31
  [D]. In worlds 27 and 35 the player sits in it from the start: his figure leaves the world at load, and no button gets
  him out [D].
- **Driving.** Left stick, seen from the camera: speed `800 × deflection²` units/s along the stick direction, whatever way
  the vehicle faces. The body tilts up to 0.15 rad and leans up to 15 units with speed. Contacts have no elasticity; the
  friction is 1.5, and 0 just after a hit.
- **Turning and firing.** The right stick (deflection above 0.7) sets the heading; the whole vehicle turns to it. It
  fires as long as the stick is held and the vehicle is within 0.5 rad of that heading. There is no fire button.
- **Its state machine** (OID 848) [D]: 1727 start, 849 empty, 850 driving, 851 firing, 852 hit, 853 destroyed.

  | Change | Clip | What happens |
  |---|---|---|
  | 849 → 850, he gets in | 1730, 60 frames | the player's figure leaves the world at once |
  | 850 → 849, he gets out | 1731, 60 frames | after it the figure is put at the hatch and jumps for 0.5 s to the point beside it |
  | 851 → 851, a shot | 1732, 20 frames at speed 2 | one shell at the start of the clip: **6 shots per second** |
  | 852 → 850, hit | 1733, 180 frames | no control for 3 s; from 1.5 s on (label 350) the right stick ends it early |

  (The clip OIDs are those of world 27. World 35 has the same clips under other OIDs.)
- **Shell** [D]: leaves the muzzle at 1500 units/s, level with the vehicle's own axes, and does not follow a target. It
  speeds up by 5000 units/s² (the default) to at most 3500 (option 829). It explodes on contact, or after **0.45 s**,
  which is about 1175 units. The launcher holds 16. The explosion hurts what the shell touched, not what is near
  (option 716).
- **Hit.** Any contact that would hurt the player, except a fall, hits the vehicle: with a charm left, one charm is used
  up and it flashes and is safe until 2 s after control returns; without one it is destroyed, the player is thrown out
  (700 units/s level, 650 up) and dies.
- Options on all four: 41 = 60, 42 = 400 (shadow radius and depth), 709 = 35, 710 = 4 (step settings). [D]

### 7.2 World 27 "A Ghastly Voyage" [D]

- **Goal: break three generators** on the last deck. Breaking a generator (OID 1758) also breaks the lamp above it:

  | Generator, placed as | Position | Its lamp |
  |---|---|---|
  | 1757 | (4437, −13695, 1148) | 1742 |
  | 1794 | (4909, −14470, 1148) | 1743 |
  | 1795 | (4694, −12775, 1148) | 1741 |

- **Win.** When all three lamps are broken, the game waits (checking every 0.2 s) until the vehicle is in the volume OID
  1735 (4881, −13687, 1361) **and** no enemy released by a generator is alive. Then:
  1. Guards within 1500 units, inside the volume 1736, leave the world, and breakables there break without coins.
  2. A 2 s clip (1746) shows the key and the exit. The player is put out of the vehicle, which fades away in 0.5 s
     (after 0.5 s).
  3. A guide walks the player: 1748 to the key (OID 1752, (4614, −13690, 1868)), or, if the level's main goal was done
     before, 1747 to the exit 1737. The key is given when the guide ends, and in any case 8 s after it starts; the exit is
     triggered 8 s after it starts, if he has not reached it.
- **Loss**: only the player's death. There is no timer.
- **Generators.** Eleven, with the same settings: these three and 1850, 1864, 1877, 1878, 1888, 1889, 1890, 1891. One shot
  breaks one (no option 227). While it is whole and switched on, it throws out an enemy (OID 1772, placed as 1744) if fewer
  than **3** of its own are alive and the player is **200 to 2000** away and not flashing. The enemy flies 500 units/s
  outward, at a random angle within ±90° of the front, and 200 up. The next try comes 1.0 to 1.5 s + 0.5 s × h later (h the
  difficulty help).
- Enemy 1772 notices within 1000 and follows. How fast it goes, as a share of its full speed, grows with the distance s:
  0.01 + 0.0004 × s × clamp(1 − h, 0.3, 1) (option 675, set by a script when it is thrown out).
- **Cannon guards** (OID 1399; placed as 1398, 1488 to 1491, 1849) stand still, notice at 4000 and shoot at up to 4200
  (1489: 2800 and 3000), over the angles their placements allow.
  - The attack clip lasts 160 frames and repeats. A ball leaves at frame **100**: one every 2.67 s. Each guard has 7.
  - The ball is aimed at where the player is. It leaves at an elevation of clamp(d ÷ range, 0, 0.25) rad (nearly; d the
    distance, range 4200 or 3000; option 940 = 1 fixes the elevation), and its gravity is (0, 0, −g) × clamp(1 − h, 0.3, 1). g is 1500 on 1490, 800 on 1489, and
    1000 on the others. The launch speed is the one that reaches him with these. [R]
- **Switched on and off.** These sleep until the player enters a volume, and sleep again when he leaves it:

  | Volume | Centre | Guards | Generators |
  |---|---|---|---|
  | 2144 | (−1899, −10609, 277) | 1491 | 1888 to 1891 |
  | 2145 | (5193, −13546, 1154) | - | 1757, 1794, 1795 |
  | 2146 | (9882, −10395, 1085) | 1398, 1488, 1489 | 1864 |
  | 2149 | (9922, −10403, 277) | 1490, 1849 | 1850, 1877, 1878 |

- Small crates (OID 1745, 56 of them) take 10 shots: each shot frees one of ten pieces.

### 7.3 World 35 "Rapid Fire Assault" [D]

- **Goal: shoot down the machine in the middle** (around (2930, −240, −1200)). It is five shells one inside the other,
  OIDs 1551, 1553, 1555, 1557, 1559, and each takes **20 shots** (option 227). When one breaks, the next moves out (30
  frames at speed 0.7, 0.7 s) and can be hit only after that. So 100 shots in all: at least 16.7 s of fire.
- **Win.** When the last shell breaks, all rolling bombs explode without harm, the player is put out of the vehicle, which
  fades away in 0.5 s, and the barrier 1568 opens. The key (OID 1562) comes out, or the exit 1581 if the level's main goal
  was done before; a guide walks the player there (1572, 1570).
- **Loss**: only the player's death. There is no timer.
- **Bomb throwers** (seven guards, OID 1882, placed as 1881 and 1952 to 1957) stand still and notice at 4000, but only
  while the player is inside their volume (option 847: 1868 for the first two, then 1869, 1870, 1871).
  - Clip of 240 frames, repeated; speed 1.4 − 0.4 × h at a player they see, 1 − 0.3 × h otherwise (then they throw at a
    fixed point, OID 1946). The bomb is in the hand from frame 40 to 53.
  - It is thrown toward the player but falls short: it lands at 0.4 × his distance, at most 400 units away (options 937,
    938).
  - Where it lands it starts to **roll** (radius 70) in the direction of the throw, at 1800 × (1 − h) + 1000 × h units/s.
    It explodes at a touch, or **4 s** after landing.
  - 1952 to 1956 and 1881 leave the world at load and come back when the player enters their volume (2145: 1952, 1881;
    2146: 1953, 1954; 2147: 1955, 1956).
- **Generators** (eight, OID 1959; one shot each). They work like those of world 27, with other figures: at most **6**
  alive each, range **300 to 3000**, next try 1.5 to 2.0 s + 0.35 s × h later. Each is on only while the player is in its
  volume.
- **Conveyors** (−400 units/s, against the player). Each slows to a stop in 2 s once its generators are broken:

  | Conveyor | Generators |
  |---|---|
  | 1535 (10922, −1072) | 1537, 1538, 1539 |
  | 1540 (12674, 1393) | 1541, 1542 |
  | 1543 (10414, 2916) | 1544 |
  | 1545 (9016, 1639) | none: it never stops |

- **Three gates** (OID 1698) cannot be shot themselves. Each has three parts (1713, 1714, 1715) that take **12 shots**
  each, and the gate breaks as soon as one part does.
- **The wall 1368** (12600, −1965, −225; 1055 wide, 694 high) cannot be shot (options 225 and 226 off) until the bomb OID
  1477 (13256, −354, −465) has gone off once. Then one shell breaks it. Correction: the bomb's own explosion does not
  reach it (radius 200, about 1600 units away). The steps:
  1. At load the bomb hangs fixed in its holder (OID 1479), with explosion radius 0 and no effects, and is set to go off at
     contact.
  2. Anything that touches it, such as a shell, sets it off for the first time. That does no harm; there is a flash, a
     sound and a jolt of the camera. A script puts the bomb back with radius 200 and effects, makes the wall 1368 breakable
     by explosions, and presses the button OID 1486 beside it.
  3. The press breaks the holder and lets the bomb fall. The button leaves the world. For 0.5 s the bomb ignores contacts;
     after that it goes off at the first contact, for good. If nothing touches it, the button's clip (1489, 100 frames at
     speed 0.75, 2.2 s) sets it off.
  4. Hitting the button itself (kind 3, hit) starts at step 3 directly; the wall is made breakable by the explosion that
     follows, and one more follows after that. [I]

## 8. World 29: rhythm duel (boss of episode 3)

**Summary.** The duel alternates a **rhythm turn** (repeat the boss's notes in time, while standing on or crossing
moving platforms) with a **fight** (hit her once with the cane). There are three rhythm turns and four fights. Only the
four cane hits lower her health. The player dies on the first missed note without a charm.

Corrections to the earlier text of this section: the input window is measured in **beats**, not seconds; a finished
sequence is **not** a boss hit; a wrong press costs nothing, and only an unanswered note is a miss.

### 8.1 Stages

The boss's state machine (OID 1259) runs the whole level. [D] for the states and links; [X] and [R] for the rest.

| State | What happens | Leaves when |
|---:|---|---|
| 1260 | arrival; opening dialogue (skipped when the player arrives by warp 1473, the default) | dialogue ends → 1261 |
| 1261 | on foot along the approach, past obstacles that move on the beat (60 beats a minute); its sequence (OID 1592) has no commands | the player enters trigger volume 1836 → 1262 |
| 1262 | **fight 1** | the boss's stun from the hit ends → 1263 |
| 1263 | control taken away; 1 s later a dialogue (proxy OID 1612), whose end starts jump guide 1768 | the guide → 1264 |
| 1264 | **turn 1**, sequence 1596, on the moving platform (OID 1518) | its last note's guide, 1773 → 1265 |
| 1265 | **fight 2** | stun ends → 1266 |
| 1266 | after 1 s the next platforms appear and guide 1714 starts | the guide → 1267 |
| 1267 | **turn 2**, sequence 1604, from platform to platform | last guide, 1775 → 1268 |
| 1268 | **fight 3** | stun ends → 1269 |
| 1269 | after 1 s guide 1606 starts | the guide → 1270 |
| 1270 | **turn 3**, sequence 1607 | last guide, 1774 → 1271 |
| 1271 | **fight 4** | the hit is fatal → 1272 |
| 1272 | end dialogue (proxy OID 1608) | see 8.6 |

### 8.2 The beat clock

- A beat lasts 60 / option 1150 seconds (option 1150 is beats per minute, 60 on the boss [D]). Four beats make a
  measure. The position in beats is measure × 4 + beats since the measure began. [X `0x1ED050`, `0x1ED278`]
- A tempo change made during a sequence takes effect at the start of the next measure. [X]
- Each stage change selects a music section (0 to 10, music register 0). When the music reports that it has reached the
  section (register 1), the clock restarts at measure 0, beat 0, and the sequence set by script method 1152 becomes the
  active one. [X] [R] So a turn's measure numbers count from the start of its music section.
- Tempo per stage, set by the machine's script [D]: 1261: 60; 1263: 80; 1264: 120; 1267: 120; 1270: 140. The turns'
  own sequences change it further (8.3). [D]

### 8.3 Notes

- Sequence commands (at most 192 per sequence), each with a measure and a beat [D] [X]:

  | Option | Command |
  |---:|---|
  | 1161 | note: button 0 square, 1 triangle, 2 circle, 3 cross |
  | 1162 | call the sequence's script event 27 with the given value |
  | 1163, 1164 | input on, input off |
  | 1165, 1166 | show, hide the boss's own effect (she is "singing" while it shows) |

- A 1161 command is when the **boss throws** the note. It must be pressed **lead** beats later: due = measure × 4 +
  beat + lead. Lead is option 1151, 8 by default [X `0x1ED070`]. The sequences set it as below. [D]
- Up to 8 notes can be waiting. Each travels as an object from the boss's launcher for that button (launchers 1255 to
  1258, target markers 1232 to 1235 on the player's rhythm object 1476), launched when her throwing clip reaches label
  421, and timed to arrive when the note's window closes. [D] [X `0x1ECBC8`]
- What each turn's script sets, by measure:beat of the command (a new tempo starts with the next measure) [D]:

  | Turn | Lead | Tempo | Guide for the next cross note |
  |---:|---|---|---|
  | 1 | 4; 2 from 14:2 | 120 | 1773 |
  | 2 | 4; 8 from 6:0; 4 from 14:0 | 120; 100 at 21:3; 120 at 23:3; 100 at 25:3; 120 at 27:3 | at 3:0 1767, 5:0 1764, 8:0 1776, 12:0 1777, 17:0 1765, 21:0 1766, 25:0 1778, 29:0 1775 |
  | 3 | 4; 8 from 5:0; 4 from 13:0 | 140; 145 at 22:0; 160 at 24:0; 175 at 26:0 | 1774, at 28:0 |

  The next platform of turn 2 appears one beat before each guide is named (for example at 2:3 for the guide named at
  3:0), and the platform just left is removed when the boss next sings. [D]

### 8.4 Input and scoring

- **Window:** width = (1 − u) × 0.5 + u × 0.8 **beats**, centred on the due time, so a press counts when it is less than
  half of that away. u is the difficulty help (0 to 1); it is read once, when the level loads. [X `0x1EB460`, constants
  at `0x275C70`] At 120 beats a minute that is ±0.125 s without help and ±0.2 s with full help.
- Only the **oldest waiting note** can be answered. If several buttons go down in one frame, square wins, then
  triangle, circle, cross. Presses count only while input is on. [X `0x1EC7A8`]
- **Right button in the window:** success. Sound 574 (square), 576 (triangle), 575 (circle) or 577 (cross); the player's
  figure plays that button's move; the next note becomes current. [X]
- **Wrong button, or outside the window:** sound 123 and nothing else. The note stays and can still be answered. [X]
- **Miss:** the note is still unanswered when its window closes. Sound 81, then [X `0x1ED318`, `0x1EB698`]:

  | Player | Result |
  |---|---|
  | invulnerable (hands-off, or already charm-protected) | nothing |
  | has a charm | one charm is used; the player flashes and cannot be hurt until the sequence's next "input off" |
  | no charm | control goes back to the on-foot character, who is hurt and thrown 700 back and 650 up; the sequence stops, the boss taunts, and the player dies (8.6) |

- **Cross notes** end a stretch. Whether hit or missed (and survived), control goes back to the on-foot character and
  the jump guide last set in option 1160 starts, once. In turn 2 these guides (1764 to 1767, 1776 to 1778) jump to the
  next platform; the last cross note of each turn leads to the next fight. [X] [D]
- There is no score and no number of notes to reach: a turn is passed by surviving to its last cross note. [X]

### 8.5 Fights

- The boss health bar shows only in the four fight states. The player moves freely. Her heading
  points away from the player while she fights, towards the player in the rhythm turns, and along her marker in the
  states between. [R]
- **Her attack** is one per cycle, always starting on a beat: when she is ready she waits for the next beat. The attack
  clip is stretched to **2 beats** in fight 1 and **4 beats** in the others. The tempo is the one the stage left
  behind, so later fights are faster. Attack range is unlimited (option 653 = 0 to 10000) with no delay between attacks
  (option 654 = 0, 0). Her attack damages the player by the normal rules (a charm, or a life). [D] [X] [R]
- **One cane hit ends a fight.** Option 665 (non-fatal hits left) is 3 [D]. Each of the first three hits lowers it,
  takes 1 from the boss's health (4 in all) and stuns her; when the stun clip (OID **1866**, 90 frames) ends, the
  machine goes to the next state. (Correction: the earlier text named 1865. The disc binds state 16, stunned, to
  1866, and state 10, the taunt after she has hurt the player, to 1865, 240 frames. [D]) With 665 at 0, the fourth
  hit is fatal. [R]
- The script stores a clean-up per fight that removes that fight's obstacles; it runs at frame label 16040 (frame
  40) of the stun clip 1866, in which she also leaves. [D]

### 8.6 Losing, winning, leaving

- **Loss:** the player loses a life and the world reloads ([level-flow.md](level-flow.md) 4). There is one checkpoint
  (OID 2135); its volume lies over the platform of turn 1, so it is set when guide 1768 carries the player there. [D]
  - Died **before** that: everything restarts at 1261 (warp 1473, no opening dialogue).
  - Died **after** it, in any later stage: the player appears at warp 2136 and its script puts the machine at 1263, sets
    120 beats a minute, starts guide 1768, and applies one boss hit (method 1158: health down by 1, option 665 = 2, bar
    drawn at its new value at once). So **turn 1 is always replayed, and hits 2 to 4 are lost**. [D] [X]
  - The placed charms return on every attempt in this world ([pickups-and-progress.md](pickups-and-progress.md)). [R]
- **Win:** at the fatal hit the world is marked complete and the game autosaves, before any clip plays. The death clip
  (OID 1864, 320 frames) starts, and its label 18180 sets state 1272; the end dialogue plays. [D] [R]
- **Leaving:** at line label 2082 of the end dialogue, 0.5 s later, clip 2083 queues movie identity `0x348` and wipes
  (kind 0) to world 2, "The Hideout". The level's only exit object (OID 2075, to world 22) is the "leave level" exit
  and is **not** used on a win. No key object is involved. [D] The same kind of clip ends worlds 11 (OID 1439), 20
  (OID 1400) and 38 (OID 1373): each wipes to world 2. [D]
- Script events 26, 27 and 28 report sequence start, each 1162 command, and stop (scripts.md 6). [D]

## 9. World 39: gun platform ("A Hazardous Path")

[R] unless marked.

**Summary.** A van drives by itself along a track; the player aims and fires the gun on its roof at flying enemies, mines
and barriers. There is no timer, no counter of hits and no score.

### 9.1 The van and the gun

- The van (class 26, OID 1375) is built like the race vehicles (section 5) and always drives itself: script 598 = 1
  drives along the curve OID 1487, 0 stops it. Script 1102 is its speed. [D]
- **Aim.** The left stick moves the sight over the screen: 1.5 half-screens per second at full deflection, smoothed (0.1 s
  scale), stopped at the edges. The gun points at the place under the sight. Its depth follows the target nearest to the
  sight on the screen (at least 100 in front; the current one counts as half as far), never less than 1000. The aim
  itself is not pulled to the target. The option for an inverted stick turns the vertical direction round.
- **Fire**: hold **Square**. A shot leaves each time the 8-frame firing clip starts: about 7.5 per second. [D]
- **Shot** [D]: flies at 12,000 units/s plus the van's velocity, for at most 1 s; radius 20; explodes on contact and hurts
  what it touched. The launcher holds 80.
- **Hit.** Contacts that would hurt the player hurt the van. With a charm left it loses one: no aiming or firing for 3 s
  (180 frames), which **Cross** ends early (pressed at most 0.15 s before control may return). It is safe until 2 s after
  that. Without a charm the player is thrown out and dies.

### 9.2 Flying enemies (class 36, OID 1489) [D]

- One leaves when the wave switch is on, fewer than the limit are alive (**3**, or **7** after the volume 2016), more than
  **0.33 s** passed since the last, and the van is not in its hit state. The launcher holds 10.
- It takes one of four flight curves carried along the track with the van (on OID 870), in this repeating order: 1689, 1690, 1691, 1692, 1689, 1691,
  1690, 1692, 1691, 1689, 1692, 1690. The flight takes **9 + 6 × h** seconds (h the difficulty help).
- Along the curve it is slower in bends, and at the end it goes from 6000 to 3000 units/s before all is scaled to that
  time (options 1109, 1110, 1112) [R]. In the last **2.5 s** it changes to its diving state [X 0x263E58].
- When the time is up, or when it is diving and within **300** units of the van [X 0x263E54], it bursts and hurts the van,
  wherever that is. One shot destroys it.

### 9.3 Course [D]

- **Start.** The van stands at (8570, −28669, 504). The player shoots the breakable OID 1695 (7303, −28741, 927; one shot).
  The clip 1374 (90 frames) then plays; at frame 60 the barrier 1376 goes and the van starts at **350** units/s.
- After a checkpoint restart at the points 2003 (−10904, −30759, 680) or 2004 (74, −28422, 601) it drives at once at 350.
- **Volumes on the way**, in order:

  | Volume | Centre (x, y) | Effect |
  |---|---|---|
  | 2029 | 8213, −28667 | camera 1688; dialogue 1938 after 1 s |
  | 2027 | 6941, −28667 | dialogue 1951 |
  | 2015 | 665, −29193 | camera 1686; dialogue 1933, or speed **550** if it was heard before |
  | 2018 | −1150, −27808 | waves on; speed 350 |
  | 2013 | −4412, −27026 | waves off |
  | 2028 | −5577, −25949 | **wait** (below), then dialogue 1954 |
  | 2026 to 2022 | −6498 to −7897, about −25,700 | five blows, each knocks a part out of the wall 1640 (−13201, −25374) |
  | 2017 | −10238, −27335 | waves on, from another side (the flight curves turn to 30°); camera 1378; dialogue 1948 |
  | 2012 | −10810, −29885 | waves off |
  | 2014 | −11443, −31895 | wait |
  | 2021 | −13532, −32647 | camera 1687; blow on the wall 1618 |
  | 2020, 2019 | −14287 and −14622, −32480 | the other two of three blows on the wall 1618 (−23750, −26478) |
  | 2016 | −19149, −29921 | waves on, limit 7, flight curves at 90°; camera 1378 |
  | 2009 | −19559, −29706 | dialogue 1941 |
  | 2011 | −23976, −30554 | waves off |
  | 2010 | −25932, −30265 | wait, then dialogue 1944 |

- **Wait**: while any flying enemy is alive the van slows by 250 units/s² and stands below 100. When none is left it goes on
  at 350.
- Targets on the way: 51 mines (class 59, OID 1380, radius 90; explosion 150, for the van 100); three columns (OID 1620,
  **12** shots each, changing look at hits 4 and 8); the breakable 1962 (−28982, −27746, 3076), which takes 10 − 4 × h
  shots.
- **End**: the exit OID 1932 (−29910, −27144, 235; a cube of half size 1000), with the world-map wipe and no destination of
  its own. It is an ordinary exit: it triggers when the origin of the current player object is inside, and here that is the
  van [R]. The track's last point (−29655, −27129, 511) lies inside, so the van enters it about 800 units before the end.
- The track has 25 points, from (8991, −28692) to (−29655, −27129), all at height 511, and is not closed. It runs from east to
  west, so the table above is also the order on the way.
- The three contact buttons OID 1515 on the chimneys (heights 4536 to 5317) only change the chimneys' own lamps and smoke when
  something touches them. They open nothing; the van cannot reach them, though a shot may touch one [I].

## 10. World 42: small remote vehicle

An arena seen from above: shoot rocks to pieces, collect the **13** security codes hidden in them, and avoid a saucer
that fires guided shots. The vehicle's rules were read in the executable from 0x1C3390 to 0x1C4458 [X]; the stages,
rocks and shots come from the disc [D].

### 10.1 Controls and movement

- **Left stick** drives, relative to the camera. Speed asked for = **1200** units/s × deflection. The velocity moves
  toward it by at most 3000 × max(0.25, deflection) units/s², so with the stick released it glides to a stop at
  750 units/s². The body turns to the stick's direction at up to 20 rad/s (closing in 0.3 s). [X]
- **Right stick** aims and fires. Any deflection at all fires, in the stick's direction (the turret turns at up to
  40 rad/s); there is no fire button. [X] A shot leaves each time the 10-frame firing clip (OID 1483) starts: about
  6 a second. [D]
- **Shot** (class 60, OID 1318): 3000 units/s along the gun, gone after 2 s, up to 16 in flight. [D] (Its own option
  says 1500; the firing script overrides it.)
- (Correction: the earlier text read the 0.25 and 0.1 as dead zones. They are the smallest values used for the
  braking force and for the size of the aiming mark.)

### 10.2 Energy, damage and charms [X]

- The vehicle starts with an energy of **5**; the bar shows at most 4. (Correction: the damage radius of 150 is not a
  hit test, and options 131 to 133 are not health: they say how the body reacts to pushes, and its radius, 50.)
- **Touching a rock** (class 33) with energy above 0 costs **1**. For the length of the damage clip (OID 1326, 20
  frames [D]) nothing more is lost, the **game clock runs at 0.2** of its rate, and the vehicle's collision radius
  grows evenly from its own size to 150, which pushes the rocks around it away. When the clip is over, both are
  normal again.
- **Touching a rock with energy 0** (and no damage clip running) is fatal. The vehicle is thrown away from the rock
  at 1000 units/s.
- **Any other damage**, so a hit by the saucer's shot, is fatal at once, whatever the energy.
- **Fatal, with a charm**: energy 0, the clip OID 1323 (120 frames [D]; no control), the charm is used, then energy
  **3** and play goes on. All fatal damage is ignored from the hit until 2 s after that clip. Touching rocks still
  costs energy.
- **Fatal, without a charm**: clip OID 1324 (120 frames [D]), then the question "Try again?" (ID 26). Yes restarts
  the world with nothing kept, No leaves for The Hideout. [R for the answers] The difficulty help rises as for
  a death, but **no life is taken**.
- Nothing is hurt while hands-off is on.

### 10.3 Rocks and codes [D]

| Rock | OID | Shots to break | Breaks into |
|---|---:|---:|---|
| large | 1494 | 3 | one each of 1495, 1496, 1497 |
| medium | 1495, 1496 | 2 | four small: 1499 to 1502 |
| medium with the code | 1497 | 2 | three small, 1499 to 1501, and the **code** OID 1327 |
| small | 1499 to 1502 | 1 | nothing |

- There are 13 large rocks (placements OID 1493 and 1511 to 1522), so 13 codes.
- When a rock breaks, each piece appears where it sits in the rock, moving away from the rock's centre horizontally
  at 400 units/s relative to it.
- A code is collected by touching it: it bursts, disappears, and the count goes up by one. [X] The counter shows
  codes / 13.
- **A large rock is brought in** at the free point that is farthest from everything already in play (the vehicle,
  the saucer, the other large rocks), out of the points added so far; it fades in over 1 s, moving in a random
  direction at 0 to 300 units/s and turning at −1 to 1 rad/s. [X] The saucer is brought in the same way, without
  the push.

### 10.4 The saucer (class 10, OID 1328) [D]

- It cannot be hurt: shots at it are absorbed.
- It detects the vehicle at any distance, except during the 0.5 s after it is brought in and between stages. It
  chases with the clip OID 1479 and fires with OID 1478 (100 frames; the shot leaves at frame 70) when the vehicle
  is within the attack distance, it is on the last leg of its path, and a shot is loaded.
- It moves at **400 units/s** while it chases and stands still while it fires (from the two clips).
- With h the difficulty help and e = clamp((h − 0.2) / 0.8, 0, 1), all read when the object loads:

  | Quantity | Value |
  |---|---|
  | attack distance | 0 to 1000 − 250·e |
  | shots in flight at once | 3; 2 when h > 0.35; 1 when h > 0.75 |
  | shot's top speed and launch speed, units/s | max(400, 1000 − 1000·e) |
  | shot's greatest acceleration, units/s² | max(0, 600 − 800·e) |

- **Its shot** (class 61, OID 1472) keeps asking for its top speed straight toward the vehicle, and can change its
  velocity only by the acceleration above. It has no time limit; it goes off on touching anything.

### 10.5 Stages [D]

The machine OID 1542 of the object OID 1416 runs the level. A stage ends when the number of codes is reached.

| Stage (goal) | Brought in | Ends at |
|---|---|---:|
| 1 (1417) | 1 large rock, at the point OID 1529 | 1 code |
| 2 (1544) | the saucer and 2 large rocks; 6 more points | 3 |
| 3 (1546) | the saucer and 4 large rocks; 12 more points | 7 |
| 4 (1548) | the saucer and 6 large rocks | 13 |

1. **Start**: an introduction clip of 120 frames, hands off. The first time the dialogue OID 1412 plays, and stage 1
   starts at its end; later the stage starts at the end of the clip.
2. **Between stages**: a clip of 30 frames removes the saucer from view. Then every **0.15 s** one thing is
   destroyed, first the saucer's shots, then the rocks still there, until none is left. Then a clip of 120 frames
   plays with the next stage's announcement, and at its end the next stage's rocks and saucer are brought in. The
   player keeps control, energy and position throughout.
3. **Win**: after 13 codes everything is cleared the same way, a clip of 30 frames starts the dialogue OID 1422,
   and at its end the exit OID 1370 is triggered: to world 41, by its map. There is no key.

## 11. World 45: final boss

**Summary.** Three stages in one level: **A** and **B** are flown with a jet pack against the boss (20 weak-point
hits each), **C** is on foot against his head (16 cane hits). A death in any stage restarts at stage A.

Corrections to the earlier text: the 1250 and 750 units/s are only the speeds at which the boss's leaning animations
are full, not his speed limits; the boss's path is keyframed. The 16 hits belong to stage C alone.

### 11.1 Stages

One state machine (OID 1746) runs the level; its root is the moving rig (OID 1121) that carries both the boss and the
player's jet pack. [D]

| State | What happens | Leaves when |
|---:|---|---|
| 1747 | arrival (first visit only): camera on the jet pack; dialogue OID 1612 | its label 1614 → 1616 |
| 1616 | second dialogue (OID 1717) | its label 1702 → 1726 |
| 1726 | **stage A**: rig path, 1200 frames, looping | 20 hits, then 2 s → 1749 |
| 1749 | explosions (300 frames); scenery changes from set 1 to set 2 | see below → 1715, then 1703 |
| 1715 | approach (400 frames), dialogue OID 1705 the first time | → 1703 |
| 1703 | **stage B**: rig path, 1720 frames, looping | 20 hits, then 2 s → 1750 |
| 1750 | the boss falls (240 frames) | → 1751 |
| 1751 | **stage C**: jet pack and boss removed, arena placed, control to the on-foot player (OID 5) | the head's last hit → 1752 |
| 1752 | closing shot (300 frames) | the ending, 11.7 |

- The level keeps two numbers across restarts (level data, key 1288): **1793** = furthest stage started (1, 2, 3)
  and **1796** = how many times stage B has started. They only shorten talk: the talk between A and B plays the
  first time; when stage B has started exactly twice and stage C never, another dialogue (OID 1700) plays;
  otherwise the machine goes straight on. [D]

### 11.2 The jet pack

[X] for the numbers (tables at `0x263C04` to `0x263D08`, input at `0x179A68`); [R] for the description.

- **Left stick** moves the player and the aim point together. Vertical is reversed by the "invert" setting.
  - Movement: a value from −1 to 1 on each axis. The jet pack is pulled by a spring (gains 20 for position, 10 for
    velocity) to the point 600 × value sideways and 300 × value up or down from its place on the rig. The value
    changes at up to 1.5 a second and slows over the last 0.75 s near each end.
  - Aim: a second pair of values with the same limits, spanning 750 sideways and 450 vertically around the centre of
    the aiming frame, 1 each way. The reticle is drawn there and both guns turn to it. The body turns to face the
    aiming frame.
- **Square, held,** fires: the two guns take turns, one shot every 10 frames (6 a second). [X] [D] Shots fly at 5000
  units/s for 1 s, home on the aim point and burst on touch. [D]
- **Damage:** pits do nothing. Any other damage: with a charm, the jet pack is knocked upwards, flashes and plays a
  hurt clip during which it cannot be steered or hurt; **cross** pressed within 0.15 s before or during the clip's
  window (labels 350 to 351) uses the charm at once, otherwise it is used when the clip ends. It then flashes and
  cannot be hurt for 2 s more. Without a charm: the death clip (OID 1114, 180 frames) gives control to the on-foot
  player, who falls and loses a life. [X] [R]

### 11.3 How the boss is hurt (stages A and B)

- Only a **shot** that hits the **current weak point** counts; everything else is absorbed without effect. [X
  `0x17B3A8`] Each hit takes 1 from the health bar (4 phases × 5) and plays the damage clip. The bar is refilled
  when stage B starts. [X `0x17B410`]
- The stage's script holds a list of 24 steps, taken one by one: at the start, and then at every hit. Steps 6, 12,
  18 and 24 are **breaks**: a part of the boss blows off (its smoke and wreck replace it), a 100-frame clip plays,
  and the next step follows by itself when the clip ends. So every **5th hit** is a break and the **20th hit** ends
  the stage. [D]
- After each break the player's place on the rig swings to another side of the boss. The swing takes 4 s in stage A
  and 2 s in stage B; the boss does not attack and has no weak point during it. Then the attack cycle for that side
  repeats until the next break. [D]

### 11.4 Stage A cycle (6 s, 360 frames)

| Frame | Event [D] |
|---:|---|
| 0, 10, 20, 30, 40, 50 | one missile each, from the launchers in the table below |
| 0 | the ally (proxy OID 1787) fires at the boss's armour plate; the shot takes 2 s |
| 120 | the plate comes off: **weak point open** |
| 330 | it starts to fade back (0.5 s) |
| 360 | weak point closed; the cycle restarts |

| Hits so far | Side (state) | Cycle clip | Plate / weak point | Launchers, in order |
|---:|---:|---:|---|---|
| 0 to 4 | 1942 | 1951 | 2046 / 1970 | 1973, 1994, 1989, 1973, 1994, 1989 |
| 5 to 9 | 1943 | 1953 | 1995 / 1970 | 1994, six times |
| 10 to 14 | 1944 | 1955 | 2039 / 2038 | 1989, 1994, 1989, 1994, 1989, 1994 |
| 15 to 19 | 1945 | 1957 | 2021 / 2020 | 1973, six times |

- A missile is aimed at where the player's place in the frame will be 2 s later (launcher option 967 = 2, 0, 0),
  using the player's sideways and vertical position at the moment of firing. It explodes on touch, or 3 s after
  launch. [D]

### 11.5 Stage B cycle (12 s, 720 frames)

| Frame | Event [D] |
|---:|---|
| 0 | the pattern for this cycle is drawn |
| 30, 150, 270, 390 | one shock wave each, from the emitters of the pattern |
| 360 | the ally fires; the shot takes 2 s |
| 480 | **weak point open** |
| 690 | it starts to fade back |
| 720 | weak point closed; the cycle restarts |

- **Patterns** (emitters 2022 and 1999 at the two sides, 2047 above). Each has a limit; those whose limit is above
  the current difficulty help are kept, and one is drawn evenly: 1.05: 2022, 2047, 1999, 2047; 0.75: 1999, 2047,
  2022, 2047; 0.35: 2047, 2022, 1999, 2047; 0.15: 2022, 1999, 2022, 1999. So a player who needs help sees only the
  first ones. [D]
- **Shock wave** (OID 2065): flies so that it arrives after **2 s** at any distance. It does no damage by touch;
  instead, while the player's position is inside its volume 2066, it goes off once and hurts. [D]
- **The volume is a wall with a hole**: 100 thick, 2000 × 2000 wide, with a round opening of about 250 radius in the
  middle. The player avoids the wave by being in the hole as it passes. (Correction: an earlier version called it a
  box to stay out of.) [D]
- **Where a wave aims**: at the player's place marker (OID 1120) plus the emitter's own offset (property 1188, set on
  the placement): **1999: (0, −300, 0)**, **2022: (0, 300, 0)**, **2047: (0, 0, 100)**. The axes are x toward the
  boss, y to the player's left, z up. The safe hole is centred on that point. The launch speed is distance ÷ 2. [D]
- Sides and weak points: 0 to 4 hits: state 1946, clip 1960, plate 2029 / point 2028; 5 to 9: 1947, 1962, 1998 /
  1997; 10 to 14: 1948, 1964, 2046 / 1970; 15 to 19: 1949, 1966, 2011 / 2010. [D]
- In both stages, once per cycle, the boss may say one of five taunts: chance 0.35, each used once. [D]

### 11.6 Stage C, on foot

- The arena is a ring of platforms, perches and pipes over lava, guarded by turning laser sensors. The head (class
  75, OID 2138) is at its centre. [D]
- A fixed launcher (OID 2263) checks once a second: when the player is nearer than its range it fires a missile at
  them. Its range is 0, except **5000** while the player is inside volume 1759. Volume 1757 raises its aim by 200.
  [D]
- Volume 1758, beside the head, starts the fight proper: the bar appears (4 phases × 4 = 16, full) and the head
  begins to rock (clip 2287, 360 frames). [D] [X `0x17B8C0`]
- **Any cane hit** that would hurt a guard takes 1 of the 16 (option 1148). A smash, a forward sweep and a backward
  sweep only choose different recoil clips. [X `0x17B7A8`] Pieces break off when 14, 11, 9, 3 and 0 hits remain. [D]
- Damage and death follow the normal on-foot rules.

### 11.7 Winning, losing, leaving

- **Win:** at the 16th hit the world is marked complete and the game autosaves; machine state 1752 starts. **3 s**
  later the ending starts: a keyhole wipe to The Hideout with movie titles 13 and 15
  ([level-flow.md](level-flow.md) 10). [X `0x17B648`] [R] No exit object or key is used.
- **Loss:** a life is lost and the world reloads. The level has no checkpoint, so the player always arrives at the
  default warp (OID 2090), whose script puts the machine at 1616 and sends it to **1726: stage A from its
  beginning**, with the bar full. The first arrival uses warp 2093 (default after the map wipe) and plays the
  opening. [D] for the warps, [I] for the conclusion
- Two scripts for restarting at the end of stage A and of stage B are on the disc, but no object uses them. [D]

## 12. Test vectors

- Distinctive class counts per world: the table of section 1 (counted through proxies). [D]
- World 29 sequences, counts of commands 1161 / 1162 / 1163 / 1164 / 1165 / 1166: OID 1596: 25 / 24 / 11 / 10 / 11 /
  11; OID 1604: 40 / 47 / 12 / 11 / 12 / 12; OID 1607: 44 / 27 / 12 / 11 / 12 / 12; OID 1592: none. Notes as
  measure:beat button: 1596 begins 1:1, 1:2, 1:3 square and ends 17:1 circle, 18:1 cross; 1604 begins 2:1 square, 2:2
  circle, 2:3 cross and ends 28:1 triangle, 28:2 cross; 1607 ends 27:1, 27:2 triangle, 27:3 cross. [D]
- Lead 4: the first note of 1596 (measure 1, beat 1) is due at beat 9, which is 4.5 s after the clock restarts at 120
  beats a minute; without help it accepts a press from beat 8.75 to 9.25. [I]
- World 45: hits per stage 20, 20, 16; breaks at hits 5, 10, 15 and 20 in A and B; weak point open for frames 120
  to 360 of 360 (A) and 480 to 720 of 720 (B). [D]
- World 9 controller options (two objects): 771 = OID 1488, 772 = OID 1468, 773 = OID 1421, 774 = OID 1460 (one
  object), 776 = 2.25 / 1.0, 777 = 2.5 / 4.5, 779 = 1.0 / 2.25 / 2.0, 780 = 2.5 / 4.5 / 4.75. [D]
- Race vehicles, option 1080 values: 60 (×2), 65, 75, 84 (×3), 26.25; option 1081: 60, 75, 80, 88, 94 (×3), 37.6. [D]

## 13. Open questions

None at the moment.

## 14. World 28: the bird pit ("Down Home Cooking")

[R] unless marked. The player character is on foot, with his normal moves.

- **Goal: knock out 50 birds in 90 s** [R defaults; the disc sets neither]. A counter shows birds hit and goal, a clock the
  time.
- **Start** [D]: a guide walks him in. When he enters the volume OID 1646 (0, −169, −79) the pit's machine (OID 1018, state
  1020) goes to 1021 and the clock starts.

### 14.1 The two birds

| | Bird (class 17, OID 1651) | Exploding bird (class 18, OID 1554) |
|---|---|---|
| Worth | 1 | 0 |
| Speed [D] | 1000 units/s × w | 623 units/s × v |
| Behaviour | flees | hunts the player from the start; never loses him |
| Touching the player | nothing | hurts him (a blunt hit) and it bursts |
| Hit by the player | knocked out | knocked out, but the hit **hurts the player too** |
| Knocked out | leaves the world | a bomb (OID 1555) goes off there: it hits everything within 20,000 units, so every bird, but not the player (radius 0 for him) [D] |
| Launcher, stock [D] | 1017, 8 birds | 1016, 4 birds |

- Two exploding birds that touch each other both burst.
- **The bird's notice**: it starts to flee when the player is nearer than **900** [X] and moving toward it (cosine of the
  angle between his velocity and the line to the bird above 0.3), and stops when he is more than **1200** away [X].
- **The bird's way**: every update it compares 16 headings, all round, by a penalty for each, and takes the least. The
  parts: leaving the path zone OID 1648 within the first 0.75 of a 3000 unit step (up to 4); passing near the player's
  path over the next 3 s (up to 3, from 5 × the two radii down); passing near another bird's path (up to 0.5, from 2 × the
  radii); turning (up to 1 for half a turn).

### 14.2 Arrival

- Ten cages [D] (OIDs 1631, 1634 to 1638, 1641 to 1644). Their exits: (−1047, 5), (−733, −1033), (469, −987), (1226,
  −638), (1111, 576), (−981, 580), (−1082, −631), (1170, 11), (934, −967), (−136, −1013), all at height 4 except (−981,
  580) at 29. A cage opens with a clip of 90 frames and is busy for that time.
- **Birds** come one at a time from a free cage at random, as long as fewer than the maximum are in the pit.
- **Exploding birds** come only after a share of the goal is reached. There are at most **2**; they come from the free
  cage farthest from the player (and from the other one, if two come), one out of sight if there is one.
- All figures go from a start value to an end value with the progress p = hits ÷ 50, and lie between the two columns by
  the difficulty help h (0 normal, 1 full help), fixed at load:

  | Figure | No help: start → end | Full help: start → end |
  |---|---|---|
  | most birds at once (rounded down) | 8 → 6 | 8 → 8 |
  | seconds to the next bird | 0.3 to 0.6 → 0.8 to 1.3 | 0.3 to 0.6 → 0.3 to 1.3 |
  | exploding birds from p above | 0.15 | 0.6 |
  | seconds to the next exploding bird | 3.5 to 5 → 2 to 2.5 | 12 |
  | v, exploding bird's speed | 0.9 → 1.0 | 0.65 → 0.7 |
  | w, bird's speed | 0.8 → 1.0 | 0.7 → 0.75 |

  The disc sets 6, 0.15, 0.9, 1.0 (no help) and 8, 0.6, 0.65, 0.7, 0.3, 0.7, 0.75 (full help) [D]; the rest are defaults
  [X 0x249F00].

### 14.3 Win and loss [D]

- **Won** (1022): at the 50th hit the clock stops and all exploding birds burst. If the level's main goal was not done
  before, a 10 s clip (1376) shows a flying enemy (OID 1429) being hit and dropping the key (OID 1377) into the pit. If it
  was done before, the exit 1576 to world 22 is triggered at once.
- **Lost** (1023): the clock runs out first. The difficulty help rises as after a death, by 1 − 0.8 × p of the full step.
  The question "Try again?" (ID 25) follows. Yes (1076): exit 1550, the same world again. No (1077): exit 1576, world 22.
- The player's death is an ordinary death. The win does not count if the player is dying at that moment.
