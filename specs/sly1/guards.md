---
id: sly1-behaviour-guards
title: Sly 1 guards and enemies - patrol, perception, alert, chase, attack, knock-out
side: reference
status: draft
sources:
  - kind: disc
    what: SCUS-97198 image (SHA-256 b7d46b478efd1455f2142c00a0c81c3cf900bf46a72d0808e6d8bc477d25f49a), all 46 world files
    used_for: >-
      which guard classes occur where and how many are placed (proxy use counts); every option value set on guard
      templates and in proxy overrides; guard-group membership; the state numbers carried by typed option arguments
  - kind: executable
    what: SCUS_971.98, SHA-256 d4ba3ce30047ffb2a825ef13d37a48c4df63aa57977157a194f66bd0b859796c
    used_for: >-
      confirmation of the sight test points, the attack-angle scale, the search and timer ranges at the addresses
      given in section 9 (read as data); the hit, detection and stage routines of the three bosses in section 8
      (disassembled, checked against the reference); the sight test, the
      clip-label handler and the launcher's fire routine
  - kind: reference-project
    what: >-
      ProjectCane @ f77825d6 (2026-10-22), Sly1-Release/stepguard.cpp, smartguard.cpp, smartguard.h, gomer.cpp,
      rwm.cpp, missile.cpp, bomb.cpp,
      boss.cpp, ub.cpp, mb.cpp, murray.cpp, puffer.cpp, crusher.cpp, ruby.cpp, flash.cpp, spaprops.cpp
    used_for: >-
      the behaviour of guards and guard groups, default values, and which option ID sets which property; read for
      what the game does, re-expressed here; values the disc confirms are tagged [D]
  - kind: observation
    what: general knowledge of the game as played
    used_for: statements tagged [O]
reviewed_by: pending
date: 2026-12-23
---

# Guards and enemies

Tags: **[D]** disc data, **[O]** observable in play, **[R]** reference behaviour to be confirmed, **[I]** inferred.
Class IDs and option numbers are those of [object-stream.md](object-stream.md) and
[option-encodings.md](option-encodings.md). Distances are game units, angles radians unless stated, times seconds.
The player character is OID 5 in every world [D]. "Horizontal" means in the X-Y plane (Z is up).

## 1. Guard classes and where they are

Each guard kind is written once per world as a template and placed many times through proxies
([classes/proxy.md](classes/proxy.md)); the placed count is the template's proxy use count [D].

| Class | Plain name (ours) | Worlds | Placed | Notes |
|---:|---|---|---:|---|
| 9 | flashlight guard | 17 worlds (4, 7, 10, 13–15, 17, 19, 21, 22, 26, 30–34, 36) | 83 | Sees with a light cone: a flash volume, class 96 [D] [R] |
| 10 | proximity guard | 31 worlds | 193 | Sees by distance and facing angle; stays inside a leash area [D] [R] |
| 11 | world-11 enemy | world 11 "The Eye of the Storm" | 1 | Hopping boss; detects only while its jump counter is not 0 (section 8.1) [D] [X] |
| 12 | world-20 boss | world 20 "Last Call" | 1 | Alerted only while its state machine is at goal OID 1082, 1084 or 1086 [D] [R] |
| 13 | world-38 boss | world 38 "Flame Fu!" | 1 | Alert flag set by scripts (section 8.3) [D] [X] |
| 14 | companion character | worlds 15, 16, 34, 37 | 4 | Allied character driven by scripts; not a threat [D] [O] |
| 15 | world-25 enemy | world 25 "Piranha Lake" | 12 | [D] |
| 17, 18 | minigame enemies | world 28 "Down Home Cooking" | 1 each | See minigames.md [D] |
| 19 | world-29 boss | world 29 "A Deadly Dance" | 1 | Rhythm boss; see minigames.md [D] |
| 74, 75 | final boss and its part | world 45 "A Strange Reunion" | 1 each | Part has a hit counter of 16 (option 1148) [D] |
| 137 | guard group | worlds 14, 21, 22, 30 | 5 groups | Lists member guards by OID (option 694; 21 links on the disc) [D] |
| 138 | path zone | 27 worlds | 98 | Walkable navigation area for chasing and searching [D] |

Sections 2 to 7 describe classes 9 and 10, which make up 276 of the 302 placed enemies. Section 8 covers the rest.

## 2. Guard groups and the alert level

Every guard belongs to exactly one **group**: the class-137 record that names it, or else a group of its own made
at load [R]. Guards in a group share one alert level [R]:

| Group level | Meaning |
|---|---|
| patrol | nobody has seen the player |
| attack | at least one member sees the player now |
| search | the player was seen and then lost |
| dead | the group was removed (every member dead) |

Rules, re-evaluated whenever a member asks (at least once per frame while members are active) [R]:

- **patrol → attack** when any member detects the player (sections 4, 5). If every member is a flashlight guard,
  sound 63 plays (audio.md: start distance 3000, full volume 300) [R].
- **attack → search** when no member detects the player.
- **search → attack** when any member detects the player again.
- **search → patrol** when the search is abandoned: every member reports "done searching", or any member reports
  "give up now" (5.4).
- On entering **attack**: the music intensity request 107 is raised (audio.md 5.4), every alarm linked to the group
  is triggered (alarms-sensors.md), and each member is given a time to stop patrolling: now if it sees the player
  itself, otherwise after a random 0 to 1.5 s [R] [D for the range, section 9].
- On leaving **attack**: the intensity request is removed and each member gets a "lost the player" delay, random 0 to
  0.3 s [R] [D].
- On entering **search**: members are sent to search points (5.3). On leaving it, each member gets a give-up delay,
  random 0 to 4 s [R] [D].
- On entering **patrol**: linked alarms return to armed. On entering **dead**: linked alarms are disabled [R].

The last position where a member saw the player is remembered per group [R].

## 3. One guard's states

A guard is always in one of these states. The numbers are data: scripts and options name states by them (options
662, 663, 664, 703; for example option 664 binds physics to states 11 and 16, option 703 binds a flashlight target
to state 6 or 2) [D].

| No. | State (our name) | What the guard does |
|---:|---|---|
| 0 | decide | transient: picks the next state from the group level |
| 1 | patrol | follows its patrol animation (root motion drives position and heading) |
| 2 | stand at post | no patrol animation, or patrol paused: turns back to its original heading and idles |
| 3 | at waypoint | patrol reached a waypoint object (class 98); waits there until the waypoint releases it |
| 4 | return to patrol | walks back to its patrol route (to the closest point, or the point it left, option 676) |
| 5 | go to search point | walks to its assigned search point |
| 6 | search on the spot | at the search point, faces the given direction and plays its look-around animation |
| 7 | spot | noticed the player: plays the "spotted" animation, then chases |
| 8 | lost the player | plays a confused animation, then decides again |
| 9 | give up search | plays a shrug animation, then returns to patrol |
| 10 | taunt | after hurting the player: plays a taunt, then decides again |
| 11 | dying | knocked out; stays down |
| 12 | chase | runs toward the player along a path (section 6) |
| 13 | wait while chasing | close enough or no path; faces the player |
| 14 | attack | plays an attack animation |
| 15 | (unused by the generic rules) | — |
| 16 | stunned | took a non-fatal hit; plays a stun animation, then decides again |

Each state may have its own animation (option 656 and the call option 657 bind an animation segment, class 131,
to a state number; 192 bindings on class 9 templates and 367 on class 10 templates [D]). A state with no animation
bound is skipped where the table below says so.

**Transitions** [R] (checked every frame; "anim done" means the state's animation reached its end):

| From | Group level | Goes to |
|---|---|---|
| 0 decide | patrol / search / attack | 4 / 5 / 7 |
| 1 patrol | patrol | 2 if the patrol animation ended or is paused |
| 2 stand at post | patrol | 1 if a patrol animation exists and runs |
| 1, 2, 3, 4 | search | 5, once the stop-patrol time has passed |
| 1, 2, 3, 4 | attack | 7, once the stop-patrol time has passed |
| 4 return | patrol | 1 on reaching the route |
| 5 go search | patrol / search / attack | 9 / 6 on arrival / 7 |
| 6 search spot | patrol | 9 after the give-up delay |
| 6 search spot | search | 5 if its path became invalid |
| 6 search spot | attack | 7 |
| 7 spot | any | 12 when anim done |
| 8, 10, 16 | any | 0 when anim done |
| 9 give up | patrol / search / attack | 4 when anim done / 5 / 7 after stop-patrol time |
| 12 chase | patrol or search | 8 after the lost-the-player delay |
| 12 chase | attack | 13 when anim done; 14 if an attack is possible (6.2); 13 on reaching the goal if a wait animation exists |
| 13 wait | patrol or search | 8 after the lost-the-player delay |
| 13 wait | attack | 14 if an attack is possible; 12 if the path became invalid |
| 14 attack | patrol or search | 8 after the lost-the-player delay |
| 14 attack | attack | 12 when anim done |
| 11 dying | — | stays |

Before these rules, from any state except 11 and 16: if a taunt animation is bound and the taunt time has come, go
to 10 [R].

## 4. Perception: flashlight guards (class 9)

### 4.1 The light cone

A flashlight guard owns a **flash volume** (class 96; a convex volume, collision.md 5) named by option 701; the
volume is attached to the guard and aimed by the game [D] [R]. 65 flash volumes exist on the disc, all in the 17
worlds with flashlight guards [D]. The volume is scaled smoothly toward a target scale [R]:

| Group level | Target scale | Aimed at |
|---|---|---|
| patrol | 1.0 | a point 1000 units straight ahead of the guard, or a per-state target (option 703) |
| search | 1.3 | as patrol |
| attack | 1.3 | the player (unless the guard's look is locked, option 669) |
| dead | 0.1 | ahead |

Scaling follows a smoothing with fast rate 1.0, slow rate 0.2 and 0.1 s ramp [R]. A point is **in the light** when,
after dividing its position in the volume's local space by the current scale, it is inside the convex volume [R].

### 4.2 Detection test

Each check, in order [R]:

1. Not while the game has taken control away from the player (cutscenes), not with option 705 set ("never
   detect"), never while the guard is dying (11) or stunned (16).
2. Option 704 set: always detects.
3. The player's test position is the player's ground contact point while he has one, and otherwise the point 70
   units below his origin. It is used for steps 4 and 5 only, not for the line of sight. [X 0x1B7314]
4. **Close range or light**: the player is detected only if it is inside the light, or within the near range —
   horizontal distance ≤ near distance (option 696, default 300) **and** height difference ≤ near height
   (option 697, default 300).
5. **Hiding**: unless detection flag bit 0 (option 706) is set or the group is already at attack level, a hidden
   player is not seen (4.3).
6. Detection flag bit 1 (option 706): detected without a line-of-sight test.
7. **Line of sight**: from the guard's head (or its origin) to four test points on the player. The points are
   measured **from the player's origin** and turn with him; the origin is 90 above his feet. Detected if **any** of
   the four segments is clear of solid objects [X 0x1B74C0 to 0x1B75BC]:

   | Group level | Test points (x, y, z) |
   |---|---|
   | patrol or search | (0, 0, −20), (0, 0, 70), (0, −30, 30), (0, 30, 30) |
   | attack | (0, 0, −80), (0, 0, 100), (0, −70, 40), (0, 70, 40) |

   [D] Both sets are in the executable (section 9). So from his feet they are at heights 70 to 160 (patrol and
   search) and 10 to 190 (attack). Measuring them from the feet puts every point 90 too low.

   **What blocks the sight** [X 0x1B71C8, 0x1DC238]: every solid whose contacts are on, except the player, his decoys
   and the objects of option 708 (up to 4). Nothing else is asked. In particular a **barrier**
   ([interactables.md](interactables.md) 8) blocks the sight **whatever its own list says**, also when it lets the
   guard or the player walk through: that list is only read for contacts. Option 708 exists for this case.

Values on the disc [D]: near distance (696) 230 on 5 templates and 600 on 1; in proxy overrides 200, 220, 130, 0,
400, 230, 250; near height (697) 200 in 7 overrides; options 704 and 705 set on 7 placed guards each (scripted
guards).

### 4.3 When the player counts as hidden

[R], used by both guard kinds and the searchlights:

- Flattened against a wall: hidden from a guard on the wall side of the player (the guard is behind the player's
  facing direction), unless the hiding spot is marked detectable (below).
- Ducking in cover: hidden from a guard in front of the player, unless the spot is marked detectable.
- In a hiding barrel (or similar) while standing still: hidden.
- A fourth hiding mode ([player-moves.md](player-moves.md) 5.5) counts as hidden, from every side, only while a
  particular vault power-up is owned (power-up mask `0x12000`).
- **Marked detectable** (added 2026-12-23): option **637** on a curve (class 111), **630** on a point (127). **No object on the disc
  has either** [D], so every spot hides. Option 639 is something else: whether the place is remembered for putting him back.
- Moving along the spot or looking round its end changes nothing.

### 4.4 Sneaking music

While the player is within the sneak area of a flashlight guard — a volume named by option 700, or else horizontal
distance < 2000 (option 698) and height difference < 300 (option 699) — the guard raises the music intensity
request −20 (quiet sneaking music), and removes it when the player leaves or the guard dies [R].

## 5. Perception: proximity guards (class 10)

### 5.1 Leash

A proximity guard gives up on the player outside its **leash** [R]:

- a volume (option 843, an OID; set in 34 proxy overrides [D]), or else
- distance from the guard's starting position > abandon distance (option 841, default 2000) or height difference
  > abandon height (option 842, default 300).

Disc values [D]: 841 = 4200, 1600, 1500, 2000, 3000, 2200 on templates; 20000 (26) and 80000 (9) in overrides;
842 = 400 or 500 on templates; 4000 (26) and 80000 (9) in overrides. A player in the "grabbed/held" state is never
outside the leash [R].

### 5.2 Detection

Once detected, the guard stays alerted (latched) until the player leaves the leash [R]. Otherwise [R]:

1. Inside the detect volume (option 847, an OID; set in 17 proxy overrides [D]) counts as seen, skipping 2.
2. Else with distance `d`, detection range `(dmin, dmax)` (option 845, default (1000, 1500)) and view-angle range
   `(amin, amax)` (option 846, default 45° to 180°):
   - `d ≥ dmax`: not seen;
   - `d < dmin`: seen if the player is within `amax` of the guard's heading;
   - between: the allowed angle shrinks linearly from `amax` at `dmin` to `amin` at `dmax`.
3. A hidden player (4.3) is not seen.

Disc values of option 845 [D]: on templates (1200, 1500) 12, (1300, 1500) 9, (2000, 2100) 8, (4000, 4000) 5,
(1500, 1600) 4, (1300, 1400) 4; in overrides (1, 1) on 26 placed guards (effectively blind until scripted),
(700, 800) 10, (500, 600) 7, (1100, 1200) 6.

Proximity guards have no line-of-sight test [R].

### 5.3 Search points

On entering search, the group's guards are given points [R]:

- First, search markers listed for the group (option 695; none on the disc [D]): each guard in turn takes the
  unused marker nearest the last seen position, and faces the marker's X axis.
- Remaining guards are spread on a circle around the last seen position: with `n` members, angles step by `2π/n`
  starting from the direction of the player's last velocity, each jittered by a random fraction −0.2 to +0.2 of
  the step; radius `n × 700 / (2π)` times a random 0.8 to 1.2 [R] [D for 700, the jitter ranges].

### 5.4 Ending a search

A flashlight guard searching on the spot reports "done" after it has looked around at least once and 5 s have
passed in that state; dying guards report "still busy". Proximity guards report "still busy" by default [R].

## 6. Chasing and attacking

### 6.1 Moving

- Guards move by root motion of their state animations (animation.md 4.2) and steer toward a goal [R].
- With a path zone (option 652; 132 overrides set it [D]) the guard plans a route of up to 16 points through the
  zone's walkable triangles (classes/paths-and-maps.md) to the goal; without one it heads straight [R]. How the route is
  planned (added 2026-12-23) [R]:
  - **The points are the zone's vertices.** Start and goal are joined to the three corners of the triangle each lies in. The
    cost of a step is its length in space, and the cheapest whole way wins. If both are in the same triangle the way is straight.
  - **Then it is shortened**: seen from a kept point, the points after it are left out for as long as the straight line stays
    inside the zone; this is repeated until nothing changes. Points beyond the 16th are cut off.
  - **No margin**: the zone is authored with one, so he may walk right on its edge.
  - **Goal outside the zone**: it is moved to the nearest point of the boundary edges, measured flat. The player outside the zone
    can thus never be reached, only approached. **The guard himself outside**: his way starts with the nearest boundary point.
  - **No way found**: he heads straight at the (moved) goal.
  - A point counts as reached within **50** units, flat. The way is planned anew every **0.5 s**, and when the moved goal has shifted by more than **40**.
- Gravity scale: option 711 (default 1.5; 2.0 to 8.0 on the disc [D]). Turn rate scale: option 710 (0.4 to 2.0
  [D]). The turn rate itself: physics.md 5.1 ("Turning"): at most 25·r rad/s, accelerating at up to 100·r^1.5
  rad/s², r = option 710 (default 1) [X 0x274B80] [R]. Contact friction: option 691 (default 1.25; 2.0 to 5.0 on the disc [D]).
- Option 709 lifts the guard's contact point (0 to 80 [D]).

### 6.2 Attacks

A guard may attack when all hold [R]:

- the player is not in a state that cannot be hurt (hidden, already being hurt);
- the distance `d` is inside the attack range (option 653, default 0 to 300);
- the angle `a` between the guard's heading and the player, scaled by `min(1, 0.005 × d)`, is at most the maximum
  attack angle (option 655 in **degrees**; default 10°) [D for 0.005, section 9];
- the attack cooldown has passed: after every attack a new cooldown is drawn from the attack interval (option 654,
  default 0.2 to 0.5 s);
- a flashlight guard must also detect the player at that moment (4.2);
- a guard with a ranged weapon (option 682) must have its ammunition loaded.

Disc values [D]: attack range (653) on templates (0, 10000) 14, (0, 1500) 6, (0, 500) 5, (100, 700) 5, (0, 2000) 3, (0, 700) 3, (0, 350) 3,
(1700, 2000) 3; in overrides (0, 80000) 12, (0, 1100) 7, (0, 300) 6. Attack interval (654) (1.0, 1.5) on 6
flashlight templates, (0, 0) on most others, (4, 4) and (10, 10) in overrides. Attack angle (655) 7° (12), 180° (6),
20°, 360° [D].

What an attack does to the player: option 661 is a method with two arguments, (effect object, damage kind). Each
occurrence adds one attack effect to the guard; a guard keeps at most 4 [R]. The kinds are the player's damage
kinds ([player-moves.md](player-moves.md) 7), and the disc uses **0 blunt, 2 fire, 4 crush and 6 thrown** [D for
the values, R for the names]. When the effect object touches the player [R]:

- **0 blunt**, or **6 thrown** from a guard that is not flying: the player is thrown. The velocity is the effect
  object's motion at the contact point × 1.25 (elasticity 0.25 + 1), shortened to at most 1,200 units/s, with its
  upward part raised to at least 600 units/s.
- **6 thrown** from a flying guard: the throw reaction with zero velocity.
- **Which guards are flying**: it is a per-template flag, not a class. Option **673** (a byte) sets it [R for the
  meaning]. On the disc only six **class-10** (proximity guard) templates set it, all to 1, all in Vicious Voodoo
  worlds [D]: OID 1612 in world 21 (The Dread Swamp Path), 1993 in 23 (The Lair of the Beast), 1601 and 1729 in 24
  (A Grave Undertaking), 1772 in 27 (A Ghastly Voyage) and 1429 in 28 (Down Home Cooking). Every other guard,
  including all flashlight guards, is not flying. The same flag also gives flying guards a tilted drive while moving
  [R].
- **2 fire**, **4 crush**: the damage of that kind with no throw (crush sets the player's velocity to (0, 0, −1,000),
  player-moves.md 7).
- The effect objects are removed after the hit (one shot).
- Non-player objects that touch the effect are pushed by its motion instead.

The constants 0.25, 600 and 1,200 are from the reference; they are not stored as data words in the executable
(probably immediate values in code).

### 6.3 Taunting

When a guard's group hurts the player, guards that are chasing, waiting or attacking schedule a taunt [R]: the
nearest guard after the minimum of the taunt range (option 689, default 0 to 0.8 s; (0, 0) on the disc [D]), the
others staggered across the range by distance rank.

### 6.4 Ranged weapons: what fires the launcher

A guard's launcher is the class-140 object named by option 682, or else the first one inside the guard. [R] Being able
to attack (6.2) only starts the attack clip; the shot itself comes from the clip, in one of three ways.

**Label 421 in the attack clip fires the launcher**, once per label, with "aim" on [X 0x1CA224]. If the launcher names
no target (stream option 929), its target becomes the guard's enemy. If nothing can be loaded, nothing happens. The
labels a guard listens for, in any clip that plays as its state animation [X 0x1C9F94] [R]:

| Label | Effect |
|---:|---|
| 312 | sets the guard's velocity to the clip's root motion at this moment (a push-off) |
| 421 | fires the launcher |
| 422, 423 | animated jump begins (also does what 312 does), ends. 422 does nothing if the clip has no 423 |
| 424, 425 | heading locked, unlocked: between them the guard does not turn toward its target |
| 426, 427 | state locked, unlocked: between them the guard makes no decisions, so nothing but a hit or a script takes it out of the clip. Entering a state clears the lock |
| 428, 429 | hop clip begins, ends (8.1): reads the length and time of the hop from the clip's root motion between 430 and 432 (or 433 without 432) |
| 430 | takes off: the hop velocity is set |
| 431 | in the air |
| 432 | start of the airborne loop |
| 433 | landing; still in the air, the clip goes back to 432, or stands still here without 432 |
| 434, 435 | absorbs all damage from here, until here |

**Muggshot** (class 12) has two launchers and labels of its own: **1090 fires OID 1088, 1091 fires OID 1089**.
[X 0x18B340, table 0x264934] Before the shot the target position is set: in the fights 1082 and 1084 it is the player's
predicted position with the height replaced by the boss's own origin height + 20, so those shots fly level; in 1086 it
is the predicted position + 20 in height. The prediction is min(distance / 6000 s, 1 s), scaled by the difficulty help.
[X] [R]

**Script events.** The guards with a launcher but no label 421 are fired by the script of their attack clip [D]:

- **The throwers of worlds 30 to 34 and 36** (1948, 1731, 1928, 1931, 1409, 2056): clip event 2560 (frame 20 in world
  32) loads the launcher, fires from the hand object's position, at the guard's enemy (the player if it has none),
  aim offset (0, 0, 30), homing, with a flight time of **0.66 × distance / launch speed**, "aim" on. Event 2610
  (frame 70) puts the guard back into state 2.
- **1990 in world 26 and 1399 in world 27**: clip event 200 loads the launcher and fires it from the marker's
  position and orientation at the player, with a set tilt that depends on the distance as a share of its longest
  range, within 0 to 0.25 rad; the thrown object's gravity (stream option 129) is set from the guard's own custom
  properties and the difficulty help, and since the arc is computed from the gravity this sets how fast it flies.
  Events 140 and 230 only hide and show the thing in its hand.

**Where a shot is aimed.** The aim point is the target object's **origin** (for the player, 90 above his feet) plus the
launcher's target offset (script 869, [scripts.md](scripts.md) 12; zero unless set), turned
with the target. [X 0x1A95D0] Whether it leads is the launcher's aim kind (script 966, stream 933): 0 does not, 1 aims
at where the target will be, 2 is homing. On the disc 50 launchers are homing and 4 lead; the rest do not lead. [D] The
lead time is a quadratic of the distance, clamped (scripts 967 to 969, streams 934 to 936). The distance can be
remapped the same way (970 and 971, streams 937 and 938): 12 launchers aim at 0.4 × the distance, at most 400 units
away. [D] Note the two numberings: as **stream** options, 966 to 971 belong to dialogues.

A shot never hits the guard that fired it, and the guard ignores its own ammunition. [R] What the projectiles do:
[interactables.md](interactables.md) 6.

## 7. Being hit

- A hit from the player's attacks (cane, bomb, crush) knocks the guard out [R]. A guard with a remaining **stun
  count** (option 665) is stunned instead and the count drops by one; the default count is 0, so one hit knocks a
  guard out [R]. Disc values [D]: 3 (world-11 boss, world-29 boss), 4 (world-38 boss), 80000 (world-20 boss,
  effectively unkillable by hits), 2 and 3 in overrides. How each boss uses it is in section 8.
- A hit counts only if the object's reaction mask for that kind of attack (options 110 to 115,
  options-by-class.md 1.1) has **bit 32** [X 0x1A9B08 for class 13] [R]. Without it the hit can still rebound (2), be
  absorbed (4) or push (8), but it neither stuns nor kills.
- Option 692 makes a guard ignore all damage (2 placed guards [D]).
- The guard turns toward where the hit came from, scaled by the fling factor (option 684: 0 to 0.8 on the disc,
  default 1.0) [R] [D].
- A death animation may be chosen per kind of hit (option 662). An explosion object can fire on the hit (option
  681) [R].
- **After death**: the guard drops coins (option 678 count; −1 default lets the difficulty system decide; 0 on all 23
  records that set it [D]) at an offset (option 679) [R]; it stays dead after the player respawns at a checkpoint
  [R]. Automatic fading of the body (option 685) is set **off on every template that sets it** (classes 9 to 13, 15, 19) [D]; when on, the
  body fades after its death animation plus option 659 (2.0 s where set [D]).
- Its patrol waypoints are released so other guards can use them [R].

## 8. Other enemies

| Class | What differs [R] |
|---|---|
| 11 | Boss of world 11: section 8.1 |
| 12 | Boss of world 20: section 8.2 |
| 13 | Boss of world 38: section 8.3 |
| 14 | Never fades, no fling; follows scripts as an ally |
| 15 | Twelve placed in world 25 [D]; buoyancy 2 and viscosity 3 (options 134, 135 [D]) |
| 17, 18 | Part of the world-28 minigame: a spawner (class 104) keeps a kill goal of 50 within 90 s, respawning up to 2 at a time [R]; see [minigames.md](minigames.md) section 14 |
| 19 | Rhythm boss: beats of 60 frames, 8 beats per measure, measures of 8 s [R]; see minigames.md |
| 74, 75 | Final boss; its part takes 16 hits (option 1148 [D]) |

### 8.1 Class 11, the boss of world 11

**Correction**: the earlier text gave this boss the proximity rules of section 5 and said scripts set its jump
counter. It uses none of the distance, angle or leash rules, and the game sets the counter itself. [X 0x1E8DB0]

**Detection**: it detects the player exactly when the jump counter is not 0 and its "abandon" flag (stream option
850, script option 755) is off. There is no range, no line of sight and no hands-off test. [X 0x1E8DB0] Option 845
(script 886), the detection range, therefore has **no effect** on this class, although a clip of world 11 sets it
to (5000, 6000) [D]. The abandon flag is set to on when the world starts; the arrival at the arena (warp OID 1409)
and the end of the introduction dialogue (OID 1446) turn it off, and that starts the fight. [D]

**The stage** is a goal OID kept by the boss, first 728. The state machine OID 725 of the world is sent to the same
goal, and so runs the clips between stages. [D] [X 0x1E8A50]

**Jump counter** [X 0x1E8A50 to 0x1E8ED8]:

| When | Counter |
|---|---|
| enters patrol (state 1), stage 730 | 5 |
| enters patrol, any other stage | 8 if it is less than 300 units (horizontally) from where it started, else 5 |
| enters taunt (10) or attack (14) | 0 |
| each hop it starts, in every stage but 730 | −1, never below 0 |
| stage 730: each landing on a pad while chasing, when the nearest pad is not the last one it struck | −1, never below 0; if the counter is still above 0, that pad is struck (goal 736) and remembered |

Entering patrol also forgets the last pad struck. The pads are the six objects OID 737 to 742. [D]

**One round** [X] [D]: with the counter not 0 the boss is alerted: it plays the spot clip (state 7, OID 1506, 190
frames), chases in hops (state 12) and may attack. When the counter reaches 0 it no longer detects the player, so
after the lost-the-player delay it goes to state 8 (clip OID 1502, 75 frames, facing the player), then returns to
its middle marker (the transform OID 743) in state 4, enters patrol, gets a new counter and starts again. While it
returns and the abandon flag is on, it goes to its starting place instead. [R]

- **Attack** (state 14, clip OID 1516, 440 frames): only in stage 731, and only when the counter is neither 5 nor
  0, so never before the first hop after a counter of 5. [X 0x1E8DD0] Since the attack sets the counter to 0, it
  ends the round.
- **Taunt** (clip OID 1507, 270 frames): after hurting the player (section 6.3); then state 8. A taunt that is due is
  cancelled while the counter is 0. [X 0x1E8D58]
- Player attacks can hurt it **only while it is deflated** [D]:

  | Moment | Cane reaction (option 110) | Aimed at (option 91) | Other |
  |---|---|---|---|
  | at load | 3: the cane rebounds, no damage | 0: no | |
  | spot clip, frame 120: inflates (clip OID 1489, 50 frames at 1.5×) | 3 | 0 | buoyancy and viscosity 2; path zone 1490; time between hops 1.0 to 1.5 s |
  | state 8 begins: deflates (clip OID 1493, 50 frames at 2×) | **33 when that clip ends**: damage | 14: yes | path zone 1494; time between hops 1.0 to 4.0 s |
  | stunned (state 16) | 4: absorbed | 0 | until the next deflation |

  So the opening runs from 25 frames into state 8 until frame 120 of the next spot clip.

- **His solids do not shrink.** The inflate and deflate clips scale the body bone OID 96 (1 ↔ 1.5) and the ring under
  him, OID 1495 (1 ↔ 2.90 by 2.21), and morph the skin OID 1491. The solid he is touched and hit by, OID 405 (a hull
  about 220 wide and 255 high), hangs on the boss himself, and no clip scales it. [D] The boss's own record has no
  collision surfaces. [D]
- **How he chooses a hop** [R] [X for the clip values, 0x1CA090]: a hop goes **straight toward the current goal** (the
  player while chasing, the marker 743 while returning), as far as the clip's own root motion between labels 430 and
  433, or to the goal if that is nearer. The landing point is then moved to the nearest point of his path zone. If that
  leaves less than half the hop, he tries again 100 units farther toward the goal, until it is enough or the goal is
  reached. Last, the point is put on the ground found between 500 above and 100 below it, so he stands on the pads.
  There is no other choice: he does not pick a pad. The flight time is the clip's, scaled by distance / clip length
  within the limits of the time between hops, and the take-off velocity is the one that lands there under his gravity.
  The path is renewed every 0.5 s and after each landing.

**Losing health** [X 0x1E8BD0 to 0x1E8D10]: a counted hit follows section 7 with a stun count of 3. Each of the
first three stuns (clip OID 1519, 110 frames) moves the stage 728 → 729 → 730 → 731 and takes one from the health
bar. The fourth hit kills: stage 733, all pads safe, the last health removed, the world marked finished and the
game saved. Each stun also sets a checkpoint flag of its own, but only the adaptive difficulty uses it: a death
restarts the whole fight with full health. [R]

**Pads** [D] [X 0x1E8AF0]: on every entry to patrol each pad is sent to a goal: 734 (safe) in stages 728 and 730;
in stages 729 and 731 the pad nearest the player gets 734 and the other five 735. Going from 734 to 735, or to 736
when struck in stage 730, takes 180 frames: the pad sparks for 2.5 s as a warning, and from frame 150 it no longer
keeps off the electrified water around it (the exclusion shape OID 1628 of the water 1464 and the hazard zone 1626,
damage kind 1), so standing on it hurts. Going back to 734 takes 60 frames and the pad is safe when they end; 736
goes back to 734 by itself.

After the win the machine's last clip (OID 1565) starts the dialogue OID 1419 at frame 60; that ends with clip OID
1439, which leaves the world as in [minigames.md](minigames.md) 8.6. [D]

### 8.2 Class 12, the boss of world 20

**Health never falls from the player's hits.** A cane hit stuns him for 45 frames (clip OID 1730 at 0.65×) but the
stun count is given back at once and he stays solid; the disc also sets it to 80000. [X 0x18ABB4] [D] What costs him
health is the script method **1026** ("next stage"), which the world's script calls. [X 0x18AC58]

**Buttons and lamps** [D]. Each button is a pair at one place: OID 1480 (class 40, kind "hit") is struck with the
cane and turns on; OID 1483 (class 40, kind "contact", only for class 61, the boss's shots) turns it off. Which
lamp a button lights is custom property **1178** of the button, a proxy OID. The button's own record says −1; the
real value is in the **override entry of the button's proxy** (option 19, classes/proxy.md 1.2), as is property
1179.

| Floor | Button proxy (button position) → lamp proxy | 1483 in the world? | 1179 |
|---|---|---|---|
| 1, ground | 1572 (1064, 1052, 62) → 1425; 1573 (28, 1317, 62) → 1424; 1574 (−1054, 1082, 62) → 1423; 1575 (−1266, 0, 62) → 1426; 1576 (−1082, −1060, 62) → 1429; 1577 (0, −1214, 62) → 1430; 1578 (1078, −1065, 62) → 1431; 1579 (1261, −1, 62) → 1428 | **no** | false |
| 2 | 1559 (−10, −1199, 1838) → 1551; 1562 (1385, 1615, 1837) → 1554; 1563 (−10, 1713, 1838) → 1552; 1564 (−1218, 1908, 1842) → 1550; 1565 (−1337, −55, 1842) → 1556; 1566 (1319, 604, 1838) → 1555; 1567 (1286, −1701, 1847) → 1553; 1568 (−1294, −1185, 1826) → 1549 | **no** | false |
| 3, roof | 1479 (−569, −328, 3094), 1493 (−572, 330, 3096), 1496 (0, 645, 3088), 1499 (554, 320, 3086), 1502 (555, −320, 3086), 1505 (0, −649, 3090): all six → **1529**, the one lamp in the middle | yes | true |

- **Only on the roof can a lit button go out.** On floors 1 and 2 the same override entries take OID 1483 out of the
  world (option 2) and nothing brings it back. So there each button is struck once and stays lit; 8 strikes always
  finish the floor. On the roof all six must be lit **at the same time**, while the boss's shots put them out.
  (Correction: the earlier text let the shots put out lamps on every floor.)
- **Striking** sets the button's machine (OID 1481, states 1484 off, 1482 on) to 1482: a clip of 40 frames, the
  look changing at frame 30. A button that is lit, or on its way, does not react. A shot that touches 1483 sets it
  to 1484: a clip of 30 frames, the look changing at once. If the goal changes during a clip, the clip is cut
  short, its end still counts, and the other clip follows (transition flag bit 1, scripts.md 9).
- **When the clip ends** the lamp's machine (OID 1532) gets the goal 1489 (on) or 1491 (off). Its clip is 30 frames
  at double speed (0.25 s); off is the same clip backward.
- **Counting.** Floors 1 and 2: the *lamp* counts, 0.2 s after its clip starts: +1 forward, −1 backward. So a strike
  counts after about 0.87 s. Roof (1179 true): the *button* counts, +1 at the end of its on clip (0.67 s after the
  strike), −1 at the end of its off clip (0.5 s after the shot); the shared lamp does not count. It follows the
  button that changed last, so it can go dark while others are still lit. A port that counts lamps instead of
  buttons can never finish the roof.
- Four further lamps have no button and never light: 1427 in the middle of the ground floor, and 1097, 1098 and
  1545 on floor 2.
- The count belongs to the present floor. When it reaches **8, 8 or 6** the script calls the method once and moves
  on to the next floor's count.
- Striking a lamp itself (class 33, OID 1530) only gives sparks: the script gives the hit back.
- The ground-floor lamps are taken out of the world 0.1 s after the introduction starts, and put back at the
  start of clip 1382, which comes just before the first fight.

**Each call** [X 0x18AC58]: removes one health (3 in all) and then, by stage:

| Call | State | Clip | Machine goal set when the stun ends |
|---:|---|---|---:|
| 1 | stunned (16) | 1094 | 1083 |
| 2 | stunned (16) | 1095 | 1085 |
| 3 | dying (11) | 1096 | none (1087 is listed, but a dying boss never leaves the state) |

The third call marks the world finished and saves the game. [X 0x18ABC8]

**The fight's machine** is OID 1079 [D]: 1080 waiting, 1081 introduction, **1082, 1084, 1086 the three fights**, 1083
and 1085 the moves to the next floor. The moves are scripted: hands off, letterbox, the boss placed on his path, then
the player's jump guide or walk to the next floor starts the next fight. The boss detects the player only during the
three fights, and never while the hands-off flag is set, the abandon flag is on, or he is stunned or dying. There is
no range. [X 0x18AAE0] The health bar shows only during the fights. [R]

**From floor to floor** [D]. The two lifts are OID 1406 for the player (0, −1827) and OID 1408 for the boss (0,
2237). Each has a machine with the states 1407 (rest), 1684 (open), 1465 (floor 2) and 1456 (roof); every step is a
clip of 120 frames. The player never has to climb or jump to a higher floor by himself:

1. At the first call of the method both lifts go to 1684, and the ground-floor object OID 1443 goes to 1764.
2. **1083 (or 1085)**: letterbox and hands-off. The boss is put at marker 1466 (1457) and walks to 1467 (1458). The
   player character is put at marker 1468 (1463), at rest.
3. When the boss's walk has ended: 0.5 s later his lift starts for 1465 (1456); 1.5 s later the player's guide 1464
   (1455) starts, which walks him onto his lift at marker 1571 (1558).
4. 0.5 s after the guide's end the player's lift starts for 1465 (1456). The clip carries him up.
5. To floor 2: at the end of the clip the pit volume 1557 (z 1180) is added, the letterbox ends, and 0.1 s later the
   machine goes to **1084**. To the roof: at the end of the clip the pit volume 1478 (z 2620) is added and guide 1404
   jumps him to one of the six perches (OID 1513, z 3147); **1086** begins at the *start* of that guide.

The pit volumes (damage kind 5) are there only after the lift has passed, so falling off a floor is a pit death
from then on. A new try after a loss uses warp 1399, which starts the first fight again; nothing in the scripts
resumes at a higher floor (warps 1540 and 1476, on floor 2 and the roof, are named by no script).

**Attacks** [R]: not before the time between attacks has passed, and not while the player is in a damage reaction
or dead. At 1086 always; at 1082 and 1084 only when a cylinder of radius 150 from him to the player is clear of
obstacles, tested to where the player is and, if blocked, to where the player will be in 0.25 s. The time between
attacks, set when a fight starts, goes with the blend b below: 0.4 + 0.6·b s in the first fight, 4.5 + 7.5·b s in
the third. [D]

**Options of class 12** (stream number, then the script number that scripts use):

| Stream | Script | Meaning |
|---:|---:|---|
| 1024 | 1057 | read only: the fight's running state machine. Scripts write its goal (script option 600) [X] [D] |
| 1025 | 1058 | a transform marker: while it is set, "return to patrol" (state 4) walks him to it. Scripts use it for the walks between floors; the null object clears it [X] [D] |
| 1026 | 1059 | the method above: no arguments, no result [X] |
| 1027 | 1060 | read only: the blend b, 0 to 1, from the difficulty help h (0 to 1, pickups-and-progress.md 3.4), read each time: in fights 1 and 2 clamp(1.3·h − 0.3, 0, 1); in fight 3 h² [X 0x18B460] |

### 8.3 Class 13, the boss of world 38

**Two kinds of hit** [X 0x1A9AE8]. While **hit clips** are set, a counted hit is **absorbed**: the absorbed-hit
counter goes up by one, one health is removed, a hit clip plays over whatever the boss is doing, and the hit goes
no further: no stun, no interruption. While they are not set, the hit follows section 7: a stun, or death when the
stun count is 0.

The world's script ties the two together [D]:

1. The counter is 0 at the start, and the script sets the hit clips 1737, 1738, 1739.
2. The player lands **10 absorbed hits**, each worth one health (one full phase).
3. At 10 the script clears the hit clips and makes the boss decide again with the exhausted clip OID 1743 (90 frames)
   as his attack. He repeats it, open to attack, until he is hit.
4. The next hit stuns him (state 16, clip OID 1786). As the clip starts the counter returns to 0, so step 1 applies
   again; at frame 35 the player is thrown out to 2400 units from the centre, taking 0.5 s, with hands off meanwhile.
5. The stun count is 4, so four stuns; the **fifth** time, the hit in step 4 kills him: world finished, game saved.

That is 5 × (10 + 1) = 55 hits. The bar holds 50, is already empty before the killing hit, and is not touched by the
hits of step 4.

**Which hit clip**: a sweep plays the second one when it is a backward sweep (either the running or the standing
one), otherwise the first; a smash plays the third; anything else the first. [X 0x1A9BB8 to 0x1A9C08]

**Detection** is one flag and the hands-off test, with no range. [R] It is off at load. Entering state 1 or 2 turns
it on. The script turns it off when the player arrives at the arena's warps (OID 1607, 1709) and when he enters the
close volume below: the boss then drops what he is doing, falls back through states 8, 0, 4 and 2, and so detects
again and starts afresh. [D]

**Attacks** [D] depend on two volumes round the arena: inside OID 1395 the boss fights at close range (attack
distance 0 to 650), outside OID 1394 he throws (0 to 10000).

- Thrown: clip 1735 or 1736, by where he stands: he has three places, −525, 0 and +525 units across the line from
  the arena's centre to the player. On an outer place the clip is the one that brings him back, in the middle
  either at random. Fire leaves the launcher OID 1783 at frame 40. With h the difficulty help, the flight speed is
  v = near + s·(far − near), where near = 1250 − 750·h, far = 2000 − 1000·h and s = clamp((d − 1000)/1500, 0, 1)
  for the distance d to the target; the flight lasts d/v and the shot explodes 1 s after that at the latest. It
  aims at the player's place, at the height of the ground there: 100 within 1000 units of the centre, then falling
  evenly to −240 at 2400 and beyond. At frame 45 he jumps one place across, landing 0.5 s later.
- Close: he takes a list of clips at random from the current set and plays them one attack at a time, then picks
  again. The sets by stun count left:

  | Left | Lists |
  |---:|---|
  | 4 (start) | (1732) |
  | 3 | (1744, 1732), (1732, 1744, 1732) |
  | 2 | (1745, 1732), (1745, 1745, 1732) |
  | 1 | (1745, 1732), (1745, 1745, 1744) |
  | 0 | (1744, 1732), (1745, 1744, 1732), (1745, 1732) |

**Options of class 13**:

| Stream | Script | Meaning |
|---:|---:|---|
| 1167 | 398 | absorbed-hit counter; scripts read it and write 0 [X] [D] |
| 1168 | 1165 | method, 3 arguments: the hit clips (normal, backward sweep, smash); null objects clear them [X] |
| 1169 | 1166 | the detection flag [X] |

Script numbers 1165 and 1166 mean something else on the rhythm sequences of world 29 (minigames.md 8.3): script
option numbers depend on the class.

### 8.4 Script options of all guards

Asked for by number; the script number is what scripts use, the stream number what records use.

| Script | Stream | Meaning |
|---:|---:|---|
| 404 | 678 | **coins dropped** at death. It is not a route: scripts write 0 just before they kill a guard themselves [D] |
| 406 | 680 | on: this death does not count for the adaptive difficulty |
| 706 | 652 | path zone; −1 for none |
| 707, 708 | 653, 654 | attack distance range, time range between attacks |
| 711 | 657 | method: clip to use for a state (state number, clip), from now on |
| 715 | 662 | method: death clip for a kind of attack |
| 716 | 663 | method: **force a state** (state number, clip or null object). The guard's own decisions stop until the script calls it with −1. Forcing 11 kills the guard [R] |
| 718 | 665 | stun count left |
| 736 | 686 | read only: the current state number |
| 755 | 850 (classes 10, 11), 1023 (12), 705 (9) | abandon: while on, the guard never detects the player |
| 886 | 845 | detection distance range (section 5.2); no effect on classes 11, 12 and 13 |

A guard's route is not an option: it is the patrol clip bound to it, whose root motion moves the guard (section 3,
state 1).

## 9. Constants in the executable

All in SCUS_971.98 (SHA-256 above); file offset = virtual address − 0xFF000. Check these values before use [D]:

| Virtual address | Contents |
|---|---|
| `0x00274620` | Attack-level sight test points, 4 × (x, y, z, pad): (0, 0, −80), (0, 0, 100), (0, −70, 40), (0, 70, 40) |
| `0x00274660` | Patrol-level sight test points: (0, 0, −20), (0, 0, 70), (0, −30, 30), (0, 30, 30) |
| `0x002746A0` | Flashlight aim point ahead of the guard: (1000, 0, 0) |
| `0x00274CC0` | Attack-angle distance scale as a quadratic (0, 0.005, 0) |
| `0x00274D08` | Give-up delay range (0, 4) |
| `0x00274D10` | Stop-patrol ("spot") delay range (0, 1.5) |
| `0x00274D18` | Lost-the-player delay range (0, 0.3) |
| `0x00274D20` | Search circle spacing 700 |
| `0x00274D28` | Search angle jitter (−0.2, 0.2) |
| `0x00274D30` | Search radius jitter (0.8, 1.2) |

Defaults marked [R] elsewhere (300, 2000, 1000 to 1500, 45° to 180°, 10°, 0 to 300, 0.2 to 0.5 s) were not found
as data and are probably immediate values in code.

## 10. Test vectors

- Placed counts per world, flashlight guards (class 9) [D]: world 4: 3, 7: 3, 10: 2, 13: 4, 14: 9, 15: 6, 17: 2,
  19: 3, 21: 7, 22: 6, 26: 5, 30: 11, 31: 5, 32: 4, 33: 5, 34: 7, 36: 1 (total 83).
- Proximity guards (class 10) [D]: world 3: 5, 4: 1, 5: 2, 6: 11, 7: 1, 8: 6, 10: 5, 12: 13, 13: 4, 14: 1, 15: 14,
  17: 2, 18: 8, 19: 5, 21: 13, 22: 1, 23: 17, 24: 14, 26: 4, 27: 7, 28: 1, 30: 7, 31: 1, 32: 7, 33: 6, 34: 13,
  35: 8, 36: 2, 40: 4, 42: 1, 43: 9 (total 193).
- World 4 "Prowling the Grounds", flashlight-guard template OID 1555 [D]: options 281 = 1, 659 = 2.0, 110 = 41,
  91 = 14, 703 = (state 6, target OID 1580), 701 = 1594 (its flash volume), 41 = 125, 42 = 300, 653 = (0, 10000),
  710 = 0.6, 684 = 0.5, 681 = 1565, 685 = 0.
- World 3 "A Stealthy Approach", proximity-guard template OID 1520 [D]: 845 = (1200, 1500), 684 = 0.3, 681 = 1525,
  41 = 200, 42 = 300; a second copy has 653 = (1700, 2000), 684 = 0.4.
- World 14 "Boneyard Casino" guard groups [D]: OID 1578 lists guards 2178, 2177, 2176, 2174; OID 1579 lists 2056,
  2052.

## 11. Open questions

- Chase and patrol speeds come from animations; per-animation speeds belong to animation.md and player-moves.md.
- The meaning of options 41, 42 (shadow radius and depth), 91 and 110 (what the player's attacks may do to the
  object) is for options-by-class.md.
- Whether a guard alone in its group ever triggers alarms without option 291 (unused on the disc [D]); scripts may
  link them.
- (Settled: option 661's damage kinds, section 6.2; the throw constants are [R].)
- All [R] rules need checking against play, especially the detection ranges and the hidden rules.
