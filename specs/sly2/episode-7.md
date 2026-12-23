---
id: sly2-behaviour-episode-7
title: Sly 2 episode 7 (sawmill) - the ten jobs, task by task
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; rows 32 to 37 (`7_sawmill`) walked 2026-12-22:
      jobs and tasks 3022 to 3293 with their script modules in `c_sawmill_macro`, the sequences they start, and the
      placements, volumes and spots named below (packages `c_sawmill_ext_*`, `c_sawmill_mulch_*`, `c_sawmill_burn_*`,
      `c_sawmill_lighthouse_*`, `c_sawmill_bearcave_*`, `c_sawmill_boss_battle`, `robot_tank`, `robot_shell_ammo`,
      `robot_dual_ammo`, `c_bear_switch`, `c_fish_bait`, `c_grapple_turret`, `c_thermal`, `npc_eagle_thermal`,
      `c_powerchop_stump`, `c_ewok_trap_*`)
    used_for: every task, object, position, number and completion route below, unless marked otherwise [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp, actorai.cpp, spliceglue.cpp
    used_for: what the task events and script methods mean; marked [R]
reviewed_by: pending
date: 2026-12-23
---

# Sly 2 episode 7 (sawmill), job by job

Tags as in [missions.md](missions.md). **Unless a line says otherwise it is [D]**: read from the records, option lists,
scripts and sequences of the rows above. The conventions, and the event-17 handling every job shares (restart on
event 16, the fail screen on 29, ending the job on an exit, the abandon icon on 61), are those of
[episode-3.md](episode-3.md) 1. Here the fail screen is 1749 (dialog 3018). Differences are given with each job; not
every job handles event 29. Not checked in play.

## How far this was rechecked

| Part | Compared with the disc a second time |
|---|---|
| The scripts of all ten jobs and their tasks: order, completion, failures, exits, times, scores | yes |
| Every pair "object ID (position)" | yes, by a program |
| The scripts of the oil mains, the fish, the grapple turret, the hot-air columns, the eagles and the chair | yes |
| Photo target sizes and distances, spot radii, ammunition per pickup, boat times, the 3,750 hook speed, trap clips and what they touch, the number of geese and pads | **no**, read once |
| What sequences show on screen (only their commands were read) | **no** |

| Row | World | Used by |
|---:|---|---|
| 32 | the lumber camp (`c_sawmill_ext`) | every job |
| 33 | the mulch mill (`c_sawmill_mulch`) | RC Combat Club |
| 34 | the burn mill (`c_sawmill_burn`) | Laser Redirection |
| 35 | the lighthouse (`c_sawmill_lighthouse`) | recon, Lighthouse Break In |
| 36 | the bear cave (`c_sawmill_bearcave`) | Bearcave Bugging |
| 37 | the control room (`c_sawmill_boss`) | the fight with Jean Bison |

Characters: 7 Sly, 8 Bentley, 9 Murray. The safe house spot is 17240 (2513, −3462, 635).

## 1. Order

| Job | Display name | Player | First … last task | Needs | Leads to |
|---|---|---|---|---|---|
| 3025 `m7_recon` | Recon the Sawmill | Sly | 3026 … 3041 | 3024 | briefing 3043 |
| 3044 `m7_bearcave` | Bearcave Bugging | Sly | 3045 … 3069 | briefing 3043 | briefing 3118 |
| 3071 `m7_robot_war` | RC Combat Club | Murray, Sly | 3075 … 3083 | briefing 3043 | briefing 3118 |
| 3090 `m7_laser` | Laser Redirection | Sly | 3091 … 3115 | briefing 3043 | briefing 3118 |
| 3119 `m7_lighthouse` | Lighthouse Break In | Sly | 3121 … 3133 | briefing 3118 | briefing 3189 |
| 3135 `m7_bear` | Old Grizzle Face | Murray | 3138 … 3143 | briefing 3118 | 3179 |
| 3145 `m7_boat_hack` | Boat Hack | Bentley | 3147 … 3175 | briefing 3118 | briefing 3189 |
| 3177 `m7_thermals` | Thermal Ride | Sly | 3179 … 3186 | 3143 | briefing 3189 |
| 3191 `m7_heist` | Operation: Canada Games | all three | 3197 … 3271 | 3190 | 3278 directly |
| 3274 `m7_boss` | Brains over Brawn | Bentley | 3278 … 3291 | 3271 | `t7_complete` 3293 |

- Task 3022 `t7_intro` runs sequence 3023 when it becomes available. Task 3024 `t7_ice_wall_trainer` follows: when it is
  made current with Sly, sequence 2971 speaks and closes it (state 3).
- Briefing 3118 needs 3069, 3083 and 3115; briefing 3189 needs 3133, 3175 and 3186.
- **Buying the alarm clock.** Task 3190 `t7_alarmclock_purchase` (options 1272 and 1273) looks every 2 s whether the player
  has gadget **26**. If so it closes (state 3) and the heist opens. If not, line 3218 and hint 2772 (as Sly) or line 2773
  (as Bentley or Murray) are given, again after about two minutes. So the heist cannot be started without buying it.

## 2. `m7_recon` (3025): Recon the Sawmill

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3026 `t7_recon_intro` | enters the marker 33680 (−1034, −6861, 1227); entrance 33679 | sequence 2351, on a replay 2972 |
| 3027 `…_spytarget_jeans_house` | photographs Bison's house, at 33681 (−1702, 10750, 1784) | the photo target |
| 3028 `…_spytarget_boat` | the boat, at 33683 (−12179, 5582, −548) | the photo target |
| 3029 `…_spytarget_bear` | the bear | the photo target |
| 3030 `…_spytarget_sawmill_blades` | the saw blades, at 33686 (2271, 6947, 611) | the photo target |
| 3031 `…_outside_done` | – (option 1272) | sequence 3032 |
| 3033 `…_inside_lighthouse` | crawls into the lighthouse by 33443 (−14662, −3770, −607) | arriving at entrance 33689 in row 35 |
| 3034 `…_battery`, 3035 `…_door`, 3036 `…_spinner` | photographs each | the photo target |
| 3037 `…_one_more` | – (option 1272) | sequence 3038 |
| 3039 `…_jean` | photographs Jean Bison | the photo target |
| 3040 `…_bison_confront` | puts the camera away | the photo view closing (event 11) makes it current; sequence 2973 |
| 3041 `…_complete` | – (option 1272) | sequence 1997 |

- **Photo targets** (size; longest distance):
  - outside: house 700, 10,000; boat 600, 10,000; bear 200, 6,000; blades 300, 5,000. The bear target rides on the bear that
    walks the grounds, a copy of 33440.
  - inside, with no longest distance: 33692 (195, 307, 1441), size 140; 33693 (308, −1553, 1130), size 140; 33694, size 100,
    which turns with the spinner; Bison 33439, size 300.
- **3033 to 3041 need row 35** (added 2026-12-23). None of the inside targets, nor Bison, is in row 32. 3033 is finished only by crawling
  through 33443, which changes the row and arrives at 33689. If 3033 is set to done in any other way, everything after it is out of
  reach.
- Before 3033 the hole is shut by the stone 33559 (−14634, −3793, −623). It goes when 3033 becomes available.
- Volume 33688 (−12865, −3573, −238) at the front door says line 2641: the door is locked, he needs another way in.
- In row 35 Bison cannot be hurt or alarmed by the player in this job [I: he is flagged 357 and has notice off (407)].
- **Exits:** the job has no exit rule: no exit ends it. There is no event 29 handling either.

## 3. `m7_bearcave` (3044): Bearcave Bugging

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3045 `t7_bearcave_intro_ext` | enters the marker 33695 (4851, 7596, 28); entrance 33696 | sequence 2975, on a replay at once |
| 3046 `…_intro_int` | crawls into the cave by 33447 (5975, 7726, −360) | arriving at 33697 makes it current; sequence 2976, on a replay at once |
| 3047 to 3052 `…_radio1` to `6` | picks a "Radio Transmitter" from each of six bears | the item (option 906) |
| 3054 `…_radio_collect_complete` | – (option 1272) | at once |
| 3055 `…_back_outside` | goes back out; entrance 33698 (5587, 7709, −443) | sequence 2977, on a replay at once |
| 3056, 3058, 3060, 3062, 3064, 3066 `…_place_radio1` to `6` | places a transmitter at each spot | sequence 3057, 3059, 3061, 3063, 3065, 3067 |
| 3069 `…_complete` | – (option 1272) | sequence 3070 |

- **The bears** are all asleep, and each carries one transmitter:

| Bear | Task |
|---|---:|
| 34496 (−1811, 3986, −93) | 3047 |
| 34494 (−3479, 4509, −243) | 3048 |
| 34492 (−2555, 6175, −234) | 3049 |
| 34490 (−967, 6593, −118) | 3050 |
| 34488 (−461, 3835, 53) | 3051 |
| 34414 (335, 5245, 65) | 3052 |

- **Taking a transmitter** (added 2026-12-23) is ordinary pickpocketing ([pickpocket-and-pickups.md](pickpocket-and-pickups.md) 2.1).
  The placement gives the bear its transmitter with option 309, and the transmitter's option 906 names the task [D]. Being asleep does not stop it
  [R]. The volumes in which Sly can reach the pocket lie on the bear's front side, centred about 530 units ahead of its origin [D]. Attacking a bear does not finish the task; it
  has 10,000 hit points [D].
- **Failure in the cave:** any detection (task event 19) in row 36: string 1136, "The bears will wake up if you step on the
  ice or if you run."
- **Thin ice:** fourteen pads (class 83) in the cave. Treading on one puts a crack (33449) on the ground there. The pad
  itself does not fail the job; what wakes the bears is the noise [I].
- **The spots** outside: 33700 (3183, 8746, 1345), r 120, any character; 33706 (2193, 5186, 16), 33712 (−1743, 10600, 2722),
  33718 (−2201, 3613, 1139), 33724 (−7746, 7777, 1707), 33730 (−8124, 4436, 987). Any order. After the second one
  line 2663 is said.
- **Exits.** Until 3054 is done, only the exit to row 36 is allowed; afterwards only the one to row 32. Any other ends the job.
  The abandon icon also changes sides then.

## 4. `m7_robot_war` (3071): RC Combat Club

| Task | Row | Player | What the player does | What completes it (→ 2) |
|---|---:|---|---|---|
| 3075 `t7_robot_war_intro_ext` | 32 | Murray | enters the marker 33736 (−4482, −1280, 832); entrance 33738 | sequence 2988, on a replay 2989 |
| 3076 `…_intro_int` | 33 | Murray | opens the door, spot 33444 (−6222, −5137, 196) | sequence 2990, on a replay 2992 |
| 3077 `…_murray_hide` | 33 | Murray | hides in barrel 33674 (19094, −2545, 953) | getting into the barrel |
| 3078 `…_sly_get_costume` | 33 | Sly | takes the stuffed moose head, spot 33740 (19553, −1050, 1802), r 200 | sequence 3080, which asks for 3081 |
| 3081 `…_robot_war` | 33 | Murray | beats the other drone; entrance 33748 | the other drone's defeat |
| 3083 `…_complete` | 33 | Murray | – (option 1272) | sequence 3089, then out to entrance 33470 |

- **Failures in row 33:** being noticed (event 19): string 1137. A guard killed (23 or 24): string 1138. The own drone
  destroyed: string 1139.
- **3077** (added 2026-12-23) is set by the barrel 33674 itself, when Murray has got into it (Circle beside it); standing at its place does nothing.
- **The end of the duel** (added 2026-12-23). When the other drone is destroyed, its script first makes the player's drone proof against every contact and then sets
  3081 to 2. If the player's drone goes first, sequence 3088 waits 0.75 s and fails the job, unless 3081 is done by then.
- **The closing scene 3089** brings a moose guard, 33433, into the ring after 1 s, right before Murray, with the game paused (kind 3) for the whole scene. The rule against being noticed still holds
  for the job. In the game he does not notice Murray [I: guards do not look while the game is paused]. If he does, the job fails with string 1137 one second into the
  scene and goes back to 3081, again and again.
- While 3081 runs, the seven guards on patrol, 33450 to 33456, are gone; five spectators, copies of 33457 to 33461, stand
  around the ring.
- **The duel.** The driving, the weapons and the other drone's tactics are in
  [vehicles-and-minigames.md](vehicles-and-minigames.md) 6. The numbers of this job:

| | Player's 33464 (19368, −345, 788) | Other 33465 (20636, −345, 788) |
|---|---:|---:|
| Hit points | 100 | 50 |
| Value of its hits | −5 | −10 + 5 × the difficulty help (0 to 1), rounded |

  - **Ammunition** is dropped into the ring every **5 s**, from the two kinds 33466 and 33467 in turn, at (19990, −345,
    1288) ±550 in both directions. Each gives 30. If the kind's copy is still in use, it tries again after 0.1 s.
  - Taking the kind-0 pickup turns the player's kind-0 ammunition into kind 1 as well: kind 1 is set to the sum of both
    and kind 0 to 0.
- **Exits:** any exit but the one to row 33 ends the job.

## 5. `m7_laser` (3090): Laser Redirection

| Task | Row | What the player does | What completes it (→ 2) |
|---|---:|---|---|
| 3091 `t7_laser_intro` | 32 | enters the marker 33756 (−4865, 6891, 768); the hatch 33445 (−4860, 6861, 969) opens and he goes in by himself | becoming current |
| 3092 `…_intro_int` | 34 | – | sequence 2980, on a replay 2981 |
| 3093 `…_burn_pa` | 34 | passes volume 33758 (11, 19712, 1948); not needed for anything | sequence 2982 |
| 3094 `…_turn_on` | 34 | works the switch, spot 37902 (674, 22631, 1237), r 150 | sequence 3095 |
| 3096 `…_outside` | 32 | goes back out, entrance 33766 (−4830, 6822, 894) | sequence 3097, on a replay 3098 |
| 3099, 3103, 3105, 3107, 3109, 3113 `…_crystal1`, `3` to `6`, `8` | 32 | puts a crystal where the beam ends | the spot; sequences 3100, 3104, 3106, 3108, 3110, 3114 |
| 3101, 3111 `…_crystal2`, `7` | 32 | lands on a standing mirror that then turns | touching the hook 44512 or 44500 on it; sequences 3102, 3112 |
| 3115 `…_complete` | 32 | – (option 1272) | sequence 3116: the ice melts and he takes the "Log Chopping Guide!" |

- **The crystal spots**, r 75, any character: 33767 (−2574, 4866, 661), 33774 (5830, 2592, 1479), 33778 (−4358, −3151, 1085),
  33782 (−6315, 1513, 920), 33786 (5045, −1180, 709), 33792 (2224, 10156, 107). They are used in this order; only the
  next one is there.
- **The beams** are laser objects, one switched on by each step: 33472, 26782, 26781, 33476, 18774, 33479, 33481, 33483 and at
  the ice 18772. Each runs from the last mirror to the next, and hits the player for the usual 10
  ([alarms-sensors.md](alarms-sensors.md) 2).
- Row 34 holds four moose guards. The job has no rule against being noticed, and no event 29 handling.
- **Exits.** Until 3094 is done only the exit to row 34 is allowed; afterwards only the one to row 32. Any other ends the job.

## 6. `m7_lighthouse` (3119): Lighthouse Break In

| Task | Row | What the player does | What completes it (→ 2) |
|---|---:|---|---|
| 3121 `t7_lighthouse_intro_ext` | 32 | enters the marker 33809 (−9488, −3052, 1396); entrance 33810 | sequence 2983, on a replay 2984 |
| 3122 `…_on_top` | 32 | climbs to the top: volume 33812 (−13830, −3990, 3676) | sequence 3123 |
| 3124 `…_intro_int` | 35 | opens the hatch, spot 33446 (−13698, −4073, 3386), r 50 | arriving at 33494: sequence 36138, then 2985 |
| 3125 `…_bison_pa` | 35 | passes volume 33814 (−17, 18, 4545) on the way down; not needed (option 1271) | sequence 3126 |
| 3127 `…_open_door` | 35 | smashes the chair 33815 (292, −1440, 973) that bars the door | sequence 3128, on a replay 3129 |
| 3131 `…_battery` | 35 | climbs back up and throws the switch, spot 18592 (−645, 526, 5919), Sly only | sequence 3132 |
| 3133 `…_complete` | 35 | – (option 1272) | sequence 3134 |

- **The chair** breaks only while 3127 is available and only for a playable character [I: another hit adds 1 to its value and
  this one takes 8 off]. Volume 33817 at the bottom starts a 15 s wait, after which line 2723 tells the player to
  smash it.
- **The time limit.** 3128 and 3129 start sequence 3130: Bentley works the machine while Murray holds it, two lines are
  said, then "you're almost out of time", then "hurry!", and at its end the job fails: string 1126, "You didn't shut
  off the switch in time." (Event 29 shows the same string.) It first waits until Sly passes volume 33826 (5, 1, 1967) on the way up. So the
  limit is the length of those spoken lines, not a number in the script.
- Three parts in the shaft (33805, 33807 and 33808) go through their moves again and again, a random one first and then the
  other two together (sequence 3120).
- Seven geese stand along the shaft, and there is one spotlight 33818, removed when the door opens.
- **Exits:** only the one to row 35 by entrance 33494 is allowed.

## 7. `m7_bear` (3135): Old Grizzle Face

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3138 `t7_bear_intro` | enters the marker 33843 (−4163, 180, 1131); entrance 33842 | sequence 2978, on a replay 2979 |
| 3139 to 3142 `…_station1` to `4` | lures the bear to an oil main | the main, when it breaks |
| 3143 `…_complete` | – (option 1272) | sequence 3144 |

- **The oil mains**, any order: 33503 (−2563, 3087, 195), 33504 (−3151, −1790, −811), 33505 (5286, 2539, −191), 33506 (−5684, 11412,
  776). **Only the job's bear can hurt them**: every other hit does nothing. They have two stages; the second takes two hits
  [I for the count of the first: one].
- **The fish.** Whenever there is no fish, Bentley throws one, at most one every **10 s**. It falls from 1,000 above Murray, up
  to 250 to each side.
  - While Murray carries it, the bear follows him, at 500 from the fish.
  - When the fish hits something that is a guard or an oil main, that becomes the bear's target; a hit guard also turns on
    the bear. The fish breaks after one hit [I].
- **The bear** is a copy of 33508 (−1339, 2092, 199). If it is killed another one comes after **2 s**.
- If Murray has carried no fish within 60 s, line 2753 is said. When the bear is after him or a main and more than
  5,000 away, one of the lines 2755 to 2759, at least 15 s apart.
- Meanwhile the grounds' own bear spawner 33507 is off. Guard spawners 33844 (two moose guards by mains 3 and 4) and 33845 (two geese
  by main 2) are on once 3138 is done.
- **Exits:** any exit ends the job.

## 8. `m7_boat_hack` (3145): Boat Hack

Murray throws Bentley on a boat; he hacks its steering, it sails to the silo, and he shoots its grapple into the silo.
Three times.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3147 `t7_boat_hack_intro` | enters the marker 33854 (−10790, 3212, 33); entrance 33855 | sequence 2986, on a replay 2987 |
| 3148, 3159, 3167 `…_throw1`, `2`, `3` | goes to Murray, who throws him over | need not be done (option 1271) |
| 3152, 3161, 3169 `…_station1`, `2`, `3` | hacks the boat's station 33858, 33873, 33888 | docking the hack ship: sequence 2411 |
| 3153, 3162, 3170 `…_grapple1`, `2`, `3` | shoots the hook at the silo (option 1272) | 1 s after the hook enters the target volume |
| 3157, 3165, 3173 `…_station1_complete` … | – (option 1272); checkpoints 33869, 33883, 33901 | sequences 3158, 3166, 3174 |
| 3175 `…_complete` | – (option 1272) | sequence 3176 |

- **The throws.** Bentley's volume 33520 (−10378, 5007, −447) starts the first. For the second and third, Bentley's volumes
  33872 (−10963, −1238, −354) and 33886 (−8167, −5613, −45) let Murray come along; when **Murray** enters 33871 (−6557, −6146, 1080)
  or 33885 (−1042, −8124, −412), the throw task becomes current and he stands ready.
- **How the throw works** (added 2026-12-23): when the sequence before it ends (2986, 2987, 3160 or 3168), a script puts Murray in his throwing stance with
  Bentley in his hands (script ID 939) [D]. That is the toss of [characters.md](characters.md) 4.6 and 7: the player aims, throws, and is Bentley when he
  lands [R]. While Murray waits, guards do not see him (script ID 741 = true) [D; R for the meaning]. The throw tasks are never asked for state
  2. What counts is that Bentley gets to the station on the deck; its spot takes only Bentley.
- **The hacks** use states 17350, 17352 and 17354 with areas 17351, 17353 and 17355, and all three also use area 33519, which has the exit dock; the
  rules and the contents are in [vehicles-and-minigames.md](vehicles-and-minigames.md) 4.6 and 10. A lost ship restarts only the hack (sequence 2408).
- **The boats** then sail for 13.07 s, 5.67 s and 33.47 s. For the third three ice blocks on its way break up.
- **The grapple turret** (class 69) turns ±1.5 and tilts 0 to 1.5 (radians) at 0.7 a second [I for the unit]. The hook
  flies at 3,750 for the first boat; the prefab's default is 3,000. After 2 s it breaks up and is drawn back in 1 s, or
  at once if the button is pressed again while it flies.
- **A hit** (added 2026-12-23) [D]: when the hook enters the target volume it slows to a quarter of its speed and is drawn to the
  silo's anchor point (33524, 33527 and 33530, for the three boats in order), and the camera lets go of it. 1 s later the current task is asked for state 2. A
  miss costs nothing: the hook comes back and can be fired again.
- **Targets** (±218): 33522 (−9787, −2960, 1442), 33525 (−9443, −3385, 1420), 33528 (−9762, −3301, 1423). A box of ±1,500 around the
  silo turns the camera on the hook as it comes.
- **Exits:** any exit ends the job.

## 9. `m7_thermals` (3177): Thermal Ride

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 3179 `t7_thermals_intro` | enters the marker 33903 (−13540, −3944, 3947); entrance 33904 | sequence 2997, on a replay 2998 |
| 3180 `…_get_height` | glides from one hot-air column to the next | reaching the last one, 33540 (−1664, −4454, 3200) |
| 3181 `…_eagle_attack` | flies on to the iceberg | volume 33914 makes it current; volume 33913 (−6533, −17585, 67): sequence 3182 |
| 3183 `…_get_egg` | takes the egg, spot 33918 (−6633, −17672, 752), Sly only | sequence 3184 |
| 3185 `…_return_to_safehouse` | glides back; entrance 33921 (−6566, −17676, 731) | volume 33922 (2124, −3507, 535) |
| 3186 `…_complete` | – (option 1272) | sequence 3187 |

- **The columns:** 33536 (−10047, −270, 789), 33537 (−7323, 5657, 1900), 33538 (−750, 5565, 2763), 33539 (2476, 984, 3463), 33540. While Sly
  glides inside one, every 0.5 s his velocity is set to **700** towards a point in its middle, with at least 700 upwards.
- **3180 needs the glide** (added 2026-12-23): each column's object has the property 1480 for a task, and only the last one, 33540, names 3180. Sly has to be gliding inside it. It stands at
  z 3,200 with no floor, so standing or walking near a column does nothing. When the task
  becomes available the five hatches 33906 and 33908 to 33911 below the columns open.
- **Failures:**
  - **He must stay in the air.** Once Sly has left the start volume 33905 (−13750, −4005, 4836), the job looks every 0.1 s whether he is
    still airborne (his state 1); if not: string 3152. This ends at the iceberg volume 33913.
  - **Flames:** a hit by one of the five fires 33541 to 33545 (event 15 about it): "Stay out of the flames!", and the job
    restarts.
  - **The egg:** any hit Sly survives on the way back (event 15 during 3185): string 1141, "You lost the egg."
- **The eagles** 33553 to 33556 start one after another, 5 s apart, at 800. Each is led along with its nest until Sly comes
  within 2,000, and from then flies straight on [I].
- During the job the iceberg 33549 (−6593, −17698, −979) stands still at its place; otherwise it runs a looping clip. The
  grounds' four eagles are gone.
- **Exits:** any exit ends the job.

## 10. `m7_heist` (3191): Operation: Canada Games

Six rounds against Jean Bison: three events, each first won by skill, then by cheating. Three geese, 33561, 33562 and
33563, are the judges.

| Round | Tasks | Player | Event | Time | Won when | Lost when |
|---:|---|---|---|---:|---|---|
| 0 | 3197, 3200, 3202 | Bentley | walks to Bison, the others following unhurt: volume 33931 (854, −8473, −514); marker 33924 (1631, −4325, 117) | – | – | – |
| 1 | 3204, 3205, 3211 | Murray | chopping | – | ten good strokes in a row | any bad stroke among the ten (string 1142) |
| 2 | 3213, 3216, 3227 | Bentley | brings Bison the eagle egg | 60 s | he reaches volume 33941 (6661, −8347, −367) | time out (1143); the egg breaks (1144) |
| 3 | 3229, 3230, 3233 | Sly | climbs the wall of hooks | 30 s | volume 33952 (10484, −1926, 4602) | time out (1145) |
| 4 | 3234, 3236, 3249 | Murray | pulls Bison off the wall with three grapples | Bison's climb | all three have hit him | Bison is up (1146); Murray noticed, hit or a guard killed (1149) |
| 5 | 3250, 3251, 3254 | Bentley | stays on the rolling logs | 50 s | time out | he falls off or is hit (1147) |
| 6 | 3255, 3258, 3271 | Sly | gets rid of the three judges | 120 s | all three are gone | time out (1148); noticed (1149); a judge fought (1150); goes near the logs (1083) |

- All tasks of the job have option 1272. The first task of each round is its checkpoint (1274) with its row and character.
- **A lost round is repeated alone** in rounds 1, 2, 3 and 5, and in round 4 when Bison gets up: the task is asked for as 5, then
  4 (sequences 3210, 3221, 3222, 3232, 3243, 3253). Being noticed, hit or fighting in round 4 shows the fail screen. After any loss
  in round 6 the whole job is restarted (sequence 3267), which leads to the round's checkpoint.
- **The points** are out of 10, and a round's result does not depend on them except in round 1. Each judge below 10 adds −2 to +2
  at random, kept within 0 to 9.
  - Round 1: 10 less the bad strokes. It is won only at a full 10, so without a bad stroke.
  - Round 3: 10 for the top in time; otherwise the share of the height climbed, at most 0.9, times 10.
  - Round 5: 10 for the full time; otherwise the share of the time he lasted, times 10.
  - Rounds 2, 4 and 6 score Bison: 10 if he is not stopped, 0 if he is. In 2 and 4 the judges are then scolded and show 10
    anyway.
- **Round 1, the stroke.** A pointer runs from 0 to **1.5 s** over and over. **Cross** stops it. **Good:** between 0.27 and 0.48 s, or between 1.02 and 1.23 s. After ten strokes the round
  is over. The log breaks in ten stages.
- **Round 2.** Bentley carries the egg in his gadget place; four eagles, 33942 (1955, −8851, −898), 33943 (2128, −10566, −898),
  33944 (2389, −12208, −898) and 33945 (3636, −13427, −898), attack on the way. Bison takes one stage off the log after every four
  swings. When the time is out he finishes it in one go.
- **Round 4.**
  - The three turrets are 33609 (7620, −67, −730), 33610 (7532, −1049, −729) and 33611 (7465, −1884, −715); their spots 33615, 33616 and
    33617, Murray only. They are those of section 8, with
    a hook speed of 5,000 and turning at 0.75. Each has its own target of ±200 on Bison, 200 behind and 100
    above him, and answers only its own hook. So **each turret has to hit him once**; hooks stay on.
  - Bison climbs hook by hook. At each stop he waits **3 s + 4 s × the difficulty help** (0 to 1). Three times he picks one of
    two ways at random.
- **Round 5.** Three logs, 33629 to 33631. Again and again they start to spin: a random one (not the one that was first the time
  before), and the other two at once and 1 s later, in either order. Leaving volume 33995 (531 × 1,043 around the logs) or any hit also ends it.
- **Round 6.**
  - A judge is out when he enters volume 34002 (4569, −3743, −893). He is then replaced by Bentley, the second by Murray and
    the third by Sly.
  - Only one judge at a time can be drawn away (property 447: −1 for the first left, 4 for the rest; see below). The alarm clock is
    meant to draw him: using one (4029) within 10,000 closes the reminder task 3256; until then line 3215 is said from
    the second try on. The barrel 34003 (5153, −3544, −880) is there to hide in.
  - "Near the logs" is volume 33633, ±501 × ±984 (event 26 about it) [I: Sly in it].
- After round 6 sequence 2595 sets 3271 and asks for 3278; the exit leads to row 37.
- There is no event 26 and no event 29 handling in the job.
- **What the player has to do in each round, in short** (added 2026-12-23). None of the rounds ends by waiting, except round 5; the others end lost then.

| Round | The act that ends it |
|---:|---|
| 1 | Each stroke waits for Cross without limit, and the pointer starts at 0 each time. Pressing 0.27 to 0.48 s after it starts, ten times, wins. Then 3196 (the judges), 3209, 3205 done |
| 2 | Bentley, with the egg, enters volume 33941 (±921 × about ±1,060 × ±611) in time. Sequences 3224 and 3226 follow |
| 3 | Sly enters volume 33952 (±1,264 × ±264 × ±218, on top of the wall) in time |
| 4 | Murray uses each turret's spot, aims at Bison and fires; the next turret has to be manned after each hit. A target box is spent with the first hit |
| 5 | Bentley is on the logs when 50 s have passed, without one hit or fall |
| 6 | Three times: draw a judge into volume 34002 (±338 × ±500 × ±500) |

- **Round 5, the logs' rhythm:** 2 s of rest once, at the start. Then every 4.5 s a new set of spins: the first log at once, the other two after 0 and 1 s, in either order.
- **Round 6, drawing a judge.** Property 447 is **the least kind of noise the creature takes** (option 323, [guards.md](guards.md) 4.2) [X: `0x00208C10`; field `0xE68`]. The first judge left has
  −1 and goes after every noise; the others have 4 and take alarms of kind 4 only. The job also sets their property 407 to true, without which they
  take no noise at all [R for this meaning]. So a noise the first judge can hear, best the alarm clock laid near the barrel, brings him to it. Volume 34002 answers every creature of class 56 and its kin and does not test that it is a judge.
- **Everything that can bring up sequence 1749 here** (added 2026-12-23). The job never makes a fail call. Two places start
  1749:
  - **Task 3236** (round 4), on task event 19, 21, 22, 23 or 24. It does not check what the event is about, so any character
    noticing, being hit, investigating or being knocked out counts while 3236 is available or current (missions.md 3.2). String 1149; it also turns
    off option 1002 of dialog 3018.
  - **Sequence 3193**, the "lost round" sequence, whose first command starts 1749. Sequences 3210, 3221, 3222, 3232, 3243, 3253
    and 3267 start it. So a lost round shows the same screen, and then the round is asked for again.
- **So 3205 (round 1) shows 1749 in one case only:** the round was lost, that is, at least one of the ten strokes was bad.
  The order is: ten strokes, sequence 3196 (the judges), then 3209 when won, or string 1142 and 3210 when lost. 3210
  starts 3193, asks for 3205 as 5 and then as 4, and the round begins again. No task event fails 3205. The player's
  defeat (event 16) restarts the job from its checkpoint without 1749.
  - Both ends of the good ranges are excluded: a stroke at exactly 0.27, 0.48, 1.02 or 1.23 s is bad.
  - The pointer goes back to 0 when it has passed 1.5 s, and each new stroke starts it at 0.
- **The other losses** that reach 1749 through 3193: round 2, 1143 (3220, then 3221) and 1144 (3222); round 3, 1145 (3232);
  round 4, 1146 (3243); round 5, 1147 (3253); round 6, every loss (3267): at once on 1149, 1150 and 1083, and by way of
  3265, 3196 and 3266 when the time is out (1148). Round 6's handler does not check which object events 19, 21, 23 and 24
  are about either.

## 11. `m7_boss` (3274): Brains over Brawn

| Task | Row | What the player does | What completes it (→ 2) |
|---|---:|---|---|
| 3278 `t7_boss_intro` | 37 | – | sequence 3279, which asks for 3280 |
| 3280 `…_battle` | 37 | – | at once; the fight begins |
| 3282 `…_phase1` | 37 | 4 trap hits | sequence 3003 |
| 3283 `…_phase2` | 37 | 12 | sequence 3004 |
| 3284 `…_phase3` | 37 | 16 | sequence 3005 |
| 3285 `…_phase4` | 37 | 20 | sequence 3286, which asks for 3287 and leaves to row 32 |
| 3287 `…_complete` | 32 | – ; entrance 33666 | sequence 3288, which asks for 3290 |
| 3290 `…_get_to_battery` | 32 | runs to the silo: volume 34019 (−9521, −2952, −19), Bentley only | the volume, within **60 s** |
| 3291 `…_complete` | 32 | – (option 1272) | sequence 2343 |

- **The hits.** Bison is 32248 (−1462, 0, 0). A hit counts when it lowers his hit points below the lowest so far and does not come
  from Bentley. **Twenty** end the fight. Each phase task is asked for 1 s after its hit, and only if Bentley still has hit
  points. His bar shows 20 less the hits, over 20.
- **The traps.** Bentley calls them, and all of one kind go off together 0.5 s later:

| Button | Traps | Where |
|---|---|---|
| Circle | three logs (32640, 32684, 32686) | (1272, −685, 0), (−1219, 1179, 0), (291, 254, 0) |
| Triangle | six circular saws (32628, 32630, 32632, 32634, 32636, 32638) | (−501, −358, −3), (1335, 1030, 7), (−835, 848, 7), (−523, −1102, −10), (−283, 1627, 0), (1139, 1045, 11) |
| Square | three fire pads (32562, 32624, 32626) | (677, −585, 7), (−1416, −585, 12), (20, 962, 19) |

  - A trap's clip lasts 2.33 s. The saws hit from 0.17 to 1.58 s. Saws and fire touch Bentley as well; the logs' striking part
    touches only the class family 56 (guards and Bison) [I for the family].
  - A call is accepted only if none has been accepted since the last wait began and its kind is not still recharging. **Each
    kind recharges for 3.0 s** from the moment it is called (sequence 3281, one endless block per kind). If Bentley is dead by then, nothing goes off.
- After the fight Bentley runs with the others following unhurt.
- **Bison's attacks:** his near one always; the throw 32373 (from 600 away on) only after the twelfth hit, and then at least **2.5 to 3.5 s**
  apart, drawn anew each time (property 1464 sets that range).
- **Geese:** from the end of phase 1 until the eighth hit, and from the end of phase 3 until the twentieth, one comes every
  **2 s** if a copy is free.
- **Failures.** Bentley dies in the fight: sequence 3277, then the job restarts. The 60 s run out: string 1125, "Get to the silo
  before the blimp has taken off."
- On task event 31 the job resets the heist and makes 3197 available again. The event is sent when a whole job is reset:
  when the player leaves it for another job's checkpoint, or by the reset method (script ID 1079) [R].
- There is no exit rule.

## 12. To build

- A purchase that a job waits for (1).
- Sleeping creatures that wake by noise, with items to pick from their mouths (3).
- A drone duel with dropped ammunition (4).
- A beam led on by mirrors, spot after spot (5).
- A follower lured by a carried bait, whose hits alone break certain props (7).
- A hook turret with a target volume for each hook (8, 10).
- Hot-air columns, and a job that fails when the glider lands (9).
- A timing bar with two good windows, judges with score cards, rounds that repeat alone (10).
- A fight won by calling traps, with waves switched by the count of hits (11).

## 13. Open questions

1. (Closed: task event 31, section 11.)
2. The length of sequence 3130, the time limit of the lighthouse (section 6): it needs the lengths of the spoken lines.
3. (Closed: the traps' recharging, section 11.)
4. (Closed: property 1464 of Bison, section 11.)
5. How the throw tasks 3148, 3159 and 3167 lead to the hack station in play: the station names its own task (option 1260), and the
   throws count as done for what follows, so the job does not depend on it (section 8).
6. The eagles' flight in section 9. (Property 447 of the judges: closed, section 10.)
