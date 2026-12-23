---
id: sly1-save-format
title: Sly 1 saved state, save triggers and restore rules
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      SCUS-97198 (USA) disc image sha256 b7d46b478efd1455f2142c00a0c81c3cf900bf46a72d0808e6d8bc477d25f49a;
      executable SCUS_971.98 sha256 d4ba3ce30047ffb2a825ef13d37a48c4df63aa57977157a194f66bd0b859796c
    used_for: save-related strings and the slot description format; the save, load, checkpoint-store and resume routines at the addresses given
  - kind: observation
    what: the game as played
    used_for: when the game saves, what a loaded game restores
  - kind: reference-project
    what: ProjectCane @ f77825d6 (2026-10-22), Sly1-Release, files game.h, game, save, prompt, transition, coin, pzo, credit, mb, ub, ruby, clkwork, hubblot, hubsel, Input
    used_for: the game-state record's fields, the auto-save triggers, the settings bits; [R]
date: 2026-12-23
---

# Saved state, save triggers and restore rules

This builds on pickups-and-progress.md sections 6 and 7, which give the memory-card files and the logical content of
a slot. SlyNX stores saves in its own format; this file says what must persist and how it is used.

Tags: [D] disc data, [X] executable data at the given address (hash check as in disc.md), [O] observable, [R]
reference behaviour, [I] inferred.

## 1. State that must persist (one slot)

[R] unless marked.

| Scope | Item | Range / type |
|---|---|---|
| slot | play time | seconds (float) |
| slot | current episode and level (where Load resumes) | episode 0 to 5, level index |
| slot | lives | −1 (game over) to 99; a new game starts with 5 |
| slot | charms | 0 to 2 |
| slot | coins | 0 to 99 |
| slot | game flags (one word, settings and milestones) [X] | bit 0: first bottle dialogue played; bit 1: the episode-unlocked voice line has played; bit 2: all-bottles dialogue played; bits 3 and 4: first and second vault dialogue played; bit 5: vibration off; bit 6: mono sound; bit 7: music off; bit 8: the auto-save notice has been acknowledged (auto-save enabled); bit 9: binocucom up = look up; bit 10: turrets inverted; bit 11: jet pack inverted |
| slot | power-up reward mask | one bit per power-up won from vaults (pickups-and-progress.md 4.2) |
| slot | unlocked movies | bit mask |
| slot | movies already watched [X 0x18F884] | bit mask, one bit per title; only these can be skipped ([movies.md](movies.md) 1.2). Correction: this word was described as milestone flags, which are in the game flags |
| slot | last power-up selected | index, or none |
| per episode (6) | keys, vaults, sprints done; time spent; flags (visited, finished) | counts, seconds, bits |
| per level (9 per episode) | goal flags: visited, key, vault, sprint, boss beaten | bits 0 to 4 |
| per level | time spent; best sprint time | seconds |
| per level | adaptive difficulty value and its raw value | 0 to 1 each |
| per level | 12 "dialogue already played" flags | booleans |
| per level | 4 key/value pairs for the level's scripts | integers |
| per level | 64 clue-bottle collected bits; 8 checkpoint-reached bits | bit arrays |

### 1.1 The checkpoint store: kept in memory, not in the save [X 0x140D90 to 0x141100]

What happened to placed objects within a visit (collected coins, charms and life tokens, among others) is kept apart
from the slot, as up to **512 bits**, one per object that asks for one. There are two copies:

- **current**: set at once when the object is collected or used;
- **saved**: a copy of the current bits, taken when a checkpoint is reached, together with the level and the warp to
  come back to.

A death copies *saved* over *current* and puts the player at that warp (or at the default start). So what was
collected since the last checkpoint is there again. Entering another world clears both copies. Nothing of it is written
to the card: after loading, or on the next visit, a level has all its coins, charms and life tokens again. Keys, vaults,
sprints and clue bottles do not depend on it: they are in the level's record.

## 2. When the game saves

- **Auto-save** [X `0x18C7F8`], only when a slot is in use. The first one shows the auto-save notice (prompt 20) and
  saves after it is acknowledged (settings bit 8). It happens at:
  - collecting a level's key;
  - opening a vault (not the one in Paris);
  - a **better** sprint time; and a first sprint win only if it was the last sprint missing in the whole game;
  - the defeat of each of the five episode bosses, after the episode is marked finished;
  - in the hideout, when the first progress dialogue starts;
  - after loading a world, if the notice was acknowledged and the slot on the card names another episode or level. This
    is the one that catches everything else.
- **Manual**: "Save Game..." in the options menu, or "Save and Quit" in the pause menu. [X] [R]
- While saving, the auto-save icon shows (hud.md 6); the player must not switch off (a text the port may drop). [X]

## 3. Restoring a slot

[R] [O]

- **Load** goes to the **very level stored in the slot**, at its default start, with an iris wipe [X 0x160948]; an
  unknown level id gives the first level. (Correction: not to the episode's hub or approach.) Lives, charms and
  coins are the saved ones.
- Goal flags decide what each level contains on entry: a level whose key is collected loads without its key; opened
  vaults stay open; collected clue bottles are not placed again (their bits).
- After a death the checkpoint store (1.1) decides where the player starts; after a load it is always the level's
  default start.
- Settings bits are applied at once (vibration, mono, music, inverts).
- **Game over** (lives below 0) offers "Try again?": Yes restarts the level with 5 lives and no charm, No leaves it.
  The episode's progress is kept. [X 0x160DA0]
- **New game** resets everything to the new-game values (prologue, 5 lives, no rewards, no power-up selected).

## 4. Slot list

Three slots. Each shows "Empty" or `%d%% - %s - %d:%02d`: completion percent (pickups-and-progress.md 6), the episode
or world name, and play time as hours:minutes [X `0x24C418`] [R]. Overwriting and erasing ask for confirmation
(ui-and-menus.md 4).

## 5. SlyNX save file (guidance for the implementation)

- One file per slot, holding exactly the state of section 1, with a format version; values outside the ranges of
  section 1 are clamped on load.
- A separate settings file for the port's own options (display, controls) so they survive slot changes; the original's
  settings bits (vibration, sound, music, inverts) stay in the slot to match the original's behaviour.
- Write atomically (write a new file, then replace), so a crash cannot leave a half-written slot.

## 6. Optional: importing an original memory-card save

The original's slot files are `save1` to `save3` in the directory `BASCUS-97198YAOTWTD!`, 6,656 bytes each
(pickups-and-progress.md 7.1). Each holds the record of section 1 in this order: version (18), record size, a check
word, play time; six episode records (each nine level records, then keys, vaults, sprints, time, flags); then current
episode and level, lives, charms, coins, game flags, reward mask, unlocked movies, watched movies, last power-up.
[R] A level record is: flags, time, best sprint time, two difficulty values, 12 dialogue flags, 4 key/value pairs,
64 bottle bits, 8 checkpoint bits. Field sizes and the check word must be confirmed from a card written by the game
before an importer is built. [I]

**Header and check word** [X]. The routine that writes a slot (`0x0018CFC0`) and the one that reads it back
(`0x0018CE90` onward) fix the record's first three words:

| Offset | Value |
|---:|---|
| 0 | version, **18** |
| 4 | record size, **6,656** |
| 8 | **check word**: the sum of the 6,644 bytes from offset 12 to the end, each read as an unsigned byte, added into a 32-bit integer (`0x00160650`) |

On loading, the slot is refused with a different error for each failure: the file cannot be used by its directory
entry (error 20); its size, or the version or size inside, is wrong (error 28); fewer bytes read than asked (error
8); check word ≠ the recomputed sum (error 27). So the check word is a real checksum, a plain byte sum. A new record
(`0x001605E8`) is zero-filled, then gets the version, the size and a few starting values (below). A failed read
leaves the slot in this new state too.

**The game part of the record** [X] (32-bit words):

| Offset | Value | New record |
|---:|---|---|
| 6,616; 6,620 | current episode; current level in it | 0; 3 (Paris) |
| 6,624; 6,628; 6,632 | lives; charms; coins | 5; 0; 0 |
| 6,636 | game flags: settings and milestones | 0 |
| 6,640 | power-up reward mask | 0 |
| 6,644 | unlocked movies, one bit per title | 0 |
| 6,648 | movies already watched, one bit per title | 0 |
| 6,652 | last power-up selected | −1 |

(Correction: the 3 is the level index, not a count.)

**The card** [X]: creating the save needs 50,176 bytes free. The slot last written, by the directory's time stamps,
is the one the title screen offers. If the card with the slot in use is missing for 0.3 s, prompt 21 appears.

## 7. Open questions

1. (Settled: section 1.1.)
2. (Settled: the check word is a byte sum, section 6.)
3. (Settled: section 3.)
4. The byte layout inside a level record.
