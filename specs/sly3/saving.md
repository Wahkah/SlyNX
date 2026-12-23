---
id: sly3-behaviour-saving
title: Sly 3 saving - the save-variable tree, the progress block, memory-card names - differences from Sly 2
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 USA (SCUS-97464), the save-variable section of all 39 worlds; executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338
    used_for: >-
      the names, records and tree of the save variables; the memory-card directory and file names in the
      executable at 0x323A00 to 0x323B10; the adaptive difficulty code at 0x171AA0 and 0x171C98, the world-load writes
      at 0x25B6B8, the default items at 0x349938 and the episode job lists at 0x349B20 [X]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly3-Release/card3.h, savedata.cpp
    used_for: the slot size; the statement that Sly 3 keeps Sly 2's save mechanism; marked [R]
reviewed_by: pending
date: 2026-11-18
---

# Sly 3 saving

Read [../sly2/saving.md](../sly2/saving.md) first: the section layout, the 10-byte records, the value kinds, path
lookup, the live progress block, autosave and the layout check carry over [R]. Tags as in [guards.md](guards.md).

## 1. The save-variable section [D]

Layout as Sly 2 ([world-file.md](world-file.md) 3.3). All 39 worlds carry the **same** section:

| Item | Sly 2 | Sly 3 |
|---|---:|---:|
| Names | 960 | **1,201** |
| Records | 5,461 | **6,559** |
| Used size of the block (the terminator's offset field) | 20,632 | **21,764** |
| Layout checksum (sum of the record-table bytes) | 2,582,452 | **2,978,085** (`0x2D7125`) |
| Record-table SHA-256 | | `6f8dd2fd21595151534f82f90d7e7d770a68ac91ca8bcba6c7e25b8038450988` |

Every record is reachable from the root (record 0); the last record is the terminator (−1, −1, 0, 21,764, 0, 0).
Tree depth: 1,161 entries at depth 1, 5,363 at depth 2, 33 at depth 3.

Value kinds used: group (1,167 including root and terminator), integer (2,980 single, 7 arrays), object ID (10),
float (267), flag (2,121 single, 5 arrays), world ID (2).

## 2. What the tree holds [D]

| Path | Kind | Offset | Notes |
|---|---|---:|---|
| `episodeCurrent`, `episodeBest` | integer | 0, 4 | |
| `widCurrent` | world ID | 8 | |
| `oidCheckpointForce` | object ID | 12 | new: replaces Sly 2's `oidPoCurrent` |
| `widCheckpointForce` | world ID | 16 | new |
| `dt` | float | 20 | total play time |
| `suck` | integer | 24 | the last 32 wins and losses, one bit each (section 3; Sly 2 kept three floats under `suck_history`) |
| `flags/…` | | 28 to 80 | `lang`, `nMixerMode`, `fAutosaveWarned`, `uMusicVolume`, `uEffectsVolume`, `fUseHeadset`, `dxScreenCenter`, `dyScreenCenter`; per controller (`joyLeft`, `joyRight`): `fNoVibration` and two 7-flag arrays `mpcamprefkfReverseHorizontal` / `…Vertical` (camera inversion per camera kind) |
| `sly`, `bentley`, `murray`, `shaman`, `panda`, `penelope` `/apukCur` | 3 integers each | 84, 96, 108, 120, 132, 144 | gadget slots; three recruits have slots too |
| `powerUps/mppukfAcquired` | 67 flags (bits) | 156 | owned items, indexed by item-table record ([characters.md](characters.md) 3.1) |
| `powerUps/fAcquiredWebcamWeapon` | flag | 168 | new |
| `loot/ccoin` | integer | 172 | coins |
| `battle/cSunk`, `battle/cCaptured` | integer | 176, 180 | ship battles [I] |
| `hack_multi/iBoard` (36 integers), `hack_multi/nHighScore` | integer | 184, 328 | the hacking mode's boards and high score [I] |
| `episode/<name>/dt`, `/config`, `/found_treasure` | float, object ID, flag | 332 to 436 | nine episodes: `MultiPlayer`, `Intro`, `Trainer`, `Venice`, `Outback`, `Holland`, `China`, `Pirate`, `Isle`; 12 bytes each |
| 76 jobs `m<n>_…` | | 440 to 1,652 | `focus_count`, `is_complete`, `time_played`, `suck_value` (16 bytes each; as Sly 2) |
| 965 tasks `t<n>_…` | | 1,656 to 20,952 | `focus_count`, `complete_count`, `is_complete`, `state`, `from_memcard` (20 bytes each; as Sly 2) |
| 101 challenges `w<n>_…` | | 20,956 to 21,760 | new: `high_score` (float), `is_complete` (flag), 8 bytes each |

Job prefixes `m0` to `m6` hold 8, 11, 11, 14, 12, 12, 8 jobs; challenge prefixes `w0` to `w6` hold 1, 18, 19, 20,
14, 16, 13. Each of the 101 challenges belongs to one of the 101 class-170 records of the menu world, which names
its two fields in options 1456 and 1457 ([missions.md](missions.md) 17.3) [D].

**Gone from Sly 2** [D]: `oidPoCurrent`, the per-character `hpCur`, `mpCur` and `oidBooty`, the loot counts
`mplootkc`, and the per-level `booty`, `afClue` and `fVault` entries. Loot is not kept as counts
([pickpocket-and-pickups.md](pickpocket-and-pickups.md)); health and power are not saved.

Examples (records: name ID, kind, count, offset, first child, next sibling):

- `loot/ccoin`: (66, 0, 0, 172, 0, 0)
- `powerUps/mppukfAcquired`: (63, 4, 67, 156, 0, 39)
- `sly/apukCur`: (56, 0, 3, 84, 0, 0)
- `oidCheckpointForce`: (37, 2, 0, 12, 0, 5)
- `w1_ball/high_score`: (1134, 3, 0, 20964, 0, 6260)
- `t0_ascend_complete/state`: (167, 0, 0, 1668, 0, 470)

## 3. When the game saves and restores [R]

As Sly 2 section 3, with the paths above. The layout check compares the slot's check words with 21,764 and
2,978,085.

**Cached keys** [X]: the routine `0x0025B1B8` looks up the common paths once and keeps their handles in the game
state (`0x00475480`):

| Offset | Path |
|---:|---|
| +0x406C | `dt` |
| +0x4070 | `widCurrent` |
| +0x4074 | `episodeCurrent` |
| +0x4078 | `episodeBest` |
| +0x407C | `oidCheckpointForce` |
| +0x4080 | `widCheckpointForce` |
| +0x4084 | `loot/ccoin` |

It also caches per-world and per-episode handles (`episode/<name>`, `…/dt`, `…/found_treasure`, `battle/cSunk`, …).

**The current job and task keys are not saved** [X]. The game state's +0x1498 (the current job's OID) and +0x149C
(the current task's OID), at `0x0036DB98` / `0x0036DB9C`, have **no save-tree path**. The tree's only object-ID
entries are `oidCheckpointForce` and the nine `episode/<name>/config`.

**The current player object is not saved either** [X]. There is no key for it. It is kept in the same block of the game
state, which is not written to the card: **+0x10 for player 0 and +0x14 for player 1** (`0x0036C710`, `0x0036C714`), an
object ID each.

- **Written** by the player-control routine (`0x001F4B38`) whenever control goes to a playable character (so
  not a lock, a camera object or a vehicle of another kind), but not during a world
  transition; and by the routine that enters a task (`0x0018A360`), with the task's characters (option 1402, one for
  each player).
- **Read** at a world start (`0x0025BA10`): the object with that ID gets control. If there is none, player 0 gets the
  first character that is present in the executable's list of six at `0x00344050`; player 1 stays empty.
- So the choice lasts across world loads within a session. After a memory card is loaded, the task that becomes
  current decides.

- Setting the current job (`0x0018AA48`) and the current task (`0x0018AAB8`) write the OIDs there, or −1 for none.
- The game's initialisation (`0x00184968`) clears the 5,288-byte block and sets +0x1498, +0x149C, +0x14A0 and
  +0x14A4 to −1.
- `0x0025BDD0`, in the world-start path, keeps the two values across its own job and task reset and writes them
  back afterwards.
- So the keys carry the current job and task **across world loads within a session**. After loading a memory card
  they start at −1, and the world start's 1399 pass ([missions.md](missions.md) 4.1a) chooses the current task.

**`oidCheckpointForce` / `widCheckpointForce`** [X] hold a **task's object ID and its world**, not an arrival point:

- Three routines write the pair: `0x00164228`, `0x00186338` and `0x00187270`. They write a task's ID (its field
  +0x18) and its world (field +0xAC). `0x00187270` is the job-completion routine: it takes the **resume task
  (option 1366) of the job that follows** ([missions.md](missions.md) 4.1) [X]. `0x00186338` also clears the pair to (0, 0).
- The episode start routine (`0x00289198`, [level-flow.md](level-flow.md) 3) reads the pair when starting
  **episode 8**. If the saved task is 0 or −1 it starts task 1841; otherwise it starts the saved task in the saved
  world.
- *Interpretation:* the final episode resumes at a forced checkpoint task, because its jobs run across several
  worlds [I].

**`episode/<name>/config`** (object ID): the executable has no string `config` [X: search of the whole file]. So no
game code reads or writes it by path; only world data (scripts or task records that name save paths) can. No use was
found; its meaning stays open.

**The adaptive difficulty value** (`suck`) [X]. The routine `0x00171C98` returns a value f from 0 to 1; built-in 107
gives it to scripts:

- 1 in world 22 (`h_hack`); 0 while the challenge record at `0x004BC244` has kind 0 or 2;
- with a current job, that job's `suck_value`;
- with none, the number of 1 bits in the saved integer `suck`, divided by 32.

`0x00171AA0` updates it: task event 16 (an enemy defeated) shifts a 0 bit into `suck`; event 12 (the player defeated)
shifts in a 1 bit. For a job with option 1362, event 12 also adds **0.1** to the job's value; event 32 adds 0.1; event
41 (task state changed), for a task of the current job that is finished for the first time, adds **−0.2**. The
job's value stays between 0 and 1 (constants at `0x00344898`).

**So every defeat of the player raises the job's value by 0.1, once, whichever kind of job it is** [X]. An ordinary job
(1362 false) answers event 12 by failing, and failing sends event 32 ([missions.md](missions.md) 2, "What failing a job
does"): that adds the 0.1. A job with 1362 does not fail, so event 12 adds it directly. Two things follow:

- A job that fails for **any other reason** (time up, someone seen, a line of 1259 to 1262) also gets 0.1, by event 32.
- A 1362 job whose own script answers a defeat by failing the job gets it **twice**: 0.2.

f changes the damage a player's character takes, the dodge odds of guards ([guards.md](guards.md) 4c) and the hits of
class-85 enemies. It does not change the damage guards take.

**What each world load writes** [X: `0x0025B6B8`, called by the world loader]: `widCurrent` = the world,
`episodeCurrent` = that world's episode, and `episodeBest` = the same if it is higher (not in game mode 2). The menu
world counts: after returning to `dvd_menu`, `episodeCurrent` is **1**.

**What a save holds at the start of each episode** [D for jobs and items; X for the tests]. The game decides from the
jobs' `is_complete` flags ([level-flow.md](level-flow.md) 3a), so a save "at the start of episode N" needs the rows
above N:

| After | Jobs with `is_complete` set | Items the story has granted by then |
|---|---|---|
| a new game | — | 1 to 5 (placeholders), 6 Trigger Bomb, 7 Fishing Pole, 17 Be The Ball, 41 Spin Attack Level 1: set at every world load from the table at `0x00349938` |
| 1 prologue | `m0_jbintro` | — |
| 2 training | `m0_navigate`, `m0_climb` (the other five are optional) | — |
| 3 Venice | `m1_recon`, `m1_follow`, `m1_gauntlet`, `m1_canal_chase`, `m1_turf_war`, `m1_ball`, `m1_run`, `m1_disguise`, `m1_heist` | 38 Venice Disguise |
| 4 Outback | `m2_recon`, `m2_bridge`, `m2_cave`, `m2_dumptruck`, `m2_shaman`, `m2_claw`, `m2_bar_brawl`, `m2_feed_croc`, `m2_heist` | — |
| 5 Holland | `m3_roster`, `m3_frame_b`, `m3_frame_a`, `m3_hangar_defense`, `m3_semifinals`, `m3_windmill_hack`, `m3_wolf`, `m3_muggshot`, `m3_heist` | 11 Hover Pack, 27 Paraglide (the player must buy them) |
| 6 China | `m4_recon`, `m4_get_job`, `m4_van`, `m4_webcam`, `m4_stealing_thiefnet`, `m4_zombies`, `m4_rccar`, `m4_battery`, `m4_heist` | 13 Grapple-Cam (bought), 39 Photographer Disguise |
| 7 pirates | `m5_recon`, `m5_love`, `m5_jollyboat`, `m5_treasure`, `m5_squid`, `m5_dive`, `m5_battle`, `m5_heist` | 28 Silent Obliteration (bought), 36 Treasure Map, 40 Pirate Disguise |

- Tasks of earlier episodes need no state: no world of a later episode contains them [D].
- Coins and the other bought items are the player's own and nothing on the way into an episode tests them [I].
- The jobs `m2_shaman_wayback`, `m4_murray_bounce`, `m5_boat_hunt`, the `…_map` jobs, the purchase jobs and the
  multiplayer jobs are not in the executable's lists and do not count towards an episode [X].
- `episode/<name>/dt` (time played) is not 0 for an episode that has been entered; the menu uses it
  ([level-flow.md](level-flow.md) 3a).

## 4. Memory-card files [X] [R]

The executable's names (`0x323A00` to `0x323B10`) [X]:

| Item | Value |
|---|---|
| directory | `/BASCUS-97464YAOTWTD!` |
| directory's name file | `/BASCUS-97464YAOTWTD!/BASCUS-97464YAOTWTD!`, holding the text `Sly 3` (string at `0x323A48`) [R for the contents] |
| icon | `/BASCUS-97464YAOTWTD!/icon.sys` (magic `PS2D`) and `/BASCUS-97464YAOTWTD!/memcard_icon.ico` |
| slots | format `/%s/%s%d` with `BASCUS-97464YAOTWTD!` and `save`: `save1` to `save3` [R for the numbering] |

Slot file: **26,632 bytes** (`0x6808`) [R]: *interpretation:* a 26,624-byte (`0x6800`) block, of which the first
21,764 bytes are described by the tree, then the layout word and the layout checksum, as in Sly 2 [I].

## 5. Open questions

1. The slot-file layout and the icon file: write a save in an emulator and compare.
2. What `episode/…/config` and the `battle` and `hack_multi` values hold, and the exact moments the three
   routines of section 3 set or clear the forced checkpoint.
3. Where the memory-card icon comes from on the disc.
4. The autosave points of Sly 3.
