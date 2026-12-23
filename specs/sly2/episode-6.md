---
id: sly2-behaviour-episode-6
title: Sly 2 episode 6 (train) - the eight jobs, task by task
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; rows 27, 28, 29, 30 and 31 (`6_train`) walked
      2026-12-22: jobs and tasks 2842 to 2970 with their script modules in `c_train_macro`, the sequences they start,
      and the placements, volumes and spots named below (packages `c_train_ext_*`, `c_train_cabins_rig`,
      `c_train_a_*`, `c_train_b_*`, `c_train_c_rig`, `c_cabose_ext`, `c_balloon_small`, `c_train_missile_launcher`,
      `rc_chopper`, `npc_rc_fighter`, `npc_rc_shooter`, `npc_rc_boss`, `npc_bear_cub`, `c_cart_cage`)
    used_for: every task, object, position, number and completion route below, unless marked otherwise [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp, actorai.cpp, spliceglue.cpp
    used_for: what the task events and script methods mean; marked [R]
reviewed_by: pending
date: 2026-12-22
---

# Sly 2 episode 6 (train), job by job

Tags as in [missions.md](missions.md). **Unless a line says otherwise it is [D]**: read from the records, option lists,
scripts and sequences of the rows above. The conventions, and the event-17 handling every job shares (restart on
event 16, the fail screen on 29, ending the job on an exit, the abandon icon on 61), are those of
[episode-3.md](episode-3.md) 1. Here the fail screen is 1749 (dialog 2837). Differences are given with each job. Not
checked in play.

### How far this was rechecked

Every "object ID (position)" was compared with the records by a program. Beyond that:

| Section | Compared with the scripts a second time | Read once, not compared again: take as unconfirmed |
|---|---|---|
| 1 | the jobs' tasks, first and last, and the players | the lengths of the three trains' clips |
| 2 to 5, 7, 8 | everything | – |
| 6 | the tasks, the waves, the enemies, the chopper's shots and hit points | how the chopper steers and slows down |
| 9 | the tasks, the boss's health, sets, attacks and shot numbers | the times between the shots of an attack |
| 10 | – | everything |

| Row | World | Used by |
|---:|---|---|
| 27 | the valley (`c_train_ext`) | every job |
| 28 | the three cabins | recon |
| 29 | Iron Horse 2 (`c_train_a`) | Aerial Assault, Theft on the Rails |
| 30 | Iron Horse 3 (`c_train_b`) | the heist |
| 31 | Iron Horse 1 (`c_train_c`) | Ride the Iron Horse |

Characters: 7 Sly, 8 Bentley, 9 Murray. The safe house spot is 49525 (−748, −11030, 128).

## 1. Order

| Job | Display name | Player | First … last task | Needs | Leads to |
|---|---|---|---|---|---|
| 2844 `m6_recon` | Cabin Crimes | Sly | 2845 … 2861 | `t6_intro` 2842 | briefing 2865 |
| 2867 `m6_paraglide` | Spice in the Sky | Sly | 2868 … 2875 | briefing 2865 | 2889 |
| 2888 `m6_train_red` | Ride the Iron Horse | Bentley | 2889 … 2891 | 2875 | briefing 2917 |
| 2893 `m6_carmelita` | A Friend in Need | Sly | 2896 … 2914 | briefing 2865 | briefing 2917 |
| 2918 `m6_rc_chopper` | Aerial Assault | Bentley | 2919 … 2923 | briefing 2917 | 2925 |
| 2924 `m6_train_blue` | Theft on the Rails | Sly | 2925 … 2927 | 2923 | briefing 2947 |
| 2930 `m6_kidnap_bearcubs` | Bear Cub Kidnapping | Murray | 2931 … 2940 | briefing 2917 | briefing 2947 |
| 2948 `m6_heist` | Operation: "Choo-Choo" | Murray, Sly, Bentley | 2951 … 2968 | briefing 2947 | `t6_complete` 2970 |

- Briefing 2917 needs 2891 and 2914; briefing 2947 needs 2927 and 2940. So two chains run side by side in each wave.
- Task 2866 `t6_bison_pa` also becomes available after briefing 2865. Volume 49716 (−763, −10986, 136) is there while it
  is; nothing depends on it.

**The three trains of the valley** run on looped clips started by object 49519:

| Train | Moving object | Clip | Length |
|---|---:|---:|---:|
| Iron Horse 1, red | 55698 | 55937 | 80.43 s |
| Iron Horse 2, blue | 49632 | 55942 | 55.98 s |
| yellow | 55449 | 55939 | 77.93 s |

## 2. `m6_recon` (2844): Cabin Crimes

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2845 `t6_recon_intro` | enters the marker 49688 (−6391, 5458, 928); entrance 49690 | at once; sequence 2826, on a replay hint 1080 |
| 2846 `…_enter_jb_cabin` | enters cabin 1 by spot 49527 (−4048, 7074, 2069) | arriving at entrance 49691 makes it current; sequence 2827 sets it, on a replay at once |
| 2847 to 2849 `…_spytarget_1` to `3` | photographs the three route maps | the photo target |
| 2850 `…_spytargets_complete` | – (option 1272) | the photo view closes (event 11): sequence 2862, which asks for 2852 |
| 2852 `…_get_blueprint_1` | takes the plans, spot 49696 (−8742, −5703, 554) | the spot's sequence 52780 |
| 2853 `…_complete_blueprint_1` | leaves the cabin | arriving in row 27 |
| 2854 `…_get_blueprint_2` | cabin by spot 49702 (−12444, −3636, 2008); plans, spot 49700 (8497, −5682, 551) | sequence 52768 |
| 2855 `…_complete_blueprint_2` | leaves | the way-out sequence 52717 |
| 2856 `…_get_blueprint_3` | cabin by spot 49709 (6140, 6388, 920); plans, spot 49707 (8471, 9089, 571) | sequence 52756 |
| 2858 `…_complete_blueprint_3` | leaves | the way-out sequence 52706 |
| 2859 `…_blueprints_complete` | – (option 1272) | at once |
| 2860 `…_goto_satellite` | climbs to spot 49714 (1009, 5478, 4842), r 150 | the spot's sequence 56329 |
| 2861 `…_complete` | – (option 1272) | sequence 1997 |

- Cabins 2 and 3 may be done in either order. The door spots have r 150. The door of cabin 1 is there only until 2852 has
  been done once.
- **Photo targets**, size 150: 49692 (−9428, −5545, 818) "Iron Horse 3 Route Map", 49693 (−8272, −8639, 805) "Iron Horse 2
  Route Map", 49694 (−9399, −8646, 822) "Iron Horse 1 Route Map". They have no longest distance.
- **Failure: Jean Bison notices.** Bison is 32248 (−8920, −6401, 20), class 62, in cabin 1. Task event 19, 21, 23 or 24
  about him fails the job: string 1083, "You can't let Jean Bison see you". So hitting him fails it too.
- This job's fail sequence is 2863, with a spoken line before the dialog 2837.
- **2852 can be undone** (added 2026-12-23). Taking the plans sets it to 2 at once, but 2853 is done only by arriving in row 27, and 2852 is the task with
  the checkpoint (49691). If Bison notices Sly between the two, the job restarts at 2852 and the plans have to be taken again. So the
  task is finished for good only by leaving the cabin unseen.
- The other cabins hold five geese (cabin 2) and four moose guards (cabin 3).
- **Exits:** leaving for any row but 27 and 28 ends the job.

## 3. `m6_paraglide` (2867): Spice in the Sky

Murray's ice plane lifts Sly. He pops balloons to fill a gas tank, then has to land on a caboose. Three times.

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2868 `t6_paraglide_intro` | enters the marker 49720 (−3728, 9894, 831); entrance 49721 | at once; it asks for 2872; sequence 2831, on a replay 2882 |
| 2869 `…_opened_red_train` | lands on caboose 49556 with a full tank | sequence 2878 |
| 2870 `…_opened_blue_train` | the same, 49554 | sequence 2878 |
| 2871 `…_opened_yellow_train` | the same, 49555 | sequence 2878 |
| 2872, 2873, 2874 `…_need_3_trains`, `2`, `1` | the checkpoints: three, two, one still to do | sequence 2878 sets whichever is current |
| 2875 `…_complete` | – (option 1272) | sequence 2887 |

- **The order of the trains is free.** When 2873 or 2874 becomes available, the job compares the number of unopened trains
  with 2 or 1. If it differs, as after a restart, it sets red as done (2873), or red and blue (2874), whichever were
  really done.
- **A round:**
  1. The first time the plane comes by itself. Afterwards Sly meets it at volume 49537 (−2544, 9011, 240): sequence 2884.
  2. Sly rides on the plane and is let go high up (2885, 2886). The tank is emptied, and the balloons and the landing
     contacts of the unopened cabooses are switched on.
  3. The round ends 1/60 s or less after Sly leaves the air: his state is no longer 1, or clip 169 is playing [I for
     "in the air"].
- **Balloons:** twelve small ones, 49542 to 49553, between 4,562 and 7,838 high. Touching one bursts it, adds **20** of
  **100** to the tank and sets Sly's upward speed to **2,500**. So five fill it. They come back only for the next round.
- **On the caboose** (touch 49557):
  - Tank full: sequence 2878. The lock 49562 breaks and the task is done.
  - Not full: sequence 2879, "Get more spice gas", and a new round straight away.
- **Anywhere else:** the gas goes off (sequence 2880). Sly does not lose hit points by it [I: he is flagged 358 while it
  explodes]. Hint 1084 is shown and a new round starts.
- **In the air** Sly's property 351 is changed by two volumes: 0.7 inside the upper one 49538, 4.2 inside the lower one
  49539, 1.3 outside. 351 is the character's **size**: a scale of the whole body, default 1, never below 0.1; his mass goes
  with it (added 2026-12-23) [R; X for the setter `0x00204DA8`]. How this looks beside the gas balloon wasn't seen in play.
- **Nothing is done on foot** (added 2026-12-23). All six open tasks (2869 to 2874) are ended by sequence 2878 only, and that runs only when Sly comes down on
  an unopened caboose from the air with five balloons' gas. Standing at a checkpoint or being put on a caboose without a full tank ends nothing.
- **Exits:** any exit ends the job. There is no event 29 handling.

## 4. `m6_train_red` (2888): Ride the Iron Horse

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2889 `t6_train_red_intro` | enters the marker 49742 (−3289, −520, 1990); entrance 49743 | at once; sequence 2833, on a replay hint 1089 |
| 2890 `…_interior` | jumps on the red train and opens the hatch, spot 49682 | becoming current; also volume 48517 in row 31 |
| 2891 `…_complete` | reaches the engine: volume 48517 (30, 25224, 362) | sequence 2892 (the lung 48352) |

- On starting, the red train's clip is set to 47 s (66 s on a replay), rate 1.
- **Failure:** the red train reaches volume 49745 (−9685, 1537, 225), the tunnel, before Bentley is in: string 3236, "You
  need to break into the caboose roof before the train leaves the area."
- Using the hatch also removes parts of the tunnel frame 41347, so that the train may pass.
- The way through row 31 is in section 10.
- **Exits:** any exit but the one to row 31 ends the job.

## 5. `m6_carmelita` (2893): A Friend in Need

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2896 `t6_carmelita_intro` | enters the marker 49746 (−11002, −1956, 1825); entrance 49747 | at once; sequence 2832, on a replay hint 1087 |
| 2897 `…_follow` | follows Carmelita | her last command list makes it current; Sly must then be in volume 49592 |
| 2900 `…_follow_complete` | – ; entrance 49752 (10019, 818, 1816) | sequence 2901, which asks for 2902 |
| 2902, 2907, 2910 `…_pickpocket_1_intro` to `3` | – (the last two option 1272) | at once |
| 2905, 2908, 2911 `…_key_1` to `3` | picks a key, "Power Box Key" | the item (option 906) |
| 2906, 2909, 2912 `…_pickpocket_1` to `3` | gets away from her | see below |
| 2913 `…_free_murray` | uses the power box, spot 49758 (10330, 1074, 1872) | the spot (option 1076) |
| 2914 `…_complete` | – (option 1272) | sequence 2915 |

- **Carmelita** is a copy of 49587 (−9688, 846, 297), carrying the three keys.
- **The tail.** She walks a chain of lists: 49591, 56606, 56604, 56602, 56600, 56598, 56596. At the end she makes 2897 current.
  Sly has to be inside volume 49592 (9550, 228, 1644) at that moment; if not, string 1079.
  - **When 2897 is current** (added 2026-12-23): it is only *available* during the walk. Becoming current is the end test itself: Sly in 49592, done; Sly elsewhere, failed at once.
    So nothing but her last list may make it current. An engine or a test that makes the next available task current by itself
    fails the job at the start.
  - Her way is seven walks along curves, joined by jumps over spires and ledges (command 606 on two-point curves, between commands 607 and 608): from
    (−9688, 846, 297) by way of (−5930, −4340, 230), (−2810, −9740, −605), (3310, −7230, −390) and (6400, 370, 500) to (8870, −540, 1410). Each
    list names the next at its end; a jump that does not end stops the walk and with it the task.
  - **Too far:** he leaves volume 49579, a cube of ±5,000 around her: string 1079, "You have to stay close to Carmelita."
  - **Seen:** she notices him (task event 19, she being class 63, with her notice of him at 1): sequence 2898, then string
    1078, "You have to follow Carmelita without being seen."
  - Three barriers, 49749 to 49751, stand during the tail and stop only Carmelita's class (63)
    ([interactables.md](interactables.md) 6).
  - Meanwhile the grounds' two spawners 49583 and 49584 (two creatures each) are replaced by 49585 and 49586 (one each),
    and 49580, 49581 and 49582 are removed.
- **The keys.** Each round starts her at another place: 49596 (6465, −1746, 942), 49600 (2549, −1555, 425),
  49601 (2549, 487, 874).
  - When a key is gone (task event 25 about her [I]) she runs list 2903: after about 1.5 s she is set on Sly for 20 s
    (property 437).
  - 5 s after the theft, and then every second, the job looks whether Sly is still her target. If not, the round is done.
    If Sly has no hit points at such a look, the looking ends for good; the restart begins the round again.
  - So the second task of a round cannot end soon after the theft: she is held on Sly for those 20 s, and only then can she lose him (added
    2026-12-23) [I: that 437 keeps him her target].
- The spot 49758 is there once 2911 is done, but 2913 needs 2912 as well. Asking too early plays line 2546, "Lose
  Carmelita before you try to free Murray."
- **Exits:** any exit ends the job.

## 6. `m6_rc_chopper` (2918): Aerial Assault

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2919 `t6_rc_chopper_intro` | enters the marker 49770 (−2157, 3556, 2371); entrance 49771 | at once; sequence 2834, on a replay hint 1090 |
| 2920 `…_battle_intro` | jumps on the blue train and opens the hatch, spot 49684 | arriving in row 29 |
| 2922 `…_battle` | flies the chopper | 20 targets destroyed |
| 2923 `…_complete` | – (option 1272) | sequence 2069 |

- On starting, the blue train's clip is set to 10 s (18 s on a replay), rate 1.
- **Failures:** the blue train reaches volume 49773 (−3206, 7670, −25) before Bentley is in: string 1077, "You have to get
  into the train before it goes through the tunnel." The chopper is destroyed in row 29: string 847.
- The scene 2921 before the battle plays the first two times; later the battle starts at once with hint 1091.
- **The battle** moves along the train in steps. A step starts when the count of destroyed targets is reached:

| Count | State | What comes |
|---:|---:|---|
| start | 49606 | launchers 51663 and 51661 |
| 2 | 49613 | ten fighters, one each 0.5 s; shooters after 8 and 9 s |
| 4 | 49614 | launchers 51659, 51657, 51655, 51653, one each 0.5 s |
| 8 | 49615 | twenty fighters; shooters after 14, 15, 17 and 18 s |
| 12 | 49616 | launchers 51651 and 51649; ten fighters |
| 14 | 49617 | thirty fighters; after 18 s the last step begins by itself |
| – | 51960 | shooters after 2, 2, 6 and 6 s; launchers 51643 and 51614 |

  At each step the whole field (49603) moves on along the train in 1.67 s: y −8,724, then −5,489, −1,722, 1,954, 6,036,
  10,118, 13,748, 17,805.
  Launchers and shooters count, fighters do not. Launchers 51645 (548, 11027, 562) and 51647 (−502, 11027, 562) are never
  switched on by these steps, but would count if destroyed.
- **Launcher:** three stages, so three hits: a stage with no count takes one [R]. When working, it lobs a missile every 4 s
  to a point near its aim point (±150), 1.5 s in flight; there it bursts into 7 pieces flying out at 350 for 5 s.
- **Fighter:** flies one path of 2.8 to 8.1 s, one hit. **Shooter:** three hits [I, as above]; every 0.75 to 2 s it
  jumps to another place; every second time it fires one piece at 400.
- Touching a fighter or a shooter sets off a blast of value −20, radius 100, and destroys it.
- **The chopper 49605** (class 50 object 50723):
  - Speed 600 × stick in this job, along the axes of the world [I]; with the stick let go the speed falls by a tenth each update.
  - Missile (Square, may be held): one every 0.25 s, speed 4,000, value −5, 0.5 s of life.
  - Bomb (Cross, each press): at most one every 0.5 s, value −20, radius 400, dropped away from the camera at 8,000.
  - **100 hit points.** A hit takes the bullet's value, anything else 20. Then 1.67 s without further harm. At 0 the job fails
    2 s later.
- **To finish 2922** (added 2026-12-23) only the chopper's own shots and bombs matter, on launchers and shooters. Bentley himself is out of play, and none of
  the creatures of row 29 counts.
- **Exits:** any exit but the one to row 29 ends the job.

## 7. `m6_train_blue` (2924): Theft on the Rails

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2925 `t6_train_blue_intro` | enters the marker 49776 (−12553, −4132, 2325); entrance 49777 | at once; sequence 2835, on a replay hint 1092 |
| 2926 `…_interior` | jumps on the blue train and opens the hatch, spot 49686 | arriving in row 29; also volume 49780 |
| 2927 `…_complete` | reaches the engine: volume 49780 (−5, 21388, 328) | sequence 2929 (the lung 48352) |

- The blue train runs on another clip for this job, 49622 (55.97 s), from 25 s (36 s on a replay), rate **0.75**.
- **Failure:** the train reaches volume 49779 (−9742, 5801, 1521) before Sly is in: string 1077.
- The way through row 29 is in section 10.
- **Exits:** any exit but the one to row 29 ends the job.

## 8. `m6_kidnap_bearcubs` (2930): Bear Cub Kidnapping

| Task | What the player does | What completes it (→ 2) |
|---|---|---|
| 2931 `t6_kidnap_bearcubs_intro` | enters the marker 49790 (4798, 3632, 2041); entrance 49791 | at once; sequence 2836, on a replay hint 1099 |
| 2932 `…_grab1` | Murray picks up cub 49625 (7023, 5718, 860) | the cub's script, on state 22 |
| 2933 `…_throw_in_cage1` | throws it over the fence | the cub enters volume 56714, by 49792 (934, −5876, 223) |
| 2936 `…_throw_in_cage1_complete` | – ; entrance 49794 (839, −5268, −67) | at once |
| 2937 `…_enter_cave` | goes into the bear cave | volume 56686 makes it current; then at once |
| 2938 `…_grab2` | picks up cub 49626 (−3008, 4227, −319) | the cub's script, on state 22 |
| 2939 `…_throw_in_cage2` | throws it over the fence | the cub enters volume 56708, by 49797 (934, −5876, 223) |
| 2940 `…_complete` | – (option 1272) | sequence 2941 |

- **The grabs** (2932, 2938) are ended by the cub's own state 22, being held by Murray, and by nothing else; volume 49796 only takes the train away
  (added 2026-12-23). Killing the cub fails the job, so he has to pick it up, not fight it.
- The two fence volumes are boxes of ±75 × ±75 × ±50 and each answers only its own cub.
- **A cub that gets loose** (its state becomes 30 or 31) puts its grab task back to 1: it has to be caught again.
- **Failure:** a cub is killed (task event 23 or 24 about it): string 1098, "You must keep the bear cub from dying!" A cub
  has 100 hit points.
- When Murray enters volume 49796 (−2697, 4119, 62) in the cave, the blue train (49628 to 49632) and 49581 leave the world. They
  come back, about half-way through their clips, when the job stops.
- **The mother.** Sequence 2941 brings the bear 49639 (−3839, −3771, 174). The fence 49634 (947, −5886, −81) breaks only by
  her hit, only while she runs list 2942 and 2940 is current; every other hit on it does nothing.
- While the job is current, barrier 49788 (939, −5884, 420) stands at the fence and stops only Murray
  ([interactables.md](interactables.md) 6).
- **Exits:** any exit ends the job.

## 9. `m6_heist` (2948): Operation: "Choo-Choo"

| Task | Row | Player | What the player does | What completes it (→ 2) |
|---|---:|---|---|---|
| 2951 `t6_heist_intro` | 27 | Murray | enters the marker 33924 (594, −5994, −144) | sequence 1891, exit 2952 to row 30 |
| 2953 `…_train_1_intro` | 30 | Sly | – | sequence 2954; on a replay at once |
| 2955 `…_train_1` | 30 | Sly | goes through the first half of the train | volume 49830 (0, 4618, 390); volume 49829 (0, 1175, 674) makes it current |
| 2957 `…_rc_chopper_1_intro` | 30 | Sly | – | sequence 2958; on a replay at once |
| 2960 `…_rc_chopper_1` | 30 | Bentley | beats Neyla's flying machine | its health at 0 |
| 2961 `…_rc_chopper_1_complete` | 30 | – | – (option 1272) | sequence 2962 |
| 2963 `…_train_2_intro` | 30 | Sly | – ; entrance 49837 (201, 4684, 97) | at once; line 2615 after 4 s |
| 2964 `…_train_2` | 30 | Sly | goes on to the engine | volume 49846 (6, 25728, 369), which asks for 2965 |
| 2965 `…_rc_chopper_2_intro` | 30 | Sly | – | sequence 2966; on a replay at once |
| 2967 `…_rc_chopper_2` | 30 | Bentley | beats her again | its health at 0 |
| 2968 `…_complete` | 30 | Sly | – (option 1272) | sequence 2128 (the stomach 49854) |

- There is **no event 26 and no event 61 handling**: no way out by an exit, no abandon icon.
- The marker opens the heist only after briefing 2947. In row 27 the job removes 49581, 49583 and 49584.
- Murray and Bentley ride the hand car 49650 (0, −10971, −151) behind the train.
- Barrier 49817 (0, −9942, 703) stands at the back once 2953 is done and stops only Sly. The way through is in section 10.

### 9.1 Neyla's machine

The same object 49642 fights twice. The chopper is that of section 6, with a fresh 100 hit points; losing it fails the job.

- **Its health** is **200 − 100 × the difficulty help** (0 to 1), so 200 with no help. A chopper missile takes 1, a
  chopper bomb 3, anything else nothing.
- At **80 %** of its health it changes to the second set of attacks. It uses that set to the end.
- **Choice:** when an attack is over, the next is drawn at random from the current set, never the same twice running.

| Fight | Until 80 % | After |
|---|---|---|
| 1 (2960) | 50565, 50555, 50559 | 50565, 50555, 50567, 50563 |
| 2 (2967) | 50557, 50553, 50549 | 50557, 50553, 50551, 50561 |

| Attack | What it does |
|---:|---|
| 50549 | crosses the field; twenty fighters, one each 0.5 s, and four aimed pieces between them; straight pieces from three points at the start [I: until the first crossing ends] |
| 50551 | crosses the field; ten fighters, one each 0.5 s |
| 50553 | two mortar shells, 1.5 s apart, repeated while it waits |
| 50555 | shoots the main gun (Neyla's own list 50650, six bursts) |
| 50557 | fans, then homing missiles from alternating sides, one each 0.5 s, then fans |
| 50559 | aimed pieces from alternating sides, three to a side, with fans between; straight pieces all the while |
| 50561 | three fans, then five volleys of three aimed pieces, 0.35 s apart |
| 50563 | six drifting objects, one each 1.25 s, from alternating sides; aimed pieces all the while |
| 50565 | crosses the field shooting straight pieces from both sides, a pair each 0.3 s |
| 50567 | three pairs of homing missiles, 0.5 s apart, then three fans |

**How long an attack lasts** (added 2026-12-23). Every attack is a sequence that steers her machine with command 638 on the state machine 49649 and
**waits for each change**. The changes are clips of the machine:

| Change to | Clip length |
|---|---:|
| 11700, 4486, 4491 (the crossing places), 51236, 51237 | 1.67 s each |
| 51233 (standing to shoot) | 1.67 s; 3.33 s if she is there already |
| 51234 | 2.0 s, back to the start 5.0 s |
| 51235 | 4.17 s, back to the start 1.67 s |

So 50565, five changes and 1 s, takes about 9 s; 50555, one change and Neyla's list 50650 of six 1 s clips (command 711, also waited for), 7 to 8 s;
50557 about 7 s; 50553 about 11 to 15 s. The shots come during these times. If the attacks end within a frame or about a second, the machine is
not moving through its states, or Neyla (8436) is not running her lists: then hardly any shot is fired, and the fight is empty but still endless.

**What ends the fights.** Only her health at 0, and only the chopper's shots lower it: with no help 200 missiles, 50 s of steady hits at one
each 0.25 s, or 67 bombs. There is no time limit. Nothing Sly, Murray or Bentley do on the train counts.

| Shot | Numbers |
|---|---|
| Fan | 7 pieces over 160°, speed 450, 3 s |
| Aimed piece | at the chopper, speed 450, 2.5 s |
| Straight piece | speed 600, 2.5 s |
| Drifting object | speed 500 |
| Mortar shell | to a point 300 ahead of the chopper, ±200 to the side; 2 s in flight; bursts into 7 pieces all round, 2.5 s |
| Homing missile | started with the values 800, 0.3, 0.7 and 2 (properties 1559 to 1562); their meaning was not read |

**Contact values** of the enemies' shots in rows 29 and 30 [D; which attack uses which is taken from the names, I]:

| Object | Value | Radius | Speed |
|---|---:|---:|---:|
| 50539, the pieces of a launcher's burst (its missile 50710 itself: 0) | −20 | 200 (default) | – |
| 50434, fighters, shooters and jammers | −20 | 100 | – |
| 50663, the boss's bursting pieces | −20 | 150 | – |
| 50671, the boss's missile | −20 | 100, characters 200 (default) | – |
| 19728, machine-gun bullet | −10 | 50, characters 200 (default) | 10,000 |

## 10. Along the trains: rows 29, 30 and 31

All three trains stand still in their own rows and run along +y; the player starts on the caboose, around y −8,400, and
the engine is at the far end. The names below are the packages'. A carriage is about 3,890 long. The floor inside is at
z 50, the roofs at about z 500 and above.

| Row | Carriages in order (y of the middle) |
|---:|---|
| 31 | caboose −8,087; passenger −5,089, −1,201, 2,686; flatbed 6,566; passenger 10,446; flatbed 14,336; passenger 18,218; flatbed 22,097; engine 25,979 |
| 29 | caboose −8,087; passenger −5,089, −1,207, 2,666; flatbed 6,555; passenger 10,435, 14,342, 18,222; engine 22,099 |
| 30 | caboose −8,087; passenger −5,110, −1,218, 2,672, 6,560; flatbed 10,452; passenger 14,341; flatbed 18,236; passenger 22,132; engine 26,011 |

- **Nothing is locked.** No door, volume or script along the way holds the player back; only the volumes at the engine
  (and in row 30 half-way) complete anything. The inner doors (`c_door_train_int`) have no options and no script: whether
  they stand open is in their placement and was not looked at.
- Inside a passenger carriage, volume 47858 exchanges the outdoor sound of the train for the indoor one.
- Row 31 has two bouncing tarpaulins 37225, at (13, 1000, 106) and (13, 8748, 106), each a pad (class 83).

**Laser beams** (class 85, see [alarms-sensors.md](alarms-sensors.md) 2). They stop only the playable characters and take
the usual 10. A "floor grid" is a set of beams some 60 above the floor, a "sweep" hangs from the ceiling to the floor and
swings across the carriage.

| Row | Lasers | Beams |
|---:|---|---|
| 31 | 47811 (9, −6051, 303), 47805 (9, −5079, 303), 47810 (9, −4108, 303) | sweep, five each; their lower ends go back and forth in 2 to 2.7 s |
| 31 | 47927 (11, −1727, 11) | floor, five lengthwise, moving sideways, 1.5 s |
| 31 | 47928 (259, −1171, 11), 47933 (37, −1635, 11) | floor, five each, still |
| 31 | 48175 (10, 17776, 12) | floor, two lengthwise, moving sideways, 4 s |
| 31 | 48176 (258, 18255, 12), 48177 (36, 17801, 12) | floor, five each, running round the carriage in 9 s |
| 29 | 51487 (0, −1722, 15) | floor, six lengthwise still and one moving, 1.3 s |
| 29 | 51535 (44, 10002, 39), 51536 (367, 10465, 39) | floor, five each, running round the carriage in 2.3 s |
| 30 | 50201 and 50206, both at (5, −1208, 272) | three each, from fixed points to points that move in 1.3 to 2.3 s |
| 30 | 50211 (282, −1186, 95), 50212 (36, −1602, 95) | floor, five each, running round in 3 s |

- In row 30's laser carriage three crawl spaces, 50187 (−156, −2280, 49), 50189 (341, −2280, 49) and 50191 (49, −178, 49),
  lie at its two ends. While the player is in one, object 50199 is there. So one can crawl past the beams [I].

**Guards.** A moose guard is class 58 with 40 hit points. Some walk a loop, for 5 to 15 s at a time with 3 to 4 s of
standing between; the others stay where they are, some with another resting clip.

| Row | Who | Where |
|---:|---|---|
| 31 | geese 48461, 48463, 48465 | on the first flatbed, y 6,035 to 7,840 |
| 31 | geese 48467, 32423 | on the roof of the carriage after it, (104, 11040, 877) and (−24, 10239, 877) |
| 31 | eagles 33532 to 33535 and 48475; 48469, 48471, 48473 | y 2,275 to 4,016 at z 764; y 10,211 to 11,564 at z 2,307 |
| 31 | goats 48459, 44947 and moose 48481, standing | second flatbed, y 15,170 to 15,586 |
| 31 | moose 48477 and 48479, standing | last flatbed, y 22,983 |
| 29 | moose 48477 (258, −3918, 58), 48481 (−228, −5331, 58), standing | first carriage |
| 29 | two goats, both 51748, each on a loop (51752, 51757) | on the roof of the third carriage, y 1,812 to 4,120 |
| 29 | geese 48465, 48467 | the same roof |
| 29 | moose 33453 (−238, 6326, 113) and 33454 (−346, 7114, 102), loops 51762 and 51773 | flatbed, y 5,727 to 7,520 |
| 29 | moose 51765, loop 51768; 51744 (81, 13611, 58) and 33455 (186, 15002, 58), standing | fifth carriage |
| 29 | moose 48479, 49656, 51743, standing | last carriage; volume 51741 (9, 18234, 86), from about y 10,230 on, brings them in |
| 30 | moose 49656 (−69, −4830, 48) and 36821 (202, −3595, 104), standing | first carriage |
| 30 | **Bison** 32248 (−81, 3517, 65), loop 50874 | third carriage, y 1,817 to 3,407 |
| 30 | eagles 33532, 33533, 33534 | y 6,240 to 7,179 at z 801 |
| 30 | moose 48479, loop 21988; 49659 (−28, 11172, 92), standing | first flatbed, y 9,731 to 11,359 |
| 30 | geese 48467, 32423 | y 13,400 to 13,780, carriage after it |
| 30 | moose 49657 and 49658, loops 50883 and 49676 | second flatbed, y 17,296 to 19,518 |
| 30 | moose 48477, loop 50890; 33452 (−286, 22267, 50), standing | last carriage |

- **Hiding tables** 37155 (class 98, crawl space on each side): row 29 (16, 6116, 94) and row 30 (25, 10044, 94), both on
  the flatbeds with walking guards.
- **Climbs.** Row 30: six iron plates (`c_iron_plate`) and four copies of the class-19 object 32416 along both outer walls
  of the carriage at y 14,341, from y 13,684 to 15,719, and ladders 50842 (−238, −8989, 112) and 50802 (−195, 4924, 112).
  Row 29: ladder 51201 (−232, 1037, 101).
- **Way back.** In row 31 the climbing object 48519 (−330, 25252, 481), while used, switches on volume 34519
  (−315, 25224, 769). Entering that starts sequence 34517, which leaves by exit 34514 to row 27.
- Lines on the way in row 29: 2571 at volume 49781 (−107, 1091, 1088), 2572 at volume 49782 (−16, 8829, 370), once each.
- At the end of a train the sequence there removes the guards that could disturb it: 48477 and 48479 in row 31, all eight
  moose guards in row 30.

## 11. To build

- Trains on looped clips that can be set to a time, boarded while they move, with a volume that fails the job (4, 6, 7).
- Balloons that throw the glider up, and a landing contact that tests a tank (3).
- A tail with two limits, distance and notice, and a pickpocket round that ends when the victim loses the player (5).
- A flying machine steered along the world's axes and stepped waves counted by destroyed targets (6, 9.1).
- A carried creature that can get loose and set its task back (8).
- Beams that swing from the ceiling and grids that run round a carriage (10).

## 12. Open questions

1. Which floors, roofs and hatches join the carriages, and whether the inner doors stand open (section 10): this needs the
   carriages' shapes.
2. The gliding values (section 3).
3. Which of the objects in 9.1's value table each attack uses, beyond the names.
4. Whether launchers 51645 and 51647 can really be hit before the end, which would shorten the battle (section 6).
5. Whether Bison (32248 (−81, 3517, 65) in row 30) can fail the heist by noticing Sly: the job itself has no such rule.
