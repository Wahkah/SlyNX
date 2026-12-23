---
id: sly3-behaviour-task-completion
title: Sly 3 - what completes every task (appendix)
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 3 USA (SCUS-97464), all 39 worlds walked; executable SCUS_974.64 SHA-256
      ce817858306efd711f08bbc14f393455280119cb00b894bdc9fb1fa47bcbb338: the options, scripts and script modules of every
      object that names a task
    used_for: every row of the tables [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp
    used_for: what the task states mean; marked [R]
reviewed_by: pending
date: 2026-12-22
---

# Sly 3: what completes every task

A list to check a build's route against: for each of the 965 tasks, what makes it current and what completes it. What
the player does is in [missions.md](missions.md) 4 to 16; the rules for the states are in its sections 2 to 4.

**How it was made.** A program collected every option, script and module that names a task. The 133 tasks without a
direct route were then read by hand. **The rows are a single reading, and nothing was checked in play.** Where this
list and missions.md differ, compare both with the disc.

- **Becomes current by:** "at once" is option 1399 (when it becomes available). "At a world start" is a request that the
  task's module makes when a world starts. A waypoint, trigger, use point or lever is an object that asks for it. "–"
  means that no direct trigger was found: the task is completed from the available state, or code asks for it by a
  list. At most four are given.
- **Completed by:** sets state 2. "(→ 3)" sets it closed instead, which also opens the tasks after it. Several entries
  are alternatives; at most four are given.
- "Own script" is option 1408, the script that starts when the task becomes current. It completes the task when it
  has run, which can be after waiting for the player.
- "At once, on becoming current" is option 1405.
- An object ID can stand for different objects in different worlds (script 2087 is in two episodes). Read it in the
  task's own world.

**Result:** every task has a known route or is never completed by design; none is left untraced. **25 tasks are never
completed**, and a check of a build must not count them as failures [D that nothing completes them; I that this is
intended]:

| Tasks | What they are | Does another task wait for them? |
|---|---|---|
| 1818, 2515, 2933, 3321, 3805, 4207, 4568 | the end markers `t0_trainer_complete` and `t1_complete` to `t6_complete` | no |
| 2408, 3322, 3333, 4208 | the `…_multi_sentinel` tasks and `t1_cops_robbers_sentinel` | yes: 1811, 1814, 1815, 1816, the starts of the two-player games. So these stay shut in the story, and the games are started from outside the task graph |
| 2413, 3329, 3337, 4214 | the two-player games | yes: 2415, 3331, 3339, 4217, the resume tasks of their jobs. A game ends on its result screen |
| 2840 | `t2_shaman_wayback_intro`, the Guru's walk home; entering a safe house takes the player out of it | no |
| 2815, 2824, 2828, 3969, 3971, 3973, 3975, 3977, 3979 | tasks with option **1398**: they count as done while they are only available | yes, but the option satisfies them at once |

- **2673 to 2676** are a side chain of spoken hints. They are completed only if the player gets the hints, and no task
  outside the chain waits for them.
- 52 tasks are only ever closed (→ 3), never set to 2. A check for "state 2" alone would miss them.
- **Tasks that wait for a purchase:** 3161 (Hover Pack), 3256 (Paraglide), 3537 (Grapple-Cam) and
  3988 (the quiet-kill move). Each starts a job, and the job stays shut until the item is owned. The task's script
  tests for it.

## 0. Prologue (world 35)

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1798 | `t0_jbintro_approach_intro` | trigger 16374 | own script |
| 1799 | `t0_jbintro_approach_complete` | at once | at once, on becoming current |
| 1800 | `t0_jbintro_trek_to_vault_intro` | at once | own script |
| 1801 | `t0_jbintro_vault` | at once | own script |
| 1802 | `t0_jbintro_vault_run_away` | at once | at once, on becoming current |
| 1803 | `t0_jbintro_land_beast_intro` | trigger 16432 | own script |
| 1817 | `t0_jbintro_complete` | at once | at once, on becoming current |
| 4253 | `t0_intro` | – | script 4262 (→ 3) |
| 4266 | `t0_attract_mode` | at once | own script |
| 4272 | `t0_jbintro_approach_reminder` | at once | event 29 |
| 4274 | `t0_jbintro_approach_chatter` | trigger 16377 | own script |
| 4276 | `t0_jbintro_approach_rc_chopper` | trigger 16378 | own script |
| 4278 | `t0_jbintro_approach_shaman_bridge` | trigger 16385 | own script |
| 4280 | `t0_jbintro_approach_pk_strike` | trigger 16389 | own script |
| 4285 | `t0_jbintro_lab_entrance` | trigger 16394 | event 29 |
| 4287 | `t0_jbintro_lab_security_walls` | trigger 16395 | own script |
| 4289 | `t0_jbintro_lab_complete` | trigger 16396 | own script |
| 4290 | `t0_jbintro_elevator_intro` | trigger 16398 | own script |
| 4299 | `t0_jbintro_elevator` | – | script 4297 (of 4289) |
| 4300 | `t0_jbintro_elevator_complete` | – | script 4297 (of 4289) |
| 4302 | `t0_jbintro_trek_to_vault_alarm` | trigger 16410 | at once, on becoming current |
| 4304 | `t0_jbintro_vault_power_intro` | trigger 16411 | own script |
| 4306 | `t0_jbintro_vault_power` | module 4 of `m_ext_jbintro_lab_vault` (15351) | own script |
| 4314 | `t0_jbintro_vault_escape` | trigger 16420 | trigger 16421 |
| 4316 | `t0_jbintro_escape` | at once | script 4315 (of 4314) |
| 4319 | `t0_jbintro_land_beast` | at once | own script |
| 4323 | `t0_jbintro_land_beast_complete` | at once | own script |

## 2. Episode 2, the training in the Hazard Room (world 2)

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1818 | `t0_trainer_complete` | at once | **never**: end marker |
| 4573 | `t0_trainer_intro` | at once | own script (→ 3) |
| 4575 | `t0_trainer_second_group_available` | – | its module, when the saved progress it tests is set (→ 3) |
| 4576 | `t0_trainer_murray_available` | – | its module, when the saved progress it tests is set (→ 3) |
| 4579 | `t0_navigate_intro` | lever 163566 | own script |
| 4583 | `t0_navigate_dest_1` | trigger 164125 | at once, on becoming current |
| 4584 | `t0_navigate_dest_2_intro` | at once | own script |
| 4586 | `t0_navigate_dest_2` | trigger 164121 | at once, on becoming current |
| 4587 | `t0_navigate_dest_3_intro` | at once | own script |
| 4589 | `t0_navigate_dest_3` | trigger 164117 | at once, on becoming current |
| 4590 | `t0_navigate_dest_4_intro` | at once | own script |
| 4592 | `t0_navigate_dest_4a` | trigger 164113 | at once, on becoming current |
| 4593 | `t0_navigate_dest_4b` | trigger 164109 | at once, on becoming current |
| 4594 | `t0_navigate_complete` | at once | own script |
| 4598 | `t0_climb_intro` | lever 163564 | at once, on becoming current |
| 4599 | `t0_climb_spire_intro` | at once | own script |
| 4601 | `t0_climb_spire` | trigger 163879 | at once, on becoming current |
| 4602 | `t0_climb_crawl_intro` | at once | own script |
| 4604 | `t0_climb_crawl` | trigger 163875 | at once, on becoming current |
| 4605 | `t0_climb_complete` | at once | own script |
| 4609 | `t0_ascend_intro` | lever 163524 | at once, on becoming current |
| 4610 | `t0_ascend_hook_intro` | at once | own script |
| 4612 | `t0_ascend_hook` | trigger 163870 | at once, on becoming current |
| 4613 | `t0_ascend_pipe_intro` | at once | own script |
| 4615 | `t0_ascend_pipe` | trigger 163866 | at once, on becoming current |
| 4616 | `t0_ascend_wallhook_intro` | at once | own script |
| 4618 | `t0_ascend_wallhook` | trigger 163862 | at once, on becoming current |
| 4619 | `t0_ascend_complete` | at once | own script |
| 4624 | `t0_npc_intro` | lever 163562 | own script |
| 4626 | `t0_npc_pickpocket` | – | trigger check: the pocket is empty |
| 4627 | `t0_npc_pickpocket_done` | at once | own script |
| 4629 | `t0_npc_pickpocket_move_intro` | at once | own script |
| 4631 | `t0_npc_pickpocket_move` | – | trigger check: the pocket is empty |
| 4632 | `t0_npc_pickpocket_move_done` | at once | own script |
| 4634 | `t0_npc_run_away_intro` | at once | own script |
| 4636 | `t0_npc_run_away` | at once | own script |
| 4638 | `t0_npc_run_away_done` | at once | own script |
| 4640 | `t0_npc_run_by_intro` | at once | own script |
| 4644 | `t0_npc_run_by_dest` | trigger 164169 | at once, on becoming current |
| 4645 | `t0_npc_run_by_escape` | at once | own script |
| 4649 | `t0_npc_run_by_escape_1` | – | script 4647 |
| 4650 | `t0_npc_run_by_escape_2` | – | script 4647 |
| 4651 | `t0_npc_run_by_done` | at once | own script |
| 4653 | `t0_npc_kill_intro` | at once | own script |
| 4655 | `t0_npc_kill` | – | event 16: the guard is beaten |
| 4656 | `t0_npc_kill_move_intro` | at once | own script |
| 4658 | `t0_npc_kill_move_1` | – | event 16: the guard is beaten |
| 4659 | `t0_npc_kill_move_2` | – | event 16: the guard is beaten |
| 4660 | `t0_npc_move_kill_done` | at once | own script |
| 4662 | `t0_npc_deathtrap_intro` | at once | own script |
| 4664 | `t0_npc_deathtrap` | at once | event 16: the guard is beaten |
| 4666 | `t0_npc_complete` | at once | own script |
| 4668 | `t0_trainer_intial_missions` | at once | its module, on becoming current (→ 3) |
| 4671 | `t0_spycam_intro` | lever 163560 | own script |
| 4673 | `t0_spycam_binoc` | – | own script |
| 4675 | `t0_spycam_pic_1` | – | photo of 164009 |
| 4676 | `t0_spycam_pic_1_done` | at once | own script |
| 4678 | `t0_spycam_move_intro` | at once | own script |
| 4680 | `t0_spycam_move_binoc` | – | at once, on becoming current |
| 4681 | `t0_spycam_move_1` | – | photo of 164041 |
| 4682 | `t0_spycam_move_2` | – | photo of 164039 |
| 4683 | `t0_spycam_complete` | at once | own script |
| 4687 | `t0_bentley_npc_intro` | lever 163558 | own script |
| 4689 | `t0_bentley_npc_bomb` | module 0 of `i_trainer_bentley_npc` (163912) | at once, on becoming current |
| 4690 | `t0_bentley_npc_bomb_asleep_intro` | at once | own script |
| 4692 | `t0_bentley_npc_bomb_asleep` | – | at once, on becoming current |
| 4693 | `t0_bentley_npc_sleep_intro` | at once | own script |
| 4695 | `t0_bentley_npc_sleep` | at once | own script |
| 4697 | `t0_bentley_npc_combo_move_intro` | at once | own script |
| 4699 | `t0_bentley_npc_combo_move` | – | at once, on becoming current |
| 4700 | `t0_bentley_npc_pickpocket_intro` | at once | own script |
| 4702 | `t0_bentley_npc_pickpocket` | – | trigger check: the pocket is empty |
| 4703 | `t0_bentley_npc_pickpocket_done` | at once | own script |
| 4705 | `t0_bentley_npc_pickpocket_move_intro` | at once | own script |
| 4707 | `t0_bentley_npc_pickpocket_move` | – | trigger check: the pocket is empty |
| 4708 | `t0_bentley_npc_pickpocket_move_done` | at once | own script |
| 4710 | `t0_bentley_npc_complete` | at once | own script |
| 4714 | `t0_murray_intro` | lever 163556 | own script |
| 4716 | `t0_murray_throw` | module 4 of `i_trainer_murray` (164295) | at once, on becoming current |
| 4717 | `t0_murray_throw_guard_intro` | at once | own script |
| 4719 | `t0_murray_throw_guard` | – | module 3 of `i_trainer_murray` (164291) |
| 4720 | `t0_murray_throw_guard_done` | at once | own script |
| 4722 | `t0_murray_combo_guard_intro` | at once | own script |
| 4724 | `t0_murray_combo_guard_remind` | module 7 of `i_trainer_murray` (164358) | own script |
| 4726 | `t0_murray_combo_guard` | – | module 2 of `i_trainer_murray` (164282) |
| 4727 | `t0_murray_combo_guard_done` | at once | own script |
| 4729 | `t0_murray_shakedown_intro` | at once | own script |
| 4731 | `t0_murray_shakedown` | – | event 17 with an empty pocket |
| 4732 | `t0_murray_shakedown_done` | – | event 16: the guard is beaten |
| 4734 | `t0_murray_juggle_more_intro` | at once | own script |
| 4736 | `t0_murray_juggle_more` | module 1 of `i_trainer_murray` (164259) | at once, on becoming current |
| 4738 | `t0_murray_juggle_more_done` | at once | own script |
| 4740 | `t0_murray_bellyflop_intro` | at once | own script |
| 4742 | `t0_murray_bellyflop` | module 0 of `i_trainer_murray` (164235) | at once, on becoming current |
| 4743 | `t0_murray_complete` | at once | own script |

## 3. Episode 3, Venice

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1804 | `t1_canal_chase_minigame_intro` | at once | own script |
| 1810 | `t1_gauntlet_interior_intro` | at once | own script |
| 1811 | `t1_cops_robbers_intro` | – | own script |
| 1819 | `t1_heist_complete` | at once | own script |
| 1825 | `t1_chalktalk1` | at a world start | its module, on becoming current (→ 3); module 9 of `v_macro` (2065) (→ 3) |
| 1826 | `t1_chalktalk2` | at a world start | its module, on becoming current (→ 3) |
| 1827 | `t1_chalktalk3` | at a world start | its module, on becoming current (→ 3) |
| 2064 | `t1_intro` | – | script 2065 (→ 3) |
| 2083 | `t1_intro_outside_safehouse` | script 2061 | own script (→ 3) |
| 2086 | `t1_recon_intro` | waypoint 121540 | own script |
| 2089 | `t1_recon_interpol_roof` | trigger 140617 | own script |
| 2091 | `t1_recon_cell_dialog` | at once | own script |
| 2099 | `t1_recon_key_intro` | at once | own script |
| 2105 | `t1_recon_go_to_key` | use point 138235 | at once, on becoming current |
| 2106 | `t1_recon_get_key` | at once | own script |
| 2109 | `t1_recon_get_to_cell` | trigger 138216 | own script |
| 2111 | `t1_recon_open_cell_intro` | use point 138214 | at once, on becoming current |
| 2112 | `t1_recon_open_cell` | at once | own script |
| 2115 | `t1_recon_tumble_lock` | – | event 29: the lock is open |
| 2116 | `t1_recon_escape` | at once | own script |
| 2123 | `t1_recon_chase_start` | at once | own script |
| 2128 | `t1_recon_chase_complete` | trigger 140652 | own script |
| 2134 | `t1_recon_complete` | at once | at once, on becoming current |
| 2136 | `t1_post_chalktalk1` | – | own script (→ 3) |
| 2138 | `t1_title_after_chalktalk1` | – | script 2061 (→ 3) |
| 2141 | `t1_turf_war_intro` | waypoint 140655 | own script |
| 2151 | `t1_turf_war_battle1` | at once | own script |
| 2153 | `t1_turf_war_battle1_complete` | at once | own script |
| 2155 | `t1_turf_war_battle2` | at once | own script |
| 2157 | `t1_turf_war_battle2_complete` | at once | own script |
| 2159 | `t1_turf_war_battle3` | at once | own script |
| 2161 | `t1_turf_war_battle3_complete` | at once | own script |
| 2163 | `t1_turf_war_battle4` | at once | own script |
| 2165 | `t1_turf_war_battle4_complete` | at once | at once, on becoming current |
| 2166 | `t1_turf_war_complete` | at once | own script |
| 2171 | `t1_ball_intro` | waypoint 140670 | own script |
| 2173 | `t1_ball_first_launch` | module 36 of `v_macro` (2168) | own script |
| 2175 | `t1_ball_first_pound` | – | own script |
| 2178 | `t1_ball_destroy_tank1` | – | at once, on becoming current |
| 2179 | `t1_ball_destroy_tank2` | – | at once, on becoming current |
| 2180 | `t1_ball_destroy_tank3` | – | at once, on becoming current |
| 2181 | `t1_ball_destroy_tank4` | – | at once, on becoming current |
| 2182 | `t1_ball_destroy_tank5` | – | at once, on becoming current |
| 2183 | `t1_ball_destroy_tank6` | – | at once, on becoming current |
| 2184 | `t1_ball_complete` | at once | own script |
| 2192 | `t1_run_intro` | waypoint 140673 | own script |
| 2194 | `t1_run_destroy_target_1` | use point 139451 | own script |
| 2198 | `t1_run_get_tnt_2_intro` | at once | own script |
| 2200 | `t1_run_get_tnt_2` | – | trigger 140679 |
| 2201 | `t1_run_destroy_target_2_intro` | at once | own script |
| 2204 | `t1_run_destroy_target_2` | use point 139452 | own script |
| 2206 | `t1_run_gauntlet_intro` | at once | own script |
| 2208 | `t1_run_gauntlet` | module 0 of `v_ext_run` (139494) | own script |
| 2210 | `t1_run_return_to_bentley_intro` | at once | own script |
| 2212 | `t1_run_return_to_bentley` | at once | trigger 140689 |
| 2214 | `t1_run_chase_intro` | at once | own script |
| 2220 | `t1_run_chase` | – | the last message of command list 2218 (the boss at the end of his route with Sly near) |
| 2221 | `t1_run_complete` | at once | own script |
| 2227 | `t1_title_after_chalktalk2` | – | script 2061 (→ 3) |
| 2237 | `t1_follow_intro` | waypoint 140735 | own script |
| 2241 | `t1_follow_take_picture1` | at once | photo of 140741 |
| 2242 | `t1_follow_lion_move_to_dump_station_2` | at once | own script |
| 2245 | `t1_follow_take_picture2` | trigger 140745 | photo of 139578 |
| 2247 | `t1_follow_lion_move_to_dump_station_3` | at once | own script |
| 2250 | `t1_follow_take_picture3` | trigger 140752 | photo of 139584 |
| 2252 | `t1_follow_lion_move_to_dump_station_4` | at once | own script |
| 2256 | `t1_follow_take_picture4` | trigger 140760 | photo of 139595 |
| 2258 | `t1_follow_pictures_complete` | at once | own script |
| 2260 | `t1_follow_move_to_ferris_wheel` | at once | own script |
| 2266 | `t1_follow_listen_to_lion_boss_intro` | at once | own script |
| 2268 | `t1_follow_listen_to_lion_boss` | – | script 2269 |
| 2272 | `t1_follow_control_box` | at once | own script |
| 2274 | `t1_follow_complete` | at once | own script |
| 2284 | `t1_gauntlet_intro` | waypoint 140788 | own script |
| 2286 | `t1_gauntlet_enter` | trigger 140789 | own script |
| 2289 | `t1_gauntlet_simuldoor_1` | trigger 140793 | own script |
| 2293 | `t1_gauntlet_simuldoor_2` | trigger 140795 | own script |
| 2295 | `t1_gauntlet_dock` | – | trigger 140796 |
| 2296 | `t1_gauntlet_gauntlet_intro` | at once | own script |
| 2299 | `t1_gauntlet_door_bomb_1` | trigger 140797 | at once, on becoming current |
| 2301 | `t1_gauntlet_gauntlet` | – | use point 140799 |
| 2302 | `t1_gauntlet_bomb_door_1` | at once | object 140800 broken (Bentley's bomb) |
| 2304 | `t1_gauntlet_tunnel_intro` | at once | own script |
| 2306 | `t1_gauntlet_lasers_1` | trigger 140802 | own script |
| 2308 | `t1_gauntlet_slide_door_1` | – | use point 140809 |
| 2312 | `t1_gauntlet_bomb_door_2` | at once | object 140808 broken (Bentley's bomb) |
| 2314 | `t1_gauntlet_lasers_2` | trigger 140810 | script 2317 |
| 2318 | `t1_gauntlet_simuldoor_3` | trigger 140813 | own script |
| 2320 | `t1_gauntlet_brawl_intro` | trigger 140815 | own script |
| 2322 | `t1_gauntlet_brawl` | at once | own script |
| 2327 | `t1_gauntlet_complete` | at once | own script |
| 2331 | `t1_canal_chase_intro` | waypoint 140821 | own script |
| 2334 | `t1_canal_chase_overheat` | module 76 of `v_macro` (2329) | own script |
| 2341 | `t1_canal_chase_enemy_1` | module 7 of `v_canal_canal_chase` (139848) | own script |
| 2343 | `t1_canal_chase_enemy_2` | module 6 of `v_canal_canal_chase` (139845) | own script |
| 2345 | `t1_canal_chase_enemy_3` | module 5 of `v_canal_canal_chase` (139842) | own script |
| 2347 | `t1_canal_chase_minigame_complete` | at once | own script |
| 2350 | `t1_canal_chase_complete` | at once | own script |
| 2353 | `t1_disguise_intro` | waypoint 140822 | own script |
| 2355 | `t1_disguise_use_disguise_remind` | – | own script; module 87 of `v_macro` (2357) |
| 2357 | `t1_disguise_gate1_pass` | – | own script |
| 2361 | `t1_disguise_apt1_intro` | script 2360 | own script |
| 2364 | `t1_disguise_apt1_puzzle` | – | script 2363 |
| 2365 | `t1_disguise_apt1_complete` | at once; script 2363 | own script |
| 2368 | `t1_disguise_gate1_complete` | script 2370 | own script |
| 2371 | `t1_disguise_gate2_pass` | – | own script |
| 2375 | `t1_disguise_apt2_intro` | script 2374 | own script |
| 2378 | `t1_disguise_apt2_puzzle` | – | script 2377 |
| 2379 | `t1_disguise_apt2_complete` | at once; script 2377 | own script |
| 2382 | `t1_disguise_gate2_complete` | script 2384 | own script |
| 2385 | `t1_disguise_gate3_pass_initial` | – | script 2387 |
| 2388 | `t1_disguise_gate3_pass_final` | – | own script |
| 2393 | `t1_disguise_apt3_intro` | script 2391 | own script |
| 2396 | `t1_disguise_apt3_puzzle` | – | script 2395 |
| 2397 | `t1_disguise_apt3_alarm` | at once | own script |
| 2400 | `t1_disguise_escape_intro` | module 2 of `v_ext_disguise` (140071) | own script |
| 2405 | `t1_disguise_complete` | script 2395; use point 140838 | own script |
| 2408 | `t1_cops_robbers_sentinel` | – | **never**: keeps the two-player game shut in the story |
| 2413 | `t1_cops_robbers` | at once | **never**: two-player game; ends on its result screen |
| 2415 | `t1_cops_robbers_done` | at once | own script |
| 2418 | `t1_title_after_chalktalk3` | – | script 2061 (→ 3) |
| 2422 | `t1_heist_intro` | waypoint 51591 | own script |
| 2424 | `t1_heist_disguise_intro` | at once | own script |
| 2426 | `t1_heist_disguise_pass` | – | own script |
| 2430 | `t1_heist_disguise_get_to_door` | at once | trigger 140859 |
| 2433 | `t1_heist_disguise_double_door` | at once | own script |
| 2440 | `t1_heist_disguise_double_door_complete` | at once | own script |
| 2442 | `t1_heist_disguise_get_bentley` | trigger 140868 | own script |
| 2446 | `t1_heist_disguise_bomb1` | – | tar pipe 140193 broken |
| 2447 | `t1_heist_disguise_bomb2` | – | tar pipe 140196 broken |
| 2448 | `t1_heist_disguise_bomb3` | – | tar pipe 140198 broken |
| 2449 | `t1_heist_disguise_bomb4` | – | tar pipe 140200 broken |
| 2450 | `t1_heist_disguise_bomb5` | – | tar pipe 140202 broken |
| 2451 | `t1_heist_disguise_bomb6` | – | tar pipe 140206 broken |
| 2452 | `t1_heist_disguise_complete` | at once | own script |
| 2454 | `t1_heist_disguise_complete_ext` | at once | own script |
| 2458 | `t1_heist_opera_intro` | at once | own script |
| 2462 | `t1_heist_opera` | at once | own script |
| 2466 | `t1_heist_opera_complete` | at once | own script |
| 2477 | `t1_heist_canal_intro` | at once | own script |
| 2485 | `t1_heist_canal_boss` | – | module 11 of `v_canal_heist` (140401) |
| 2486 | `t1_heist_canal_complete` | at once | own script |
| 2488 | `t1_heist_boss_intro` | at once | own script |
| 2500 | `t1_heist_boss_stage_1` | at once | event 15 while the boss has less than 500 health |
| 2503 | `t1_heist_boss_transition` | at once | own script |
| 2505 | `t1_heist_boss_stage_2` | at once | event 16: the boss is beaten |
| 2512 | `t1_map_intro` | – | at once, on becoming current |
| 2513 | `t1_map` | – | script 4028 |
| 2514 | `t1_map_complete` | at once | at once, on becoming current |
| 2515 | `t1_complete` | – | **never**: end marker |

## 4. Episode 4, the Outback

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1805 | `t2_bar_brawl_drink` | at once | own script |
| 1806 | `t2_shaman_intro` | waypoint 121566 | own script |
| 1820 | `t2_heist_complete` | at once | at once, on becoming current |
| 1828 | `t2_chalktalk_1` | at a world start | its module, on becoming current (→ 3) |
| 1829 | `t2_chalktalk_2` | at a world start | its module, on becoming current (→ 3) |
| 1830 | `t2_chalktalk_3` | at a world start | its module, on becoming current (→ 3) |
| 2555 | `t2_intro` | – | script 2556 (→ 3) |
| 2574 | `t2_intro_inside_safehouse` | at once | own script (→ 3) |
| 2576 | `t2_intro_outside_safehouse` | script 2061 | own script (→ 3) |
| 2578 | `t2_recon_intro` | waypoint 121540 | own script |
| 2579 | `t2_recon_guru_cave_start` | trigger 121541 | at once, on becoming current |
| 2580 | `t2_recon_guru_get_to_cave` | trigger 121543 | own script |
| 2582 | `t2_recon_guru_cave` | at once | own script |
| 2584 | `t2_recon_guru_home_start` | trigger 121544 | own script |
| 2586 | `t2_recon_guru_get_to_home` | trigger 120246 | at once, on becoming current |
| 2587 | `t2_recon_guru_home` | at once | own script |
| 2589 | `t2_recon_guru_cage_start` | trigger 121545 | own script |
| 2591 | `t2_recon_complete` | trigger 120251 | own script |
| 2595 | `t2_title_after_chalktalk1` | – | script 2061 (→ 3) |
| 2597 | `t2_bridge_intro` | waypoint 121546 | own script |
| 2599 | `t2_bridge_enter_cave` | – | script 2600 |
| 2602 | `t2_bridge_cave_interior_intro` | at once | own script |
| 2605 | `t2_bridge_cave_pound_1_intro` | trigger 119434 | own script |
| 2607 | `t2_bridge_cave_pound_1` | module 4 of `o_cave_murray_bridge` (119432) | own script |
| 2609 | `t2_bridge_cave_pound_2_intro` | trigger 119418 | own script |
| 2611 | `t2_bridge_cave_pound_2` | at once | script 2612 |
| 2613 | `t2_bridge_cave_miniboss_intro` | trigger 119375 | own script |
| 2615 | `t2_bridge_cave_miniboss` | at once | own script |
| 2619 | `t2_bridge_cave_leave` | use point 119194 | own script |
| 2621 | `t2_bridge_complete` | at once | own script |
| 2627 | `t2_claw_intro` | waypoint 121551 | own script |
| 2629 | `t2_claw_section1_intro` | at once | own script |
| 2632 | `t2_claw_section1_pipe1` | at once; script 2630 (of 2629) | own script |
| 2634 | `t2_claw_section1_pipe2` | at once | own script |
| 2636 | `t2_claw_section1_pipe3` | at once | own script |
| 2638 | `t2_claw_section1_complete` | at once | own script |
| 2641 | `t2_claw_section2_pipe1` | at once | own script |
| 2644 | `t2_claw_section2_pipe2` | at once | own script |
| 2646 | `t2_claw_section2_pipe3` | at once | own script |
| 2648 | `t2_claw_section2_complete` | at once | own script |
| 2651 | `t2_claw_section3_pipe1` | at once | module 5 of `o_arena_claw` (121559) |
| 2656 | `t2_claw_section3_pipe2` | at once | module 4 of `o_arena_claw` (121560) |
| 2657 | `t2_claw_section3_pipe3` | at once | module 3 of `o_arena_claw` (121561) |
| 2658 | `t2_claw_section3_pipe4` | at once | module 2 of `o_arena_claw` (121562) |
| 2659 | `t2_claw_section3_pipe5` | at once | module 1 of `o_arena_claw` (121563) |
| 2660 | `t2_claw_section3_pipe6` | at once | module 0 of `o_arena_claw` (121564) |
| 2661 | `t2_claw_complete` | at once | own script |
| 2667 | `t2_shaman_disappear` | – | event 89 (the Guru transforms) |
| 2669 | `t2_shaman_gate` | at once | gate 120492 broken (module 1 of `o_ext_shaman`) |
| 2671 | `t2_shaman_gate_done` | at once | trigger 121576 |
| 2673 | `t2_shaman_disappear_audio1` | – | job 2663, on task event 19, after speaking a hint. Side chain: no other task waits |
| 2674 | `t2_shaman_disappear_audio2` | – | job 2663, on task event 19, after speaking a hint. Side chain: no other task waits |
| 2675 | `t2_shaman_disappear_audio3` | – | job 2663, on task event 19, after speaking a hint. Side chain: no other task waits |
| 2676 | `t2_shaman_disappear_audio4` | – | job 2663, on task event 19, after speaking a hint. Side chain: no other task waits |
| 2677 | `t2_shaman_thumper_intro` | at once | own script |
| 2682 | `t2_shaman_thumper_1` | – | at once, on becoming current; thumper 120495 broken |
| 2683 | `t2_shaman_thumper_2` | – | at once, on becoming current; thumper 120496 broken |
| 2684 | `t2_shaman_thumper_3` | – | at once, on becoming current; thumper 120497 broken |
| 2685 | `t2_shaman_thumper_4` | – | at once, on becoming current; thumper 120498 broken |
| 2686 | `t2_shaman_thumpers_done` | at once | trigger 121586 |
| 2688 | `t2_shaman_refinery_intro` | at once | own script |
| 2690 | `t2_shaman_refinery` | – | object 120500, after its third hit |
| 2693 | `t2_shaman_complete` | at once | own script |
| 2704 | `t2_dumptruck_intro` | waypoint 121588 | own script |
| 2707 | `t2_dumptruck_tower_1_intro` | at once | own script |
| 2709 | `t2_dumptruck_tower_1` | – | module 0 of `o_quarry_dumptruck` (121591) |
| 2710 | `t2_dumptruck_scorpions_1_intro` | at once | own script |
| 2712 | `t2_dumptruck_scorpions_1_trainer` | – | job 2695's counter at 1 |
| 2713 | `t2_dumptruck_scorpions_1` | at once | job 2695's counter at 8 |
| 2715 | `t2_dumptruck_tower_2_intro` | at once | own script |
| 2717 | `t2_dumptruck_tower_2` | – | use point 121595 |
| 2718 | `t2_dumptruck_scorpions_2_intro` | at once | own script |
| 2720 | `t2_dumptruck_scorpions_2` | – | job 2695's counter at 20 |
| 2721 | `t2_dumptruck_complete` | at once | own script |
| 2729 | `t2_title_after_chalktalk2` | – | script 2061 (→ 3) |
| 2731 | `t2_bar_brawl_intro` | waypoint 121607 | own script |
| 2733 | `t2_bar_brawl_enter_inside` | at once | own script |
| 2744 | `t2_bar_brawl_drink_intro` | at once | own script |
| 2754 | `t2_bar_brawl_begin` | at once | own script |
| 2756 | `t2_bar_brawl_fight` | at once; script 2755 (of 2754) | own script |
| 2763 | `t2_bar_brawl_boss` | at once | own script |
| 2773 | `t2_bar_brawl_complete` | at once | own script |
| 2786 | `t2_feed_croc_intro` | waypoint 121645 | own script |
| 2790 | `t2_feed_croc_brawl` | at once | own script |
| 2793 | `t2_feed_croc_get_dingo` | at once | script 2785: the crocodile has swallowed the guard |
| 2796 | `t2_feed_croc_complete` | at once | own script |
| 2809 | `t2_cave_intro` | waypoint 121671 | own script |
| 2815 | `t2_cave_a_enter` | script 2811 | **never**: counts as done while available |
| 2816 | `t2_cave_a_intro` | script 2813 | own script |
| 2818 | `t2_cave_a_lipflap` | trigger 121674 | own script |
| 2820 | `t2_cave_a_open_lock` | module 81 of `o_macro` (2805) | own script |
| 2822 | `t2_cave_a_lock_opened` | at once | own script |
| 2824 | `t2_cave_a_run` | at once | **never**: counts as done while available |
| 2825 | `t2_cave_a_leave` | script 2814 | script 2812 |
| 2826 | `t2_cave_a_complete` | at once | own script |
| 2828 | `t2_cave_b_enter` | script 2829 | **never**: counts as done while available |
| 2831 | `t2_cave_b_intro` | script 2829 | own script |
| 2833 | `t2_cave_b_open_lock` | module 81 of `o_macro` (2805) | own script |
| 2835 | `t2_cave_b_lock_opened` | at once | own script |
| 2837 | `t2_cave_b_run` | at once | script 2830 |
| 2838 | `t2_cave_complete` | at once | at once, on becoming current |
| 2840 | `t2_shaman_wayback_intro` | – | **never**: walking to a safe house ends the job |
| 2842 | `t2_title_after_chalktalk3` | – | script 2061 (→ 3) |
| 2845 | `t2_heist_intro` | waypoint 121684 | own script |
| 2846 | `t2_heist_shaman_intro` | at once | own script |
| 2848 | `t2_heist_shaman_hint` | – | own script |
| 2850 | `t2_heist_shaman_gyrocopter` | at once | gyrocopter 120232 (module 0 of `o_ext_rig`) |
| 2852 | `t2_heist_shaman_complete` | at once | own script |
| 2854 | `t2_heist_scare_complete` | at once | own script |
| 2867 | `t2_heist_boss_a_intro` | at once | own script |
| 2890 | `t2_heist_boss_a_hit1` | at once | the module of job 2843, one per hit |
| 2891 | `t2_heist_boss_a_hit2` | at once | the module of job 2843, one per hit |
| 2892 | `t2_heist_boss_a_hit3` | at once | the module of job 2843, one per hit |
| 2893 | `t2_heist_boss_a_hit4` | at once | the module of job 2843, one per hit |
| 2894 | `t2_heist_boss_a_hit5` | at once | the module of job 2843, one per hit |
| 2895 | `t2_heist_boss_a_complete` | at once | own script |
| 2901 | `t2_heist_boss_b_intro` | at once | own script |
| 2905 | `t2_heist_boss_b_section1` | – | script 2904 |
| 2906 | `t2_heist_boss_b_section2` | – | script 2904 |
| 2907 | `t2_heist_boss_b_section3` | – | script 2904 |
| 2908 | `t2_heist_boss_b_complete` | at once | own script |
| 2910 | `t2_heist_boss_c_intro` | at once | own script |
| 2918 | `t2_heist_boss_c_left` | – | own script |
| 2920 | `t2_heist_boss_c_right` | – | own script |
| 2922 | `t2_heist_boss_c_complete` | at once | own script |
| 2930 | `t2_map_intro` | – | at once, on becoming current |
| 2931 | `t2_map` | – | script 4028 |
| 2932 | `t2_map_complete` | at once | at once, on becoming current |
| 2933 | `t2_complete` | – | **never**: end marker |

## 5. Episode 5, Holland

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1807 | `t3_semifinals_dogfight` | at once | own script |
| 1808 | `t3_muggshot_fight_intro` | at once | own script |
| 1814 | `t3_biplane_multi_intro` | – | own script |
| 1815 | `t3_hack_multi_intro` | – | at once, on becoming current |
| 1821 | `t3_heist_complete` | at once | own script |
| 1831 | `t3_chalktalk_1` | at a world start | its module, on becoming current (→ 3) |
| 1832 | `t3_chalktalk_2` | at a world start | its module, on becoming current (→ 3) |
| 1833 | `t3_chalktalk_3` | at a world start | its module, on becoming current (→ 3) |
| 2976 | `t3_intro` | – | script 2982 (→ 3) |
| 2985 | `t3_roster_intro` | script 2061 | own script |
| 2987 | `t3_roster_talk_to_dimitri` | – | script 2993 |
| 2994 | `t3_roster_goto_castle` | at once | own script |
| 2996 | `t3_roster_at_castle` | trigger 94497 | own script |
| 2998 | `t3_roster_start_ascension` | trigger 94499 | at once, on becoming current |
| 2999 | `t3_roster_knock_down_catapult` | trigger 94501 | own script |
| 3007 | `t3_roster_bentley_ascension` | at once | at once, on becoming current |
| 3008 | `t3_roster_goto_hangar` | trigger 94512 | own script |
| 3010 | `t3_roster_open_safes` | at once | own script |
| 3012 | `t3_roster_painting_puzzle_1` | – | at once, on becoming current; script 3013 |
| 3014 | `t3_roster_painting_puzzle_2` | – | at once, on becoming current; script 3015 |
| 3016 | `t3_roster_complete` | at once; script 3013; script 3015 | own script |
| 3024 | `t3_title_after_chalktalk1` | – | script 2061 (→ 3) |
| 3027 | `t3_frame_b_intro` | waypoint 94513 | own script |
| 3029 | `t3_frame_b_distract_intro` | at once | own script |
| 3032 | `t3_frame_b_distract` | use point 94516 | own script |
| 3034 | `t3_frame_b_grab_hanky_intro` | at once | own script |
| 3041 | `t3_frame_b_grab_hanky` | at once | its module: the item is taken |
| 3042 | `t3_frame_b_grab_hanky_success` | at once | own script |
| 3044 | `t3_frame_b_ram_truck_intro` | at once | script 3047, one per ram |
| 3048 | `t3_frame_b_ram_truck_2nd` | at once | script 3047, one per ram |
| 3049 | `t3_frame_b_ram_truck_3rd` | at once | script 3047, one per ram |
| 3050 | `t3_frame_b_ram_truck_last` | at once | script 3047, one per ram |
| 3051 | `t3_frame_b_retrieve_intro` | at once | own script |
| 3054 | `t3_frame_b_retrieve_lipflap` | trigger 94522 | own script |
| 3056 | `t3_frame_b_retrieve` | – | own script |
| 3059 | `t3_frame_b_complete` | at once | own script |
| 3062 | `t3_frame_a_ext_to_sewer` | waypoint 94523 | own script |
| 3064 | `t3_frame_a_traverse_sewer_to_hotel` | at once | trigger 94524 |
| 3066 | `t3_frame_a_sewer_platform_to_hotel` | at once | trigger 94527 |
| 3068 | `t3_frame_a_sewer_to_hotel` | at once | own script |
| 3070 | `t3_frame_a_steal_item` | at once | use point 93607 |
| 3074 | `t3_frame_a_traverse_hotel_to_sewer` | at once | trigger 94530 |
| 3076 | `t3_frame_a_hotel_to_sewer` | at once | own script |
| 3078 | `t3_frame_a_sewer_platform_from_hotel` | at once | trigger 94531 |
| 3080 | `t3_frame_a_traverse_sewer_to_ext` | at once | trigger 94533 |
| 3082 | `t3_frame_a_sewer_to_ext` | at once | own script |
| 3084 | `t3_frame_a_traverse_ext_to_hangar` | at once | use point 94536 |
| 3086 | `t3_frame_a_ext_to_hangar` | at once | own script |
| 3088 | `t3_frame_a_sabotage` | at once | own script |
| 3091 | `t3_frame_a_sabotage_bomb1` | – | bomb site 93574 |
| 3092 | `t3_frame_a_sabotage_bomb2` | – | bomb site 93575 |
| 3093 | `t3_frame_a_sabotage_bomb3` | – | bomb site 93576 |
| 3094 | `t3_frame_a_sabotage_bomb4` | – | bomb site 93577 |
| 3095 | `t3_frame_a_sabotage_complete` | at once | own script |
| 3097 | `t3_frame_a_plant_item` | use point 93673 | own script |
| 3099 | `t3_frame_a_complete` | at once | own script |
| 3102 | `t3_hangar_defense_intro` | waypoint 94547 | own script |
| 3104 | `t3_hangar_defense_brawl_intro` | at once | own script |
| 3108 | `t3_hangar_defense_brawl` | at once | its module, at the fifth hit |
| 3112 | `t3_hangar_defense_brawl_complete` | at once | own script |
| 3116 | `t3_hangar_defense_security_trainer_intro` | at once | own script |
| 3121 | `t3_hangar_defense_security_trainer` | at once | trigger 93773 empty of guards after the last wave |
| 3122 | `t3_hangar_defense_security_intro` | at once | own script |
| 3124 | `t3_hangar_defense_security` | at once | trigger 93773 empty of guards after the last wave |
| 3127 | `t3_hangar_defense_security_complete` | at once | own script |
| 3129 | `t3_hangar_defense_chopper_intro` | at once | own script |
| 3131 | `t3_hangar_defense_chopper` | at once | own script |
| 3135 | `t3_hangar_defense_complete` | at once | own script |
| 3138 | `t3_semifinals_intro` | at once | own script |
| 3141 | `t3_semifinals_hangar` | waypoint 94556 | own script |
| 3144 | `t3_semifinals_ramp` | at once | own script |
| 3152 | `t3_semifinals_complete` | at once | own script |
| 3157 | `t3_title_after_chalktalk2` | – | script 2061 (→ 3) |
| 3158 | `t3_hoverpack_purchase_query` | at once | script 3159 (→ 3) |
| 3161 | `t3_hoverpack_purchase` | waypoint 94559 | script 3163 |
| 3170 | `t3_windmill_hack_intro` | script 3163; waypoint 94560 | own script |
| 3172 | `t3_windmill_hack_fly_1` | waypoint 93889 | at once, on becoming current |
| 3173 | `t3_windmill_hack_1_intro` | at once | own script |
| 3176 | `t3_windmill_hack_1` | at once | script 3177 |
| 3178 | `t3_windmill_hack_fly_2_intro` | at once | at once, on becoming current |
| 3180 | `t3_windmill_hack_fly_2` | waypoint 93903 | at once, on becoming current |
| 3181 | `t3_windmill_hack_2_intro` | at once | own script |
| 3184 | `t3_windmill_hack_2` | at once | script 3185 |
| 3186 | `t3_windmill_hack_fly_3_intro` | at once | at once, on becoming current |
| 3188 | `t3_windmill_hack_fly_3` | waypoint 93910 | at once, on becoming current |
| 3189 | `t3_windmill_hack_3_intro` | at once | own script |
| 3191 | `t3_windmill_hack_3` | at once | script 3192 |
| 3193 | `t3_windmill_hack_fly_4_intro` | at once | at once, on becoming current |
| 3195 | `t3_windmill_hack_fly_4` | waypoint 93924 | at once, on becoming current |
| 3196 | `t3_windmill_hack_4_intro` | at once | own script |
| 3198 | `t3_windmill_hack_4` | at once | script 3199 |
| 3200 | `t3_windmill_hack_complete` | at once | own script |
| 3204 | `t3_wolf_intro` | waypoint 94568 | own script |
| 3208 | `t3_wolf_dart_1` | at once | the module of job 3202, one per dart |
| 3209 | `t3_wolf_dart_2` | at once | the module of job 3202, one per dart |
| 3210 | `t3_wolf_dart_3` | at once | the module of job 3202, one per dart |
| 3211 | `t3_wolf_dart_4` | at once | the module of job 3202, one per dart |
| 3212 | `t3_wolf_ride_intro` | at once | event 26: the Guru is on an animal of class 61 |
| 3218 | `t3_wolf_ride` | at once | its module: 15 enemies beaten |
| 3221 | `t3_wolf_complete` | at once | own script |
| 3226 | `t3_muggshot_intro` | waypoint 94572 | own script |
| 3228 | `t3_muggshot_hotel_enter` | at once | own script |
| 3231 | `t3_muggshot_hotel_dialog_tree` | trigger 94574 | own script |
| 3233 | `t3_muggshot_find_carmelita_intro` | at once | own script |
| 3235 | `t3_muggshot_find_carmelita` | – | own script |
| 3238 | `t3_muggshot_lead_carmelita` | trigger 94575 | at once, on becoming current |
| 3247 | `t3_muggshot_fight` | at once | event 16 of 93683 |
| 3248 | `t3_muggshot_complete` | at once | own script |
| 3252 | `t3_title_after_chalktalk3` | – | script 2061 (→ 3) |
| 3253 | `t3_paraglide_purchase_query` | – | own script (→ 3) |
| 3256 | `t3_paraglide_purchase` | waypoint 51591 | script 3258 |
| 3261 | `t3_heist_intro` | script 3258; waypoint 94583 | own script |
| 3265 | `t3_heist_blimp_01` | use point 94585 | own script |
| 3267 | `t3_heist_blimp_01_done` | at once | at once, on becoming current |
| 3268 | `t3_heist_blimp_02` | use point 94587 | own script |
| 3270 | `t3_heist_blimp_02_done` | at once | at once, on becoming current |
| 3271 | `t3_heist_blimp_03` | use point 94589 | own script |
| 3273 | `t3_heist_blimp_03_done` | at once | at once, on becoming current |
| 3274 | `t3_heist_blimp_04` | use point 94591 | own script |
| 3276 | `t3_heist_blimp_04_done` | at once | at once, on becoming current |
| 3277 | `t3_heist_blimp_complete` | at once | own script |
| 3281 | `t3_heist_rowboat_phase1` | at once | own script |
| 3285 | `t3_heist_rowboat_phase2` | at once | own script |
| 3287 | `t3_heist_rowboat_phase3` | at once | own script |
| 3289 | `t3_heist_dogfight_intro` | at once; trigger 94605 | own script |
| 3292 | `t3_heist_dogfight_ramp` | at once | own script |
| 3295 | `t3_heist_dogfight` | at once | own script |
| 3298 | `t3_heist_dogfight_complete` | at once | own script |
| 3303 | `t3_heist_boss_battle_intro` | at once | own script |
| 3314 | `t3_heist_boss_battle_phase_1` | – | script 3308 |
| 3315 | `t3_heist_boss_battle_phase_2` | – | script 3308 |
| 3316 | `t3_heist_boss_battle_phase_3` | – | script 3308 |
| 3317 | `t3_heist_boss_battle_phase_4` | – | script 3308 |
| 3318 | `t3_heist_boss_battle_phase_5` | – | module 118 of `h_macro` (3259) |
| 3321 | `t3_complete` | – | **never**: end marker |
| 3322 | `t3_biplane_multi_sentinel` | – | **never**: keeps the two-player game shut in the story |
| 3329 | `t3_biplane_multi` | at once | **never**: two-player game; ends on its result screen |
| 3331 | `t3_biplane_multi_done` | at once | own script |
| 3333 | `t3_hack_multi_sentinel` | – | **never**: keeps the two-player game shut in the story |
| 3337 | `t3_hack_multi` | at once | **never**: two-player game; ends on its result screen |
| 3339 | `t3_hack_multi_done` | at once | own script |
| 3342 | `t3_map_intro` | – | at once, on becoming current |
| 3343 | `t3_map` | – | script 4028 |
| 3344 | `t3_map_complete` | at once | at once, on becoming current |
| 3534 | `t3_webcam_purchase_query` | – | own script (→ 3) |
| 3985 | `t3_quiet_kill_purchase_query` | at once | script 3986 (→ 3) |

## 6. Episode 6, China

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1809 | `t4_stealing_thiefnet_treetop_intro` | at once | own script |
| 1822 | `t4_heist_complete` | at once | own script |
| 1834 | `t4_chalktalk_1` | at once | its module, on becoming current (→ 3) |
| 1835 | `t4_chalktalk_2` | at a world start | its module, on becoming current (→ 3) |
| 1836 | `t4_chalktalk_3` | at a world start | its module, on becoming current (→ 3) |
| 1837 | `t4_chalktalk_4` | at a world start | its module, on becoming current (→ 3) |
| 3380 | `t4_intro` | – | its module, as soon as it is available (→ 3) |
| 3383 | `t4_recon_intro` | at once | own script |
| 3384 | `t4_recon_murray_intro` | at once | own script |
| 3387 | `t4_recon_murray_complete` | trigger 70149 | own script |
| 3389 | `t4_recon_rccar_intro` | at once | own script |
| 3394 | `t4_recon_rccar_tree_1` | – | object 68305 broken |
| 3395 | `t4_recon_rccar_tree_2` | – | object 68306 broken |
| 3396 | `t4_recon_rccar_tree_3` | – | object 68307 broken |
| 3397 | `t4_recon_rccar_tree_4` | – | object 68308 broken |
| 3398 | `t4_recon_rccar_tree_5` | – | object 68309 broken |
| 3399 | `t4_recon_rccar_tree_6` | – | object 68310 broken |
| 3400 | `t4_recon_rccar_tree_7` | – | object 68311 broken |
| 3401 | `t4_recon_rccar_complete` | at once | own script |
| 3403 | `t4_recon_sly_intro` | at once | own script |
| 3405 | `t4_recon_sly_murray_intro` | trigger 70152 | own script |
| 3407 | `t4_recon_sly_murray_pinwheel_1_complete` | module 7 of `c_intro_recon` (68420) | own script |
| 3409 | `t4_recon_sly_complete` | module 6 of `c_intro_recon` (68425) | own script |
| 3411 | `t4_recon_bentley_intro` | at once | own script |
| 3413 | `t4_recon_bentley_pinwheel_1_complete` | module 5 of `c_intro_recon` (68436) | own script |
| 3415 | `t4_recon_bentley_pinwheel_2_complete` | module 0 of `c_intro_recon` (70160); module 3 of `c_intro_recon` (68437) | own script |
| 3418 | `t4_recon_bentley_complete` | script 3414 (of 3413); script 3416 (of 3415) | own script |
| 3420 | `t4_recon_shaman_intro` | at once | own script |
| 3422 | `t4_recon_shaman_firework_1` | use point 68457 | own script |
| 3424 | `t4_recon_shaman_firework_2` | use point 68479 | own script |
| 3426 | `t4_recon_shaman_fireworks_complete` | at once | own script |
| 3429 | `t4_recon_shaman_complete` | trigger 70163 | own script |
| 3432 | `t4_recon_flashback_intro` | at once | own script |
| 3437 | `t4_recon_flashback_complete` | – | script 3436; module 10 of `c_macro` (3381) |
| 3438 | `t4_recon_complete` | at once | own script |
| 3441 | `t4_title_after_chalktalk1` | – | script 2061 (→ 3) |
| 3444 | `t4_murray_bounce_intro` | – | at once, on becoming current |
| 3445 | `t4_murray_bounce_temple_1` | trigger 70166 | at once, on becoming current |
| 3446 | `t4_murray_bounce_temple_2` | trigger 70168 | at once, on becoming current |
| 3447 | `t4_murray_bounce_cliff` | trigger 70170 | at once, on becoming current |
| 3448 | `t4_murray_bounce_complete` | at once | at once, on becoming current |
| 3451 | `t4_get_job_intro` | waypoint 70171 | own script |
| 3453 | `t4_get_job_talk_to_prince_1_intro` | at once | trigger 70173 |
| 3455 | `t4_get_job_talk_to_prince_1_dt` | at once | own script |
| 3458 | `t4_get_job_take_pictures_intro` | at once | own script |
| 3460 | `t4_get_job_take_picture_1` | at once | photo of 68599 |
| 3465 | `t4_get_job_take_picture_2` | at once | photo of 68600 |
| 3476 | `t4_get_job_take_picture_3` | at once | photo of 68601 |
| 3485 | `t4_get_job_take_pictures_complete` | at once | own script |
| 3489 | `t4_get_job_talk_to_prince_2_intro` | at once | own script |
| 3491 | `t4_get_job_take_picture_of_prince_1_intro` | trigger 70191 | at once, on becoming current |
| 3492 | `t4_get_job_take_picture_of_prince_1` | at once | photo of 68585 |
| 3495 | `t4_get_job_take_picture_of_prince_2` | at once | photo of 68586 |
| 3498 | `t4_get_job_take_picture_of_prince_3` | at once | photo of 68587 |
| 3501 | `t4_get_job_talk_to_prince_2_dt_intro` | at once | trigger 70194 |
| 3503 | `t4_get_job_talk_to_prince_2_dt` | at once | own script |
| 3506 | `t4_get_job_complete` | at once | own script |
| 3514 | `t4_van_intro` | waypoint 70195 | own script |
| 3516 | `t4_van_chopper_drag` | at once | own script |
| 3519 | `t4_van_break_ice_intro` | at once | own script |
| 3521 | `t4_van_break_ice` | at once | own script |
| 3523 | `t4_van_defend_chopper_intro` | at once | own script |
| 3526 | `t4_van_defend_chopper` | at once | own script |
| 3528 | `t4_van_defend_pkturret_intro` | at once | own script |
| 3530 | `t4_van_defend_pkturret` | at once | own script |
| 3532 | `t4_van_complete` | at once | own script |
| 3537 | `t4_webcam_purchase` | waypoint 70213 | script 3539 |
| 3543 | `t4_webcam_intro` | script 3539; waypoint 70214 | own script |
| 3545 | `t4_webcam_sly_into_place` | trigger 70215 | own script |
| 3548 | `t4_webcam_bentley_intro` | at once | own script |
| 3550 | `t4_webcam_bentley_pickpocket` | at once | its module: the key is taken |
| 3551 | `t4_webcam_bentley_pickpocket_complete` | at once | own script |
| 3553 | `t4_webcam_sly_pickpocket` | at once | its module: the key is taken |
| 3554 | `t4_webcam_key_handoff_intro` | at once | own script |
| 3556 | `t4_webcam_key_handoff` | trigger 70217 | own script |
| 3558 | `t4_webcam_get_inside_intro` | at once | own script |
| 3560 | `t4_webcam_get_inside` | use point 68893 | own script |
| 3562 | `t4_webcam_open_door_intro` | at once | own script |
| 3565 | `t4_webcam_open_door` | at once | script 3567 |
| 3568 | `t4_webcam_lower_lasers_intro` | at once | own script |
| 3570 | `t4_webcam_lower_lasers` | at once | script 3572 |
| 3573 | `t4_webcam_hack_intro` | at once | own script |
| 3576 | `t4_webcam_hack_pedestal` | waypoint 68927 | own script |
| 3578 | `t4_webcam_hack` | at once | script 3580 |
| 3581 | `t4_webcam_complete` | at once | own script |
| 3585 | `t4_stealing_thiefnet_intro` | waypoint 70229 | own script |
| 3587 | `t4_stealing_thiefnet_hall_intro` | at once | own script |
| 3589 | `t4_stealing_thiefnet_hack_pedestal` | waypoint 68927 | own script |
| 3591 | `t4_stealing_thiefnet_hack` | at once | script 3593 |
| 3594 | `t4_stealing_thiefnet_hall_complete` | at once | own script |
| 3596 | `t4_stealing_thiefnet_gauntlet_intro` | at once | own script |
| 3598 | `t4_stealing_thiefnet_gauntlet` | at once | script 3600 |
| 3603 | `t4_stealing_thiefnet_treetop` | at once | the module of job 3584: Tsao's health is used up |
| 3614 | `t4_stealing_thiefnet_treetop_complete` | at once | own script |
| 3617 | `t4_stealing_thiefnet_ground_intro` | at once | own script |
| 3620 | `t4_stealing_thiefnet_ground` | at once | the module of job 3584: Tsao's health is used up |
| 3622 | `t4_stealing_thiefnet_complete` | at once | own script |
| 3628 | `t4_title_after_chalktalk3` | – | script 2061 (→ 3) |
| 3632 | `t4_zombies_intro` | waypoint 70246 | own script |
| 3635 | `t4_zombies_dialog` | at once | own script |
| 3637 | `t4_zombies_dialog_finish` | at once | own script |
| 3640 | `t4_zombies_trainer_1` | at once | own script |
| 3642 | `t4_zombies_trainer_2` | at once | own script |
| 3644 | `t4_zombies_trainer_3` | at once | own script |
| 3646 | `t4_zombies_trainer_4` | at once | own script |
| 3648 | `t4_zombies_trainer_done` | at once | own script |
| 3650 | `t4_zombies_stash_1` | trigger 70251 | at once, on becoming current |
| 3651 | `t4_zombies_stash_2_intro` | at once | own script |
| 3653 | `t4_zombies_got_to_stash_2` | trigger 70253 | own script |
| 3655 | `t4_zombies_stash_2` | at once | own script |
| 3657 | `t4_zombies_stash_3_intro` | at once | own script |
| 3659 | `t4_zombies_got_to_stash_3` | trigger 70255 | own script |
| 3661 | `t4_zombies_stash_3` | at once | own script |
| 3663 | `t4_zombies_bomb_graveyard_intro` | at once | own script |
| 3665 | `t4_zombies_get_to_graveyard` | trigger 70258 | own script |
| 3667 | `t4_zombies_crypt_intro` | at once | own script |
| 3669 | `t4_zombies_crypt` | – | module 0 of `c_ext_zombies` (69323) |
| 3670 | `t4_zombies_complete` | at once | own script |
| 3673 | `t4_rccar_intro` | waypoint 70261 | own script |
| 3675 | `t4_rccar_trap_murray` | use point 69333 | own script |
| 3680 | `t4_rccar_race` | at once | own script |
| 3683 | `t4_rccar_complete` | at once | at once, on becoming current |
| 3685 | `t4_battery_intro` | waypoint 70272 | own script |
| 3687 | `t4_battery_collect` | – | trigger 70274 |
| 3688 | `t4_battery_charge` | at once | module 127 of `c_macro` (3692) |
| 3697 | `t4_battery_stabilize` | at once | script 3701 |
| 3702 | `t4_battery_deliver` | at once | script 3707 |
| 3708 | `t4_battery_complete` | at once | own script |
| 3711 | `t4_title_after_chalktalk4` | – | script 2061 (→ 3) |
| 3713 | `t4_heist_intro` | waypoint 51591 | own script |
| 3714 | `t4_heist_open_door` | at once | use point 70285 |
| 3716 | `t4_heist_maze` | at once | its module: the job's target is destroyed |
| 3721 | `t4_heist_alarm_intro` | at once | own script |
| 3723 | `t4_heist_alarm1` | – | object 69680 broken |
| 3724 | `t4_heist_alarm2` | – | object 69681 broken |
| 3725 | `t4_heist_alarm3` | – | object 69682 broken |
| 3726 | `t4_heist_alarm4` | – | object 69683 broken |
| 3727 | `t4_heist_alarm5` | – | object 69684 broken |
| 3728 | `t4_heist_alarm6` | – | object 69685 broken |
| 3729 | `t4_heist_alarm7` | – | object 69686 broken |
| 3730 | `t4_heist_alarm8` | – | object 69687 broken |
| 3731 | `t4_heist_alarm9` | – | object 69688 broken |
| 3732 | `t4_heist_alarm10` | – | object 69689 broken |
| 3733 | `t4_heist_alarm11` | – | object 69690 broken |
| 3734 | `t4_heist_alarm12` | – | object 69691 broken |
| 3735 | `t4_heist_alarm13` | – | object 69692 broken |
| 3736 | `t4_heist_alarm14` | – | object 69693 broken |
| 3737 | `t4_heist_alarm15` | – | object 69694 broken |
| 3738 | `t4_heist_alarm16` | – | object 69695 broken |
| 3739 | `t4_heist_alarm17` | – | object 69696 broken |
| 3740 | `t4_heist_alarm18` | – | object 69697 broken |
| 3741 | `t4_heist_alarm19` | – | object 69698 broken |
| 3742 | `t4_heist_alarm20` | – | object 69699 broken |
| 3743 | `t4_heist_alarm21` | – | object 69700 broken |
| 3744 | `t4_heist_alarm22` | – | object 69701 broken |
| 3745 | `t4_heist_alarm23` | – | object 69702 broken |
| 3746 | `t4_heist_alarm24` | – | object 69703 broken |
| 3747 | `t4_heist_alarm25` | – | object 69704 broken |
| 3748 | `t4_heist_alarm26` | – | object 69705 broken |
| 3749 | `t4_heist_alarm27` | – | object 69706 broken |
| 3750 | `t4_heist_alarm28` | – | object 69707 broken |
| 3751 | `t4_heist_alarm29` | – | object 69708 broken |
| 3752 | `t4_heist_alarm30` | – | object 69709 broken |
| 3754 | `t4_heist_alarm_finish` | at once | own script |
| 3758 | `t4_heist_trapdoor` | at once | own script |
| 3761 | `t4_heist_enter_hall_intro` | at once | own script |
| 3763 | `t4_heist_enter_hall` | use point 69869 | own script |
| 3766 | `t4_heist_stabilize_intro` | at once | own script |
| 3768 | `t4_heist_stabilize` | at once | own script |
| 3775 | `t4_heist_webcam_intro` | at once | own script |
| 3777 | `t4_heist_webcam` | trigger 70294 | own script |
| 3781 | `t4_heist_steal_bride` | at once | own script |
| 3788 | `t4_heist_dragon_intro` | at once | own script |
| 3797 | `t4_heist_dragon` | at once | its module: the health is 0 or less |
| 3805 | `t4_complete` | – | **never**: end marker |
| 3807 | `t4_map_intro` | – | at once, on becoming current |
| 3808 | `t4_map` | – | script 4028 |
| 3809 | `t4_map_complete` | at once | at once, on becoming current |

## 7. Episode 7, the pirates

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1816 | `t5_battle_multi_intro` | – | own script |
| 1823 | `t5_heist_complete` | at once | at once, on becoming current |
| 1838 | `t5_chalktalk_1` | at a world start | its module, on becoming current (→ 3) |
| 1839 | `t5_chalktalk_2` | at a world start | its module, on becoming current (→ 3) |
| 1840 | `t5_chalktalk_3` | at a world start | its module, on becoming current (→ 3) |
| 3844 | `t5_intro` | – | its module, as soon as it is available (→ 3) |
| 3845 | `t5_title_after_flythru` | – | script 2061 (→ 3) |
| 3846 | `t5_prerecon_lipflap` | script 2061 | own script (→ 3) |
| 3852 | `t5_recon_intro` | waypoint 51413 | own script |
| 3853 | `t5_recon_go_meet_pete` | trigger 51414 | at once, on becoming current |
| 3854 | `t5_recon_meet_pete` | at once | own script |
| 3856 | `t5_recon_collect_lure_start` | at once | own script |
| 3858 | `t5_recon_collect_lure` | module 14 of `p_ext_recon` (50187) | script 3862 |
| 3863 | `t5_recon_collect_before_peg_leg` | at once | own script |
| 3865 | `t5_recon_collect_peg_leg_intro` | trigger 51422 | own script |
| 3867 | `t5_recon_collect_peg_leg` | – | script 3869: the item is taken |
| 3870 | `t5_recon_collect_peg_leg_after` | at once | own script |
| 3872 | `t5_recon_collect_before_chase` | at once | own script |
| 3874 | `t5_recon_collect_chase_climb` | trigger 51425 | own script |
| 3876 | `t5_recon_collect_chase_start` | trigger 51428 | at once, on becoming current |
| 3877 | `t5_recon_collect_chase` | at once | own script |
| 3885 | `t5_recon_collect_chase_finish` | trigger 51477 | own script |
| 3888 | `t5_recon_collect_complete` | at once | at once, on becoming current |
| 3889 | `t5_recon_get_to_insult` | at once | script 3890 |
| 3892 | `t5_recon_insult_cp` | – | at once, on becoming current |
| 3893 | `t5_recon_insult_intro` | – | own script |
| 3896 | `t5_recon_insult` | at once | script 3902 |
| 3904 | `t5_recon_complete` | at once | own script |
| 3906 | `t5_title_after_chalktalk1` | – | script 2061 (→ 3) |
| 3908 | `t5_love_intro` | waypoint 51481 | own script |
| 3916 | `t5_love_rccar_box_1` | – | at once, on becoming current; module 13 of `p_ext_love` (50344) |
| 3917 | `t5_love_rccar_box_2` | – | at once, on becoming current; module 12 of `p_ext_love` (50345) |
| 3918 | `t5_love_rccar_box_3` | – | at once, on becoming current; module 11 of `p_ext_love` (50346) |
| 3919 | `t5_love_rccar_box_4` | – | at once, on becoming current; module 10 of `p_ext_love` (50347) |
| 3920 | `t5_love_rccar_box_5` | – | at once, on becoming current; module 9 of `p_ext_love` (50348) |
| 3921 | `t5_love_rccar_box_6` | – | at once, on becoming current; module 8 of `p_ext_love` (50349) |
| 3922 | `t5_love_rccar_box_7` | – | at once, on becoming current; module 7 of `p_ext_love` (50350) |
| 3924 | `t5_love_rccar_finish` | at once | at once, on becoming current |
| 3925 | `t5_love_to_keep_intro` | at once | own script |
| 3927 | `t5_love_to_keep_blocked` | trigger 51494 | own script |
| 3929 | `t5_love_to_keep_blocked_reminder` | trigger 51496 | own script; script 3932 (of 3931) |
| 3931 | `t5_love_to_keep_scale` | trigger 51497 | own script |
| 3933 | `t5_love_to_keep_ramps_intro` | trigger 51499 | own script |
| 3935 | `t5_love_to_keep_ramp_1` | module 2 of `p_ext_love` (50446) | at once, on becoming current |
| 3936 | `t5_love_to_keep_ramp_2` | module 1 of `p_ext_love` (50447) | at once, on becoming current |
| 3937 | `t5_love_to_keep_ramps_complete` | at once | at once, on becoming current |
| 3938 | `t5_love_to_keep_top` | trigger 51507 | own script |
| 3950 | `t5_love_to_keep_guards` | module 0 of `p_ext_love` (51518) | own script |
| 3953 | `t5_love_to_keep_door` | trigger 51520 | own script |
| 3955 | `t5_love_to_keep_finish` | at once | own script |
| 3958 | `t5_love_lead_penelope_intro` | at once | own script |
| 3961 | `t5_love_lead_bridge_ring` | trigger 51524 | ring 64585 passed |
| 3963 | `t5_love_lead_begin` | at once | own script |
| 3969 | `t5_love_lead_milestone_1` | trigger 51525 | **never**: counts as done while available |
| 3971 | `t5_love_lead_milestone_2` | trigger 51526 | **never**: counts as done while available |
| 3973 | `t5_love_lead_milestone_3` | trigger 51527 | **never**: counts as done while available |
| 3975 | `t5_love_lead_milestone_4` | trigger 51528 | **never**: counts as done while available |
| 3977 | `t5_love_lead_milestone_5` | trigger 51529 | **never**: counts as done while available |
| 3979 | `t5_love_lead_milestone_6` | trigger 51530 | **never**: counts as done while available |
| 3981 | `t5_love_lead_pnl_finish` | at once; script 3968 | own script |
| 3983 | `t5_love_complete` | at once | own script |
| 3988 | `t5_quiet_kill_purchase` | waypoint 51531 | script 3990 |
| 3993 | `t5_treasure_intro` | script 3990; waypoint 51532 | own script |
| 3995 | `t5_treasure_get_to_jolly_boat` | trigger 51534 | own script |
| 3997 | `t5_treasure_row_to_ship_intro` | at once | own script |
| 3999 | `t5_treasure_row_to_ship` | trigger 51537 | own script |
| 4001 | `t5_treasure_stealth_kill_intro` | at once | own script |
| 4003 | `t5_treasure_stealth_kill` | – | own script |
| 4005 | `t5_treasure_sail_trainer_intro` | at once | own script |
| 4010 | `t5_treasure_sail_trainer` | trigger 51541 | own script |
| 4012 | `t5_treasure_get_to_island_intro` | at once | own script |
| 4014 | `t5_treasure_battle_intro` | waypoint 51545 | own script |
| 4016 | `t5_treasure_battle` | – | own script |
| 4020 | `t5_treasure_get_to_island` | waypoint 51546 | own script |
| 4022 | `t5_treasure_map_intro` | at once | own script |
| 4024 | `t5_treasure_map_close` | trigger 46936 | own script |
| 4027 | `t5_treasure_map` | at once | script 4028 |
| 4029 | `t5_treasure_complete` | at once | own script |
| 4035 | `t5_map_intro` | – | at once, on becoming current |
| 4036 | `t5_map` | – | script 4028 |
| 4037 | `t5_map_complete` | at once | at once, on becoming current |
| 4039 | `t5_jollyboat_intro` | waypoint 51548 | own script |
| 4044 | `t5_jollyboat_rudder_1` | – | its boat's module (modules 1 to 4 of `p_ext_jollyboat`) |
| 4045 | `t5_jollyboat_rudder_2` | – | its boat's module (modules 1 to 4 of `p_ext_jollyboat`) |
| 4046 | `t5_jollyboat_rudder_3` | – | its boat's module (modules 1 to 4 of `p_ext_jollyboat`) |
| 4047 | `t5_jollyboat_rudder_4` | – | its boat's module (modules 1 to 4 of `p_ext_jollyboat`) |
| 4049 | `t5_jollyboat_rudders_complete` | at once | own script |
| 4051 | `t5_jollyboat_armor_intro` | at once | own script |
| 4053 | `t5_jollyboat_armor_1` | – | boat 50779 destroyed |
| 4054 | `t5_jollyboat_armor_2` | – | boat 50780 destroyed |
| 4055 | `t5_jollyboat_armor_3` | – | boat 50781 destroyed |
| 4056 | `t5_jollyboat_armor_4` | – | boat 50782 destroyed |
| 4057 | `t5_jollyboat_armor_5` | – | boat 50783 destroyed |
| 4058 | `t5_jollyboat_armor_6` | – | boat 50784 destroyed |
| 4060 | `t5_jollyboat_armor_complete` | at once | own script |
| 4062 | `t5_jollyboat_big_intro` | at once | own script |
| 4064 | `t5_jollyboat_big_1` | at once | module 0 of `p_ext_jollyboat` (50791) |
| 4065 | `t5_jollyboat_big_complete` | at once | at once, on becoming current |
| 4066 | `t5_jollyboat_complete` | at once | own script |
| 4070 | `t5_title_after_chalktalk2` | – | script 2061 (→ 3) |
| 4074 | `t5_squid_intro` | waypoint 51560 | own script |
| 4076 | `t5_squid_fight_pk_avoid_tentacles_intro` | at once | own script |
| 4078 | `t5_squid_fight_pk_avoid_tentacles` | at once | script 4079 |
| 4080 | `t5_squid_fight_avoid_tarball_intro` | at once | own script |
| 4082 | `t5_squid_fight_avoid_tarball` | at once | script 4083 |
| 4084 | `t5_squid_fight_clear_tentacles_intro` | at once | own script |
| 4086 | `t5_squid_fight_clear_tentacles` | at once | script 4087 |
| 4088 | `t5_squid_fight_avoid_tarball_redux_intro` | at once | own script |
| 4090 | `t5_squid_fight_avoid_tarball_redux` | at once | script 4091 |
| 4092 | `t5_squid_fight_jt_avoid_tentacles_intro` | at once | own script |
| 4094 | `t5_squid_fight_jt_avoid_tentacles` | at once | script 4095 |
| 4096 | `t5_squid_complete` | at once | own script |
| 4102 | `t5_dive_intro` | waypoint 16486 | own script |
| 4107 | `t5_dive_search` | at once | own script |
| 4109 | `t5_dive_collect` | trigger 51563 | its module: 6 collars |
| 4112 | `t5_dive_catch_fish` | at once | its module: 2 fish |
| 4116 | `t5_dive_kill_sharks` | at once | its module: 5 sharks |
| 4118 | `t5_dive_complete` | at once | own script |
| 4121 | `t5_battle_intro` | waypoint 51583 | own script |
| 4123 | `t5_battle_fight_1` | at once | event 93 of the ship battle |
| 4125 | `t5_battle_sail_2_intro` | at once | own script |
| 4128 | `t5_battle_sail_2` | – | entering sail volume 57348 |
| 4129 | `t5_battle_fight_2_intro` | at once | own script |
| 4131 | `t5_battle_fight_2` | – | event 93 of the ship battle |
| 4133 | `t5_battle_sail_3_intro` | at once | own script |
| 4136 | `t5_battle_sail_3` | – | entering sail volume 57348 |
| 4137 | `t5_battle_fight_3_intro` | at once | own script |
| 4139 | `t5_battle_fight_3` | – | event 93 of the ship battle |
| 4141 | `t5_battle_complete` | at once | own script |
| 4144 | `t5_title_after_chalktalk3` | – | script 2061 (→ 3) |
| 4146 | `t5_heist_intro` | waypoint 51591 | own script |
| 4147 | `t5_heist_ship_battle` | at once | module 9 of `p_boat_deaths_head` |
| 4150 | `t5_heist_plank` | at once | own script |
| 4164 | `t5_heist_jollyboat_intro` | at once | own script |
| 4167 | `t5_heist_jollyboat_complete` | trigger 51605 | own script |
| 4169 | `t5_heist_ascention_intro` | at once | own script |
| 4171 | `t5_heist_ascention` | trigger 51608 | at once, on becoming current |
| 4172 | `t5_heist_ascention_complete` | at once | own script |
| 4176 | `t5_heist_squid_intro` | at once | own script |
| 4182 | `t5_heist_squid` | – | its module: 80 pirates |
| 4184 | `t5_heist_squid_complete` | at once | own script |
| 4186 | `t5_heist_sword_fight_intro` | at once | own script |
| 4200 | `t5_heist_sword_fight_1` | trigger 51319 | own script |
| 4202 | `t5_heist_sword_fight_2` | trigger 51320 | own script |
| 4204 | `t5_heist_sword_fight_3` | trigger 51321 | at once, on becoming current |
| 4205 | `t5_heist_sword_fight_complete` | at once | own script |
| 4207 | `t5_complete` | – | **never**: end marker |
| 4208 | `t5_battle_multi_sentinel` | – | **never**: keeps the two-player game shut in the story |
| 4214 | `t5_battle_multi` | at once | **never**: two-player game; ends on its result screen |
| 4217 | `t5_battle_multi_done` | at once | own script |
| 4220 | `t5_boat_hunt_intro` | – | at once, on becoming current |
| 4221 | `t5_boat_hunt_complete` | – | at once, on becoming current |

## 8. Episode 8, Kaine Island

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1824 | `t6_boss_complete` | at once | own script |
| 1841 | `t6_freesly_intro` | – | own script |
| 1842 | `t6_shark_intro` | script 4368 (of 4367) | own script |
| 1843 | `t6_dive_intro` | script 4394 (of 4393); waypoint 16486 | own script |
| 1844 | `t6_car_intro` | script 4119 (of 4411); waypoint 16492 | own script |
| 1845 | `t6_biplane_intro` | script 4435 (of 4434); waypoint 16514 | own script |
| 1846 | `t6_gauntlet_intro` | script 4478 (of 4475) | own script |
| 1847 | `t6_vault_intro` | script 2328 (of 4504); waypoint 16609 | own script |
| 1848 | `t6_boss_intro` | script 4542 (of 4538); waypoint 16618 | own script |
| 4326 | `t6_intro` | – | its module, at a world start or a restart (→ 3) |
| 4354 | `t6_freesly_battle` | at once | the job's module, at stage 5 |
| 4367 | `t6_freesly_complete` | at once | own script |
| 4377 | `t6_shark_pod_1_gather` | trigger 16481 | the module of job 4369 |
| 4379 | `t6_shark_pod_1_attack` | trigger 36704 | the module of job 4369 |
| 4381 | `t6_shark_pod_2_intro` | at once | at once, on becoming current |
| 4383 | `t6_shark_pod_2_gather` | trigger 16483 | the module of job 4369 |
| 4384 | `t6_shark_pod_2_attack` | – | the module of job 4369 |
| 4385 | `t6_shark_pod_3_intro` | at once | at once, on becoming current |
| 4387 | `t6_shark_pod_3_gather` | trigger 16484 | the module of job 4369 |
| 4388 | `t6_shark_pod_3_attack` | – | the module of job 4369 |
| 4389 | `t6_shark_pod_4_intro` | at once | at once, on becoming current |
| 4391 | `t6_shark_pod_4_gather` | trigger 16485 | the module of job 4369 |
| 4392 | `t6_shark_pod_4_attack` | – | the module of job 4369 |
| 4393 | `t6_shark_complete` | at once | own script |
| 4398 | `t6_dive_tunnel_intro` | at once | own script |
| 4403 | `t6_dive_tunnel` | trigger 16490 | own script |
| 4405 | `t6_dive_boss_intro` | at once | own script |
| 4408 | `t6_dive_boss` | at once | script 4410 |
| 4411 | `t6_dive_complete` | at once | own script |
| 4418 | `t6_car_1` | at once; waypoint 16492 | the module of job 4412, by its counter |
| 4421 | `t6_car_1_jump` | at once | script 4423 |
| 4424 | `t6_car_2` | at once | the module of job 4412, by its counter |
| 4426 | `t6_car_2_jump` | at once | script 4428 |
| 4429 | `t6_car_3` | at once | the module of job 4412, by its counter |
| 4431 | `t6_car_3_jump` | at once | script 4433 |
| 4434 | `t6_car_complete` | at once | own script |
| 4438 | `t6_biplane_turrets_intro` | at once | own script |
| 4441 | `t6_biplane_turret_1` | – | turret 15994 destroyed |
| 4442 | `t6_biplane_turret_2` | – | turret 15995 destroyed |
| 4443 | `t6_biplane_turret_3` | – | turret 15996 destroyed |
| 4444 | `t6_biplane_turret_4` | – | turret 15997 destroyed |
| 4445 | `t6_biplane_turret_5` | – | turret 15998 destroyed |
| 4446 | `t6_biplane_turret_6` | – | turret 15999 destroyed |
| 4447 | `t6_biplane_turret_7` | – | turret 16000 destroyed |
| 4448 | `t6_biplane_turret_8` | – | turret 16001 destroyed |
| 4449 | `t6_biplane_turret_9` | – | turret 16002 destroyed |
| 4450 | `t6_biplane_turret_10` | – | turret 16003 destroyed |
| 4451 | `t6_biplane_turret_11` | – | turret 16004 destroyed |
| 4452 | `t6_biplane_turret_12` | – | turret 16005 destroyed |
| 4453 | `t6_biplane_turret_13` | – | turret 16006 destroyed |
| 4454 | `t6_biplane_turret_14` | – | turret 16007 destroyed |
| 4455 | `t6_biplane_turrets_complete` | at once | own script |
| 4457 | `t6_biplane_birds_intro` | at once | own script |
| 4459 | `t6_biplane_birds` | at once | its module: 20 bats |
| 4461 | `t6_biplane_birds_complete` | at once | own script |
| 4463 | `t6_biplane_boss_intro` | at once | own script |
| 4468 | `t6_biplane_boss` | at once | module 1 of `m_ext_biplane` (16022) |
| 4469 | `t6_biplane_boss_complete` | at once | own script |
| 4471 | `t6_biplane_paraglide_intro` | at once | own script |
| 4474 | `t6_biplane_paraglide` | – | trigger 16524 |
| 4475 | `t6_biplane_complete` | at once | own script |
| 4480 | `t6_gauntlet_section_intro` | at once | own script |
| 4482 | `t6_gauntlet_section0` | at once | use point 16529 |
| 4483 | `t6_gauntlet_section1` | at once | use point 16531 |
| 4485 | `t6_gauntlet_section2` | at once | use point 16536 |
| 4487 | `t6_gauntlet_section3` | at once | use point 16539 |
| 4489 | `t6_gauntlet_section4` | at once | use point 16542 |
| 4491 | `t6_gauntlet_section5` | at once | use point 16558 |
| 4493 | `t6_gauntlet_section6` | at once | use point 16577 |
| 4495 | `t6_gauntlet_section7` | at once | use point 16579 |
| 4497 | `t6_gauntlet_section8` | at once | use point 16585 |
| 4499 | `t6_gauntlet_section9` | at once | use point 16600 |
| 4501 | `t6_gauntlet_section10` | at once | trigger 16605 |
| 4504 | `t6_gauntlet_complete` | at once | own script |
| 4515 | `t6_vault_brawl_1` | at once | its module: 17 guards beaten |
| 4516 | `t6_vault_brawl_2_intro` | at once | own script |
| 4518 | `t6_vault_brawl_2` | at once | its module: all beaten |
| 4519 | `t6_vault_brawl_3_intro` | at once | own script |
| 4521 | `t6_vault_brawl_3` | at once | its module: all beaten |
| 4523 | `t6_vault_face_off_intro` | at once | own script |
| 4526 | `t6_vault_face_off_1` | at once | event 66: a treasure is put on Dr. M |
| 4527 | `t6_vault_face_off_2` | at once | event 66: a treasure is put on Dr. M |
| 4534 | `t6_vault_face_off_3` | at once | event 66: a treasure is put on Dr. M |
| 4536 | `t6_vault_face_off_4` | at once | event 66: a treasure is put on Dr. M |
| 4538 | `t6_vault_complete` | at once | own script |
| 4550 | `t6_boss` | at once | own script |
| 4560 | `t6_boss_carmelita` | at once | event 16: the boss is beaten |
| 4568 | `t6_complete` | – | **never**: end marker |
