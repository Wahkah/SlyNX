---
id: sly2-behaviour-sequence-commands
title: Sly 2 sequence commands (class 114), full table
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316: every class-114 record of rows 8 to 16 (episodes 2, 3 and 4) read
      option by option (2026-12-22)
    used_for: argument lists, argument order, use counts and which commands never occur in those nine worlds [D]
  - kind: executable
    what: >-
      SCUS_973.16 (SHA-256 a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73), option table at
      0x2AC880, entries 625 to 716 (handler address and argument count of each)
    used_for: argument counts and handler addresses (0x106A80 for 625 up to 0x10A6D8 for 716) [X]
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release/scpt.cpp, scpt.h, murraycarry.cpp
    used_for: what each command does and what it waits for [R]
  - kind: disc
    what: "every class-114 record of all 43 worlds (2026-12-23)"
    used_for: flags of 647, 668 and 669, and the table of sequences that hold on walks and jumps [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce, Sly2-Release/scpt.cpp, gang.cpp, jtthrow.cpp, jump.cpp (2026-12-23)
    used_for: 632, what placing ends, jumps [R]
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 sequence commands (class 114), full table

How a sequence is started, stopped and signalled is in [dialogue-and-voice.md](dialogue-and-voice.md) 2. This file
lists every command a sequence can hold. Meanings are [R] unless marked; argument lists and counts are [D], argument
numbers were checked against the executable's option table [X].

## 1. Rules that apply to all commands

- A sequence is a list of commands run in stream order. Each command either finishes at once or holds the run until
  its condition is met.
- **Runs.** A sequence starts with one run. `625 … 626` marks a block that becomes a second run, working beside the
  first; the first run skips past the 626. The sequence ends when all its runs have ended.
- **Default object.** Where a command takes an object and the value is −1, it means the run's *current object*
  (command 633) or, if none was set, the object that started the sequence.
- **Lookup context.** Command 637 names an object inside which later object numbers of the run are looked up first.
  It is needed where a placed copy contains parts with the same numbers as another copy. −1 goes back to the
  sequence itself.
- **No-wait flags.** Where an argument is called "no-wait", 0 holds the run until the action is over and 1 goes on
  at once.
- While a run drives a playable character, the player's stick and buttons do not reach that character.
- Ending or stopping the sequence undoes what its runs hold: a pause (643), the camera (682–684), scripted clips,
  reach poses, held talk effects (697).

## 2. Flow, signals and time

| Option | Arguments | Uses | What it does |
|---:|---|---:|---|
| 625 | name | 273 | start of a parallel block, under a name |
| 626 | none | 273 | end of the block |
| 627 | name | 55 | stop the block with that name; −1 stops the run itself |
| 628 | list of names (up to 4) | 77 | wait until all named blocks have ended |
| 629 | signal, consume flag | 148 | wait for a signal (dialogue-and-voice.md 2.1) |
| 630 | signal, sequence | 43 | send a signal; −1 = this sequence |
| 631 | sequence | 15 | stop another sequence |
| 632 | character | 78 | **the character becomes the player**: he takes the controller from the previous player character and keeps it after the run and the sequence have ended (missions.md 4.3) [R; D for the record] |
| 633 | object | 108 | set the run's current object |
| 634 | value | 579 | raise event 4 with this value on the sequence's own script module |
| 636 | sequence, starter, no-wait | 148 | run a sub-sequence |
| 637 | object | 238 | set the lookup context |
| 641 | factor | 126 | clock rate for the sequence. 0 makes it run on real time, so it keeps going while the game is paused |
| 642 | task, state | 485 | ask a task for a state (missions.md 3.1) |
| 643 | on, kind | 557 | pause the rest of the game (kinds 0 to 3) until switched off or the run ends |
| 644 | name | 54 | a label |
| 645 | name | 26 | go to the label (must be in the same block) |
| 646 | name, value | 4 | go to the label if a game-wide story value equals the value. That value is always 0 in the reference, so the jump happens only for 0 |
| 660 | seconds, object to face, object | 1,163 | wait that long. With an object to face, the character turns to it while waiting |
| 693 | state, object | 4 | wait until the character is in this movement state (0 = standing on the ground) |

## 3. Moving and posing characters

| Option | Arguments | Uses | What it does |
|---:|---|---:|---|
| 635 | clip, object, no-wait, flags | 480 | play a clip on the object (animation.md 2). On a playable character it is a scripted animation |
| 638 | object, state machine, goal, no-wait, at once | 264 | send a state machine to a goal. State machine −1 = any of the object's that knows the goal. With "at once" it jumps there and does not wait |
| 647 | target, flag, object | 842 | put the object at the target's position and heading, with no speed. If the target is a crawl space (class 27) the character is put into the crawl there. See "What placing ends" below |
| 651 | target, distance, no-wait, character | 2 | a climbing character moves along its pipe to the point nearest the target |
| 654 | target, character | 212 | reach out to the target with a hand (levers, keypads, doors) and hold; −1 lets go. Holds the run until the pose is reached |
| 657 | object, character | 81 | put an object into the character's hand; −1 lets go of it |
| 659 | clip, object, text, character | 32 | the "prize" pose: the character holds the object up while the text is shown; waits for the end |
| 661 | target, speed share, arrival distance, no-wait, character, animation | 200 | walk to the target (walking gait) |
| 662 | the same | 168 | go to the target at the run gait |
| 663 | none | 4 | set a mode used by the two commands below |
| 665 | curve, direction, walk flag, speed share, character, animation | 14 | follow a curve |
| 666 | target, arrival distance, walk flag, speed share, character, animation | 13 | walk to the target round obstacles (path finding) |
| 667 | target, speed share, arrival distance, no-wait, character | 12 | in a crawl: crawl to the target |
| 668 | target, own-control flag, landing pose, no-wait, character | 52 | jump to the target and wait for the landing (details below) |
| 669 | target, share, share, no-wait, character | 3 | launch the character to the target as a pad would: elevation share, air-control share. The run goes on at once, whatever the no-wait flag says [R] |
| 705 | object, goal, value, flag, character, flag | 14 | Murray holds an object up (lifting a gate or a lever) until his state machine reaches the goal |
| 706 | character | 3 | hold Bentley's ability button (Triangle) down until he is in his ability state. Used to make him throw a bomb in a scene |

**How a walk is driven** (661, 662): the character is steered straight at the target. The stick share is the
command's speed share × (0.25 + 0.01 × distance), the bracket limited to 1, so the character slows down over the last
75 units. The walk is over when the **horizontal** distance is less than the arrival distance (25 in most uses [D]).
Nothing in the command gives up: a blocked character holds the sequence for ever, so an implementation needs the
geometry on these routes to be passable, or a time limit of its own [I].

**How a jump is driven** (668, 669; added 2026-12-23) [R unless marked].

- 668 makes the character jump so that he comes down on the target, dropped to the floor from 100 above to 150 below
  it. Without a target he jumps where he stands. The run waits until his jump has ended, that is, until he has landed.
- Its second argument, 1, leaves the character's own air-control setting alone. Its third is for Sly only: which of the two
  landing poses he uses, 1 the deep one, −1 chosen by the height of the fall as in play. On the disc the pairs are
  (0, −1) 329 times, (1, −1) 23 and (1, 1) 13 (all rows, repeated records counted) [D].
- 669 is a ballistic launch; a sequence that must wait for its landing needs a wait of its own, for example 693. Its elevation share is 0.5
  in every use but one (0.75, sequence 101829), and its air-control share is always 0 [D].

**Which sequences rely on the length of a walk or jump** (added 2026-12-23). All that hold on one do: the next command of
the run starts only when the character has arrived, and it assumes he is there. After a holding walk the disc most often
has the end of a parallel block, a timed wait (660), a jump, another walk, a camera cut (683) or a reach for a lever (654)
[D]. Ending walks at once has two effects:

- the scene is shorter by the walk's length, so talk, camera and walk no longer line up;
- the character isn't at the target, so a following 668, 654 or 638 starts from the wrong place.

If walks can't be driven yet, put the character at the target and hold the run for the walk's length [I].

- **A walk's length** is the distance less the arrival distance, over the gait's speed (characters.md 1.1). 662 runs at
  Sly 832, Bentley 750, Murray 800. 661 walks at the speed for the stick share, which falls over the last 75 units.
- The table lists **every** sequence that holds on 661 or 662 (259) or on 668 (56), by the first row that has
  it. In brackets: the number of holding walks and their added length. "+" = at least one walk's start isn't
  in the record (the character comes from play or from another sequence), so the real sum is longer. "*" = a walk is in
  a **parallel block**, beside a camera, talk or another character: these are the ones where the timing shows most.
- Lists and counts are [D]. The lengths are calculated from the placed positions along straight lines, taking an unnamed
  character as Sly, and weren't compared with play [I].

| Row | Holds on a walk | Holds on a jump |
|---:|---|---|
| 0 | 1648* (2, 1.4 s), 1667* (5, 7.3 s), 1674* (7, 2.8 s+), 1682* (5, 6.5 s+), 1685 (2, 0.5 s+), 1690* (1+), 1694 (1, 0.6 s), 1695 (1, 0.6 s), 1697* (4, 8.0 s) | 1667, 1670, 1685, 1695, 1697 |
| 2 | 1725* (1+), 1732 (2+), 1755* (1, 0.8 s), 1774 (2+), 1779 (3+), 1797* (1+), 1823 (2, 1.0 s), 1824 (2, 1.0 s), 1856* (1+), 1891* (2, 2.1 s), 1894* (1+), 1903* (3, 6.0 s+), 1905* (4, 2.9 s), 1907* (2, 3.1 s+), 1914 (1, 1.4 s), 1919 (2+), 27252* (2, 0.2 s+), 27254 (2, 0.3 s), 123891 (1, 0.2 s), 123908 (1+), 123917 (1+), 141430 (2+), 141856 (1+), 141858 (2+), 142155* (1+), 142157* (1+) | 1725, 1732, 1755, 1823, 1824, 1908, 1914, 1919, 141430 |
| 3 | 123860 (1+), 136768 (1+), 136770 (1+) | – |
| 4 | 1616 (1+), 1618 (2+), 132606 (1, 0.8 s), 132633 (1+), 132635 (1+) | – |
| 6 | 123891 (1+), 128371 (1, 0.8 s) | – |
| 8 | 1945 (1+), 1946* (7+), 1957 (2+), 2015 (3, 0.2 s+), 2026 (1+), 2027* (6+), 2029 (1+), 2033* (2+), 2036 (2, 1.1 s+), 2115* (1+), 27262 (1, 1.0 s), 27264 (1, 1.0 s), 27266 (1, 1.0 s), 118264 (1, 0.1 s), 118323* (1+) | 2015, 2027, 27262, 27264, 27266 |
| 9 | 111852 (1, 1.7 s), 111863 (1, 1.6 s) | – |
| 10 | 108534 (1, 0.8 s) | – |
| 11 | 105862 (1, 0.9 s) | – |
| 12 | 2142 (1, 4.6 s), 2151 (6, 3.2 s), 2159* (1+), 2184 (1+), 2212* (2, 1.2 s), 2217* (1, 0.3 s), 2221* (1, 0.3 s), 2231 (1+), 2274* (1+), 2285* (1, 0.4 s), 2301 (3, 1.1 s+), 2322* (2, 1.5 s), 2334 (1, 0.6 s), 27252 (1+), 27254 (1, 0.9 s), 97609 (2, 0.5 s), 97639 (12, 26.2 s+), 97643* (15, 23.8 s), 97781 (2, 0.5 s), 100641 (1+), 100643 (1, 0.4 s), 101792 (1+), 101803* (2, 0.6 s), 101829 (1, 0.3 s), 101831 (1, 0.2 s), 101843 (1, 1.0 s), 101876 (1+) | 2151, 2285, 2301, 2334, 97609, 97639, 97643, 100643, 101831 |
| 13 | 91937 (1+), 95283 (1+), 95289* (1+), 95321 (1, 0.9 s), 95323 (2, 0.5 s+), 95336 (1, 1.2 s), 95338 (2, 0.3 s+), 95425* (1, 1.5 s), 95447* (1, 1.5 s), 95449 (2, 0.7 s+) | 95447, 95449 |
| 14 | 2358 (1), 2447 (6+), 2477 (1, 1.2 s), 2479 (4, 3.0 s+), 2539 (1, 0.2 s), 2544* (1+), 2545 (2+), 2547 (3+), 2550* (3+), 2595* (3+), 2598* (3, 3.5 s), 2599* (3, 3.5 s), 27252* (2, 0.3 s+), 27254 (2, 0.3 s), 28058* (1+), 88361* (1+), 88365* (1+), 89353 (1+) | 2479, 2539 |
| 15 | 80405 (1+), 80407 (1+), 80409 (1+), 80617 (1+), 80619 (1+) | – |
| 17 | 1891* (6, 4.9 s), 2607 (1+), 2648 (3, 0.6 s+), 2663 (1, 0.1 s), 2689 (1, 0.7 s), 2724 (2, 0.2 s+), 2725 (1, 0.7 s), 2750* (3, 1.0 s+), 2754* (4+), 2760* (3+), 2772* (7+), 2774* (2, 2.7 s), 2777 (1, 1.1 s), 2782* (2, 0.2 s+), 2804 (3, 2.0 s), 2816* (4, 3.4 s), 2821 (1, 0.1 s), 55956 (2, 0.3 s+), 55964* (1, 0.5 s), 60085 (1+), 60175 (1+), 72571* (1, 0.5 s), 74819 (1+), 74827* (1, 0.5 s), 74842 (1+), 74850* (1, 0.5 s), 74865 (1+), 74873* (1, 0.5 s), 74895* (1, 0.5 s), 74956 (1+), 75117 (1, 0.2 s), 75189 (1+), 75206 (1+), 75221 (1+), 75229* (1, 0.5 s) | 2648, 2754, 2772, 2782, 2816, 72973 |
| 18 | 28058* (1+), 65767* (1+), 65773* (1+), 65781 (1+) | – |
| 21 | 34517 (1+), 62981 (1+) | – |
| 22 | 34530* (1+) | – |
| 23 | 34530* (1+) | – |
| 24 | 34530* (1+) | – |
| 25 | 34530* (1+) | – |
| 26 | 1891* (2, 0.9 s+), 2128 (1+), 2831 (1+), 2878 (1+), 2879 (1+), 2882 (1+), 2883* (1+), 2884* (1+), 2892 (2+), 2901 (1, 1.0 s), 2915 (3, 0.1 s+), 2929 (2+), 2958 (2+), 2966 (1+), 55445 (1+), 55956 (1+), 55964* (2, 0.6 s), 56329 (1+), 56350 (1+), 56358 (1+), 56366 (1+), 56373 (1, 0.2 s), 56380 (1, 0.3 s), 56387 (1, 0.4 s) | 1891, 2883, 2884, 2954, 2958 |
| 27 | 52706 (1+), 52717 (1+), 52728 (1+) | – |
| 31 | 2299 (1, 0.3 s), 2306 (1, 0.4 s), 2343* (10, 15.6 s), 2990* (2, 11.2 s+), 2993* (2, 10.7 s+), 2995 (2+), 3001* (3+), 3006* (2+), 3080* (3, 0.3 s+), 3116 (1+), 3128* (3+), 3130* (2+), 3132 (1+), 3150 (1+), 3154 (2+), 3160 (1+), 3163 (2+), 3168 (1+), 3171 (2+), 3182 (1, 0.3 s), 3199* (2, 1.0 s+), 3224 (2, 1.3 s), 3237 (1, 0.1 s), 3238 (1, 0.1 s), 3239 (1, 0.1 s), 3262 (1, 0.2 s), 3263 (1, 0.2 s), 3269 (2, 1.1 s), 3286* (3+), 27252* (2, 0.3 s+), 27254 (2, 0.3 s), 33485 (1, 0.1 s), 44137* (2, 0.3 s+), 44301 (1, 0.9 s), 44415 (1, 1.9 s), 44643 (2, 0.6 s) | 2320, 2343, 3001, 3080, 33485, 44857, 44865 |
| 32 | 38918* (2, 0.6 s+) | – |
| 33 | – | 37912 |
| 34 | 35874 (1, 1.2 s), 36138 (1, 0.4 s) | 36138 |
| 35 | 34530 (1, 2.2 s) | – |
| 37 | 3299* (4+), 3321* (2, 0.6 s+), 3323 (1+), 3387* (1, 0.4 s), 3400* (3, 0.5 s+), 3429 (3, 0.7 s), 3482* (3+), 3485* (1+), 3490* (7+), 8434 (1+), 12088 (1+), 27252* (2, 0.3 s+), 27254 (2, 0.3 s), 27630 (1, 0.6 s), 27632* (1+), 27641 (1, 0.4 s), 27643* (1+), 27651 (1, 0.4 s), 27653* (1+) | 3299, 3400, 3482, 3490 |
| 38 | 22210 (1, 0.9 s) | – |
| 40 | 12088 (1+), 18816 (1+), 18818 (1, 1.2 s) | – |

**What placing ends** (647; added 2026-12-23) [R unless marked]. The flag is 0 in 2,724 of the 2,787 uses on the disc and
1 in the other 63 (all rows, repeated records counted) [D].

- **Flag 0, a playable character:** besides being moved, he is put into the **air** state (a fall of kind 11, no
  upward speed) and his contacts are dropped. He lands on the floor below within a frame or two [I]. Entering the air
  state **leaves whatever state he was in**, with that state's normal clean-up. So:
  - a **hit reaction ends** (Sly's and Bentley's state 4, Murray's 14);
  - **Bentley held by Murray is let go**: he leaves his carried state, is no longer attached to Murray and gets his own
    movement back. Leaving that state also **makes Bentley the player**, so a scene that wants somebody else must use
    632 after the placement. Murray stays in his throw stance, back at its waiting pose with nothing to throw, until he
    is placed himself or leaves the stance;
  - **placing Murray** while he holds Bentley ends the stance. Bentley is then dropped with a small toss (400 along
    the ground away from Murray, 600 up), and becomes the player when he lands.
- **Flag 1:** only the position, heading, speeds and camera target change. The state stays, so neither a hit reaction nor
  the hold ends.
- A character held in a talk pose (697) is treated as with flag 1.
- **Target of class 41** (warp point): the warp is run instead, which puts the player there.
- **Target of class 27** (crawl space): the crawl's own start replaces the fall; it too leaves the earlier state.

## 4. Objects, effects, sound and camera

| Option | Arguments | Uses | What it does |
|---:|---|---:|---|
| 670, 671 | object, fade seconds, no-wait | 640, 630 | bring an object into the world / take it out |
| 674, 675 | object, collision group | 3, 9 | switch a collision group on / off |
| 676 | number (always 0), flag | 100 | camera jolt: [jolt-and-rumble.md](../sly1/jolt-and-rumble.md); holds the run 0.5 s |
| 677 | seconds, pattern, flag | 24 | controller rumble: [jolt-and-rumble.md](../sly1/jolt-and-rumble.md) |
| 678 | explosion group, source, contact object, scale | 6 | explosion |
| 680 | sound number (16-bit), object, near range, far range, pitch, fade, volume | 18 | play a sound |
| 648 | none | 67 | the next camera change is a cut |
| 682, 683, 684 | see [camera.md](camera.md) 2.1.1 | 1,027, 1,030, 111 | scripted camera |
| 689 | position, direction, seconds | 425 | aim point of the binocucom view during a radio talk |
| 639 | screen object, −1, flag | 78 | show a screen object ("Job Failed" and similar) |
| 685, 686, 695 to 698, 708, 679 | see [dialogue-and-voice.md](dialogue-and-voice.md) 3 | | talk, lines, eyes |
| 699, 700, 701, 704 | see [vehicles-and-minigames.md](vehicles-and-minigames.md) 5 | 272, 760, 248, 376 | dance and music time |
| 702, 703 | music number | 8, 8 | start / stop a piece of music |
| 709 | text, seconds, no-wait | 118 | show a hint box |
| 710 | text | 6 | take the hint box away if it shows this text |
| 711 | guard, command list, no-wait | 124 | make a guard run a command list (class 113) |
| 712 | guard, command list | 9 | stop that list |

Never used in rows 8 to 16 [D]: 640, 655, 656, 658, 672, 673, 687, 688, 690, 692, 694, 713 to 716. Used nowhere on the
disc [D]: 649, 650, 652, 653, 664, 681, 691, 707. The reference gives 713 to 716 a use in later episodes: Murray's throw stance (713), Bentley's
jump onto Murray (714, at most 7 s), turning Murray's aim (715, at most 10 s) and throwing Bentley (716, at most 10 s)
[R].

**Command 632 and the run** (corrected 2026-12-23). An earlier version said that 632 takes control away until the run
ends. That was wrong: 632 **gives** control, and nothing at the end of the run gives it back [R].

- The previous player character stops being the player. For the three gang characters the change of current player is
  also recorded for the rest of the game's logic [R].
- The new player's pending interaction targets are dropped [R].
- It works only on objects that can take the controller; on anything else it does nothing [R].
- What makes a scene ignore the stick is separate: while a run drives a playable character, his input comes from the
  run (section 1). It returns by itself when no run drives him.

## 5. Open questions

- The meaning of 643's kinds.
