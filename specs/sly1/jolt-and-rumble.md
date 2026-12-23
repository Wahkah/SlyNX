---
id: sly1-jolt-and-rumble
title: The camera jolt and the controller's rumble (all three games)
side: reference
status: draft
sources:
  - kind: executable
    what: >-
      SCUS_971.98 (Sly 1, USA), the eleven rumble patterns at 0x0026B8B0 and the jolt's constants at 0x002618C8
    used_for: sections 1 and 2 for Sly 1 [X]
  - kind: executable
    what: >-
      SCUS_973.16 (Sly 2, USA; SHA-256 a511a94b…6a73), the patterns at 0x002C2260, the jolt's constants at
      0x002BD850 to 0x002BD8A0, every call of the jolt 0x0014F750 and of the rumble 0x00187E28
    used_for: sections 1 to 3 for Sly 2 [X]
  - kind: executable
    what: >-
      SCUS_974.64 (Sly 3, USA), the patterns at 0x00348068, the jolt 0x00167D38 and its use in 0x00166A40 (constants
      0x00344838, 0x00320DA0 to 0x00320DC0), the rumble 0x001A9058, 0x00210A90 to 0x00210D78, every call of both
    used_for: sections 1 to 3 for Sly 3 [X]
  - kind: disc
    what: every jolt and rumble command, clip event and script call of the Sly 2 and Sly 3 worlds (2026-12-23)
    used_for: the counts and commonest values [D]
  - kind: reference-project
    what: >-
      SafeHouse @ c70803ce, Sly1-Release and Sly2-Release (camera, rumble, breakables, guards' hit reaction, clip
      events) (2026-12-23)
    used_for: what raises them where marked [R]
date: 2026-12-23
---

# The camera jolt and the controller's rumble

Both are the same in Sly 1, Sly 2 and Sly 3: same shape, same times, same patterns. Only what sets them off differs.

## 1. The jolt [X, all three games]

- **What moves:** only the picture's **roll**. The camera turns about its own line of sight. Its position, where it
  looks and its field of view stay the same. (The data has room for a shift too, but those values are all 0.)
- **How much:** with t the seconds since the jolt began, the angle in radians is

  0.05 × sin(50 × t) × (1 − t / 0.5)²

  The sine's argument is in radians.
- **How long:** 0.5 s. Then the view is exactly the unjolted one.
- **What it looks like:** four quick swings, 8 a second. The first is the largest, 0.044 rad (2.5°) after 0.03 s;
  the fade is square, so after 0.25 s a quarter is left.
- **Direction:** the camera first rolls clockwise as seen from behind it, so the picture first tilts
  **anticlockwise**.
- **It has no strength.** Sly 2 and Sly 3 take a number with a jolt and store it, but the drawing never reads it.
- **A new jolt starts again from t = 0.** Two don't add up.
- **Clock:** the game time, so it stands still in a pause and slows with slow motion.
- **Only the drawn picture turns.** The test for what is in view keeps using the unjolted camera, and so does the
  follow camera: the jolt never feeds back into it.

Test values: t = 0.01: 0.0230; 0.0314: +0.0439; 0.0942: −0.0329; 0.157: +0.0235; 0.25: −0.0008; 0.5: 0 rad.

## 2. The rumble [X, all three games]

A rumble is a **pattern** and a **time in seconds**. A pattern is a list of steps. Each step sets both motors and is held for
its length. After the last step the pattern begins again, until the time is over. Then both motors stop.

- The **small** motor is only on or off. The **big** one has a strength from 0 to 255.

| Pattern | Steps: small motor, big motor, seconds |
|---:|---|
| 0 | on, 0, 0.05 |
| 1 | off, 150, 0.05 · off, 0, 0.05 |
| 2 | off, 210, 0.05 · off, 0, 0.1 |
| 3 | off, 255, 0.1 · off, 0, 0.1 |
| 4 | off, 210, 0.1 · 190, 170, 150, 130, 110 for 0.01 each · 0, 0.25 |
| 5 | **on**, 255, 0.1 · **on**, 0, 0.05 |
| 6, 7, 8 | off, 170, 0.05 · off, 0, 0.1 (all three alike) |
| 9 | off, 160, 0.15 · off, 0, 0.1 · off, 90, 0.05 |
| 10 | off, 255, 0.2 · 0, 0.08 · 200, 0.13 · 0, 0.06 · 150, 0.11 |

- **At most one step per frame.** A step's leftover time isn't carried into the next. At 60 frames a second, a step of 0.01 s
  therefore lasts one frame.
- **A new rumble replaces the running one** and starts at its own first step, also when it is weaker or shorter.
- **Clock:** real time, not the game's.
- **The setting "Vibrations" off** stops a rumble from starting. It is one setting per save in Sly 1 and Sly 2, and
  one per controller in Sly 3.

## 3. What sets them off

### 3.1 Scripts and clips

| | Sly 1 | Sly 2 | Sly 3 |
|---|---|---|---|
| jolt, command | — | command 676: number, flag. 324 uses, every world's copy counted, the number always 0 [D] | `0x3F`: number. 957 uses, always 0 [D] |
| jolt, clip event | — | kind 2: number. 383, always 0 [D] | kind 2: number, object [X] |
| jolt, script | stream option 599 on the camera [R] | stream option 233 on the camera [R] | script ID 245 on the camera |
| rumble, command | — | command 677: **seconds, pattern**, flag. 178 [D] | `0x40`: **seconds, pattern**. 715 [D] |
| rumble, clip event | kind 37: frames (60 a second), pattern [R] | kind 3: frames, pattern. 245 [D] | kind 3: seconds, pattern, object [X] |
| rumble, script | operation 121: **pattern, seconds** [R] | operation 130: **pattern, seconds**. 265 [D] | operation 138: **pattern, seconds** [X] |

- **The order differs:** commands and clip events give the time first, script operations the pattern first. Earlier
  versions of the specs called the second value of the script operation a strength; it is the time.
- **A script operation of 0.01 s** is one short tick: one step, held for about a frame.
- **The run's wait:** a jolt with its wait flag holds the run for 0.5 s, a rumble for its seconds.
- **Commonest on the disc** [D]:
  - Sly 2's 677: pattern 10 for 0.1 s (30), 0.75 s (24), 2 s and 0.5 s (14 each).
  - Sly 2's 130: pattern 3 for 0.15 s (126) and 0.5 s (36), pattern 0 for 1 s (43).
  - Sly 3's `0x40`: pattern 10 for 1 s (116), 3 for 1 s (106), 1 for 0.5 s (104), 3 for 0.5 s (51), 10 for 0.75 s (34),
    9 for 0.5 s and 0.2 s (24 each), 2 for 5 s (21).
- **Which player, in Sly 3** [X]:
  - `0x3F` jolts **every** camera in use, `0x40` and operation 138 rumble the **first** controller only.
  - A clip event names an object, as a rule −1. For the jolt −1 means every camera, for the rumble the first
    controller. With an object it is that object's player; if nobody plays it, the jolt goes to every camera and the
    rumble to nobody.

### 3.2 The games' own code

**Sly 1** [R]:

| When | What |
|---|---|
| the player's hit counts on a breakable, and the hit isn't marked as quiet | pattern 9, 0.3 s |
| the player hits a checkpoint | pattern 2, 0.2 s |
| a dart lands on the shield that the player holds | pattern 4, 0.25 s |
| the dive attack lands | jolt |
| each step of the giant boss that reaches the ground | jolt, with sound 460 |

**Sly 2** [X for the calls, R for the conditions]:

| When | What |
|---|---|
| a guard is hit by the current player, and that is Murray or the hit's kind is `0x40000` | pattern 3, 0.15 s; the jolt 0.05 s later |
| that guard's clip reaches the marker 0x34, or 0x35, after a hit by Murray | 0x34: pattern 3, 0.15 s; 0x35: jolt |
| the current player throws a guard | pattern 3, 0.15 s |
| a guard in pursuit of the current player reaches the marker 0x2F | pattern 8, 1 s |
| a prop's event with a shake item (1035) or a rumble item (1036), **hit by the current player's character** | jolt; the item's pattern for 0.3 s |

A prop hit by anyone else neither jolts nor rumbles. It still **drops** its loot when the hit's kind is exactly
`0x100`, `0x10000` or `0x20000`, or the hitter is of class 59.

**Sly 3** has the same calls for guards and props [X: `0x00131850`, `0x0016CB38`, `0x0016CA10`, `0x0016E118`,
`0x001E57A0`], with the same values; the clips' markers for Murray's hits are 81 (rumble) and
82 (jolt) there. The rumble goes to the first controller and the jolt to every camera. It adds
these, for the player concerned only [X for the values; the owners of the routines are named only where another spec
names them]:

| Routine | What |
|---|---|
| `0x00141B78`, `0x00207AE0`, `0x0026C990`, `0x00286B00`, `0x00286E38` | a hit on a player's vehicle or machine [I]: pattern 4, 0.75 s, and the jolt. In `0x00286E38` only if a controller drives it |
| `0x00287080` | pattern 3, 0.2 s, and the jolt |
| `0x002872B0` | pattern 10, 0.05 s, and the jolt: each shot of a gun [I] |
| `0x001451C8` (a plane that scrapes, [vehicles-and-minigames.md](../sly3/vehicles-and-minigames.md) 7.2) | pattern 1, 0.2 s, again at most every 0.2 s |
| `0x0014D4F8` | pattern 3, 0.15 s, on both controllers |
| `0x00205238` | while a value of the vehicle is above 0.7: pattern 0, 1 s, begun again after 1 s; when it falls below, the rumble is cut short |
| `0x001EA4B0` | pattern 0, 0.1 s on one change of state and 1 s on another |
| `0x0027A0B0` (the ball, vehicles-and-minigames.md) | the jolt alone |

## 4. Open questions

- The rest of Sly 1's own calls: only those that the reference has were listed.
- Which class each unnamed routine of Sly 3 belongs to.
- Nothing here was measured in play.
