# Contamination log

Kept under the clean-room protocol ([CLEAN_ROOM.md](CLEAN_ROOM.md), section 5). Every incident stays in this file
after it is resolved. Newest first.

## 2026-12-23: class relations and reference function names in the specs

**Status:** closed by the push that carries this entry: it corrects the specs, the docs and the code together. The
earlier specs had already been published.

**Found by:** the clean-room check of the merged specs before a push, 2026-12-23.

**What was found.**

1. **Which class of the game derives from which**, which CLEAN_ROOM.md section 2 rules out:
   - `specs/sly2/object-stream.md` 3.1 had a table of 32 classes with the parent and the number range of each, and a
     description of the parent field in the executable's class table. `specs/sly3/object-stream.md` 3.1 described the
     same field, without a table.
   - Sentences of the kind "class n and the classes derived from it", and numbered entries of the engine's method
     tables, stood in Sly 2 `scripts.md`, `interactables.md`, `missions.md`, `guards.md`, `options-by-class.md`,
     `user-interface.md` and `classes/effects-logic-ui.md`, and in Sly 3 `interactables.md`, `missions.md`,
     `alarms-sensors.md`, `camera.md`, `characters.md`, `rendering.md` and `scripts.md`.
2. **Function names from a reference project**, 18 of them, given beside executable addresses in Sly 3
   `scripts.md`, `missions.md`, `interactables.md`, `guards.md` and `classes/placement.md`. One passage of
   `scripts.md` (7.4) also followed the engine's routines step by step.
3. **Decoded scripts of the game, quoted**: about ten handlers in Sly 3 `missions.md` and `interactables.md`, and the
   test vectors of all three `scripts.md` files. The game's scripts are the game's code. The disc tests of
   `crates/script` compare against the same text.

**Source.** The class relations were read from the class tables in the games' own executables, not copied from a
reference project: the front matter of both `object-stream.md` files records the executable, and for Sly 2 the
address of the table. The function names came from a reference project. The scripts
were read from the disc.

**How it got in.** The scripts and object options of both games test an object's class, and such a test also
accepts other class numbers. The specs needed that fact. They explained it with the class relations behind it
instead of stating the accepted numbers. How the function names came to stay in the text is not recorded. The Sly 2
table came in with the specs of 2026-11-21, and the Sly 3 description was in the specs by 2026-11-19.

**Assessment.** The accepted class numbers are facts that the games' data depends on, and they stay. The relations
and the names are not needed to build the port. No code of a reference project was found in these passages. The
passage in `scripts.md` 7.4 described the game's own routines too closely, and is rewritten for that reason.

**Remediation.**

1. The parent column, the description of the parent field and the wording about derivation are removed. The specs
   now give the class numbers for which a test is true. For Sly 2 the table is limited to classes that the disc's
   data tests or that a rule in the specs needs (done, 2026-12-23).
2. The method-table entries and the function names are removed, and `scripts.md` 7.4 is rewritten as behaviour (done,
   2026-12-23).
3. The quoted scripts are replaced by descriptions, and the test vectors by the length and SHA-256 of the decoded
   text (done, 2026-12-23). Short forms that show how a call is written stay. The disc tests compare the hash
   (done, 2026-12-23).
4. Specs, docs and code were searched for every distinctive name that the reference projects define, about 64,000
   (2026-12-23). In the specs one abbreviation was left, `grf` in Sly 3 `missions.md`, and it is removed. The same
   search, with the class wording and the quoted scripts, is part of the check before a push.
5. Code and docs: the wording about derived classes in `crates/` and `docs/` was changed to the specs' new wording,
   and the Sly 3 loader no longer reads the parent field (done, 2026-12-23, in the same push).

**Published history.** The earlier versions are in the public git history. The new commit removes the passages from
the current files, but not from that history or from copies others have made. Whether to rewrite the history is the
owner's decision (CLEAN_ROOM.md section 5, point 6).

**Closed when:** remediation 5 and the disc tests of remediation 3 are in the same push as this entry, and the check
of remediation 4 passes on it.

## 2026-11-13: reference-derived names in implementation code

**Status:** closed by the same push as the entry above. The review of 2026-11-14 found the listed names removed, but
two of them stood in files published from 2026-11-19 on (see the closing check).

**Found by:** the code review of the first implementation phase, 2026-11-13.

**What was found.** Identifiers and terms that come from the reference projects' naming, not from the specs'
neutral terms, in implementation code and its docs:

- helper and type names `GEOM`, `BSPC`, `TBSP` (geometry and collision-tree records);
- the terms "three-way", "pre-lit", "murk", "projected volume", "gleam", "warp", and "background / foreground /
  world map" (texture, lighting, effect and world-kind terms).

Affected areas: `crates/formats`, `crates/render`, `crates/viewer` and the implementation docs (`docs/formats.md`).

**What was not found.** The code review found no code, pseudo-code or comments from a reference project in the
renamed areas. The leak is limited to names. (The separate similarity findings in `crates/formats/src/iso.rs` and
`crates/render/src/png.rs`, against sly-rs, are not part of this incident and are tracked by the code review.)

**How it got in.** Early drafts of the specs, written before the naming rule (CLEAN_ROOM.md section 2, added
2026-11-13), gave the reference projects' short names as aliases (for example "Alias SO") and used the reference's
names for record kinds and render passes. The implementers read those specs as intended and used the names they
found there. The implementers did not read reference source. This is a spec-side leak, and the protocol gap (no rule
against reference names in specs) has since been closed.

**Assessment.** Short names and words are not protected by copyright on their own (37 CFR 202.1(a)), so the legal
exposure is low. They still matter: they show a path from the references into our code, they make our code look
derived from the references, and they defeat the audit's name check. The implementers stay on the implementation
side; nobody's role changes, because no reference expression was read.

**Remediation.**

1. Specs: the reference aliases and the reference's kind and pass names are removed from the specs, which now use
   neutral names of their own (done, 2026-11-13).
2. Code and docs: the affected identifiers are renamed to the current specs' neutral terms in `crates/formats`,
   `crates/render`, `crates/viewer` and the docs (done; see the reviews below).
3. Audit: the release audit checks names as well as code fingerprints, including the names listed above.
4. Review: the code review checks the renamed code against the current specs before the incident is closed.

**Open points.**

- At the time of writing, the tree still has `GEOM`, `BSPC` and `TBSP` in `crates/formats/src/stream.rs`,
  "three-way" in `crates/formats/src/textures.rs`, `docs/formats.md` and `specs/sly1/effects.md`, "gleam" in
  `crates/formats/src/geometry.rs`, and "warp" and "world map" in code and in several specs.
- Plain English words that describe what a player sees in the game (a map screen, a warp between places) may stay
  in the specs if the spec writer would use them having never seen a reference. A term used only because a
  reference uses it is replaced. The spec review decides per term and records the choice here.

**Code review, 2026-11-14.** `GEOM`, `BSPC`, `TBSP`, "three-way", "pre-lit", "murk", "gleam" and "projected
volume" no longer appear in `crates/formats`, `crates/render`, `crates/viewer` or the docs. Plain-word decisions:
"warp" (a point that moves the player to another place) and "world map" (the map screen) are kept as plain English
for what the player sees. Still open before closing: the new draft `specs/sly1/rendering.md` uses names that match
a reference project's field names (`uShadow`, `uMidtone`, `selfIllum`); the spec review replaces them with
descriptive names before that spec is published. The engine module name `geom` (geometric primitives) is a generic
abbreviation and was not taken from a reference record name; renaming it is optional.

**Closing check, 2026-12-23.** The names listed above, and the three field names of `specs/sly1/rendering.md`, were
searched for in `specs/`, `docs/`, `crates/` and `tools/`. "Projected volume" stood in the Sly 2 and Sly 3 specs,
once in `specs/sly1/textures.md`, in `docs/` and in code comments, and "murk" once in `specs/sly2/rendering.md`.
These had been published. The term is now "light-and-shadow volume", and "murk" is removed. "Warp" and "world map" stay, as decided on 2026-11-14. The other
names were not found. The check before a push now also looks for the terms of this entry.

**Closed when:** none of the names above remain in code or docs, except plain words approved under the open point
above; the audit's name check passes; the code review has signed off. Closed on 2026-12-23 by the commit
that carries this line.
