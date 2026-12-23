---
id: sly3-scripts
title: Sly 3 world scripts - differences from Sly 2
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 - Honor Among Thieves, USA, SCUS-97464; executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338 (checked); all 39 decompressed worlds
    used_for: >-
      every script block of every group parsed into trees (7,151 groups, 11,007 modules); keyword heads and list
      lengths, cell and operation histograms; the built-in table, the per-class option map and the event signature
      tables read from the executable and checked against the scripts; every top-level command script (class 135)
      parsed to its declared size; all test vectors
  - kind: disc
    what: Sly 3 executable SCUS_974.64, the routines named in 5.2, and every script that calls them (2026-12-23)
    used_for: section 5.2
  - kind: disc
    what: Sly 2 executable SCUS_973.16 (SHA-256 a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73)
    used_for: the Sly 2 built-in table, compared entry by entry with Sly 3's to support the ID correspondence
  - kind: reference-project
    what: >-
      SafeHouse @ c70803ce (2026-11-12), Sly3-Release: ref.h, eval.cpp, bif.cpp, serialize.cpp, spliceglue.cpp,
      game/scpt3.h, game/scpt3.cpp, game/scptrun3.h, game/scptrun3.cpp, game/gen/globalmap.inc
    used_for: >-
      first reading of the keyword renumbering, the built-in table's address and its correspondence with Sly 2's,
      the option-map and event-table addresses, the custom-property threshold, and the meaning of the command-script
      commands and condition kinds; every address and count was then read from the player's executable and checked
      against the disc (the correspondence by argument rules, see 4.2)
  - kind: reference-project
    what: earlier research, Games/tools/sly3_world.py (script block reader) and Games/Sly3-RE-notes.md
    used_for: the cell payload sizes; re-checked by parsing every world
  - kind: executable
    what: SCUS_974.64, the start of a runner 0x0022BF40, the choice of a command's object 0x00226BE0, the lookup 0x00226770, command 0x14 at 0x002273F8, the start of a script 0x00225EE8 (2026-12-23)
    used_for: section 7.3, which object a command acts on [X]
  - kind: executable
    what: "SCUS_974.64 (hash above): the driven character's command table 0x00326B30, Bentley's state 8 and default ability, the bomb's fuse test 0x00277610; the state machine and clips of bentley_mine (2026-12-23)"
    used_for: commands 0x5D and 0x5E (7.3c)
reviewed_by: pending
date: 2026-12-23
---

# Sly 3 world scripts

Read [../sly2/scripts.md](../sly2/scripts.md) first. Sly 3 keeps Sly 2's language and evaluator; the cell kinds,
keyword kinds and built-in IDs are **renumbered**, the per-class option map and the event tables move, and Sly 2's
sequence objects become **command scripts** with a tree of commands (section 7). Tags as in [disc.md](disc.md):
[D] disc data, [X] executable data at an address, [R] reference behaviour, [I] inferred.

## 1. Where scripts are

As Sly 2 section 1, per **group** instead of per package: each group body starts with a script block
([world-file.md](world-file.md) 4.1). [D]

| Item | Count |
|---|---:|
| Worlds | 39 |
| Groups | 7,151 |
| Groups with at least one module | 1,524 |
| Modules | 11,007 (none empty) |
| Top-level object records naming a module | 6,698, every index within its group's module count |

The implementation's count of 10,631 records naming a module at every depth (nested records included) is consistent
with this; nested records attach to their module as in Sly 2 [R]. No world sets the debug flag. [D]

## 2. Cell kinds

Same encoding as Sly 1 and 2. **Value kinds above 18 are Sly 2's minus 2** [D] (all 39 worlds parse to the end of
every script block with these payload sizes):

| Kind | Sly 2 kind | Value | Payload | Cells on the disc |
|---:|---:|---|---|---:|
| 19 | 21 | integer | `s32` | 228,405 |
| 20 | 22 | float | `f32` | 17,141 |
| 21 | 23 | boolean | `u32`, non-zero = true | 8,496 |
| 22 | 24 | symbol | `u32` ID | 258,696 |
| 23 | 25 | built-in operation | `u32` ID | 180,961 |
| 24 | 26 | vector | 3 × `f32` | 2 |
| 25 | 27 | matrix | 16 × `f32` | 0 |
| 26 | 28 | three coefficients | 3 × `f32` | 31 |
| 27 | 29 | range | 2 × `f32` | 60 |
| 28 | 30 | smoothing parameters | 3 × `f32` | 1 |
| 29 | 31 | list | one nested sequence | 463,142 |
| 31 | 33 | object | `u32` (the null object, 0) | 25,553 |
| 0 | 0 | empty list | none | 6,556 |

## 3. Special forms (keyword kinds)

The keyword kinds 1 to 18 are **Sly 2's with two kinds removed**: Sly 2's kind 4 and kind 17 have no Sly 3
counterpart, so Sly 2's 5 to 16 become 4 to 15, and Sly 2's 18 to 20 become 16 to 18 [R]. The disc agrees with
every row (counts are lists headed by the keyword outside quoted data; "length" counts the cells of such a list,
the keyword included) [D]:

| Kind | Sly 2 kind | Sly 1 kind | Form | Heads | Lengths on the disc |
|---:|---:|---:|---|---:|---|
| 1 | 1 | 1 | set | 20,132 | always 3 |
| 2 | 2 | 2 | define | 54,209 | always 3 |
| 3 | 3 | 3 | (rejected by the reader; never on the disc) | 0 | |
| 4 | 5 | 5 | assert: `(assert expr message)`, no effect in play | 585 | always 3 |
| 5 | 6 | — | evaluate one expression, or give "no value" | 0 | |
| 6 | 7 | 6 | if | 12,018 | 3 (9,708) or 4 (2,310) |
| 7 | 8 | 7 | or | 492 | 2 to 6 |
| 8 | 9 | 8 | and | 3,358 | 2 to 8 |
| 9 | 10 | 9 | cond | 579 | 2 to 7 |
| 10 | 11 | 10 | else (marker in `cond` and `case`) | 699 | mostly 2 (474), up to 6 |
| 11 | 12 | 11 | case | 7,386 | 3 to 10 and more |
| 12 | 13 | 12 | let | 26 | 3, 4 or 15 |
| 13 | 14 | 13 | while | 153 | always 3 |
| 14 | 15 | 14 | lambda | 31,321 | 3 and more |
| 15 | 16 | 15 | begin | 17,146 | 2 and more |
| 16 | 18 | 17 | quote | 6,924 | always 2 |
| 17 | 19 | — | no rule (rejected by the reader; never on the disc) | 0 | |
| 18 | 20 | 19 | **rest-parameter marker** in a `lambda` parameter list | 0 | |

- Every module is one `begin` (kind 15) holding only `define`s (kind 2, three cells each). [D]
- `lambda` parameter lists: 27,220 are lists, 4,101 are the empty list. [D]
- Quoted data: 9,279 `quote` cells in all, 2,355 of them inside quoted lists; one `and` cell sits inside quoted data
  (3,359 cells, 3,358 heads). [D]
- Kinds 3, 5, 17 and 18 never occur on the disc, as heads or as cells. [D]

## 4. Built-in operations

### 4.1 The built-in table (executable)

| Item | Value |
|---|---|
| Virtual address | `0x00342030` (file offset = address − `0x100000` + `0x1000`) |
| Entry | 12 bytes, as Sly 2: `u32` code address, `u32` minimum argument count, `u32` more arguments allowed (0 or 1) |
| Entries | **178** (IDs 0 to 177), followed by a zero word at `0x00342888` |

[X] Read after the executable's SHA-256 check. Every built-in call on the disc obeys its entry's argument rule
except **one call of 31 (not) with two arguments** [D]; a port should evaluate the extra argument and ignore it, as
Sly 2's evaluator does for surplus arguments [I].

**Calls.** 178,038 lists headed by an operation (outside quoted data) call 116 different IDs; the 180,961 cells of
kind 23 also count operation cells used as values or inside quoted data. [D]

### 4.2 Correspondence with Sly 2

Sly 3 inserted 11 new operations and dropped 2; every other ID is a Sly 2 ID shifted by a constant per range [R]:

| Sly 2 IDs | Sly 3 IDs | Shift |
|---|---|---:|
| 0 to 45 | 0 to 45 | 0 |
| 46 to 53 | 47 to 54 | +1 |
| 54 to 87 | 56 to 89 | +2 |
| 88 to 95 | 92 to 99 | +4 |
| 96 | 101 | +5 |
| 97 | 103 | +6 |
| 98, 99 | none | |
| 100 to 104 | 104 to 108 | +4 |
| 105 to 119 | 111 to 125 | +6 |
| 120 to 139 | 128 to 147 | +8 |
| 140 to 168 | 149 to 177 | +9 |

New in Sly 3: 46, 55, 90, 91, 100, 102, 109, 110, 126, 127, 148. [X]

Evidence [X]: under this correspondence the argument rule (minimum count and "more allowed") of the Sly 3 entry
equals that of the Sly 2 entry for 161 of the 167 corresponding pairs; the 6 that differ are game operations
(Sly 3 138, 160, 161, 162, 171, 172), none of them changing the meaning of a call on the disc. The argument
counts used on the disc (4.3) fit the Sly 2 meanings throughout.

### 4.3 Operations used on the disc

"Args" is the executable's rule (`+` = more allowed); "Calls" counts calls on the disc [D]. Where the Sly 2 ID is
given, Sly 2 section 4.2 and 4.3 apply unchanged [R]; otherwise the meaning is ours [R] unless marked [I].

**Arithmetic, comparison, maths**

| ID | Args | Calls | Operation | Sly 2 |
|---:|---|---:|---|---:|
| 0, 1, 2, 3 | 1+ | 1,536, 1,474, 1,033, 431 | add, subtract, multiply, divide. Multiply with vectors and matrices: as in Sly 2 4.2 [X: `0x001215D0`, matrix and vector at `0x0012196C`] | 0–3 |
| 7 | 2 | 5,505 | integers equal | 7 |
| 8, 9, 10, 11 | 2 | 1,055, 259, 1,167, 444 | <, ≤, >, ≥ | 8–11 |
| 12 | 2 | 1,364 | same value | 12 |
| 19 | 1 | 4 | is a vector | 19 |
| 25 | 1 | 651 | is the empty list | 25 |
| 27 | 1 | 4,771 | is the null object | 27 |
| 30 | 3 | 13 | near | 30 |
| 31 | 1 | 7,676 | not (one call has a surplus argument, 4.1) | 31 |
| 54 | 2 | 719 | random float in a range | 53 |
| 55 | 0 | 2 | the largest float [R] | new |
| 56, 57, 58 | 1 | 6, 49, 51 | square root, sine, cosine | 54–56 |
| 59 | 1 | 2 | tangent | 57 |
| 61 | 1 | 3 | arc cosine | 59 |
| 63 | 1 | 13 | wrap an angle into −π..π | 61 |
| 64 | 2 | 72 | two-argument arc tangent | 62 |
| 65, 66 | 2 | 25, 21 | dot product, cross product | 63, 64 |
| 67 | 1 | 63 | vector length | 65 |
| 68, 69 | 1+ | 58, 153 | distance, squared distance | 66, 67 |
| 70 | 1+ | 80 | normalise a vector | 68 |
| 71 | 2 | 5 | component along a normal | 69 |
| 73 | 3+ | 1 | launch velocity to reach a point under gravity [R] | 71 |
| 74 | 2 | 8 | angle and axis between two vectors | 72 |
| 78 | 3 | 1 | interpolate rotations (position dropped) | 76 |
| 81 | 1 | 12 | Euler angles of a matrix | 79 |
| 83 | 2+ | 61 | look-at matrix | 81 |
| 84 | 1 | 1 | tilt a matrix upright [R] | 82 |
| 85, 86 | 2, 3 | 38, 19 | evaluate three coefficients; evaluate them within a range [R] | 83, 84 |
| 87 | 4 | 1 | fit three coefficients | 85 |
| 88 | 2 | 139 | clamp a number to a range | 86 |
| 89 | 2 | 26 | is a number within a range [R] | 87 |
| 90, 91 | 4 | 29, 1 | smooth a float, smooth a vector toward a goal (value, goal, rate, time step) [R] | new |
| 92, 94, 95 | 1 | 29, 46, 11 | float to integer: down, to nearest, discarding the fraction [R] | 88, 90, 91 |
| 96 | 1 | 139 | absolute value | 92 |
| 97, 98 | 1+ | 154, 162 | maximum, minimum | 93, 94 |
| 99 | 2 | 86 | integer remainder | 95 |
| 100 | 3 | 43 | linear interpolation a + t·(b − a) [R] | new |
| 101 | 0 | 684 | current game time | 96 |
| 102 | 0 | 36 | a second clock (the real-time clock [I]) | new |
| 143, 144 | 0+ | 11, 16 | bitwise AND, bitwise OR | 135, 136 |

**Lists and values**

| ID | Args | Calls | Operation | Sly 2 |
|---:|---|---:|---|---:|
| 32 | 2 | 373 | make a pair | 32 |
| 33, 34 | 1 | 1,975, 538 | first element, rest of the list | 33, 34 |
| 35, 36 | 2 | 16, 8 | replace the first element, replace the rest | 35, 36 |
| 37 | 1 | 825 | length | 37 |
| 38 | 2 | 2,629 | n-th element | 38 |
| 39 | 2 | 533 | is an element | 39 |
| 40 | 0+ | 6,895 | make a list | 40 |
| 41 | 1 | 594 | a shuffled copy | 41 |
| 42 | 0+ | 275 | append lists | 42 |
| 43, 44, 45 | 2 | 363, 796, 3,625 | map, filter, for each | 43, 44, 45 |
| 46 | 2 | 39 | sort a list with a comparison procedure [R] | new |
| 47 | 1 | 153 | evaluate a value as an expression, **in the environment of the call** [X] (below) | 46 |
| 48 | 0+ | 2,577 | make a vector (forms of Sly 2 4.3: 0, 1 or 3 numbers; on the disc 1,098 / 78 / 1,401) | 47 |
| 49 | 0+ | 72 | make a matrix (Sly 2 4.3; on the disc 0, 9 or 16 numbers) | 48 |
| 50, 51 | 3, 2 | 173, 4,709 | make three coefficients, make a range | 49, 50 |
| 52 | 3 | 22 | make smoothing parameters [R] | 51 |
| 53 | 1+ | 962 | element of a vector, matrix or the like | 52 |

**Game state, world and objects**

| ID | Args | Calls | Operation | Sly 2 |
|---:|---|---:|---|---:|
| 103 | 0 | 661 | the current world (its index) | 97 |
| 104, 105 | 0 | 1,460, 390 | fixed game objects | 100, 101 |
| 107 | 0 | 170 | the player's adaptive-difficulty value | 103 |
| 108 | 0 | 47 | an integer game-state value (always 0 in the release build [R]) | 104 |
| 109 | 0 | 76 | the world's current condition ([world-file.md](world-file.md) 3.7, 6) [R] | new |
| 110 | 2 | 19 | **scaled count**: (object, integer n) gives n, or, when a game-wide scaling is active and applies to the object, `round(n × k)` limited to 1..n, with k a factor kept in the game state (an integer result) [X: the code at `0x125B90` and the routine it calls at `0x284828`] [I: that k is a difficulty factor] | new |
| 111 | 2+ | 491 | schedule a call (Sly 2 4.3) | 105 |
| 112 | 1 | 313 | cancel a scheduled call | 106 |
| 113 | 2 | 112 | postpone an object's updates | 107 |
| 114 | 3 | 3,910 | add a custom property | 108 |
| 115 | 3 | 81 | ensure a custom property | 109 |
| 116 | 3 | 17,281 | **set an option** | 110 |
| 117 | 2 | 68,435 | **get an option** | 111 |
| 118 | 2+ | 18,869 | find an object by OID | 112 |
| 119 | 2+ | 5 | find all objects with an OID | 113 |
| 120 | 2+ | 1,949 | another object search | 114 |
| 121 | 2+ | 828 | find the nearest object with an OID | 115 |
| 123 | 0 | 859 | **the world object** (see below) | 117 |
| 124 | 0 | 1,568 | a fixed object (see below) | 118 |
| 125 | 0 | 135 | the camera object | 119 |
| 126 | 0 | 32 | a fixed object whose script options are those of class 155 [D] | new |
| 127 | 0 | 203 | the first object of a world list, or "no value" when it is empty [R] | new |
| 128 | 2 | 345 | find all objects of a class | 120 |
| 129, 130 | 2 | 25, 8 | find objects inside a box, inside a sphere | 121, 122 |
| 131, 132 | 3 | 19, 24 | objects hit by a segment: all, first | 123, 124 |
| 133, 134 | 3 | 108, 94 | convert a position, a direction between object spaces | 125, 126 |
| 137 | 2 | 116 | play a sound effect | 129 |
| 138 | 2+ | 109 | controller rumble (pattern, seconds): [jolt-and-rumble.md](../sly1/jolt-and-rumble.md) | 130 |
| 139 | 1 | 27 | stop a sound | 131 |
| 140 | 2 | 8 | set a **progress (save) variable**: the first argument names it, the second is the value [R: Sly 2's 132 in the reference's correspondence table] | 132 |
| 141 | 1 | 225 | symbol value in the running procedure's defining environment | 133 |
| 145 | 0 | 237 | a fixed game object (its options 1149 and 1150 are read, the class-158 screen objects' options) [D] | 137 |
| 146, 147 | 1, 2 | 122, 66 | **item ownership**: is item n owned; set item n's owned flag. Not pickpocket items (correction; see below) [X] | 138, 139 |

**146 and 147: item ownership** [X] (`0x00127600`, `0x00127658`). Both work on the owned flags of the item table,
`powerUps/mppukfAcquired` ([saving.md](saving.md)), 67 flags indexed by item-table record. The argument is the record
index (7, 11, 13, 17, 27, 28 in the literal calls [D]).

- **147 (item, boolean)** calls `0x0021F5D0`, the same routine as buying in the shop (`0x0021FFBC`), a job that grants
  its item 1385 (`0x001872E0`) and one more caller (`0x00154B04`). It writes the flag as true or false, so **false
  takes the item away**. When the value is true it raises **task event 76** with the item index, also if the item was
  already owned; false raises nothing. Either way the players' item lists are then refreshed.
- **146 (item)** calls `0x0021F410`: the flag's value, so bought, granted and starting items all count (the starting
  ones, 1 to 7, 17 and 41, are written into the same flags when the save variables are set up, `0x0025B600`). An index outside 0 to 66
  gives false.
- **One exception in 146**: while a job is current (or, with none, the job in `0x0036DB98` is set) and its option 1385
  is the item asked for, the flag is not read. The answer is then whether the job's paired task **1386** has reached
  state 2 (done) or more. So in a job that hands out a disguise, the item counts as owned only from that task on, also
  on a replay.

**47: evaluate in the caller's environment** [X]. The value of the argument is evaluated as an expression **in the
environment of the call to 47 itself** (`0x00123AE8`). It is not the world's environment, not the module's, and not
the one the quoted list was written in.

- Every form and every built-in gets the current environment from its caller (`0x001296F0`, `0x00129208`). 47 hands
  it on unchanged. A symbol is then looked up from there outwards (`0x001283D0`, `0x00129B58`): the innermost
  procedure's variables, the variables of the procedures around it in the source, the module's, and so on.
- **Quoted code has no environment of its own.** `quote` returns the list as it is (`0x0012983C`). Only a `lambda`
  keeps the environment it was made in.
- The usual case on the disc: a handler or helper with the parameter `s1240` goes through a list of quoted calls and
  runs each one with 47 inside a small `lambda` [D]. The quoted code names `s1240`. It is found because the inner
  `lambda` was made while the helper was running, so the helper's variables surround it. Evaluated in the world's
  environment the same code gives "unbound 1240".
- For each (45), map (43) and filter (44) call the procedure with each element **quoted** (`0x001230A0`). So an
  element that is itself code reaches the parameter unevaluated, and 47 is what runs it.
- A `define` inside the evaluated code would bind in the caller's innermost environment [I from the same rule].

**The nearest place on a path: stream method 1330** (script ID 1243, path classes 9 to 13) [X]. It takes a position and
returns a new object of class **188**, the place on the path nearest to it (`0x0022F2E0`). That object holds the
place's position (script ID 36), its direction (+0x30), its **distance along the path** (script ID 1249, +0x40), the
curve parameter (+0x44) and the path (+0x48). The disc uses it to see who is ahead on a route: two positions, two
calls, and the 1249 values compared.

**A script's own state** (class 135) [X]. Script ID **734** is "**is it running**": read only, bit 0 of +0x60
(`0x00226190`). Starting a script (733 or 247, which do nothing if it runs already; `0x00225EE8`) sets the bit before the start
event. Stopping it (583, `0x00226050`), or its last runner ending, clears it before the end event. So inside a
script's own end handler it already reads false.

**Where an object is: script IDs 36, 37 and 43** (every placed object) [X].

| ID | Stream option | Value | Set |
|---:|---:|---|---|
| 36 | 22 | its **position in the world**, a vector (`0x002BE5F8`) | yes |
| 37 | 23 | its **orientation in the world**, a rotation matrix: the three axes of the object's world matrix (`0x002BE628`) | yes |
| 43 | 28 | **is it in the world**: true or false (`0x002BE5E0`) | no: use 41 to add and 42 to remove |

**An object's state machine: script ID 190** (stream option 76, classes 47 and up) [X]. It takes a state machine's
ID, or −1 for any, and returns the object's first running state machine with that ID, or nothing (`0x001015F0`,
`0x0023FB68`). The result is the **running** machine, not the class-132 record, so its state is read and set on it
(for example with 248). It is to state machines what 189 is to clips ([animation.md](animation.md) 4a).

**The world object.** The objects returned by 123, 124 and 125 are recognised by which options scripts read from
them [D]: the script option IDs read from 123's object (1002, 984, 983, 1000, 989, …) occur only in the option map
of class 1, and the world option list ([world-file.md](world-file.md) 3.6) holds stream options 983 and 988, which
only class 1's map contains. So 123 returns the world object, matching Sly 2's 117. 124's options (290, 291, 280,
…) occur only under class 194 and 125's (759, 1344) under class 198, classes that are created at run time and never
stored in a world [D]. *Note:* the reference port names 123 and 124 the other way round; the disc evidence above
decides for 123 = world.

IDs not listed never occur on the disc.

## 5. Options from scripts

As Sly 2 section 5, with new addresses [X]:

| Item | Value |
|---|---|
| Class map | virtual address `0x002ED518`: **249** records of 8 bytes, one per class ID 0 to 248: `u32` count, `u32` address of the class's list |
| Class list | `count` records of 8 bytes: `u32` script option ID, `u32` address of the option's 40-byte entry in the option table ([object-stream.md](object-stream.md) 1.1) |
| Stream option ID | (entry address − `0x0032CA80`) / 40 |

Read from the disc's executable [X]: 16,803 list records, every list sorted by script option ID; 1,587 distinct
script option IDs from 1 to 1,815; stream option IDs 0 to 2,043; 237 script option IDs map to different stream
options in different classes.

**Duplicate entries.** Eleven script option IDs appear twice in a row in one class's list, each time with two
different stream options [X]. With Sly 2's lookup (binary search, midpoint rounded down, first matching record
reached; Sly 2 section 5 [R], assumed unchanged [I]) the record found is:

| Class | Script ID | Stream options (first, second) | Found |
|---:|---:|---|---|
| 74 | 216 | 1565, 92 | **second: 92** |
| 88 | 939 | 1968, 937 | first: 1968 |
| 88 | 940 | 1965, 938 | first: 1965 |
| 100 | 145 | 883, 65 | first: 883 |
| 111 | 111 | 1138, 44 | **second: 44** |
| 111 | 112 | 1141, 45 | **second: 45** |
| 111 | 114 | 1139, 47 | first: 1139 |
| 111 | 115 | 1142, 48 | first: 1142 |
| 115 | 39 | 1209, 25 | **second: 25** |
| 136 | 39 | 1047, 25 | **second: 25** |
| 137 | 39 | 1047, 25 | **second: 25** |

**Custom properties.** The threshold is a fixed number in the game: script option IDs **up to 1,815 (`0x717`)** go
through the class map, **1,816 and above** go to the object's own property store [R]. The class map ends at 1,815
[X], so the first custom ID is 1,816; the scripts on the disc start at 1,817: of the 1,531 distinct option IDs that
scripts pass as literals to 114 to 117, 960 are in no class list, from 1,817 to 2,786 [D].

**Placement OIDs name the placed copy (as in Sly 2).** The Sly 2 rule (Sly 2 [scripts.md](../sly2/scripts.md) 5)
holds in Sly 3:

- [X] When a placement record (class 8, [classes/placement.md](classes/placement.md)) is loaded, its own OID is
  stored in its group's list of copies, in the row given to that copy (the routine at `0x001FAFB0`: the group entry is
  108 bytes, its OID list at +24 and its copy count at +12). Each copy then gets a namespace node keyed by group
  number × 65,536 + row (`0x001FA5A8`). When the node is made (`0x001FA640`) the routine `0x001FA5D0` looks that key up
  and gives the node the placement's OID (node +8). So the copy as a whole carries the placement's OID.
- [R] An object search (operations 118 to 121) for the placement's OID finds the copy's **root** object. Options
  that a script then reads or sets belong to the root and are looked up in the root's class map. The placement
  record itself has only the options class 8 lists.
- [D] Check: the script host reports 810 `get option` failures (class 8, option 133) in slots 31, 33 and 34 without
  this rule, and none with it.

A port should resolve a placement's OID to its copy's root for scripts. If a copy root and an ordinary object
answer to the same OID, the search order of operation 118 decides, as in Sly 2 [R].

### 5.1 Options and methods that scripts use often [D for the counts]

A count of the script modules of the six episodes gives 573 different IDs up to 1,815 that scripts read, set or call. The other
specs describe most of the frequent ones where they belong. This table has the frequent ones that no other section names by
script ID. "Uses" is the number of different modules, summed over the episodes. "On" is the kind of object; the number in
brackets is the stream option. The meaning comes from the handler or field [X] and from the matching Sly 2 option [R], unless
marked [I].

**Copies and general objects**

| Script ID | On | Uses | Kind | Meaning |
|---:|---|---:|---|---|
| 1208 | placement (1284) | 123 | read | the copy that is out at the moment, or null. Unlike 1207 ([guards.md](guards.md)) it never makes one |
| 1207, 1210, 1211 | placement | 57, 53, 98 | methods | get a copy, unlock it, give it back ([guards.md](guards.md)) |
| 195 | any solid (78) | 67 | write | its turning speed, a vector; 194 is the moving speed |
| **39** | any placed object (25) | 164 calls | method, an object | **put at that object**: it takes its position and its **whole** rotation, and its parent frame (`0x001C8FB0`). Unlike command `0x22` it keeps pitch and roll and never looks for the ground |
| 185 | any solid (71) | 36 | write | true: locks are ignored [R]. Scenes set it on characters that they move themselves |
| 131 | any solid (57) | 45 | method, seconds | fade it out over this time and then take it away |
| 133, 134 | any solid (59, 60) | 33, 10 | write | the fade in and out times used when it appears or goes [I for the split] |
| 212, 213 | any solid (88, 89) | 60, 10 | methods | start a rumble pattern for this object's player; stop it [I] |
| 383 | character (256) | 188 | method, (part, flag) | the part that the loose, simulated pieces (tail, hair, cloth) are measured from. When it changes, their points are carried over. Looks only [I for the names] |
| 946 | character (945) | 59 | read | the character's own aiming or view camera object, or null [I] |
| 943, 1072 to 1079 | character (942) and its pad | 9 | read | 943 is the player's pad. On it 1072 and 1073 are the left stick's x and y (correction: an earlier version had them the other way round), −1 to 1; 1079 is a method "is this button held", with a mask |
| 388 | controllable object (261) | 23 | read, write | its present forward speed. The class decides the option: 1636 for the truck, 1717 for a biplane |

**State machines and clips**

| Script ID | On | Uses | Kind | Meaning |
|---:|---|---:|---|---|
| 529 | state machine (416) | 157 | write | go to this state **by the normal way**: through the transition clips. 532 jumps |
| 532 | state machine (419) | 32 | read, write | the present state; a write sets it at once [I for the write] |
| 534 | state machine (421) | 14 | write | the playing speed of its clips |
| 229 | playback (115, 126) | 8 | write | the playing speed of this one clip; 0 stops it in place |

**Guards**

| Script ID | On | Uses | Kind | Meaning |
|---:|---|---:|---|---|
| 392, 393 | guard (265, 266) | 35, 36 | method (action), method | add one attack to those he chooses from; empty that list. Boss fights empty it and refill it per phase |
| 394 | guard (267) | 35 | method (kinds, clip, flags) | the clip for these situations ([guards.md](guards.md)) |
| 406 | guard (279) | 35 | read, write | his target; null: none |
| 407, 408 | guard (280, 281) | 19, 9 | method (class, priority), method (class) | watch every object of a class; stop watching it. 409 to 411 and what "watch" means: [guards.md](guards.md) 4g. Correction: the second value is a priority, and one object is 409's work |
| 436, 437 | guard (309, 310) | 9, 9 | write | near and far pursuit range |
| 440, 441 | guard (313, 314) | 2, 2 | write | the circling distances |
| 456, 464 | guard (329, 337) | 5, 3 | write | the sight flags; strikes without waiting for his turn |
| 412 | guard (285) | 12 | method (class) | never choose a target of this class. Room for 5 |
| 435 | guard (308) | 35 | write | false: he cannot be a target of the player's locks and pickpocketing [I]. The scenes set it with 425 and 951 |
| 445 | guard (318) | 9 | method (list, list) | hands two lists of objects to his reaction [I] |
| 449 | guard (322) | 9 | write | true: more prizes may be taken from him [R] |
| 457, 458 | guard, detector (330, 331; 393, 394) | 34, 22 | write | 457: he always sees his target; 458: he sees nothing. If both are set, he sees nothing [I for both] |
| 421, 482 | guard (294, 355) | 12, 12 | read, write | how many coins fall when he is knocked out (−1: half of his normal number); how much charm the drop is worth [R] |
| 463 | guard (336) | 10 | method (list) | true while he is carrying out this list of guard commands |

**Characters**

| Script ID | On | Uses | Kind | Meaning |
|---:|---|---:|---|---|
| 776 | character (773) | 24 | method (object or null) | the object his hands are fixed to in a "use" action; null lets go |
| 830, 831 | character (759, 760) | 17, 5 | write | turn towards this object; how strongly [I] |
| 842 | character (776) | 19 | read | the thing he carries or has thrown last [I]; the scenes take it away when they start |
| 878 | character (816) | 18 | read | the gadget he is using, or null [I]; the scenes end it with 963 or 42 |
| 963 | gadget (962) | 18 | method | end the gadget's action now |
| 850 | character (786) | 12 | method (state) | go to this movement state at once: 0 standing, 4 leaving through the safehouse |
| 852 | character (789) | 13 | method (kind) | put loot of this kind on his back; −1 takes it away |
| 858 | character (795) | 20 | write | true: no guard sees him [R]. Scenes set it together with 951 |
| 859 | character (796) | 16 | read | false while he may not be given to the player [I] |
| 466 | companion, guard (768, 339) | 15 | method (object, offset) | walk with this object, at this offset from it; null: stop |
| 1117 | Murray (1152) | 13 | write | the object he carries, given to him or taken from him by the script; null puts him back to empty hands |

**Shots, breakables, sounds and the rest**

| Script ID | On | Uses | Kind | Meaning |
|---:|---|---:|---|---|
| 543 | shot (433) | 26 | method, seconds | end in this time |
| 544 | shot (434) | 33 | method | end now, with its explosion and hit |
| 549 | shot (439), launcher's shot (1203) | 38 | write | the amount of its hit |
| 605 | launcher (517) | 9 | write | three coefficients: the lead time as a function of the distance; 606 its limits |
| 1105 | breakable (1126) | 30 | read | who hit it last |
| 1111 | breakable (1145) | 30 | method, 0 or more values | act as if it had been hit; it goes through the same steps as a real hit |
| 973 | loot, pickup (973, 1263) | 8 | read, write | which kind of loot it is |
| 522 | attack object (407) | 14 | write | whether the guard may choose this attack now ([guards.md](guards.md) 4h; correction: an earlier version called it a place) |
| 615 | gadget slot (533) | 11 | read | the gadget in it, −1 for none |
| 283 | speech (146) | 33 | method (−1: any) | true while a line is being spoken |
| 272 | sound (135) | 12 | method | stop it. On a screen object (1218) 272 starts the clip for a state |
| 278 | sound (141) | 8 | method (near, far) | the distances of its fall-off |
| 245 | camera (170) | 60 | method, number | jolt the camera: [jolt-and-rumble.md](../sly1/jolt-and-rumble.md). The number (0.5 and 1 are usual) changes nothing |
| 328 | camera (198) | 10 | method (place, radius) | true if this ball is in view |
| 759 | the camera (1465) | 12 | method (axis, value, −1) | feed one of the free camera's inputs |
| 1279 | task and job (1396, 1375) | 22 | read | true while it is the current one |
| 1394 | place of choice (1518) | 11 | method (list) | which choices are open |

**Still unnamed.** Another 260 IDs are used by one to seven modules each and are not listed by script ID anywhere in these
specs. Most are described under their stream option in the spec of their class, because the class map (section 5) gives the
option for a script ID.

### 5.2 More methods that the scenes call [X; D for the calls]

"Returns nothing" is meant literally: the scenes never use a result.

**Any solid object**

| Script ID | Option | Arguments | What it does |
|---:|---:|---|---|
| 111, 112 | 44, 45 | part ID | **show, hide** the meshes of this object that carry the part ID (`0x0023FE38`, `0x0023FEC0`). Only its own parts, not those of objects attached to it. Returns nothing |
| 113 | 46 | kinds | hides all its meshes of certain kinds (`0x0023FF30`) |
| 114, 115 | 47, 48 | part ID | the same for its **collision** parts: on (`0x00240000`), off (`0x00240080`). What is seen does not change. 111, 112, 114 and 115 do what the commands `0x3A` to `0x3D` do |
| 127 | 53 | contact kinds, response | one and the same method on every solid, whatever its class: see [interactables.md](interactables.md). The object gets a table of its own at the first call; others of its kind keep theirs |

**Trigger volumes (class 21)**

| Script ID | Option | Arguments | What it does |
|---:|---:|---|---|
| 109 | 410 | a point in the world | **true if the point is inside the closed shape** (`0x0027F258`). The point is taken into the volume's own frame, so its turn and its **height count**. It asks nothing else: not who is there, nor whether the volume is in the world |
| 570 | 480 | object | adds the object to the list of those who count for this trigger, as option 480 does at load (`0x0015C2B8`). At most 8; null and objects that are no solids are ignored. It holds at once |

**Paths (classes 9 to 12)**

| Script ID | Option | Arguments | What it does |
|---:|---:|---|---|
| 1243 | 1330 | a point in the world | finds the **nearest point of the path** (`0x0022F2E0`) and returns a new object of class 188. Its properties: 36 the place, 644 the direction of the path there, 1249 the distance along the path, 1251 the path itself; 1250 is another number of the place (not established) |

**Guards**

| Script ID | Option | Arguments | What it does |
|---:|---:|---|---|
| 415 | 288 | class | adds a class to his **enemies** (`0x00254400`): anyone of it ranks above every other target ([guards.md](guards.md) 4g). Room for 2; more are ignored. The scenes give 61 |
| 417 | 290 | — | empties that list |
| 395 | 268 | situations, four clips | sets his four clips for moving in four directions in these situations, as option 268 does at load, and at once (`0x002535F0`). How a clip is chosen: "Four directions" in [../sly2/guards.md](../sly2/guards.md) (option 244 there). Usual call: situation 13 with 8940, 8938, 8944, 8942 |
| 722 | 735 | path or place, forwards, face, value, flag | on a **list of guard commands** (class 134): appends "follow this path" (kind 6), the same as option 735 ([guards.md](guards.md), the table of command lists). The list grows at its end; nobody starts walking by it. The −1s mean "none". The flag is stored the other way round. The scenes build a list this way and then hand it over with command `0x62` |
| 723 | 736 | object, speed, −1, −1, flag | the same for "go to the object" (kind 7) |

**Characters**

| Script ID | Option | Arguments | What it does |
|---:|---:|---|---|
| 773 | 766 | object or null | he **reaches for the object** with his hand (interaction 5, `0x00154B48`). Null ends it, but only if that is what he is doing |
| 851 | 788 | — | read: the loot he carries, or null |
| 854 | 791 | — | he **loses the loot he carries** (`0x00155F28`). If he has none, nothing happens. Otherwise task event 70 is sent with the loot, the loot is gone, and the saved note of what he carries is cleared |
| 855 | 792 | another character | the two **exchange** what they carry (`0x001561F0`); either may have nothing |
| 1501, 1502 | 1657, 1658 | — | on a **combo** (class 148): puts it into its character's list of combos, or **takes it out** (`0x001399A0`). Out of the list it can't be done. Calling twice does no harm |
| 1685 | 1889 | — | the Panda King (56): **as if L1 were held**, whatever the player does. He begins to load, and keeps a full pack. The limit of 1 s for a full pack still holds |
| 1686 | 1890 | — | ends that. If he is loading, or holds a full pack, and at least one firework is loaded, **he fires at once** (`0x001EA9B8`). 1683 is the number loaded, 1682 the size of the pack ([missions.md](missions.md) 11.7) |

**The rest**

| Script ID | On | Option | Arguments | What it does |
|---:|---|---:|---|---|
| 852 | loot stand (35) | 1273 | loot ID or −1 | **puts this loot on the stand** (`0x0014ED90`). What lay there goes away first; −1 leaves it empty. The choice is kept in the save |
| 628 | explosion (45) | 544 | part ID | looks in the explosion's own list for the emitting part with this ID and returns an object of class 190 for it, or null (`0x001FE950`). Its properties are the part's options; writing one changes this explosion only from then on. The scenes write 644, the direction |
| 290 | music (194, from operation 124) | 153 | number of a piece | **plays this piece on top of the others** (`0x00248130`): the one playing until then stops and waits below it. If the piece is already waiting, it is taken out and goes on at the top. Returns the sound (class 193), or null if it could not start. At most 8 pieces. The scenes give 0, 6, 10, 25 and 36 |
| 291 | the same | 154 | number of a piece | the counterpart: takes the piece off |
| 1168 | screen object (158 to 161) | 1235 | 3 × 3 matrix | **places it on the screen** (`0x00262708`): the first two columns turn and scale it, the third moves it. Every call on the disc only moves it: (0, −215), (450, 350), (320, 240), (−370, 280), (0, 0) |
| 1774 | ship (88) | 2000 | a list of 13 numbers | **replaces its ladder of speed factors by the angle to the wind** (`0x00218FC8`; [vehicles-and-minigames.md](vehicles-and-minigames.md) 7.5.2), from into the wind to running before it |

The three ladders that the scenes set [D]:

| When | 0° to 180° in steps of 15° |
|---|---|
| normal | 0.3, 0.5, 0.743, 0.9, 1.1, 1.2, 1.55, 1.5, 1.45, 1.4, 1.35, 1.3, 1.3 |
| slowed (states 1947 and 1948) | 0.3, 0.5, 0.6, 0.65, 0.7, 0.73, 0.75, 0.75, 0.725, 0.7, 0.675, 0.65, 0.65 |
| some ships at their start | 0.6, 0.7, 0.8, 0.9, 1.1, 1.2, 1.55, 1.5, 1.45, 1.4, 1.35, 1.2, 1.2 |

## 6. Events

As Sly 2 section 6, with new tables [X]:

| Item | Value |
|---|---|
| Signature index | virtual address `0x002EDDC0`: 34 `s32` start positions for events 0 to 33 (0, 1, 2, 3, 4, 6, 7, 8, 11, 14, 15, 16, 17, 19, 22, 25, 28, 29, 31, 33, 34, 37, 39, 40, 41, 42, 43, 45, 47, 49, 50, 51, 55, 56). **No −1 ends it**: unrelated addresses follow |
| Signature types | virtual address `0x002EDCE4`: 55 `u32` type codes, up to the index |

Event *n*'s signature runs from start[n] to start[n+1] − 1. Events 0 to 31 fit inside the 55 type words; event 32's
single position (55) is the first word of the index itself, and event 33 starts past the end, so its signature is
empty [X] [I for how the game treats them].

Handlers on the disc (module-level definitions of the event's symbol as a procedure) [D]:

| Event | Signature | Handlers (parameter count) | Commonest classes of the objects that carry them |
|---:|---:|---|---|
| 0 | 1 | 2,978 (1) | 135, 169, 168, 2, 47 |
| 1 | 1 | 278 (1) | 92, 91, 47 |
| 2, 3 | 1 | 1,216, 1,107 (1) | 134 |
| 4 | 2 | 4,521 (2) | 135, 134 |
| 5 | 1 | 1,881 (1) | 135, 21, 92, 91 |
| 6 | 1 | 1,080 (1) | 135, 21, 116 |
| 7 | 3 | 29 (3) | 58 |
| 8 | 3 | 201 (3) | — |
| 9, 10, 11 | 1 | 32, 1, 2 (1) | 21 |
| 12 | 2 | 227 (2) | 114, 47, 91 |
| 13, 14, 15 | 3 | 57, 85, 1 (3) | 52, 58, 47 |
| 17, 18 | 2 | 844, 572 (2) | 47, 91, 58 |
| 19 | 1 | 88 (1) | 111 |
| 20 | 3 | 1,096 (3) | 169, 168, 170 |
| 21 | 2 | 16 (2) | 169 |
| 22, 23, 24 | 1 | 1,056, 754, 833 (1) | 169, 168 |
| 27 | 2 | 43 (2) | 58, 60 |
| 28 | 2 | **5 (1)**: one parameter fewer | 168 |
| 30 | 1 | 6 (1) | 90 |
| 31 | 4 | 5 (4) | — |
| 32 | 1 | 5 (1) and **5 (5)** | 70, 135 |

Every handler's parameter count equals its signature length except event 28's five handlers (one fewer) and five of
event 32's (four more). As in Sly 2, a procedure binds as many values as it has parameters; a port should bind
missing parameters to "no value" [I]. The type codes are not decoded here (`0x2002` is the commonest, 17 of 55).

**Events 17 and 18: taken into use and given back** [X]. They are about the object as a whole, not about being in the
world. The event's second value is the placement that owns the object, or nothing.

| When | Who gets event 17 |
|---|---|
| the end of a world load, after the restore of the tasks (`0x001FC458`) | every object loaded at top level and every object below it, **whether or not it is in the world** at that moment. Second value: nothing |
| a fresh placement takes a copy from its group's pool (`0x001FBB08` → `0x001FC3A0`) | every object of that copy, with the placement as second value; then the placement itself, with the copy's root as second value (`0x001FBDC8`) |
| script method 948 of characters and guards (`0x0010A520`) | that object: 18, then 17 |

- Copies that wait in a pool of a streaming group are left out at the world load (`0x001FC1F0`). They get 17 when a
  placement takes them.
- **Event 18** is the mirror: a copy goes back to its pool or passes to another placement (`0x001FB710`: the copy's
  objects, then the placement), and the end of the world (`0x001FC6A0`).
- **Adding to the world and removing from it (script methods 42 and 41, commands, option 27) raise neither.** A script
  that needs those must watch script ID 43.
- Class 8 itself skips the plain form of both events; it gets them only with a copy.

## 7. Command scripts (class 135)

Sly 3's equivalent of Sly 2's sequence objects. The body layout is in
[classes/animation.md](classes/animation.md) section 3: an option list, then `s16` command count, then per command
`s8` command ID, `s32` object ID (−1 for none), `s8` flags, `u16` first child, `u16` next sibling, and the command's
arguments. All 5,863 top-level command scripts parse to their declared size (548 more are nested); they hold
196,663 commands, at most 502 in one script, and every script's first command is `0x00` [D].

### 7.1 How a script runs [R]

The commands form a **tree**: the first-child and next-sibling fields are indices into the script's command list
(only their low 11 bits are used; 0 = none). Starting a script makes a **runner** on its first command. A runner
executes a command, then its children in order, then moves to the next sibling. Flag bit 0 is a **wait flag**: a
command that carries it keeps the runner on it until the command's own completion test passes (a dialogue line
ended, a walk arrived, a timer ran out). Commands `0x00`, `0x04` and `0x06` open blocks; several runners can run
side by side in one script, and the script stops when none is left. Time is game time, or the real-time clock
when the script's flags ask for it.

Block structure on the disc [D]: `0x00` and `0x01` occur equally often (13,840), as do `0x02` and `0x03` (1,936)
and `0x04` and `0x05` (1,550); `0x06` and `0x0A` (2,754 each) bracket every conditional, each with exactly one
`0x07` (2,754), optional further branches `0x08` (347) and an optional `0x09` (1,270). The second of each pair
closes the block the first opens [I].

**Conditions** (the first argument of `0x04`, `0x07` and `0x08`) [R; counts D]:

| Kind | Meaning | Uses |
|---|---|---:|
| 1886 (`0x75E`) | always true | 1,114 |
| 1887 | always false | 5 |
| 1888 to 1890 | a test on the object named by the condition's second word (looked up by OID, `0x0017E1B8`), in `0x00226950` [X]: **1888** its +0x54 equals 1. On a task that is the play counter, so 1888 means "the first time this task has been current" [I]. **1889** its mode (+0xFC) is 0, live play. **1890** its mode is 1, being restored (missions.md 4.1a) | 1,673 |
| 1891, 1892 | an alarm of this script is set / is not set | 86, 101 |
| 1894 | no dialogue line is playing | 132 |
| 1895 | a dialogue line is playing | 24 |
| any other value | asks the script's own module (its event handler, with the value) | 1,516 |

### 7.2 Commands

Counts [D]; meanings [R], in our words. IDs not listed occur rarely (fewer than 100 uses) or never and are listed
in section 9.

| ID | Uses | What it does |
|---|---:|---|
| `0x00` / `0x01` | 13,840 | start a block as a new runner (the object ID names the runner) / block end |
| `0x02` / `0x03` | 1,936 | a block that runs when the script finishes / its end |
| `0x04` / `0x05` | 1,550 | repeat the children while a condition holds / end |
| `0x06`, `0x07`, `0x08`, `0x09`, `0x0A` | 2,754, 2,754, 347, 1,270, 2,754 | if: the first branch whose condition holds, else the `0x09` branch; `0x0A` ends it |
| `0x0B` | 2,330 | stop runners: those with a parent, this one, or the one named |
| `0x0C` | 2,970 | wait until none of the named runners is left |
| `0x0D` | 1,557 | rendezvous: the named runners wait for each other |
| `0x0E` | 2,737 | wait until an alarm is set |
| `0x0F`, `0x10` | 411, 206 | set, clear an alarm of this script or of another script |
| `0x11`, `0x17` | 758, 1,691 | stop, start another script |
| `0x12` | 868 | activate one object, by its class (7.3) [X] |
| `0x13` | 1,331 | a job command |
| `0x14` | 674 | set this runner's target object (7.3) [X] |
| `0x15` | 6,171 | call this script's module with message 4 and a value (script hook) |
| `0x16` | 2,134 | play an animation on a character, or apply an animation-segment object to an object (7.3) |
| `0x18` | 5,390 | set the runner's **lookup scope** (+0x1C): later object IDs in this run are found inside that object; −1 restores the script's default (7.3) [X] |
| `0x19` | 5,248 | drive an object's state machine to a goal (snapping when the byte is set) |
| `0x1A`, `0x1B` | 314, 226 | show, hide a screen object |
| `0x1D` | 1,127 | set or ramp the time scale (7.3c) [X] |
| `0x1E` | 3,679 | set a task's state as at a checkpoint |
| `0x1F` | 4,387 | hold or release the player (7.3b) |
| `0x20` | 564 | a **label**; does nothing when reached (7.3) [X] |
| `0x21` | 315 | go to a label of this script (7.3) [X] |
| `0x22` | 5,950 | place the target on an object, or start an interaction (7.3) [X] |
| `0x26` | 46 | a climbing character moves along its pole, pipe or rope to the point nearest an object (7.3c) [X] |
| `0x28` | 15 | give a character a gadget action on an object (7.3c) [X, I] |
| `0x29` | 1,114 | the target puts his hand on an object, or lets go (7.3c) [X] |
| `0x2A` to `0x2D` | 40, 16, 137, 16 | throw, touch, hold or let go, put down (7.3c) [X, R] |
| `0x2F` | 15,281 | wait a random time between a minimum and a maximum |
| `0x30` | 5,135 | walk a character toward an object until within a radius |
| `0x31`, `0x32` | 1,136, 65 | set, clear a flag of the run that the walking commands read (7.3c) [X, R] |
| `0x33`, `0x34` | 955, 348 | walk the target along a path; walk him to a point (7.3c) [X] |
| `0x36` | 1,962 | move a character to an object, or where it stands |
| `0x38`, `0x39` | 5,083, 4,545 | add an object to the world, remove it (fading in or out) |
| `0x3A`, `0x3B` | 132, 149 | show, hide one part of an object (7.3c) [X] |
| `0x3C`, `0x3D` | 93, 99 | switch the solids of one part of an object on, off (7.3c) [X] |
| `0x3E` | 66 | take every object of a class out of the world (7.3c) [X] |
| `0x3F` | 957 | jolt every camera (waits 0.5 s): [jolt-and-rumble.md](../sly1/jolt-and-rumble.md) |
| `0x40`, `0x41` | 715, 469 | rumble the controller; set off an effect (7.3c) [X] |
| `0x43` | 987 | play a sound on an object (7.2a) [X] |
| `0x44` | 15 | stop that sound (7.3c) [X] |
| `0x45` | 23,653 | a camera key: the camera moves from key to key; when the script goes on is in 7.3 [X] |
| `0x46`, `0x47` | 278, 278 | open, close the binocucom |
| `0x4A` | 648 | binocucom camera targets |
| `0x4E` | 35 | wait for a press of one of the named buttons; it draws nothing itself (7.3c) [X] |
| `0x52` | 12,729 | play a dialogue line (line list, quiet flag, sound source, fall-off start and end, volume) |
| `0x53`, `0x54` | 49, 2,011 | stop the dialogue; clear the subtitle |
| `0x55`, `0x56` | 4,222, 3,998 | hold, release a character's talk effects |
| `0x57`, `0x58`, `0x5B` | 135, 680, 170 | the dance: its state, one beat, wait for a music time (7.3c) [X, R] |
| `0x59`, `0x5A` | 155, 27 | push, pop a music track |
| `0x5F` | 1,169 | wait until no dialogue line is playing |
| `0x60`, `0x61` | 1,133, 424 | show, clear a hint |
| `0x62`, `0x63` | 2,441, 353 | give a guard commands |
| `0x68` | 472 | fire an exit |
| `0x69` | 360 | put the player back at the nearest mission waypoint (7.3) [X, partly I] |
| `0x6A` | 79 | put on or take off a costume (7.3c) [X] |
| `0x6B` | 97 | give an object a hit (7.3c) [X] |
| `0x6C` | 172 | show a menu of dialogue choices and go to the label of the one chosen (7.3) [X] |
| `0x6E` | 41 | close the target character's binocucom |
| `0x6F`, `0x70` | 955, 878 | take, release an instance of a placement |
| `0x75`, `0x76`, `0x77` | 389, 1,347, 1,476 | attach an object to another; hold or free an object (7.3c) [X]; turn a character to face an object |

The example dialogue command of section 8 shows the arguments of `0x52`.

### 7.3 Commands traced in the executable

The runner's command switch is at `0x00226EA0`. It reads the command byte and jumps through a 120-entry table at
`0x00326650`. The handlers below are `0x002271C8` (`0x12`), `0x00227454` (`0x16`) and `0x00228CC8` (`0x69`) [X].
"The run's target" is the object that `0x14` sets (runner +0x24). **`0x18` sets a different field, the lookup
scope** (+0x1C, through `0x00226AE8`): every object ID a command names is found by `0x00226770`, which passes that
scope to the OID search (`0x0017E1B8`). So when a group is placed several times and each copy keeps the group's
OIDs, `0x18` picks the copy. With −1 the scope goes back to the runner's default (+0x14). If the object found is
a placement (class 8), its current instance is used (`0x001FBEC0`). Example [D]: the m1_disguise puzzle scripts
2363 / 2377 / 2395 each run `0x18` with their apartment's safe placement (93391 / 93417 / 140048) before
`0x12` 15342 (missions.md 4.1a).

**Which object a command acts on** (added 2026-12-23) [X: `0x00226BE0`, `0x0022BF40`, `0x002273F8`]. Before every command except `0x00` the
runner works out the command's object. The first of these that is set counts:

1. the **command's own object ID**, if it is not −1, looked up in the scope of `0x18`. It holds for this command only. If the
   object is not found, the command has **no** object; the steps below are not tried;
2. the target that `0x14` set **in this runner**;
3. the object that the runner's own `0x00` names, looked up once in the whole world (not in the scope) when the runner starts;
4. the object that the script was started with (script +0x58), if any.

- `0x14` takes its object from its own object ID. It changes this runner only, and with −1 (or an object that is not found) it clears
  step 2, so step 3 counts again.
- **A new runner does not take over the target** of the runner that starts it, neither from `0x14` nor from that runner's `0x00`. A nested `0x00` with −1
  begins with step 4. What it does take over is the **lookup scope** of `0x18`.
- Example [D]: script 2288 has `0x00` with 25; its commands with −1 act on Bentley by step 3.
- Objects in a command's **arguments** are looked up on their own in the scope and have no such fallback.

**`0x20`, `0x21`: label and go to** [X]. `0x20` shares the switch's do-nothing entry (`0x002293DC`). `0x21`
(`0x002277A4` → `0x0022BF08`) searches the script's command tree, children included, for the `0x20` whose argument
equals its own (`0x00226828`) and makes that the runner's next command.

**`0x22`: place** [X] (`0x002277B8`). Arguments: an object, a flag used only for characters, and a flag for the ground.

- If the object is of class 25 and the target is a character, an interaction starts instead. Class 39 has its own
  routine (`0x0027FA30`).
- Otherwise the target takes the object's position and **only its heading**; pitch and roll are dropped. With the
  ground flag set, the position is first dropped onto the ground, looked for from 100 above to 350 below.
- The position and rotation are given to the target's **body transform**, not to its root
  ([transforms.md](transforms.md) 1). The two differ on the truck of world 9 by 600.54.
- If the target has physics, its **velocity and spin become 0** (`0x0023DA68`). It isn't put to rest: gravity,
  constraints and the iced state stay as they were. So this isn't the "put to rest" operation of
  [../sly2/physics.md](../sly2/physics.md) 4.

**`0x45`: a camera key** [X] (`0x00229C40`, `0x0022BB78`): its arguments, the way from key to key, cuts, and how the follow
camera takes over are in [camera.md](camera.md) 5a. The two times after the field of view are **hold** (rest in this pose) and **move**
(the way to the next key's pose). *Correction:* they were called "move" and "stay" here, the wrong way round. For the script it comes
to the same: a key first waits until the run's previous key is over, then starts, and the script goes on **at once**. It is over after hold + move
seconds; with a move of 0 it has no end of its own, and the next key doesn't wait for it. A run whose commands are done stays
until its last key is over. Example [D]: script 2708 places the truck, gives a key of 0 + 7 s, places the truck again in the same
frame, then gives a key of 2.3 + 1.8 s. The command after that runs 7 s after the start.

**`0x6C`: dialogue menu** [X] (`0x00228DE0`; its wait and its result from `0x0022A200`). Arguments: a menu line, a
list of choice lines and a list of labels of the same length. The choice lines this script run has already used are
skipped, and the first three left are shown, with the button masks at `0x00326600`: 0x80, 0x10, 0x20. The command
does nothing if no dialogue object is active (word at `0x0036BB80`; the class-72 object that `0x13` gives control
to [I]). When one is chosen, the line is added to the run's list of used lines (+0x15C) and the runner goes to the label
in the same place of the second list, as `0x21` does. Examples [D]: missions.md 10.12.

**`0x12`, one argument `w`: an object ID, not a class** [X]. The handler finds the object and tests its class in
this order, using the first match:

| Class | What activating does |
|---:|---|
| 21 (trigger shape), 93 (contact trigger) | **as if somebody had just entered it** (`0x0015BF28`): script event 5, then all the steps of entering: task requests, alarms, the script of 491. 93 also plays its sound (`0x0015C958`). Nobody is put on its list of who is inside |
| 39, 40 | applies the checkpoint (`0x00280010`) |
| 24 (exit) | fires the exit |
| **138** | **starts the screen fade** (`0x0017D7D0`), below |
| 77 | takes its group's states set for being used, if it has any, and raises script event 5 (`0x0019E1F8`): a use without a user |
| 113 (thrown item) | sets it off (`0x002775B8`): state 3, or state 5 for an item whose kind (option 1199) is 10. State 3 is also what a hit on it leads to |
| 33, 71, 80 | act together with the run's target, and only when that is a character (class 51): a method of the object with the character (33), `0x001E8E40` (71), `0x001716F8` (80, the safe) |
| any other | raises script event 5 on the object (`0x0013BC80`) |

**Which of them are needed** [D]: over all worlds the 876 commands go to 138 (669), 40 (69), 80 (36), 71 (31), 33 to 35 (51: a stand and a
carry-use point act like a use point), 133 (13) and 47 (7; both only event 5). **None goes to 21, 24, 39, 77, 93 or 113.**

Script 2061's argument 2062 is a class-138 object, so that command **starts a screen fade**. Class 138 (863 bodies,
group `h_macro` and others) is the Sly 3 form of Sly 2's fade object [R]. It holds three colours and three times:

| Option | Field | Meaning [R] | Commonest values [D] |
|---:|---|---|---|
| 1074, 1075, 1076 | +0x40, +0x44, +0x48 | start, middle and end colours (red, green, blue, alpha from the lowest byte; alpha 128 = opaque) | 0x01000000 ×764; 0x80000000 ×494; 0x01000000 ×780 |
| 1077, 1079, 1078 | +0x4C, +0x50, +0x54 | the fade-in, hold and fade-out times in seconds, in field order [X] | 0.02 ×295; 0.05 ×295; 0 ×305 |
| 1080 | +0x5C | drawing order (1 ×835, 2 ×27, 0 once), below | |

Starting does nothing while the fade's in-world flag (bit 0 of byte +0x2F) is set. Otherwise it writes the game
time (`0x0036BB98`) to +0x58 and adds the object to the world [X]. While in the world, the fade
covers the screen. Over the first time it blends from the start colour to the middle colour, then holds the middle
colour, then blends to the end colour over the third time. When all three times have passed, it removes itself
[X: `0x0017D1D8`, `0x0017D270`]. More [X unless marked, 2026-12-23]:

- Each of the four channels changes in a straight line. The fade runs on the **game** clock, so a pause holds it.
- It is a flat colour over the whole picture of every player's view. Kind 1 is drawn last in the view, over the whole 3-D picture;
  kind 0 is drawn before it; kind 2 moves further back in the order while a screen movie of priority 32 or more is
  shown (the wipes have 32). The HUD and the menus are drawn over it [R].
- An end colour that is still opaque does not stay: the fade goes when its time is over. Fades of that kind (3626, 3765: held 3 s)
  cover until something else, such as an exit's wipe, takes over [I].
- *Usual values* [D]: black with alpha 1 to opaque black in **0.2 to 0.5 s**, held **0.2 to 0.6 s**, and back in 0.2 to 0.5 s: a cut hidden in
  black. White instead of black: 3301, 3615, 3790, 3791. Long ones: 3294 and 3505 (3 s, held 4 s), 3320 (4 s, held 8 s).
- **6225 and 6227** stand in every character's own data: a white **flash**, 60 % and 25 % opaque, that rises in 0.02 s, stays
  0.05 s and is gone at once.

**`0x16`, arguments `wwb`: animation, object, flags; the command's flag byte makes the run wait** [X: `0x00227454`, `0x00156578`,
`0x00136908`; rewritten 2026-12-23]. 2,134 uses.

*On a character (class 51 to 57):*

- The first argument is the ID of a **clip or a state machine** (class 132), looked up nearest to the character; −1 ends what he
  is playing. A state machine starts in its own first state.
- The character goes into the state "script clip" (5): whatever he was doing ends, and the player has no say. His clip is
  replaced. The clip's root motion moves him.
- **Blending in: always**, because the command sets the flag 1 itself. Each joint starts from where it is and turns to the clip's (moving) goal
  with three-value smoothing: 15 rad/s, 0, 0.5 s, plus the goal's own speed. From then on it is locked to the clip. That is no
  fixed time: it takes √(angle ÷ 15) seconds, so 0.18 s for half a radian and 0.26 s for one. Positions: 1,500 units/s, 0, 0.5 s in the same way
  ([../sly1/physics.md](../sly1/physics.md) 4.3, which also has the options that scale it) [R for "positions"].
- A clip that has a marker **461** arrives in time: the joints are on it by that marker at the latest.
- **When the clip ends** he goes to standing (state 0) by himself, and the standing clip is blended in the same way [X for Bentley, I for the others]. If
  the player was not held by `0x1F`, he has control again at once.
- **A clip that loops or holds never ends** (flags below). He goes on with it until another command gives him something else to
  do (a clip, a walk, −1), or **until the run stops, if the run was waiting for it**: then he goes to standing. If it was not
  waiting, he keeps the clip after the script is over.

*On anything else:* the first argument is a clip (class 130). It is applied to the object if that is a solid (class 47 to 67 and others), otherwise on its own,
to the objects that it names. Here the flag 1 is only set when the script gives it: without it the parts **jump** to the clip.
At its end a clip that neither loops nor holds is taken away; the parts stay where it left them unless another clip has
them. A run that waits, waits until then, and takes the clip away if it is stopped itself.

| Flags | Uses with waiting, without | Meaning |
|---:|---|---|
| 0 | 782, 147 | once, no blend (on a character: once, blended) |
| 1 | 396, 121 | once, blended |
| 8 | 237, 14 | loop, no blend |
| 9 | 430, 203 | loop, blended |
| 33 | 16, 0 | hold at the end, blended |
| 4 | 5, 0 | as 0, and the parts are put on the clip in the same moment |

*Segments.* A clip has no "from … to" here: it plays from its beginning, at its own speed (its speed and difficulty options). Where a
scene needs a start, a loop and an end, these are three clips in three commands: the first with 1 and waiting, the loop with 9 in a block of its own or
without waiting, then the end with 1. Each one blends into the next. Of two clips on the same joint the one with the higher
priority drives it; with equal priority, the newer.

**`0x69`, no arguments: acts on the run's target** [X]:

- If the target is a character (class 51), `0x001528E0` runs. It does nothing in two cases: one particular game
  mode (mode 1 with sub-state 35), or when the character's test at `0x001569B8` is set. Otherwise it looks up
  entry 42 with `0x002459F8` and starts it (`0x00244F08`) [I: a sound or screen effect]. Then it does the same as
  for a job.
- If the target is a job or the player record's owner (class 49), the player record is found (`0x001F4A80`,
  records of 4,544 bytes from `0x0036E740`), and `0x00168670(record, 0)` runs.
- `0x00168670` stores the game time in the game state and in the record (+0x444). In mode 1 it also counts (+0x440)
  and broadcasts task event 79. It then gathers up to 16 class-120 waypoints in the world. It keeps those that are
  active (`0x00282750`) and whose mask +0x1A0 shares a bit with the player's mask (default 255). Kinds 0 and 1 are
  candidates. Kind 2 is skipped. Kind −1 is kept as a fall-back, used only when no other candidate is found. It
  then takes the nearest one. It hands that waypoint, and a point 300 × a returned scale above it, to
  `0x00222C50`.

*Interpretation:* `0x69` **returns the player to the nearest suitable mission waypoint**. It is a reset used after
falls and failed sections [I]. The record field names are not established.

### 7.3c The remaining commands in use [X]

Read from the command switch (`0x00326650`) and from the table that decides when a waiting command is over
(`0x00326810`). "Waits" means: when the command's wait flag is set. The target is the runner's target character. Words
are in the order of the arguments.

| ID | Arguments | What it does | Over when |
|---|---|---|---|
| `0x1C` | screen object (class 158), kind | shows the message card 9904 (in every use), and the run waits for the player's answer. Kind (77 uses: 1 ×37, 2 ×5, 3 ×7, 4 to 6 ×8 each, 7 ×4): **1** asks whether to play the next part with the 3-D glasses (square: with, triangle: without) and is skipped while a certain flag of the game state is set; **2, 3**: square starts a load through `0x00289198` (which world was not followed), triangle goes on; **4 and up** close with X. The game is paused while the card is up. Buttons count only 0.1 s after the card has opened [X: `0x002276DC`, `0x00222E48`; texts 147 to 153 for kind 1: I] | the card is closed |
| `0x1D` | start, slope, curve, lowest, highest, seconds | sets the time scale (below) | the seconds have passed |
| `0x23` | — | cuts the camera: no blend to the next view [R] | at once |
| `0x26` | object, distance | the target, while on a pole, pipe or rope, moves along it to the point nearest the object | he is within the distance, measured along the curve |
| `0x28` | object, gadget (class 148) | the target uses that gadget on the object. −1 as object: with no object [I for "uses"] | no such action is running |
| `0x29` | object, or −1 | the target reaches out and keeps his hand on the object; −1 lets go (below) | his hand is there; −1: at once |
| `0x2A` | object, place | the object fades in within 0.25 s in the target's hands and he throws it to the place [I for the throw; R] | his interaction is over |
| `0x2B` | object | interaction 9 with the object; −1 ends it | his interaction is over |
| `0x2C` | object | ends his reach and holds the object; −1 lets go of what he holds [R] | at once |
| `0x2D` | object | reaches for the object and puts down there what he holds [R] | the reach is over |
| `0x31`, `0x32` | — | set, clear the run's flag. While it is set, characters walk without avoiding others [R] | at once |
| `0x33` | path, direction, run, stick, clip | walks the target along the path to its end (below) | he is at the end of the path |
| `0x34` | object, radius, run, stick, clip | walks the target to the object (below) | he is within the radius |
| `0x35` | object, a number, distance | only for a target in interaction 8: he is steered to the object | he is within the distance, height ignored |
| `0x37` | object, a, b | launches the target in a jump to the object. a shapes the arc, b is his own control in the air [R] | no jump is under way |
| `0x3A`, `0x3B` | object, part | shows, hides the meshes with that part ID. −1 as object: the object of the lookup scope | at once |
| `0x3C`, `0x3D` | object, part | the same for the part's contact shapes | at once |
| `0x3E` | class | takes every object of the class out of the world | at once |
| `0x40` | seconds, pattern | rumbles the first controller: [jolt-and-rumble.md](../sly1/jolt-and-rumble.md) | the seconds have passed |
| `0x41` | object, second object, scale | an effect object (class 45) is set off; any other object bursts. The second object is where it comes from | at once |
| `0x42` | object, second object, value | sets how far a character's eyes are closed: 0 open [R] | at once |
| `0x44` | sound | stops the sound the runner keeps, if it is this one; −1: any | at once |
| `0x4B` | value | the zoom of the runner's binocucom | the zoom is close to the value |
| `0x4D` | object (class 50) | changes who is on the binocucom's screen, only while it is open | the binocucom is open again |
| `0x4E` | buttons, object (class 49) or −1 | below | below |
| `0x4F` | state | nothing: only a wait | the target's movement state has this number |
| `0x50` | — | shows the title | it is gone |
| `0x51` | object (class 49) | nothing: only a wait | neither player controls the object |
| `0x57` | state 0, 1 or 2 | the dance's state, with the beats that follow it as prompts | at once |
| `0x58` | music time, button | one beat of the dance | the music has reached the time |
| `0x5B` | music time | nothing: only a wait | the music has reached the time |
| `0x5C` | object, state, clip, snap | Murray (class 53) holds an object up: his state 6. The object's machine and his own go to the state; −1: neither | he is in state 6 and his machine has reached the state |
| `0x5D` | — | Bentley (class 54): **presses triangle for him and keeps it down** (`0x0022AE74`), below | he is in state 8, with a bomb in hand |
| `0x5E` | — | lets go of triangle for him (`0x0022AE80`) | he is no longer in state 8 |
| `0x6A` | costume part, or −1 | the target changes into the costume; −1 takes it off (below) | the change is over |
| `0x6B` | object, kind, amount, flag, attacker | gives the object a hit, exactly as a contact would; −1 as attacker: the script | at once |
| `0x6D` | — | the Guru (class 55) lets go of his mount, if he has one [I] | at once |
| `0x72` | placement | gives the placement's present instance back, so that the placement no longer holds it | at once |
| `0x73` | 0 or 1 | clears the dialogue menu: its three buttons stay without a line | a choice is made; with 1 also when the time is up [I] |
| `0x74` | object, flag | Bentley takes out his ability 13 and aims it at the object | he has used it, or 10 s have passed |
| `0x75` | object, new parent or −1, flags | attaches the object to the parent. −1 frees it. 3 keeps its place in the world [I] | at once |
| `0x76` | object, linear, angular, contact mode, bits | below | at once |

- **`0x33`, walk along a path** (`0x00227E88`, over: `0x002299CC`) [X].
  - *Arguments.* The path is an object of class 9. Direction: 1 walks toward its end, 0 toward its start. Run: 1 is
    as if R1 were held. Stick: how far the stick is pushed, 1.0 fully. Clip: a clip that plays on him while he
    walks, −1 none. So `(68615, 1, 1, 1.0, −1)` runs to the end of path 68615, and `(50588, 1, 0, 1.0, 35157)` walks
    there with clip 35157.
  - *What is seen.* First his present walk, reach or gadget action ends. He starts from the point of the path nearest to
    him, not from its beginning. He heads for a point 200 further along the path. When he is within 40 of that point,
    it moves on by another 200, but never past the end. He finds his way there over the walk grid, as guards do, and is
    steered as if with the stick: fully pushed when the next point is more than 100 away, less when nearer.
  - *Over* when his point is the end of the path (to 10 units) and he is within **40** of it, height ignored. Then the
    walk and the clip end. A closed path has no end, so there the command never ends by itself.
- **`0x34`, walk to a point** (`0x00227F78`, over: `0x00229A38`) [X]. The same walk, straight to one point, and the
  same last three arguments. The radius takes the place of the direction. If the object is a path, its point nearest
  to him is meant. *Over* when he is within the radius, height ignored. On the disc the radius is 40 (336 uses), 240
  (8) or 125 (4). [D]
- **Both walks:** there is **no time limit**. A character who is blocked holds his script until he arrives. The walk
  also counts as over if something else takes it away: another script gives him a command that takes hold of him, or
  a player gets control of him. If the runner retires during the walk, it ends too (7.3a). All uses have the wait
  flag. [X] [D]
- **`0x29`, hand on an object** (`0x00227AF8`, over: `0x00154DA0`) [X].
  - With an object he starts interaction 5, the reach. It is over when his hand is within **5** units of the point he
    reaches for, the reach has got that far in its own course, and its earliest time has passed. If he is no longer in
    interaction 5, it is over as well. There is no time limit. How long a normal reach takes was not traced.
  - The script goes on then, **but the hand stays there**. It is taken away by `0x29` with −1, by another
    interaction or a walk of `0x33` / `0x34`, or when the runner retires.
  - With −1, or an object that isn't found, the reach ends and the command is over at once. The arm's way back isn't
    waited for. The scripts put a `0x2F` after it for that. Typical [D]: reach for 50171, wait 0.2 s, set the
    machine 68296 going, wait 0.4 s, let go.
- **`0x1D`, time scale** (`0x0022A430`, over: `0x00229758`) [X].
  - *Arguments:* six numbers: start, slope, curve, lowest, highest, seconds. With *u* going from 0 to 1 over the
    seconds, the time scale is start + slope × *u* + curve × *u*², kept between lowest and highest. With 0 seconds,
    *u* is 1 at once.
  - The scale is set when the command starts and again in every frame that the runner waits on it. It is *over* when
    the seconds have passed, so with 0 seconds at once. The last value stays. When the script stops, the scale goes
    back to 1.
  - The seconds are counted on the script's clock, which slows down with the scale. **While the scale is 0**, the script
    counts on the clock that keeps running, otherwise it could never go on.
  - *On the disc* (1,541 with all group copies) [D]: 1,389 have 0 seconds and set one value: 1.0 477 times, 0 243 times,
    0.5 155 times. The others are ramps such as (1, −0.75, 0, 0.25, 1, 0.15): from 1 to 0.25 in 0.15 s.
- **`0x6A`, costume** (`0x00228D20`, over: `0x0022A1E0`) [X]. Correction: this isn't a movement. The argument is one
  of the costume parts that the disguises put on too ([gadgets.md](gadgets.md)): 1881, 1882, 1884, 14502, 14535; −1
  takes the costume off. [D]
  - He goes into movement state 16 and plays its clip. The clip's event 1879 swaps the parts. The change is **over when
    state 16 ends**, which confirms the end given here before.
  - It is over at once, without a clip, if he already wears it, if he isn't in the world (the parts are swapped at
    once), or if the target can't wear costumes.
  - **A scene takes Sly's costume off.** When the target is Sly and the runner hasn't used `0x6A`, these commands
    remove his costume at once, without a clip, before they start: `0x16`, `0x26` to `0x28`, `0x2A` to `0x2E`,
    `0x30`, `0x33` to `0x37`, `0x5C` to `0x5E`, `0x64` to `0x67`, `0x6B` to `0x6E`, `0x73`, `0x74`. A script can
    choose otherwise with script ID 742, but none on the disc sets it. [D]
- **`0x5D` and `0x5E`** (correction 2026-12-23: not only waits). The run is noted on Bentley as his driver, and from `0x5D` until `0x5E` it holds
  the triangle button down on his own controls, on every frame. The rest is what triangle does for a player: he takes out his ordinary bomb and goes into
  state 8; when the button is let go he puts it down and leaves the state. No marker, door or arrival event takes part. [X]
- **His ordinary bomb** is ability **4** (set when he is created), not item 6, the Trigger Bomb. Only abilities 6, 10 and 13 wait for a second press [X].
  Number 4 has a fuse: it blinks for **1.8667 s** (clip 147757; a second path of its machine has 2.3667 s, clip 147759; which of the two follows putting down
  and which throwing was not traced), then goes off by itself: contact kind `0x100`, 20 points, radius 300 [D]. The Trigger Bomb does 100.
- **`0x4E`** is a wait, not a drawing. It is over as soon as any one of the named buttons is newly pressed. The press is
  used up. With a class-49 object, its controller is read, otherwise the first player's. The low bits `0xF0` of the mask
  are stored in a global word while it waits, and nothing was found that reads it. So the text on screen comes from a hint
  or a dialogue line of the script. Masks on the disc: 2048, 512 (L3 in the training) and 240 (any of the four action
  buttons, for the contest of [missions.md](missions.md) 9.8). [D]
- **`0x76`, hold or free.** Linear and angular are the two constraints of the shared physics options (33 and 34): 0
  free, 1 held; −1 leaves the value. The contact mode is script ID 387, −1 leaves it. The bits: 1 and 2 set and clear
  script ID 951 (the object ignores hits), 4 and 8 set and clear script ID 389 (it is hit but loses nothing), 16 stops
  it (velocity and spin 0). So `(26, 1, −1, −1, 16)` stops Murray and holds him where he stands, and `(26, 0, −1, −1, 0)`
  frees him. [D for the uses, I for "ignores hits"]
- **Counts** (all copies in all worlds; group copies repeat) [D]: `0x2B` 16, `0x37` 38, `0x42` 220, `0x44` 15, `0x4B` 78,
  `0x4D` 49, `0x4F` 83, `0x50` 5, `0x5C` 28, `0x5D` and `0x5E` 22 each, `0x6D` 38, `0x72` 49, `0x73` 12, `0x74` 4. The dance
  is one script, 2464 in Venice.

### 7.3d When a command can't start [X]

- **The rule: a command that can't start does nothing and holds nothing.** The runner then asks the usual question,
  whether the command is over. The tests of 7.3c say yes when the thing they ask about isn't there. So the script
  goes on in the same frame. There is no error, no time limit and no jump to the end of the script.
- This covers a runner without a target, a target that isn't a character (class 51), and `0x33` with an object that
  isn't found or isn't a path. `0x34` with an object that isn't found aims at the place where the character stands,
  so he has arrived at once.
- `0x30` with an object that isn't found is over at once.
- One exception was found: `0x5C` with a target that isn't Murray does nothing, but its test never says yes.
- **Nothing asks whether the character is able to.** None of the commands `0x29`, `0x30`, `0x33` and `0x34` tests his
  health, whether he is knocked down, or whether he is in another movement. The order is given all the same, his present
  interaction ends, and the script waits until he has done it. If he can't move for a while, he sets off afterwards.
- **Out of the world:** an object is found by its ID even when it isn't in the world [X]. Such a character doesn't
  walk, so the script would wait [I]. The scripts add their characters with `0x38` first. [D]
- **Without the wait flag** the runner goes on at once, whatever the command does.
- **The test is asked at once**, in the same frame as the start. If it says yes, the next command follows in that frame.
- *For a port:* a command that isn't built yet must still hold its runner for as long as its own end takes. Skipping it
  shortens the scene. [I]

### 7.2a Commands `0x2E` and `0x43` [X; R for argument names]

- **`0x2E` (`www`: animation, prize object, value)** awards a **prize**: the handler (`0x00227C64`) finds the
  objects and calls `0x00154EF0`. In 2363 it is `0x2E (7335, 139920, 1180)`:
  Bentley's prize animation 7335 on the prize placement 139920, with 1180 [I: the third word's meaning]. Then
  the script removes the prize.
- **`0x43` (sound, object, fall-off start, fall-off end, three floats)** **plays a sound on an object**. The handler
  (`0x0022846C`) calls `0x0025DB38`, and the runner keeps the sound, so it is stopped when the runner retires
  (7.3a). The three floats are volume, pitch offset and a third value [R]. In 2363 it is `0x43 (490, 93391, 300,
  3000, 0, 0, 1.0)`: sound 490 at the door. `0x44` stops it.

### 7.3a When a script ends, and what a runner releases [X]

- **A runner retires** when it runs past its last command and is not waiting (`0x00226D00`), when `0x0B` retires
  it (all runners with a parent, this one, or the one named), or when its script stops.
- **Retiring a runner** (`0x0022B930`) runs the root's finally block (the `0x02` block named by its first
  argument) and then releases everything the runner holds:
  - its clip (`0x0022B678`);
  - a script it waits on, which is stopped (`0x0022B6E0`);
  - its screen object;
  - held talk effects (`0x55`);
  - its binocucom;
  - any guard job started by `0x33` / `0x34`;
  - the player-control lock (`0x0022B238`);
  - **its pause from `0x1F`** (`0x0022B290`, off);
  - its sound and its camera keys (`0x0022BEE8`).

  **A `0x1F` hold belongs to the runner that issued it** and is released when that runner retires.
- **A script stops** (`0x00226050`, which retires every runner) when:
  - **no runner is left**: the script update (`0x00225130`) checks after running them;
  - `0x11` names it;
  - its script method 583 is called (`0x00108A18`);
  - a runner that waited on it retires;
  - the world resets (`0x0025BD68`).

  **A task closing, stopping being current, or its job ending does not stop the task's script by itself.**
  Task modules stop scripts explicitly, for example 2241's event 24 calls 583 on 2233.
- **For 2142.** A runner that loops for ever (`0x04` with condition 1886) keeps the script alive until the
  script is stopped by one of the paths above. `0x1F (1, 3)` is released when the runner that issued it
  retires, not when the loop ends. No `0x11` in v_ext and no 583 call names 2142 [D]. So unless one of its
  own runners retires the loop with `0x0B`, it runs until the world unloads [I].

### 7.3b What `0x1F` holds [X, partial]

- `0x1F (on, kind)` (handler `0x0022778C` → `0x0022B290`) pauses the game **for one player record**. The
  runner keeps the pause state (+0x3C), the kind (+0x40) and the player index (+0x44). The player index is the
  run's target's +0x130 when the target is a player owner (class 49), else −1, meaning both players.
  - Switching on calls `0x001A93C8` and `0x001A94A8`; switching off calls `0x001A9420` and `0x001A94F0`.
  - A second `0x1F` with a different kind releases the old one first.
- In each player record (4,544 bytes from `0x0036E740`), a hold (`0x001A9630`):
  - adds 1 to the **hold count** at +0x1180, which game-object method **1000** reports (missions.md 4.2);
  - adds 1 to a per-kind counter: **bit 1 → +0x1188** (the first such hold also calls `0x001C4F70` on
    `0x00370AC8`), **bit 2 → +0x118C**, bit 4 → +0x1190;
  - adds 1 to +0x1184 through the second routine;
  - then refreshes the record (`0x001A97B8`), which reconnects or disconnects the record's input objects
    (+0x1108, +0x110C, +0x1110) depending on the counts.
- **What the bits cover.** Correction: bit 1 is not the controller input.
  - Any hold, whatever its bits, raises the hold count, and that count is what holds the player.
  - **Bit 1** shows the subtitle and letterbox box. **Bit 2** only has its own counter; its use was not traced.
  - **Bit 4: hits still count.** The crew's hit routine refuses a hit while the hold count is above 0, unless the bit 4
    counter is above 0 too (`0x001C34B0`, with `0x001A9478` and `0x001A9600`).
  - On the disc the kinds of `(1, kind)` are 3 (3,290 uses), 2 (168), 1 (127), 0 (75), 7 (43), 4 (10), 6 (5) and
    5 (4) [D]. So **under the usual hold, `(1, 3)`, hits on the player do not count**; under 4 to 7 they do.
- A hand-off with `0x13` changes the record's controlled object (+0x110C) but does **not** change the hold counts.
  The refresh after a hand-off still applies them, so a hold that is never released should keep blocking the new
  character too.
- **For 2142.** The game lets the player control Carmelita (via `0x13`) and later leave the safe house, so
  2142's hold must be released before then. The runner that issues it most likely retires: the forever loop runs
  in a separate, spawned runner (`0x00` starts a new runner), so the issuing runner can finish while the loop goes
  on (7.3a). A port should check the script's runner tree rather than assume the loop holds the pause [I].

### 7.4 Module environments and copied groups [X] [D]

- **Each group's script block is loaded once per world load** (`0x002499F0`). Every module is evaluated once, which
  gives it one set of top-level variables.
- **The objects of a group's first copy share that set** (`0x00150690`, `0x00249B78`). A module that a placement
  attaches (`0x001FA778`) looks up names it doesn't define among the variables the object had before.
- **Later copies get a set of their own** (correction; matches the Sly 2 finding) [X]. When a group has more than one
  instance, each further copy starts with the values the first copy's variables have at that moment
  (`0x001507E0`). Procedures in the copied set use the copied variables, not the first copy's.
- Instances taken from a placement's pool (script ID 825, command `0x6F`) work the same way (`0x001FBB08`).
- So **each copy gets its own copy of the module's top-level variables**, cloned from the first copy's frame
  at the time of cloning. The first copy keeps the frame of the block load. For v_gauntlet's `generator_rig`
  (2 instances, taken by placements 139785 and 140134), the spawner's s1856 / s2324 … are separate per copy, and
  each copy's event 0 `set`s its own. A port must copy the variables for every object copy and every pool instance,
  rather than sharing them.

## 8. Test vectors

All from v_apt (world 5, decompressed SHA-256 `4b8beaf0de21ccf5a3694b9feced105a6dd0a970bcd09be5f1adeccb05f3f017`,
8,320,220 bytes) [D]:

- 22 groups carry scripts, 211 modules.
- Group 9 (`v_macro`) has 144 modules; its script block's module count is at `0xCCA5C`. Its module 1 starts at
  `0xCCC65`, 40 bytes, first bytes `1d 8f 1d 82 96 00 00 00 00 1d 8e 9d 16 d8 04 00`, text form
  ([../sly1/scripts.md](../sly1/scripts.md) 10) of 61 characters with SHA-256
  `c78f88fc85964cd9651fbaa92835f5290759948ef77dcf3c3ba0ae1bbc75e83e`. The handler of event 0 gets option 290 of the
  object from 124 and calls it, as a method, with 46. Object 2055 (class 2) names this module.
- Group 9, module 117 at `0xDA05F`, 63 bytes, text form of 101 characters with SHA-256
  `6b6c368d24932154f7700999cc5c32fc02d792c7e3616fccac38fd9542821801`, named by object 2447 (class 169).
  Event 24 reads the object's option 1295, then that object's custom property 2717 (a procedure), and calls it with
  the object, 140196 and the list (140197).
- Command script OID 2088 (class 135, group `v_macro`; record header at `0xEAA2A`, bytes `01 01 00 03 00 87 00 28 08 00 00
  ff ff 50 00 00 00`: mode 1, world filter (3), class 135, OID 2088, no module, size 80; body at `0xEAA3B`) has no
  options and 4 commands:
  `0x00` (argument 0, first child 1) → `0x2F` (wait flag, an 8-byte time range and −1) → `0x52` (wait flag; line
  list (1587), quiet 1, source −1, fall-off 300 to 3,000, volume 1.0) → `0x01`.

Whole disc [D]: 11,007 modules; 178,038 operation calls of 116 IDs; 6,924 quote heads; 5,863 top-level command
scripts with 196,663 commands.

## 9. Open questions

- Which game state the factor of operation 110 comes from, and the fixed objects returned by 104, 105, 124, 126 and 145 (only
  their option classes are known).
- The six game operations whose argument rules changed from Sly 2 (4.2): whether their meanings changed too.
- The event type codes; what the game passes to event 28's and event 32's handlers whose parameter counts differ.
- The finer points marked [I] in 7.3c. Never used on the disc: `0x25`, `0x27`,
  `0x48`, `0x49`, `0x4C`, `0x64` to `0x67`, `0x71`.
- Whether Sly 3's option lookup on duplicate entries is still the binary search of Sly 2 (assumed).
