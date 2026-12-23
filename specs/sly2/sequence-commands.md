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
reviewed_by: pending
date: 2026-12-22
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
| 632 | character | 78 | take control of the character away from the player until the run ends |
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
| 647 | target, flag, object | 842 | put the object at the target's position and heading, with no speed. If the target is a crawl space (class 27) the character is put into the crawl there |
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
| 668 | target, jump kind, value, no-wait, character | 52 | jump to the target and wait for the landing |
| 669 | target, share, share, no-wait, character | 3 | launch the character to the target as a pad would |
| 705 | object, goal, value, flag, character, flag | 14 | Murray holds an object up (lifting a gate or a lever) until his state machine reaches the goal |
| 706 | character | 3 | hold Bentley's ability button (Triangle) down until he is in his ability state. Used to make him throw a bomb in a scene |

**How a walk is driven** (661, 662): the character is steered straight at the target. The stick share is the
command's speed share × (0.25 + 0.01 × distance), the bracket limited to 1, so the character slows down over the last
75 units. The walk is over when the **horizontal** distance is less than the arrival distance (25 in most uses [D]).
Nothing in the command gives up: a blocked character holds the sequence for ever, so an implementation needs the
geometry on these routes to be passable, or a time limit of its own [I].

## 4. Objects, effects, sound and camera

| Option | Arguments | Uses | What it does |
|---:|---|---:|---|
| 670, 671 | object, fade seconds, no-wait | 640, 630 | bring an object into the world / take it out |
| 674, 675 | object, collision group | 3, 9 | switch a collision group on / off |
| 676 | kind, flag | 100 | camera shake; holds the run 0.5 s |
| 677 | seconds, strength kind, flag | 24 | pad rumble |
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
disc [D]: 649, 650, 652, 653, 664, 681, 691, 707. The reference gives the last four a use in later episodes: Murray's throw stance (713), Bentley's
jump onto Murray (714, at most 7 s), turning Murray's aim (715, at most 10 s) and throwing Bentley (716, at most 10 s)
[R].

## 5. Open questions

- The meaning of 643's kinds and of the third argument of 668.
