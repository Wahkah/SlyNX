---
id: sly1-player-moves
title: Sly 1 player character moves
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      SCUS-97198 (USA) disc image sha256 b7d46b478efd1455f2142c00a0c81c3cf900bf46a72d0808e6d8bc477d25f49a, all 46
      worlds; executable SCUS_971.98 sha256 d4ba3ce30047ffb2a825ef13d37a48c4df63aa57977157a194f66bd0b859796c
    used_for: >-
      move speeds computed from the root-motion channels of the player's animation segments (Paris), foot-plant
      markers, segment durations, the player's own options
  - kind: observation
    what: the game as played
    used_for: the list of moves and their controls
  - kind: reference-project
    what: >-
      ProjectCane @ f77825d6 (2026-10-22), Sly1-Release, files jt, jt.h, jump, jump.h, step, steprun, stephide,
      steppipe, steppower, mine, decoy, bomb, stepguard, stepzap, stepcane, blend, act
    used_for: >-
      jump rules and constants, gravity ratio, timers, input mapping, the lookup-list roles, damage selection, the
      marker interval used for the run speed, what raises and tests the hands-off count; values with an executable
      address there were read as stated and re-read from the executable; values without one are [R] until located in
      the executable
date: 2026-12-23
---

# Player character moves

Tags: [D] disc data (including root-motion speeds measured from the animation data), [X] a constant read from the
executable at the given virtual address (file offset = address − 0x100000 + 0x1000; the port checks the
executable's SHA-256 in disc.md before reading and refuses on a mismatch; every [X] value here was read from the
USA executable), [O] observable, [R] reference behaviour, [I] inferred.
Units: game units (about 1 cm), seconds. Animation OIDs refer to the player's lookup list (animation.md 7).

## 1. Physical parameters

| Parameter | Value | Tag |
|---|---|---|
| gravity | −1750 units/s² × ratio 1.3 = **−2275 units/s²** | [R] |
| terminal fall | below −750·√1.3 = −855.1 units/s an extra 5·(−855.1 − v_z) per second is added to gravity, so the fall settles at **−1310.1 units/s** (physics.md 2) | [X] 0x263E78, 0x263E7C |
| air-steer speed | 455 units/s × √1.3 = 518.8 units/s | [X] 0x262E14 |
| air-steer factor after a jump from water | 0.7 | [X] 0x262E18 |
| air-steer factor after an edge jump | 0.6 | [X] 0x262E1C |
| hook catch radius | 15 units | [R] |
| charm flash duration after a hit | 2 s | [R] |

## 1.1 Where the origin is

The player's origin is not at his feet. His standing collision shape (OID 100, a child solid) reaches 55 units below
the origin [D]; the walking leg's base point is 35 units (option 709 default) below that (physics.md 5.1), so when
standing on the ground the origin is **90 units above the ground contact point** [D for 55, R for the rule that
the shape is used at the origin, without the child's own 15-unit placement]. Specs that give heights relative to
the player (jump height, ledge hang, camera focus) mean this origin.

## 1.2 Stick input [X]

The routine at `0x0016E738` (pad set-up at `0x0016E630`) turns each analog stick into a direction and a deflection:

1. **Bytes to axes.** Each stick gives two bytes, b_x and b_y (0 to 255). x = 2·b_x / 255 − 1 and
   y = 1 − 2·b_y / 255, so up is positive y.
2. **Waking up.** A stick reads (0, 0) until it is first seen in use: its bytes change from one frame to the next,
   or either byte leaves the window 96 … 160. From then on it is read every frame. The flag is kept per stick.
3. **Self-calibrating range.** The routine keeps, per stick, a range [lo, hi] for each of four directions d:
   (1, 0), (0, 1), (0.7, 0.7) and (0.7, −0.7) (the table at `0x00262A30`). The ranges start at **[−0.75, 0.75]** when
   the pad is (re)connected (`0x0016E6C8`). Each frame, for each direction:
   - p = x·d.x + y·d.y;
   - if p ≥ 0, hi = max(hi, p), else lo = min(lo, p);
   - r = p / hi (or p / lo when p < 0).

   The raw deflection is e = the largest r of the four (0 when none is positive).
4. **Dead zone and response.** u = clamp(2·(e − 0.35), 0, 1): **no response below 35 % of the calibrated range**,
   linear above it, and **full deflection from 85 %**. With the starting range this is 0.2625 to 0.6375 of the raw
   axis.
5. **Output.** The deflection is u. The direction is (x, y) normalised and scaled by u: (u·x / |v|, u·y / |v|)
   with |v| = √(x² + y²). It is (0, 0) when |v| ≤ 0.0001 (`0x38D1B717`).

So the left stick's deflection used by the running rules (section 2, "u") is this u. The menus' thresholds (0.8,
0.25; [ui-and-menus.md](ui-and-menus.md) 7) apply to the same value.

## 2. Running

- The stick's direction sets the facing target; its deflection u (0 to 1) blends two locomotion segments: the
  slow one (OID 130) with weight 1 − u and the fast one (OID 131) with weight u. [R]
- Each segment's speed is its root-motion displacement divided by its duration. Measured on the disc (Paris): [D]

| Segment | Duration | Forward displacement | Speed |
|---|---:|---:|---:|
| OID 130 (slow) | 180 frames | 114.8 units | **38.3 units/s** |
| OID 131 (fast) | 32 frames | 340.5 units | **638.4 units/s** |

- Foot markers (label events, animation.md 5.3): left foot plant 286 and lift 287, right foot plant 288 and lift
  289. Segment 130: 288 at frame 0, 287 at 41, 286 at 90, 289 at 131. Segment 131: 288 at 8, 289 at 14, 286 at 23,
  287 at 30. [D]
- **Target speed at mid deflection.** Each segment has, per foot, two marker intervals: from the plant to the lift
  and from the lift to the next plant (wrapping round the segment's end). The intervals that set the run speed
  are the **left foot's plant-to-lift** intervals: 286 → 287, which is **131 frames** in segment 130
  (90 → 180 → 41) and **7 frames** in segment 131 (23 → 30). [D] The blended animation's interval is the
  weighted sum of the members' intervals, and the character's target speed is [R]

  v(u) = ((1 − u)·131·v₁₃₀ + u·7·v₁₃₁) / ((1 − u)·131 + u·7).

  | u | 0 | 0.25 | 0.5 | 0.75 | 0.9 | 1 |
  |---|---:|---:|---:|---:|---:|---:|
  | v(u), units/s | 38.3 | 48.8 | **68.7** | 121.2 | 233.2 | 638.4 |

  The other readings give other curves: the lift-to-plant intervals (49 and 25 frames) give 241 at u = 0.5 and
  whole cycles (180 and 32 frames) give 128.9. Those are not what sets the speed; the spec's ~69 stands. The body
  moves at this target speed (section 5.1 of physics.md: it is the velocity the ground contact imparts), while the
  blended animation plays at its own rate, so the feet may slide at mid deflection; that is the game's behaviour,
  not a port error. The curve is strongly non-linear; a check against the running game is still welcome.
- The same blend and marker rule, with the same two segment pictures (OIDs 190 and 191 carry identical root motion
  and markers), drives running along a rail. [D] [R]
- Sneaking caps the deflection at 0.5 [X 0x274E58], only in the fourth hiding mode of section 5.5. *Correction:* it was
  said here to hold while flattened too, and "in shadow". Sidestepping along a wall has its own speed (5.3), and no
  rule asks whether he stands in shadow.
- Turning: the speed is multiplied by clamp(1 − |Δθ|, 0, 1), Δθ (radians) between the facing and the stick's
  heading (physics.md 5.1). [X 0x274B30] [R]
- **Turn rate** [X] [R]: the facing turns toward the target heading by four-value smoothing (physics.md 4.3) of the
  heading error, giving a target turning speed; the angular acceleration needed to reach it within the frame is
  applied. Standing (and in every state other than running): (40 rad/s, 0, 0.25 s, 200 rad/s²) [X 0x263740].
  Running: the four values are interpolated toward (15, 0, 0.25, 100) [X 0x263750] by
  w = clamp(−0.2 + 0.002·speed, 0, 1) [X (−0.2, 0.002, 0) at 0x263760] (all "running" values from 600 units/s), and
  the fast and slow speeds are multiplied by clamp(0.2 + 0.8·u², 0, 1) [X (0.2, 0, 0.8) at 0x263770], u the stick
  deflection. Separately the body is kept upright (its up axis eased to vertical) with (10, 0, 0.5, 50)
  [X 0x263730]. Example: standing, a 90° turn asked from rest: the smoothing asks √(2·160·π/2) = 22.4 rad/s, the
  200 rad/s² limit allows 3.33 rad/s after the first 1/60 s; the turn takes about 0.18 s.

## 3. Jumping

| Jump | Initial upward speed | Tag |
|---|---|---|
| from the ground (standing or running) | enough for the origin to rise to **245 units** above the ground contact point: v = √(2 × 2275 × (245 − h)), h the height of the character's origin above that point at take-off. Standing, h = 90 (section 1.1): **839.8 units/s**, a rise of 155 units | [X] 0x263E84 (height) [R] [D for h] |
| from a swing, a pipe or a hook | 700·√1.3 = 798.1 units/s | [X] 0x263E80 |
| out of water | 900·√1.3 = 1026.2 units/s | [X] 0x263E88 |
| from a ledge | 800·√1.3 = 912.2 units/s | [X] 0x263E8C |
| toward a perch point or target | max(v_z, min(682 + 0.5·v_z, 682)) | [X] coefficients (682, 0.5, 0) at 0x264050, limits (−∞, 682) at 0x264060 |
| **boosted (second press)** | max(v_z, min(682 + v_z, 682)): rising slower than 682, the speed becomes 682; falling, 682 is added to it | [X] coefficients (682, 1, 0) at 0x264070, limits (−∞, 682) at 0x264080 |

In every case the jump never reduces an upward speed the player already has: the upward speed becomes the larger of
the two, they are not added.

**Horizontal speed at take-off is set, not carried over** [X 0x176878 to 0x1769A4]: it becomes the stick direction
times (stick deflection × 518.8 units/s), with 518.8 × 0.7 for a jump out of water and × 0.6 for a ledge jump. A
ledge jump with no stick gets 100 units/s along the facing. With no stick a jump from the ground goes straight up.
(Correction: the earlier text said the horizontal speed carries over.)

**Jumping off a moving platform** therefore does **not** keep the platform's horizontal speed: standing on a
platform that moves at 300 units/s and jumping with no stick, the player rises straight up in the world and the
platform moves on under him. A platform that rises or falls adds nothing either, unless it rises faster than the
jump itself. In the air nothing refers to the platform: the stick asks for a speed in the world, not relative to
it. Walking or falling off without a jump is different: no speed is set, so the player keeps what he has and is
then steered by the rules below. [I for the last sentence]

**Second press of the jump button** = the boosted jump. [R] It is accepted:

- while in the air in the ordinary jump states (rising or falling; not during a smash, a dive or an aimed
  jump onto a target);
- **once per jump** (a second boost needs a new jump from the ground, a ledge, a pipe or similar);
- only if the ground is not about to be reached: a test point at the base point (physics.md 5.1), moved by
  v·0.1 + ½·g·0.1², must not hit anything (so a press in the last ~0.1 s before landing does nothing);
- at any time after take-off: no minimum delay. The boost plays segment 145.

**The 0.07 s and 0.30 s timers are not about the jump button.** [X 0x263E70, 0x263E74] [R] They watch the **stick**
right after a jump starts and decide how air steering behaves (the "coast" mode below):

- if the stick does not reach full deflection within 0.07 s of the jump, the jump is **short-steered**;
- if it reaches full deflection but leaves it again less than 0.30 s later, the jump is short-steered too;
- releasing the jump button before the end of take-off (0.15 s, [X 0x263E50]) also makes it short-steered;
- jumps from rails, ledges with no stick and some others are short-steered from the start.

The earlier wording ("the second press is recognised from 0.07 s and fully from 0.30 s") was a misreading.

**Air steering.** [R] [X for the rates] Let s be the current horizontal speed, along direction ĥ. The stick gives a
wish vector w of length u × 518.8 units/s (section 1; × 0.7 after a jump out of water, × 0.6 after a ledge jump
with no stick). The coast target c is:

- w itself during take-off and in a short-steered jump;
- otherwise (momentum is kept): if w's part along ĥ is at least s, then w; if it is above −0.25·s, then s·ĥ plus w's
  sideways part; else w.

Expressed along ĥ (forward) and across it (side), the horizontal acceleration per second is
rate_f × (c_forward − s) forward and rate_side × c_side sideways, with

| Phase | rate_f when speeding up (s ≤ c_forward) | rate_f when slowing | rate_side |
|---|---:|---:|---:|
| take-off (first 0.15 s) | 60 | 20 | 10 |
| rest of the jump | 2.5 | 3.5 | 2.5 |

The six rates are stored at 0x263E58 to 0x263E6C (2.5, 3.5, 2.5, 60, 20, 10) [X; the assignment of each word to a
row is from the reference]. Vertical: gravity plus the terminal-fall term (physics.md 2).

- While the horizontal speed exceeds 300 units/s the facing target follows the direction of motion [X 0x263E54].
  A target jump's path is searched up to 10000 units [X 0x264048].
- A smash or dive needs at least 0.35 s in the air [X 0x264040, 0x264044].
- Ledge grab check: within 60 units horizontally and 70 units vertically of an edge. [R]

## 4. Climbing, rails, hanging

- **Ledges**: a grabbed ledge holds the player still; there is **no shimmy** in Sly 1. The player is pulled to a
  hang position 37 units out from the edge (away from the wall) and 25 units below it [X (37, 0, 25) at 0x2636F0]
  [R], easing in with smoothing (1000, 0, 0.25); the only way off is the jump button, which does the ledge jump
  (section 3). Segment 139 is the hang. [R] The offset is measured from the player's **origin**, not his feet: the
  origin sits 25 units below the edge, which puts the feet about 115 units below it (section 1.1).
- **Pipes**: the climbing speed is not stored; it comes from the animation. Each of the two climb segments (OIDs
  155, slow, and 156, fast) has no root motion [D]; the game takes the vertical velocity of the **right foot**
  relative to the character at the segment's start (time 0) as that segment's climb speed (the foot pushes down,
  the body climbs). With stick deflection u: speed = (1 − u)·s₁₅₅ + u·s₁₅₆, and the two segments are re-blended
  so the animation matches the speed. Near the pipe's ends the speed is limited by a smoothing (|s₁₅₆|, 0, 0.2)
  toward the limits: hands stop 35 units from a pipe's end, feet 100 units [X 0x274F00, 0x274F04]; reversing
  needs a stick change of 0.5 [X 0x274F08]; pipes are probed 50 units around [X 0x274F14]. [R]
  Measured on the disc [D]: the right foot (OID 58, the foot's "ball" object, a direct child of the player) moves
  at **−66.0 units/s** along the player's z at the start of segment 155 and **−365.3 units/s** at the start of 156
  (same in every world checked), so the climb speeds are **66.0 and 365.3 units/s**: speed = 66.0 + 299.3·u.
- **Rails**: running along a rail uses the run blend of section 2 (OIDs 190 to 195: slow, fast and their up/down
  slope variants), so the speeds are those of section 2; a rail may also set its own maximum speed. Reversing
  direction needs a stick direction below −0.2 against the rail [X 0x263990]; the balance segments 283 to 285
  (stationary) are blended by the balance state. [R]
- **Hooks (swinging)**: the swing segments 343, 344, 345 (40 frames each; forward, neutral, backward) are blended
  by the pendulum's phase; the swing jump is in section 3. [D] [R]
- **Perch points and jump guides**: a jump near a perch point is aimed at it (section 3) with drive mode 4 of
  physics.md 4.4 (a timed curve that lands exactly on the point). [O] [R]
- **On a perch** the player is in the hiding state (6), kind 5; a rope or rail is kind 4 of the same state. [X] [R]
  - **His feet are on the point**, not his origin: his base point is held there, so the origin is 90 above it. The jump
    itself aims his origin 75 above the point. [R] In world 20 the perches at z 3109 put his origin at 3199, well above
    the pit's edge at 3118.
  - **He can swing the cane** (Square) there, and on a rope: the standing sweeps, as on the ground. In the other hiding
    kinds (flatten, duck, barrel) he cannot, nor in the air, on hooks and pipes. [X 0x1C6928] World 20's roof buttons
    are struck this way. A Square press is remembered for 0.35 s, so one made just before landing still swings. [X]
  - He stands still and turns with the stick. Letting go of Circle does not end it; Cross jumps off. If the perch leaves
    the world he falls. [R]

## 5. Wall and hiding moves

| Move | Segments | Measured speed (Paris) [D] |
|---|---|---|
| flatten against a wall, sidestep | 159 to 164 (80 frames each) | 120 units/s (two of them) and 135 units/s (four) |
| flatten, stand and peek | 165 to 169 | stationary |
| duck walk | 170 to 177 | stationary root (moved by the blend) |
| barrel walk | 181 (38 frames), 182 (18 frames) | 72.6 and 416.7 units/s |

Entering or leaving a flattened pose smooths over 0.3 s [X 0x274E48]; the minimum sidestep speed while flattened is
25 units/s [X 0x274E4C].

Sections 5.1 to 5.6 were added on 2026-12-23. Values with [X] were read in the executable (choosing: 0x1CDFB8; the
place on a curve: 0x169E20, 0x169FC0; on a point: 0x16A320; at a basket: 0x16A910; moving: 0x1CFFD0).

### 5.1 What makes him hide: the choice on the ground

- **Button** [R]: Circle, **held**. It is asked every frame while he stands, runs or sidesteps, so he may walk up to a
  wall with Circle already down. Before hiding come, in this order: a jump, a fall, the rush.
- **What is compared** [X]: his world position (his **origin**, not his feet) with every object that is in the world:

| Object | Measure | Taken when |
|---|---|---|
| hiding curve (111) | distance **in space** to the nearest point of the curve | below the best so far |
| hiding point (127) | \|distance in space to the point − option 626\| | the same |
| hiding basket (58) | \|distance to its origin − its own radius (option 640, default 50)\| | the same |
| hook, and pipe (nearest point of its curve) | distance − 250 | below 0 **and** below the best so far |
| vault | distance below 250, all clues collected, vault not yet opened | always, before all others |

- The best so far starts at **150** [X 0x274E00]. So a curve, point or basket is taken from less than 150 away, a hook
  or pipe from less than 250. A hook or pipe within reach practically always wins over a hiding place, since its value is
  negative. **Neither his facing nor the stick is asked, and no line of sight.**
- Option **638** isn't asked here. It only counts when he aims at the curve **from the air** (5.6).
- A script-driven move can name one object. Then only that one is looked at, at any distance. [R]
- A basket taken from the ground is **ducked behind from outside**, not climbed into: he gets in only by jumping on it
  ([interactables.md](interactables.md) 7). [X]

### 5.2 Where he stands

The curve has a direction (its points in order). **He stands on its right-hand side**, seen from above, looking along it. [X]

| | Flat (633 or 627 = 0) | Ducked (1) |
|---|---|---|
| distance from the curve | 20 | 70 |
| distance from a point (127) | option 626 + 20 | option 626 + 70 |
| distance from a basket | – | its radius + 70 |
| facing | **away** from the curve or point: his back is to the wall | **toward** it: he looks at his cover |

- Round a point or basket he takes the place on the circle at the angle where he is now.
- On a curve it is the nearest point, but never less than **30** units from either end of an open curve. A closed
  curve has no such limit.
- Only the **horizontal** position is pulled to that place. His height stays that of the floor under him.
- He is pulled there with a smoothing time of 0.3 s and at most at the speed of 5.3, and turns to the facing meanwhile.
  Until he is within 0.25 rad of it he is in the turning state. [X 0x274E54]

### 5.3 Moving along it

- **Speed** [R]: the speed of one segment of the set times the rate at which the set is played while he sidesteps. Flat: the root speed of
  segment **163** × **2.0**. Ducked: segment **172** × **1.75**; these segments have no root motion, and the speed is that of the
  left foot at the start of the segment, relative to the body.
- **Stick**: the cosine of the angle between the stick's heading on the ground (camera already taken into account) and
  the direction of the curve, × **1.5**, limited to ±1, then × the stick's deflection. Below **0.2** it is 0. The result ×
  the speed is the wish: positive along the curve, negative back. Round a point or basket "along" is anticlockwise from above. So pushing
  straight at or away from the wall doesn't move him. [X 0x274E50]
- What the pull of 5.2 already uses of the speed isn't left for the wish: together they never exceed the speed. [X]
- **Ends** of an open curve: he slows down with the same smoothing and stops 30 units before the end. **Corners** need no rule: the place and
  the facing are taken from the nearest point anew each frame, so he follows them, and round a sharp one he turns. [X]
- Below **25** units/s he stands still. [X 0x274E4C]

### 5.4 Looking round an end, leaving, and being hidden

- **Looking round** [X]: he has come to rest at an end (his speed is below 25), and the stick still asks for more than 25 beyond it, and
  option 636 has the bit of that end: 1 start, 2 end. Then he plays the look. Flat: segments for the right at the start and for
  the left at the end; ducked: the other way round. There is none on points and baskets. It lasts as long as the stick is held.
- **He stays hidden while he looks, and while he moves**: the rule of [guards.md](guards.md) 4.3 asks only for the
  way of hiding and his facing.
- **Leaving** [R]: letting go of Circle, at once. He stands where he is. **Cross doesn't jump** from a wall or cover; but a press
  is remembered for 0.1 s, so Cross just before letting go of Circle jumps. He also leaves by falling, when for
  more than 0.1 s there is no ground within 60 units under his feet, and by being hurt. Square does nothing.
- The camera treats it as its own case: its home direction is his facing, or option 634/635's tunnel holds.

### 5.5 With nothing near: the fourth way of hiding

- With nothing in reach, Circle does **nothing** unless reward bit **0x2000 or 0x10000** is owned (pickups-and-progress.md 4.3). [X 0x1CE51C]
- With one of them he crouches on the spot (the ducked standing pose), at 35 % opacity (reached in 0.5 s), and counts as **hidden from every side**, until Circle is let go.
- Only with bit **0x2000** can he also move, with the run's blend and the deflection × 0.5. Without it he can't move. [X 0x1D0574]
- That is the only place "in shadow" could have come from: there is no test of light or shade anywhere in it. [X]

### 5.6 From the air

- Circle must be newly **pressed** in the air. He then picks a landing among hooks, pipes, spires, rails, points and
  curves: the lowest cost wins. The cost is the flight time × the mean of the horizontal speeds needed at its start and at its end
  [X 0x1CE590]; 2,500 or more is out of reach. For curves and points it is taken × 1.25. Then are added: 500 for a curve or a
  point, 1,250 for a pipe, −250 for a spire, 0 for a rail, and 1,000 for the object he has just jumped from. [X 0x274E10 to 0x274E3C] [R]
  A way that something blocks is left out. With nothing found only sound 126 plays.
- Here option **638** (curve) and **631** (point) count: the thing is left out if his origin is **more than that far above** the
  nearest point of it. Without the option there is no limit. [R]
- He flies to the place of 5.2, 75 units above it, and is then in the hiding state. Baskets aren't among these targets. [R]

## 6. Attacks and buttons

Buttons (PS2 names) [R] [O]: Cross jumps, Square attacks, Circle is the context button (hide, grab, flatten),
**Triangle uses the selected power-up**.

| Attack | Input | Segment | Motion |
|---|---|---|---|
| sweep forward/back, moving | Square on the ground | 243, 245, 247, 249 (40 frames) | in place [D] |
| sweep, standing | Square, standing | 251 to 257 (40 frames), returns 259, 260 | in place [D] |
| **rush** | Triangle on the ground, when the selected power-up is the dive power-up and reward bit 0x0002 is held | 261 (60 frames) | 550 units forward in 1 s (550 units/s) [D] |
| **smash** | Square in the air, after 0.35 s | 263 (40 frames) | no speed of its own: the player keeps falling with gravity and the terminal term; the move only turns him toward the nearest target [R] |
| **dive** | Triangle in the air with the dive power-up selected and reward bit 0x0010, after 0.35 s | 440 (120 frames) | see below |

So the rush has no button of its own: it is the ground form of the dive power-up, and the dive is its air form
(together the reward mask 0x0012 of section 8.1). [R]

**Dive** [D] [R]: labels in segment 440: 442 and 312/316 at frame 20, 443 and 317 at frame 100. Gravity is cancelled
from the start until label 443 (frame 100); the horizontal velocity, and the vertical velocity until label 442, are
pulled toward zero at a rate of 10 per second; between frames 20 and 100 the segment's root motion becomes the
character's velocity (labels 312/317, animation.md 7): the root drops 2075 units in 80 frames, **1556.3 units/s
straight down**. After frame 100 ordinary gravity resumes. So the dive is a 0.33 s hover followed by a 1556 units/s
plunge.

**Reach** [D] [R]. Hits are made by small solid "effect" objects under the player, enabled during the attack:
their contacts with targets do the damage (physics.md 3.2). Their shapes, in their own space (each is a child of
the player or of one of his bones, placed at the position shown):

| Attack | Effect object (OID) | Placed at | Shape extent (x; y; z) |
|---|---|---|---|
| sweep | 126 | (0, 0, −55.4) | −83.9 to 28.8; −201.2 to −27.6; −60 to 40 |
| smash | 127 | (4.8, 0, 29.8) | ±50; ±50; −1.4 to 148.6 |
| rush | 128 | (75.8, 0, 18.6) | ±25; ±87.5; ±87.5 |
| dive | 441 | (−6.9, 0, −40.0) | ±54.9; ±53.6; ±42.1 |

(The sweep's shape follows the cane bone through the swing.) **Aiming**: when an attack starts, the player turns
toward the best attack target (target markers, default radius 25): the one closest to the attack's natural hit
point, (175, 0, 0) for the sweep, (250, 0, 125) for the rush, (125, 0, 0) for the smash in the player's frame,
with both points predicted 0.15 s (sweep) or 0.25 s ahead, within 300 units (550 for a character, which gets a
250-unit bonus), and within ±1.6 rad of the heading for a moving sweep, ±1 rad for the rush, any direction for a
standing sweep or a smash. [R] [X 0x274BD0 to 0x274C08 for the values]

More on aiming (added 2026-12-23) [R]:

- **The smallest distance wins, not the smallest angle.** The angle is only a limit. The distance is that from the predicted
  hit point to the line between the target's present and its predicted place. The target's radius (option 617) plays **no part**
  in the choice.
- **Which target answers which attack**, option 616, one bit each: **2** sweep, **4** smash and dive, **8** rush and rolling
  ball, **16** bombs, shots and explosions. Bit 1 marks what the cane hooks on to. The default is 30: all four.
- **Turning**: standing sweep, rush and smash set the wanted heading straight at the target's predicted place, by the whole
  angle, and he gets there at his ordinary turn rate. A **moving** sweep doesn't turn him. **No attack moves him toward
  the target**: a rush only goes where he then looks.
- **Height**: the sweep is a blend of a low and a high swing: share of the high one = (height of the target above his
  origin + 50) ÷ 110, limited to 0 to 1; without a target 1.
- **Option 617 counts when it hits**: with 618 = 1 the target is a ball of that radius, and is hit when it touches the
  attack's effect object. Without 618 only the contact of solid shapes counts. Bombs and shots test that ball too.

- After a smash, the contact window lasts 0.25 s. [X 0x26399C]
- A dive landing affects objects within 300 units and knocks coins loose within 500 units. [R]

## 7. Damage and death

Hazards and attacks pass a damage kind (interactables.md 5, alarms-sensors.md). The reaction and the segment
played, by kind and by whether a charm is left [R], with the segments' root motion [D]:

| Kind | With a charm | Without a charm |
|---|---|---|
| 0 blunt (hits) | 233, then 226 while the charm is used | 233, then death |
| 1 electric | 227, then the charm is used | 227, then death |
| 2 fire | 228, then the charm is used | 228, then death |
| 3 water | **229**, the charm is used | **235** (sinks: the root drops 337 units over 302 frames) |
| 4 crush | 230, the charm is used | **238** |
| 5 pit | **231**, the charm is used | **237** (falls: the root drops 1920 units over 229 frames) |
| 6 thrown | 233, then 232 (169 frames), then the charm is used | 233, 232, then death |

"Death" (after kinds 0, 1, 2, 6) is segment **236**, or **234** when the player is moving backward faster than 250
units/s relative to his facing; in that case he is turned toward facing away from his motion by a fraction
clamp(−1 + 0.004·speed, 0, 1) of the angle (0 at 250 units/s, all of it at 500) [X (−1, 0.004, 0) at 0x2639A0].
(The earlier description of this rule as "death in water" was wrong.) A death that happens while jumping at a
pipe, rail, perch, hook or hand-hold, with a charm left, uses the charm and lands on the target instead. Every
hit with a charm left uses one charm and flashes the player for 2 s.

**Crush velocity**: on any crush hit (with or without a charm) the player's velocity is set to **(0, 0, −1000)**
units/s, straight down (world axes), replacing his velocity [X 0x275040] [R]. There is no sideways knock-back.

**When a hit is ignored** [X 0x1D54E0, called first by the damage routine 0x1D4D08]: an ignored hit does nothing at
all: no reaction, no charm, no flash. There is no repeat timer.

- **Blunt, electric, fire, crush, thrown** (0, 1, 2, 4, 6): ignored while the player is already in a damage reaction,
  in a scripted (puppet) state, flashing after a charm hit (2 s), or while the hands-off count is above 0.
- **Water and pits** (3, 5): flashing does not stop them. They are ignored while the player is on a hook, a pipe or a
  ledge, in an aimed jump, already in a water or pit reaction, or in a puppet state; and, in every state not named
  here, while the hands-off count is above 0. While hidden they are ignored, except in the casual and reach hiding
  kinds, where they always count. In a damage reaction other than those of water and pits they always count, too.
  (Correction: the earlier text left hands-off out for these two kinds.)

**Hands-off** is a count in the world, not a flag: each user adds one and takes its own away, and it is on while the
count is above 0. [X 0x1DDA20, 0x1DDA50, 0x1DDA80] While on, the player's buttons are dead as well, most enemies do
not detect him, and crushers do not hurt him. [R] Only these raise it [X: the seven callers of 0x1DDA20]:

| Raised by | For how long |
|---|---|
| a jump guide (class 143) whose option 1130 is on, the default | from its start to its end (scripts.md 13) |
| a dialogue of the "confront" kind | while it plays |
| an animation clip with option 180, or between its events 14 and 15 | while it runs |
| script methods 663 (on) and 664 (off) of the world | until the script calls the other one |
| a level exit | from when the player leaves, to the end of the world |
| the attract screen | while it shows |
| the player's own pipe script state ("puppet on a pipe") [R] | while it lasts |

**So, can the player be hurt in a jump guide or a cutscene?**

- **In a jump guide: no**, by any kind of damage, in all 60 guides on the disc but 16. Those 16 are all in world 43
  (A Temporary Truce) and set option 1130 to 0: there the guided character can be hurt as usual. [D]
- **In a cutscene: only if nothing above is running.** A confront dialogue protects him; the other dialogue kinds
  (binocular calls, instructions) do **not**, and neither does the letterbox (353, 354) by itself.
- **Protection ends with its cause.** In the fight of world 38 only these protect him: the entry guides (OID 1608,
  1710), the dialogue after them, and 0.5 s each time he is thrown back (guards.md 8.3); for the rest of the fight he
  can be hurt, apart from the 2 s of flashing after a hit. A port whose player never dies there is holding the
  count above 0 after the guide or dialogue has ended.

## 8. Power-ups

**Choosing** [X 0x1D29C8 to 0x1D3000]: **L2** goes to the previous and **R2** to the next power-up owned, in this
order, with wrap: dive, ball, slow motion, mine, speed-up, decoy, stun (list at `0x274F38`, names at `0x274F58`).
Its name shows for 3 s as a note (scale 0.6), 8 s when none was selected before. It cannot be changed while a
power-up is in use (slow motion on, rolling, a rush or dive, a decoy, stun or mine being placed) or while the
binocucom is open. The choice is saved.

| Power-up | Bits | How it is used and what it does [X] |
|---|---|---|
| dive | 0x0002, 0x0010 | the rush (0x0002) and the dive in the air (0x0010), section 6 |
| ball | 0x0004, 0x0400 | while Triangle is held; below |
| slow motion | 0x0008, 0x1000 | game time × 0.25 (`0x274F88`). With 0x0008: Triangle in the air, until landing. With 0x1000 also on the ground, while Triangle is held |
| mine | 0x0040 | on the ground: Triangle places it (class 63), Triangle again sets it off; it fades in 0.5 s when another power-up is chosen |
| speed-up | 0x0080 | game time × 1.5 (`0x274F84`) while Triangle is held; eases back to 1 afterwards |
| decoy | 0x0200 | on the ground: places the decoy (class 76). It goes when it has taken its number of hits, when the player is more than 2,000 units away, or when another power-up is chosen; sound 103 |
| stun | 0x8000 | the animations of all guards stop; they go on after 3 s |

Slow motion and speed-up are off while a dialogue plays in the overlay. Player animations: segments 339 to 342
(8.2). [D]

**More on the power-ups** (added 2026-12-23) [R unless marked]. Mine, decoy, stun and rush start only while he
stands or runs on the ground. Each clip runs to its end before he moves again; Cross doesn't break it off.

- **Rush**: clip 261, 60 frames: **550 units in 1 s**, at the speed of the clip's root [D]. It ends with the clip,
  and he stands. There is no waiting time: Triangle can start the next one at once.
- **Mine**: one object, a child of the player, **OID 402 in all 41 levels** [D]; so there is **never more than
  one**. It is only added to the level and taken out again.
  - *Placing*: clip 341 (130 frames), the mine is out at frame **58** [D]. *Setting off*: clip 342 (90 frames), the
    blast at frame **50** [D]; he turns toward the mine first. The distance to the mine does not matter.
  - *Correction:* it does **not** drift toward targets. It runs in its own forward direction at up to **50**
    units/s while it spins at **10** radians/s and stays upright, so it wanders in a small circle (radius about 5).
    Both build up in the first 0.25 s, and end for good at its first contact, or in water. [X: values at
    `0x00275188` to `0x002751C0`]
  - *Blast*: option 714 = 1 [D], so contact never sets it off, nor does another bomb's blast. Nothing else is set,
    so the bomb's own defaults hold: radius **200**, for the player as well [X `0x0013B4D8`]; push up to 800
    units/s for solids under mass 5,000; attack bit **16** (bombs); blunt damage to player characters, him
    included. The strength is one hit: what a hit does is for the target to say.
- **Decoy**: a child of the player, **OID 337 in all 41 levels** [D]; one at most. Placing a second one destroys
  the first. Clip 339 (120 frames), with script steps at frames 40 and 85 [D].
  - *Hits*: the number is option 1176; no decoy on the disc has it, so **the first hit destroys it** [D]. A harmful
    contact, a blow, or water counts as a hit. His own attack destroys it too.
  - *Guards*: only guards whose enemy is the player, and only while their group isn't attacking. The guard tests
    the decoy with **its ordinary senses** ([guards.md](guards.md)): there is no distance of its own. If he notices
    it, it becomes his enemy, and that of **every guard of his group**. They attack it instead of the player until
    it is gone or the attack is over.
- **Stun**: clip 340 (88 frames); it takes effect at frame **43** [D], when a lightning flash (class 145, a child
  of his) lights up too. Neither the code nor the clip's script plays a sound.
  - All guards of the level are stopped, at any distance (256 at most): their clip stands still, and they neither
    decide nor turn to look. That includes the kinds built on the ordinary guard, **bosses of that kind too**.
    Sensors, alarms, turrets and shots go on.
  - It ends **3 s** later. No waiting time; using it again while it lasts does **not** lengthen it.

**Rolling ball** [R]: Triangle held turns the player into a ball of radius **50 units** [X 0x262E30] (segment 282).
Both other values are speeds in units per second:

- **850 units/s** [X 0x262E2C] is the launch speed: when rolling starts, if the player already moves at 150 units/s
  or more, his velocity keeps its direction and is raised to at least 850 units/s; below **150 units/s**
  [X 0x2639B0] he is launched at 850 units/s along his facing.
- While rolling, the stick asks for a spin of (u × 1000) / 50 = 20·u rad/s about the horizontal axis across the
  stick direction, reached with a damping rate of 2.5·u per second; the ball's contacts have friction 0.8 and
  elasticity 0.5. The camera uses the direction of motion, since the model spins.
- Releasing Triangle after at least 0.25 s ends the ball and the player recovers upright.

## 8.1 Rules defined in other specs

- **Hidden from guards**: when flattened, ducking in cover, in a hiding place, or (with the power-up mask
  `0x12000`) in a fourth hiding mode, the player counts as hidden by the rules of guards.md 4.3; sneaking movement
  limits are in section 5 above.
- **Damage kinds**: section 7. **Water and pits do not bypass charms**: with a charm left, falling into water or a
  pit uses the charm (reaction 229 or 231) and the player is put back; only without a charm do they cost a life.
  [R] This replaces the earlier [I] guess.
- **Power-ups from vaults** (pickups-and-progress.md 4.2): each power-up needs bits of the reward mask [R]: dive
  attack 0x0012 (0x0002 rush on the ground, 0x0010 dive in the air), rolling ball 0x0404, slow motion 0x1008, mine
  0x0040, speed-up 0x0080, decoy 0x0200, stun 0x8000; bit 0x0020 pulls coins toward the player and 0x20000 clue
  bottles. Which vault gives which: pickups-and-progress.md 4.3. Choosing one: section 8.

## 8.2 Animation OIDs by state

Entries of the player's lookup list (animation.md 7) [D for the OIDs and segment lengths, R for the roles]:

| State | OIDs |
|---|---|
| idle | 325 is not a segment but the idle **state machine** object (it chooses the idle variations); standing still between idles is the run blend at u = 0 [I] |
| run (ground) | 130 slow, 131 fast; 132 to 135 the uphill and downhill variants (section 2) |
| jump | 140 standing jump, 141 running jump, 142 jump from a swing, a pipe, water or a ledge, 144 aimed (target) jump, 145 boosted jump |
| fall | the current jump segment from its label 308 (frame 25); a fall that does not start with a jump (walking off an edge) starts the standing (140) or other jump segment at label 308 |
| ledge hang | 139 (380 frames) |
| hook swing | 343, 344, 345 |
| perch | landing on a perch point uses the aimed jump (144) and its landing; a separate perch-pose OID is not identified (open question 6) |
| pipe | 158 enter, 154 stay, 155/156 climb, 157 turn round; 221 and 222 enter and leave from the ground |
| rail | 190 to 195 run blend, 283 to 285 balance |
| flatten, duck, barrel | 159 to 166 flatten sidestep blend, 167 flatten stand, 168/169 flatten peek right/left, 170 to 177 duck blend, 178 duck stand, 179/180 duck peek right/left, 181 to 186 barrel run blend, 187 barrel stand, 188/189 barrel jump in and out; 146 to 153 another eight-way sidestep blend (use not identified) |
| attacks | 243 to 260 sweeps, 261 rush, 262 rush bounce, 263 smash, 264 smash bounce, 440 dive |
| damage | 226 to 238 (section 7) |
| ball, power-ups | 282 ball, 339 decoy, 340 stun, 341/342 mine place and activate |

## 9. Test vectors

| Case | Expected |
|---|---|
| standing jump on flat ground (origin 90 above the contact point) | leaves at 839.8 units/s; apex 155 units above the take-off height after 0.3691 s; the fall back (155 units) stays above the terminal threshold (reached only after 160.7 units), so it **lands after 0.7383 s** at −839.8 units/s |
| the same rule with the origin at the contact point (h = 0; for checking the terminal term) | leaves at 1055.8 units/s; apex 245 after 0.4641 s; lands after 0.9293 s at −1019.1 units/s (0.9291 s at 60 frames/s); without the terminal term 0.9282 s |
| jump from a swing (v_z before = 0) | apex 140.0 units after 0.3508 s |
| boost while falling at −500 units/s | new v_z = 182 units/s |
| boost while rising at 300 units/s | new v_z = 682 units/s |
| full-deflection run on flat ground, steady state | 638.4 units/s |
| half deflection | 68.7 units/s |
| no deflection, walk cycle | 38.3 units/s |
| rush attack from standstill | 550 units forward after 1.0 s |
| dive | 0.333 s hover, then 1556.3 units/s down for 1.333 s |
| rolling ball from standing | 850 units/s along the facing |

## 10. Open questions

1. Ground acceleration and deceleration while running (the turn rate is now in section 2).
2. The mid-deflection run speed of section 2 should still be checked by measurement in the running game.
3. (Settled: section 4 gives 66.0 and 365.3 units/s.)
4. (Settled: the stick dead zone and response curve, section 1.2.)
5. The [R] constants above (gravity −1750 and ratio 1.3, ledge-grab box, dive radii) are not stored as data words
   in the executable; they are probably immediate operands in code and are confirmed only by the reference.
6. A dedicated perch pose, if any.
