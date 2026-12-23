---
id: sly1-ui-and-menus
title: Sly 1 title screen, menus, hideout and map screens
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      SCUS-97198 (USA) disc image sha256 b7d46b478efd1455f2142c00a0c81c3cf900bf46a72d0808e6d8bc477d25f49a, all 46
      worlds; executable SCUS_971.98 sha256 d4ba3ce30047ffb2a825ef13d37a48c4df63aa57977157a194f66bd0b859796c
    used_for: >-
      the menu, prompt and response text tables and other strings read from the executable at the addresses given;
      the menu, hideout, movie-menu and map-screen routines at the addresses given; the font tables of all 46 worlds (glyph sets, sizes, bitmap and palette hashes, decoded pictures); the prompt
      table's layout flags; the movie-title pointer table
  - kind: observation
    what: the game as played
    used_for: screen flow, what each menu shows
  - kind: reference-project
    what: ProjectCane @ f77825d6 (2026-10-22), Sly1-Release, files ui, prompt, resp.h, font, title, totals, attract, hubsel, hubblot, wm, Input, blot, fmv
    used_for: rules that build the pause and options menus, navigation repeat timing, the text markup rules; [R]
date: 2026-12-23
---

# Title screen, menus, hideout and map screens

Tags: [D] disc data, [X] read from the executable at the given virtual address (file offset = address − 0x100000 +
0x1000; before reading any table by address the port checks the executable's SHA-256 against disc.md and refuses on
a mismatch), [O] observable, [R] reference behaviour, [I] inferred.

## 1. Text and fonts

### 1.1 Fonts

Each world's material tables hold its fonts (textures.md 2.6, which also gives the record and glyph layout). Fonts 0
to 3 are in every world; a fifth font (font 4) is in **13 worlds**, not only the hideout. [D]

| Font | Bitmap | Cell width, space width, line height (px) | Scale | Glyphs | Use |
|---:|---|---|---:|---|---|
| 0 | 512 × 512, 4-bit | 25, 10, 41 | 1.0 | 133: printable ASCII and accented letters | all running text |
| 1 | 256 × 128, 8-bit | 32, 32, 32 | 2.0 | 19: `! ( ) + < > L O R S T X ^ _ a b l r v` | controller button pictures |
| 2 | 512 × 128, 8-bit | 39, 21, 62 | 1.0 | 24: `% , - . / 0-9 : = ? B H L T h i` | large counter numerals and icons |
| 3 | 512 × 64, 8-bit | 39, 21, 62 | 1.0 | 7: `! C K k l v w` | counter icons (coin, key, vault) |
| 4 | varies (below) | 39, 21, 62 | 1.0 or 2.0 | varies | hideout pictures, minigame counters |

Fonts 0, 1 and 2 are identical in all 46 worlds (same glyphs, same bitmap and palette bytes). [D]

**Font 3 has six pictures**, one per part of the game, with the same seven glyph codes and positions [D]: one for
the splash, Paris and the hideout; one for each episode's worlds (worlds 3 to 11, 12 to 20, 21 to 29, 30 to 38, 39
to 45). What changes is the art: the coin picture `C` shows the episode's emblem; the key and vault pictures are
alike. The port takes font 3 from the world being played, never from another world.

**Font 4** [D]:

| Worlds | Bitmap | Scale | Glyphs | Pictures |
|---|---|---:|---|---|
| 2 The Hideout | 512 × 256 | 1.0 | 21: `_`, `a` to `t` | hideout screen pictures |
| 11, 20, 29, 45 (boss fights) | 512 × 128 | 1.0 | `r s t u v z` (20 has no `v`) | `r`…`v` the boss's face in five states (seen in world 11; the others by their letters [I]), `z` the frame of the health bar (356 wide) |
| 38 Flame Fu! | 512 × 128 | 1.0 | `r s t u v w z` | as above, one more state |
| 16, 37 (races) | 512 × 64 | 1.0 | `F N V` | `F` lap flag, `N` boost bottle, `V` the van |
| 25, 40 | 512 × 64 | 1.0 | `F N` / `N V` | the same letters, presumably the same pictures [I] |
| 9, 28 | 512 × 64 | 1.0 | `V` / `N` | one picture each, by its letter presumably the van and the boost bottle [I] |
| 42 Bentley Comes Through | 256 × 64 | 2.0 | `b d m s` | `d` a bomb-timer sign, `s` Bentley, `b` and `m` the full and empty parts of a bar |

**Picture meanings** (from the decoded bitmaps; the pictures are art, the letters are fixed by the data) [D]:

- **Font 1**: `X` Cross, `O` Circle, `S` Square, `T` Triangle, `(` left stick, `)` right stick, `L` L1, `R` R1,
  `l` L2, `r` R2, `<` `>` `^` `v` the direction pad's left, right, up and down arms, `+` the whole direction pad,
  `_` Select, `!` Start, `a` Sly's mask (blue: the save icon), `b` the mask in orange.
- **Font 2**: digits and `% , - . / : =` as text (`-` is a small ring and `=` a soft dark spot, used as decoration);
  `?` a clue bottle, `L` Sly's head (lives), `H` an hourglass, `h` the hourglass without its backdrop, `i` its
  outline, `T` a stopwatch, `B` Bentley.
- **Font 3**: `C` coin, `K` key, `k` key without backdrop, `l` key outline, `!` a vault bursting open, `v` the
  vault without burst, `w` the vault outline.

### 1.2 Text markup

Strings mix text and markup [R]:

| Sequence | Effect |
|---|---|
| `&` digit | switch to a font: `&0` font 0, `&2` font 1 (buttons), `&1` font 2 (numerals), `&3` font 3 (icons), `&4` font 4; the switched font is scaled to the current line height |
| `&.` | back to the base font and colour |
| `^` d d | multiply the text scale by d.d (for example `^15` = 1.5) until the matching `^.` |
| `~` RRGGBB | colour (hex); halved to the console's 0 to 128 colour range, so `~ffffff` is full white |
| `~.` | back to the base colour |
| `&&`, `^^`, `~~` | the literal character |
| `\n` | new line |

A malformed sequence prints its first character and resets font and colour. Example: `&2X&. : New Game` shows the
Cross button picture followed by ": New Game".

## 2. Text tables in the executable

| What | Address | Layout |
|---|---|---|
| Prompt table | `0x269D50` | 33 records of 24 bytes: `u32` address of the title text, `f32` title text scale, `f32` response text scale, `s32` **layout** (1: responses stacked vertically, one per line, chosen with up/down; 0: responses side by side on one line, chosen with left/right), `s32` response count, `u32` address of the list of response IDs (`s32` each) [X] [R for the layout meaning] |
| Response text table | `0x26A068` | 27 `u32` text addresses, one per response ID 0 to 26; IDs whose text depends on a setting point to buffers the game fills at run time [X] |
| Two-state response texts | `0x26A0D8` onward | pairs of `u32` text addresses: quit (New Game / Empty … "Quit Game", "Save and Quit"), vibration, music, speakers, the three invert options [X] |
| Movie titles | pointer table `0x2699C0`: 16 `u32` addresses, in the order of movie table entries 1 to 16 (movies.md); the strings lie at `0x24B438` to `0x24B578` (the last, "Credits", starts at `0x24B578`) | null-terminated strings [X] |
| Level names | world table, disc.md 4.2 | [X] |

Prompts (index: title, responses) [X]: 0 "Paused" (8 responses, built at run time, section 4); 1 "Game Over. Try
again?" (Yes, No); 2 "Really Quit?" (Yes, No); 3 to 10 memory-card messages; 11 "Save Game", 16 "New Game", 17 "Load
Game" (slot 1, slot 2, slot 3, Back); 12, 19 saving and erasing notices; 13 "Game Saved" (Continue); 14 "Do you want
to overwrite this game?", 18 "Do you want to erase this game?" (Yes, No); 20 the auto-save notice (Continue); 21 card
removed; 22 disc removed; 23 "Options" (9 responses, built at run time); 24 the centre-screen help text; 25, 26 "Try
again?"; 27 to 30 Master Thief Sprint results; 31 "Controls" (three invert options, Back); 32 insert-card notice.

Response IDs [X]: 0 Yes, 1 No, 2 Continue, 3 Return to Game, 4 View Map, 5 Options..., 6 New Game..., 7 Load Game...,
8 Save Game..., 9 Quit (two states), 10 to 12 slots, 13 Vibrations (two states), 14 Center Screen..., 15 Music (two
states), 16 Speakers (two states), 17 Back, 18 Restart Race, 19 Restart Sprint, 20 Restart Level, 21 Exit Level, 22
Exit to Hideout, 23 Controls..., 24 to 26 invert options (two states each).

Layout flag [X]: 21 prompts have 1 (0, 3, 5, 6, 8 to 13, 15 to 17, 19 to 24, 31, 32: the menus, slot lists and
notices); the 12 with 0 are the yes/no questions (1, 2, 4, 7, 14, 18, 25, 26, 28 to 30) and the sprint result 27.
Yes/no answers therefore sit side by side.

**Movie titles** [X]: the 16 strings are not interleaved name lists; they are the movie menu's titles in movie
order: four bonus movies (The Secret Police File, The Tokyo Police File, The Making Of Sly Cooper, Commercials &
Outtakes), then per episode its introduction and its boss-defeat movie (Tide of Terror / Raleigh Hung out to Dry,
Sunset Snake Eyes / Muggshot Busted, Vicious Voodoo / Mz Ruby Vexed, Fire in the Sky / The Panda King on Ice, The
Cold Heart of Hate / Ten Seconds), then The Thievius Raccoonus and Credits. The introduction titles are also the
episode names, which is why the hideout can show entries 5, 7, 9, 11 and 13 (pointer-table slots 4, 6, 8, 10, 12)
as episode names.

Slot description format: `%d%% - %s - %d:%02d` (completion percent, the world being played, play time in hours and
minutes) or "Empty" [X] [R for the fields].

## 3. Screen flow

[O] [R]

1. **Start-up**: the logo and legal screens, then the attract loop (the title world with "Sly Cooper / and the
   Thievius Raccoonus" and "Press START button for New Game" or, with a save loaded, "Press START button to Resume
   Game"; "Press SELECT button for Menu" opens the options menu). Idle on the title plays the attract movie.
2. **New game** starts the prologue world; **Load game** resumes the saved world and level (save-format.md).
3. **Playing**: Start opens the pause menu (the game clock eases to 0, clock-and-loop.md 3).
4. **Hideout**: between levels the player is in the hideout world with the episode select (section 5).
5. **Map screen**: "View Map" from the pause menu, and the level select inside an episode (section 6).
6. **Wipes**: every world change goes through a screen wipe (level-flow.md).

The game's user-interface states: splash, attract, hideout, playing, pausing, paused, unpausing, map, wiping. [R]

## 4. Pause and options menus

**Pause menu** (title "Paused"), entries in this order, each only when its rule holds [X: order at `0x269CD8`, rules at
`0x1936A0`]:

| Entry | Shown when |
|---|---|
| Return to Game | always |
| Restart Race | "At the Dog Track" and "A Desperate Race", while the race runs (race state machine OID 1068 in state 1071 or 1072) |
| Restart Sprint | a Master Thief Sprint is running |
| Restart Level | in three levels only: Piranha Lake, Down Home Cooking, Burning Rubber |
| View Map | the level has a map object |
| Options... | always |
| Exit Level, or Exit to Hideout | not in the prologue; "Exit to Hideout" in the final episode, in an episode's hub, and in an episode's approach level while the hub has not been visited; else "Exit Level" |
| Quit Game / Save and Quit | always ("Save and Quit" when a save slot is in use) |

**Options menu** (title "Options") [X: order at `0x269D18`]: New Game... (only from the title screen), Load Game...,
Save Game... (not from the title screen), Music On/Off, Speakers Stereo/Mono, Vibrations On/Off, Center Screen...,
Controls..., Back. **Correction:** the earlier text had Vibrations and Center Screen before Music.

**Controls**: Binoc-u-com "Up = Look Down/Up", Turrets "Up = Aim Down/Up", Jet Pack "Up = Fly Down/Up", Back. [X]

**Center Screen**: left/right move the picture by 5 within 424 to 848, up/down by 2 within 10 to 90 (console video
units); Triangle restores the old position, Cross accepts. [X] The port may omit or replace it.

**Save, load, new**: a list of the three slots and Back (4.3).

### 4.1 What the entries do [X `0x195958`]

| Entry or answer | Effect |
|---|---|
| Return to Game | closes the menu |
| View Map | opens the map (section 6), or plays the refusal sound if it cannot |
| Restart Race | the race counts as lost and its state machine goes to state 1070 |
| Restart Sprint, Restart Level | loads the level again, iris wipe |
| Exit Level | the level's default exit, map wipe. In "Treasure in the Depths" it ends the fight instead (that level's end state 6) |
| Exit to Hideout | The Hideout, map wipe |
| Quit → "Really Quit?" Yes | with a slot in use: the auto-save notice (20) if it was never acknowledged, then saving (12), then the title world; without a slot, straight to the title world |
| Music, Speakers, Vibrations, the three inverts | switch the settings bit ([save-format.md](save-format.md) 1) at once and stay on the entry |
| "Game Over" (1), "Try again?" (26), sprint results 28, 29 and 30: Yes / No | restart the level / leave it; both iris |
| "Try again?" (25) Yes / No | the race's state machine goes to 1076 / 1077 |
| Sprint result 27, Continue | leaves the level with a map wipe; if every sprint of the game is now done, the sprint ending instead ([level-flow.md](level-flow.md) 10) |

### 4.2 Menu behaviour [X `0x1943E8`, `0x1961C0`]

- **Three levels of prompt** can be set at once (for example the pause menu, a notice and an error); only the
  highest one shows, and the one below comes back when it closes. [X `0x194D30`]
- The buttons count only once the prompt has been fully shown for 0.1 s. The selection wraps round at both ends.
- **Cross** accepts, **Triangle or Start** goes back, **Square** erases (4.3).
- **Back** goes: from the pause menu to the game; from "Really Quit?" to the pause menu; from the slot lists, Center
  Screen and Controls to the options; from Options to the pause menu, or to the title or The Hideout if it was opened
  there; from 13, 14 and 18 to the slot list below. The other prompts ignore it: they must be answered.
- **Preselected answer** [X `0x24C4D0`]: No in the prompts 2, 4, 7, 14 and 18; the slot in use in the Save and Load
  lists; the first empty slot in the New Game list; otherwise the first.
- **Sounds**: 121 when the selection moves, 123 when something is refused, both at volume 1. No sound for accept or back
  was found.
- **Counters**: with the pause menu, lives, bottles, keys and coins show, except in seven levels (Treasure in the
  Depths, At the Dog Track, Piranha Lake, Down Home Cooking, A Desperate Race, Burning Rubber, Bentley Comes
  Through). The percent counter shows with the pause menu and the Save and Load lists.
- With no controller for 5 s, the hideout screens open the options and the map closes. In "A Deadly Dance" the pause
  menu and the map also pause the song.

### 4.3 The slot lists [X]

| | New Game (16) | Load Game (17) | Save Game (11) |
|---|---|---|---|
| An empty slot reads | "New Game" | "New Game" | "Empty" |
| Cross on an empty slot | puts the slot in use and starts a new game | the same | saves (12) |
| Cross on an occupied slot | refused, sound 123 | loads it ([save-format.md](save-format.md) 3) | asks to overwrite (14), then saves |
| Square on an occupied slot | asks to erase (18), then erases (19) | – | asks to erase, then erases |

- An occupied slot reads `percent - level name - h:mm`; the time is at least one minute. [X `0x1935B0`]
- Under the list a line names what Cross and Square do on the selected slot; text scale 0.6; none on Back.
- The first save asks the auto-save notice (20) before it writes.
- After a successful save the prompt closes by itself. A failed one returns to the options with the error notice 15.

### 4.4 The title screen

- Texts [X `0x24CF18` onward], scale 0.7: "Press START button for New Game", or "... to Resume Game" when the card's
  most recently written slot has play time; "Press SELECT button for Menu" (the options); "No Controller" in red
  (111, 31, 31) when none is connected.
- **Start** with a used slot goes to that slot's level with an iris wipe; with a never-played one it lets the title
  world run on into the prologue (it activates object OID 1172). [X `0x160948`]
- **Start and the slot in use** [X `0x1E9254` to `0x1E9284`]: Start puts the slot in use that the title offers to
  resume, i.e. the most recently written one with play time. **When no slot has play time, none is in use.** The new
  game then runs without a slot: it is never auto-saved, and quitting loses it, until the player saves by hand in the
  pause menu. That save puts its slot in use, and from then on the game auto-saves ([R] for the last sentence).
  "New Game" in the options is the way to begin with a slot. (Not an inference: a fresh title's Start has no slot.)

## 5. Hideout (class 105)

[X `0x16AB38`, `0x16B0F8` to `0x16B47C`] unless marked.

**Choosing.** Positions 0 to 5: 0 is the movie menu (5.1), shown by the name "Bentley" [X `0x24A7A8`]; 1 to 5 are the
episodes.

- Left/right or up/down moves one step. It stops at 0 and at the last open episode ([level-flow.md](level-flow.md)
  7); once episode 5 is open it wraps round.
- **Cross or Select** accepts. On a visited episode its map screen opens (after the camera move, at most 0.3 s). On
  an episode never visited it shows "Press Cross to Start Mission!" [X `0x24A7B8`] (pulsing between 0.9 and 1.0 of
  its size at 10 rad/s); accepting it unlocks the episode's introduction movie and plays the selector's animation
  for it, which shows the movie and leads to the approach.
- **Start** opens the options menu.
- On entry the episode the player came from is selected, if visited; else the newest visited one.
- An unvisited episode shows the name "Murray" [X `0x24A7B0`] in place of its totals.

**Voice.** A short hint plays when an unvisited episode is selected, at most every 20 s. The first time a *visited*
episode is selected a fixed line plays once (settings bit 1). On entry one of four progress dialogues may play, each
once ever: one the first time, and one each when all keys, all vaults and all sprints of the game are done.

**Totals panel**: text scale 0.8, gone in 0.5 s. For an episode: its name and its counts of keys, vaults and
sprints. For a level (map screen): its name and a picture for each goal it has, solid when done and as an outline
when not; beside the hourglass the best sprint time, half size, colour `b2a83d`. A level never visited reads "<
unknown >". [R]

### 5.1 Movie menu [X `0x16BBA8`]

- 16 pictures in four rows of four: font 4, glyphs `a` to `p` in title order; a locked one shows glyph `_`. Below
  stands the title of the selected one, or for a locked one the fixed text at `0x24A7D8`.
- It opens on the highest unlocked title. Moving past the left or right edge goes on in the next row; it wraps at
  both ends. Sound 121. The selected picture pulses between 1.0 and 1.1 of its size at 10 rad/s.
- Cross plays the movie, or sound 123 if it is locked. Start, Select, Triangle, Circle or Square leaves.
- What unlocks a movie: [level-flow.md](level-flow.md) 10.

## 6. Map screen (class 103)

[R] unless marked. Five map objects, one per episode (OIDs in [level-flow.md](level-flow.md) 8). It opens from "View
Map" and from The Hideout, where it starts on the episode's hub if that has been visited, else on the approach.

- **Places.** 11 per map: 0 to 8 the episode's levels in id order (0 the approach, 1 the hub, 8 the boss), 9 a
  second picture of the hub, never chosen, and 10 The Hideout. Episode 5 has no 1 and no 7.
- **Which can be chosen**: The Hideout and every visited level; and, once the hub has been visited, the open jobs
  even if unvisited: 2 to 4 in episode 1, 2 and 3 in the others, and all jobs up to 6 when the hub's 3-key door is
  open ([level-flow.md](level-flow.md) 7.1; episode 5 has no such door).
- **Which can be entered**: The Hideout and visited levels only. An unvisited job has to be reached on foot.
- **Moving** follows a neighbour table [X]: 11 rows (one per place) of four `s32`: the place reached with **up,
  down, left, right**, −1 for none. The tables are at `0x276298` (episode 1), `0x276348`, `0x2763F8`, `0x2764A8` and
  `0x276558` (episode 5); read them from the player's executable. If the neighbour cannot be chosen, the same
  direction is followed on from there. Sound 121, or 123 when there is nothing.
- **Cross**: on the level the player is in, closes the map; on an unvisited one, sound 123; else goes there with a
  map wipe, through the level's default start.
- **Triangle, Select or Start** closes. Sounds: open 138, close 139.
- The totals panel shows the selected place (section 5). A line below explains the three controls (scale 0.6, half
  brightness). The dot on each place turns at 0.5 to 0.7 rad/s from a random angle.

## 7. Navigation rules

- Move: direction pad, or the left stick pushed past 0.8 of its range. Holding repeats: the first repeat after
  0.3333 s, each next interval two thirds of the previous, never below 0.1 s; holding the stick past 0.25 of its
  range keeps the repeat going. [R]
- Accepting and going back: section 4.2.
- Menus slide in and out (0.25 s each by default, hud.md 2). [R]
- Sounds: section 4.2.

## 8. Open questions

1. (Settled: section 1.1 gives every picture of fonts 1 to 3.)
2. (Settled: section 4.2.)
3. Where the places lie on the map picture (they are taken from the map object's own parts), and the exact pixel
   layout of the menus.
4. (Settled: section 4.)
5. Whether the prompt "Game Saved" (13) is ever shown: no use of it was found.
