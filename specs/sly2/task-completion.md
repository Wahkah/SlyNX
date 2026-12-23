---
id: sly2-behaviour-task-completion
title: Sly 2 - what completes every task (appendix)
side: reference
status: draft
sources:
  - kind: disc
    what: >-
      Sly 2 - Band of Thieves, USA, SCUS-97316; executable SCUS_973.16 SHA-256
      a511a94b1dbe8cd9bc9b764c34ffda3f88869713a338e188b4f407732fec6a73; all rows of episodes 0 to 8 walked 2026-12-22: the
      options and script modules of every object that names a task, compared with the task graph
    used_for: every row of the tables [D]
  - kind: reference-project
    what: SafeHouse @ c70803ce (2026-11-12), Sly2-Release/task.cpp
    used_for: what the task states and script methods mean; marked [R]
reviewed_by: pending
date: 2026-12-22
---

# Sly 2: what completes every task

A list to check a build's route against: for each of the 795 tasks, what makes it current and what completes it. The job specs say what the
player does; the rules for the states are in [missions.md](missions.md) 4 and 5.

**How it was made.** The rows were collected by a program from every option and script that names a task or acts on the current one. Tasks without
a direct route were then read by hand. **The rows are a single reading, and nothing was checked in play.** Where a job
spec and this list differ, compare both with the disc.

- **Becomes current by**: "at once" is option 1272 (when it becomes available), "at a world start" option 1273. "–" means that no direct trigger was
  found: the task is completed from the available state, or a script reaches it by a list. At most four triggers are given.
- **Completed by**: sets state 2. "(→ 3)" sets it closed instead. Several entries are alternatives (often the first time and a replay);
  at most four are given. "Own script, on becoming current" often holds only for a replay or for a photo or an item already taken.
- "Nothing; counts as done at once" is option 1271: the tasks after it open while it is still available, so nothing waits for it.
- The end markers are explained in [level-flow.md](level-flow.md) 4.2.

**Result:** no task was left without a known route. The tasks that nothing completes are the nine end markers and those with
option 1271 alone, and no other task waits for either. Two tasks wait for a **purchase**: 2745 (Paraglide) and 3190 (Alarm Clock); the
heists of episodes 5 and 7 stay closed until then.

## 0. Prologue

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1582 | `t0_attract_mode` | – | sequence 1672 |
| 1583 | `t0_security_shutdown` | at once | sequence 1674 |
| 1664 | `t0_rooftop_prerunup` | – | sequence 1667 (→ 3) |
| 1668 | `t0_rooftop_runup` | sequence 1667 | sequence 1667 (→ 3); sequence 1670 (→ 3) |
| 1679 | `t0_wire_work` | volume 150221 | sequence 1640; own script, on becoming current |
| 1680 | `t0_murray_help` | – | sequence 1682 |
| 1684 | `t0_clockwerk_room` | – | sequence 1685 |
| 1689 | `t0_chase_hallway_start` | at once | sequence 1690 |
| 1696 | `t0_chase_hallway_complete` | – | script of sequence 1697 |
| 1699 | `t0_rooftop_start` | volume 150001 | sequence 1700 |
| 1703 | `t0_cop_car_chase2` | volume 150778 | sequence 1704 |
| 1705 | `t0_cop_car_chase3` | volume 150726 | sequence 1706 |
| 1707 | `t0_cop_car_chase4` | volume 150695 | sequence 1708 |
| 1709 | `t0_van_rescue_attempt` | volume 150660 | volume 150658 |
| 1711 | `t0_van_escape` | volume 118395 | exit 150652 (→ 3) |
| 1713 | `t0_complete` | – | never: end marker |

## 1. Episode 1

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1584 | `t1_follow_intro` | marker 124033; placement 124033 | own script, on becoming current |
| 1585 | `t1_brawl_intro` | marker 77428; placement 77428 | own script, on becoming current |
| 1586 | `t1_disco_ext_intro` | marker 124081; placement 124081 | own script, on becoming current |
| 1587 | `t1_moulin_intro_exterior` | marker 124058; placement 124058 | own script, on becoming current |
| 1752 | `t1_intro` | – | sequence 1753 (→ 3); script of clip 123963 (→ 3) |
| 1754 | `t1_roof_intro` | sequence 27254 | sequence 1755 (→ 3) |
| 1756 | `t1_l3_reminder` | sequence 1755 | own script, by its own rule (→ 3) |
| 1757 | `t1_abandon_reminder` | – | own script, by its own rule (→ 3) |
| 1761 | `t1_sat_intro` | marker 123967; placement 123967 | own script, on becoming current |
| 1762 | `t1_sat_dish1` | spot 123969; sequence 1763 | sequence 1763 |
| 1764 | `t1_sat_dish2` | spot 123982; sequence 1765 | sequence 1765 |
| 1766 | `t1_sat_dish3` | spot 123987; sequence 1767 | sequence 1767 |
| 1769 | `t1_sat_complete` | at once | sequence 1770 |
| 1772 | `t1_recon_intro` | marker 49688; placement 49688 | own script, on becoming current |
| 1773 | `t1_recon_inside_intro` | script of arrival point 397 | sequence 1774; sequence 1775 |
| 1776 | `t1_recon_brawl` | at once | script of job 1771 |
| 1778 | `t1_recon_lift` | volume 123998 | sequence 1779 |
| 1780 | `t1_recon_checkpoint1` | volume 136512 | nothing; counts as done at once (1271) |
| 1781 | `t1_recon_teach_crawltable` | volume 136534 | nothing; counts as done at once (1271) |
| 1782 | `t1_recon_teach_smartguard` | volume 136532 | nothing; counts as done at once (1271) |
| 1783 | `t1_recon_teach_crawlvent` | volume 136530 | nothing; counts as done at once (1271) |
| 1784 | `t1_recon_checkpoint2` | volume 136528 | nothing; counts as done at once (1271) |
| 1785 | `t1_recon_teach_juggle_1` | volume 136526 | nothing; counts as done at once (1271) |
| 1786 | `t1_recon_teach_juggle_2` | volume 136524 | nothing; counts as done at once (1271) |
| 1787 | `t1_recon_teach_swarmer_battle` | volume 136522 | nothing; counts as done at once (1271) |
| 1788 | `t1_recon_teach_vent2` | volume 136520 | nothing; counts as done at once (1271) |
| 1789 | `t1_recon_vent2_broken` | – | script of exit 136718 |
| 1790 | `t1_recon_teach_spycam` | volume 122761 | sequence 1791; own script, on becoming current |
| 1793 | `t1_recon_spytarget_access_point` | – | photo 122768 |
| 1794 | `t1_recon_spytarget_dimitri` | – | photo 122764 |
| 1795 | `t1_recon_spytarget_talon_plates` | – | photo 122766 |
| 1796 | `t1_recon_complete` | at once | sequence 1797 |
| 1799 | `t1_chalktalk1` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 1800 | `t1_binoc_reminder` | sequence 27254 | own script, on becoming current (→ 3) |
| 1801 | `t1_booty_reminder` | – | own script, by its own rule (→ 3) |
| 1804 | `t1_brawl_box1` | – | the power box breaks |
| 1805 | `t1_brawl_box2` | – | the power box breaks |
| 1806 | `t1_brawl_box3` | – | the power box breaks |
| 1807 | `t1_brawl_complete` | at once | sequence 1808 |
| 1810 | `t1_bug_ext_intro` | marker 124017; placement 124017 | sequence 1717; own script, on becoming current |
| 1811 | `t1_bug_intro` | volume 124024 | own script, on becoming current |
| 1812 | `t1_bug_vent` | – | script of placement 123876 |
| 1813 | `t1_bug_office_door` | – | script of volume 133043 |
| 1814 | `t1_bug_swap` | at once; volume 124031 | nothing; counts as done at once (1271) |
| 1815 | `t1_bug_complete` | spot 123877 | sequence 1816 |
| 1817 | `t1_bug_r1_reminder` | – | sequence 132606; own script, on a state change (→ 3) |
| 1819 | `t1_follow_start` | script of placement 123881 | sequence 1823; sequence 1824 |
| 1821 | `t1_follow_dimitri_on_streets` | at once | nothing; counts as done at once (1271) |
| 1822 | `t1_follow_complete` | script of object 1826 | sequence 1833 |
| 1835 | `t1_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 1837 | `t1_moulin_intro` | volume 124059 | own script, on becoming current |
| 1839 | `t1_moulin_key1` | – | item 22020; own script, on becoming current |
| 1840 | `t1_moulin_key2` | – | item 22013; own script, on becoming current |
| 1841 | `t1_moulin_key3` | – | item 22004; own script, on becoming current |
| 1842 | `t1_moulin_key4` | – | item 21990; own script, on becoming current |
| 1843 | `t1_moulin_key5` | – | item 72556; own script, on becoming current |
| 1844 | `t1_moulin_key6` | – | item 72554; own script, on becoming current |
| 1845 | `t1_moulin_keys_complete` | at once | own script, on becoming current |
| 1846 | `t1_moulin_shut_off_fans` | spot 124060 | sequence 1847 |
| 1848 | `t1_moulin_complete` | spot 124070 | sequence 1849 |
| 1850 | `t1_pickpocket_reminder` | – | sequence 128371; own script, on a state change (→ 3) |
| 1852 | `t1_neela_intro` | marker 97772; placement 97772 | sequence 1856 |
| 1857 | `t1_neela_chase` | – | script of object 123907 |
| 1858 | `t1_neela_complete` | at once | sequence 1722 |
| 1860 | `t1_disco_bomb_teach` | volume 124082 | own script, on becoming current |
| 1861 | `t1_disco_laser_entrance1` | – | script of placement 123909 |
| 1862 | `t1_disco_sleep_teach` | volume 124083 | own script, on becoming current |
| 1863 | `t1_disco_laser_entrance2` | – | script of placement 123910 |
| 1864 | `t1_disco_intro` | volume 124084 | own script, on becoming current |
| 1865 | `t1_disco_laser_bar` | – | script of placement 123912 |
| 1866 | `t1_disco_bomb1` | prop 123913 | sequence 1867 |
| 1868 | `t1_disco_bomb2` | prop 123914 | sequence 1869 |
| 1870 | `t1_disco_bomb3` | prop 123915 | sequence 1871 |
| 1872 | `t1_disco_bomb4` | prop 123916 | sequence 1873 |
| 1875 | `t1_disco_complete` | at once | sequence 1876 |
| 1878 | `t1_waterpump_intro` | marker 124101; placement 124101 | own script, on becoming current |
| 1879 | `t1_waterpump_murray_teach` | volume 124102 | own script, on becoming current |
| 1880 | `t1_waterpump_box1` | – | the power box breaks |
| 1881 | `t1_waterpump_box2` | at once | the power box breaks |
| 1882 | `t1_waterpump_guard` | volume 124105 | own script, on becoming current |
| 1884 | `t1_waterpump_break_tank` | volume 124111; own script, on a task event | own script, by its own rule |
| 1885 | `t1_waterpump_complete` | at once | sequence 1886 |
| 1888 | `t1_chalktalk3` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 1890 | `t1_heist_intro` | marker 33924; placement 33924 | sequence 1891; sequence 1892 |
| 1893 | `t1_heist_fight_guards` | script of volume 123930 | sequence 1894 |
| 1895 | `t1_heist_open_piperoom` | – | prop 123934 breaking |
| 1896 | `t1_heist_piperoom` | sequence 141858 | script of object 141980 |
| 1898 | `t1_heist_piperoom_complete` | at once | sequence 1899 |
| 1900 | `t1_heist_2_pickpocket_guard` | at once | item 123938 |
| 1902 | `t1_heist_3_rendezvous` | at once | sequence 1903 |
| 1904 | `t1_heist_4_hijack_truck` | at once | sequence 1905 |
| 1906 | `t1_heist_5_peacock_climb` | sequence 1905 | sequence 1908 |
| 1909 | `t1_heist_7_shoot_harpoon` | at once | script of volume 124157 |
| 1911 | `t1_heist_8_siege` | at once; placement 123956 | sequence 1914 |
| 1918 | `t1_dimitri_boss_intro` | sequence 1914 | volume 122501; sequence 1919; own script, on becoming current |
| 1920 | `t1_dimitri_boss_start` | at once | sequence 1921; sequence 1922 |
| 1929 | `t1_dimitri_boss_fight` | at once | own script, on a task event |
| 1931 | `t1_dimitri_boss_complete` | at once; script of arrival point 122794 | sequence 1732 |
| 1934 | `t1_complete` | – | never: end marker |

## 2. Episode 2

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 1588 | `t2_boardroom_brawl_intro` | marker 106891; volume 106892; placement 106891 | own script, on becoming current |
| 1589 | `t2_boardroom_brawl_found_code` | placement 108360 | own script, on becoming current |
| 1590 | `t2_boardroom_brawl_vault_lever` | spot 106904 | sequence 2026 |
| 1591 | `t2_boardroom_brawl_battle` | sequence 2027 | sequence 2028 |
| 1592 | `t2_bomb_bridge_intro` | marker 77466; placement 77466 | sequence 1953; sequence 2090 |
| 1593 | `t2_heist_dance` | at once | sequence 1960 |
| 1978 | `t2_intro` | – | sequence 1979 |
| 1980 | `t2_teach_spires` | volume 106683; volume 106857 | own script, on becoming current (→ 3) |
| 1984 | `t2_recon_intro` | marker 49688; placement 49688 | own script, on becoming current |
| 1985 | `t2_recon_enter_ballroom` | script of sequence 118264 | own script, on becoming current |
| 1986 | `t2_recon_spytarget_winch` | – | photo 105901 |
| 1987 | `t2_recon_spytarget_wing_left` | – | photo 105899 |
| 1988 | `t2_recon_spytarget_wing_right` | – | photo 105897 |
| 1989 | `t2_recon_spytarget_rajan` | – | photo 105895 |
| 1990 | `t2_recon_tier1_complete` | at once | own script, on a task event |
| 1991 | `t2_recon_spytarget_bison` | – | photo 105885 |
| 1992 | `t2_recon_spytarget_contessa` | – | photo 105889 |
| 1993 | `t2_recon_spytarget_neela` | – | photo 105887 |
| 1994 | `t2_recon_spytarget_carmelita` | – | photo 105893 |
| 1995 | `t2_recon_spytarget_arpeggio` | – | photo 105891 |
| 1996 | `t2_recon_complete` | at once | sequence 1997 |
| 1999 | `t2_chalktalk1` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2002 | `t2_lower_drawbridge_intro` | marker 106863; placement 106863 | own script, on becoming current |
| 2003 | `t2_lower_drawbridge_hint_lounge` | volume 106865 | script of task 2010 (→ 3); own script, on becoming current |
| 2004 | `t2_lower_drawbridge_key_grass` | – | item 117238; own script, on becoming current |
| 2005 | `t2_lower_drawbridge_key_lounge` | – | item 117236; own script, on becoming current |
| 2006 | `t2_lower_drawbridge_key_guesthouse` | – | item 117232; own script, on becoming current |
| 2007 | `t2_lower_drawbridge_key_cobra` | – | item 117234; own script, on becoming current |
| 2008 | `t2_lower_drawbridge_key_bridge` | – | item 117230; own script, on becoming current |
| 2009 | `t2_lower_drawbridge_keys_complete` | at once | own script, on becoming current |
| 2010 | `t2_lower_drawbridge_complete` | spot 106714 | sequence 2011 |
| 2013 | `t2_turret_intro` | marker 17609; placement 17609 | own script, on becoming current |
| 2014 | `t2_turret_lift_lever` | – | sequence 2015 |
| 2016 | `t2_turret_attack_chopper` | sequence 2015 | the chopper is shot down: script of placement 106716 |
| 2018 | `t2_turret_complete` | – | sequence 2019 |
| 2022 | `t2_boardroom_brawl_find_code` | – | nothing; counts as done at once (1271) |
| 2024 | `t2_boardroom_brawl_laser_door` | spot 106897; sequence 2025 | sequence 2025 |
| 2032 | `t2_boardroom_brawl_complete` | at once | sequence 2033 |
| 2035 | `t2_dance_audition_fake_intro` | marker 106932; placement 106932 | sequence 2036 (→ 3) |
| 2038 | `t2_steal_tuxedo_intro` | marker 106936; placement 106936 | own script, on becoming current |
| 2039 | `t2_steal_tuxedo_hall_pa` | volume 106939 | script of task 2053 (→ 3); own script, on becoming current |
| 2040 | `t2_steal_tuxedo_sneak_attack_reminder` | – | script of task 2053 (→ 3); own script, on becoming current |
| 2041 | `t2_steal_tuxedo_piece_jc` | volume 106941 | sequence 2042 |
| 2043 | `t2_steal_tuxedo_piece_arpeggio` | volume 106945 | sequence 2044 |
| 2045 | `t2_steal_tuxedo_piece_rajan` | volume 106949 | sequence 2046 |
| 2047 | `t2_steal_tuxedo_piece_carmelita` | volume 106954 | sequence 2048 |
| 2049 | `t2_steal_tuxedo_piece_countessa` | volume 106958 | sequence 2050 |
| 2053 | `t2_steal_tuxedo_complete` | at once | sequence 2054 |
| 2057 | `t2_dance_audition_intro` | marker 106961; placement 106961 | sequence 1945 |
| 2058 | `t2_dance_audition_opening` | at once | sequence 1946 |
| 2059 | `t2_dance_audition` | at once | sequence 1947 |
| 2060 | `t2_dance_audition_complete` | at once | sequence 1952 |
| 2062 | `t2_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2065 | `t2_rc_chopper_intro` | marker 49770; placement 49770 | sequence 1954; own script, on becoming current |
| 2067 | `t2_rc_chopper_destroy_enemy` | at once | the jeep is destroyed: script of placement 106760 |
| 2068 | `t2_rc_chopper_complete` | at once | sequence 2069 |
| 2072 | `t2_elephant_rampage_intro` | marker 106856; placement 106856 | sequence 1955 |
| 2073 | `t2_elephant_rampage_scare_elephant` | volume 106963 | sequence 2074 |
| 2075 | `t2_elephant_rampage_intro_2` | own script, on a task event | sequence 1956; own script, on becoming current |
| 2076 | `t2_elephant_rampage_collect_1a` | – | sequence 2082 on signal 106777: the elephant's next task in its list |
| 2077 | `t2_elephant_rampage_collect_1b` | – | sequence 2082 on signal 106777: the elephant's next task in its list |
| 2078 | `t2_elephant_rampage_collect_1c` | – | sequence 2082 on signal 106777: the elephant's next task in its list |
| 2079 | `t2_elephant_rampage_collect_2a` | – | sequence 2082 on signal 106777: the elephant's next task in its list |
| 2080 | `t2_elephant_rampage_collect_2b` | – | sequence 2082 on signal 106777: the elephant's next task in its list |
| 2081 | `t2_elephant_rampage_collect_2c` | – | sequence 2082 on signal 106777: the elephant's next task in its list |
| 2083 | `t2_elephant_rampage_complete` | at once | sequence 2085 |
| 2088 | `t2_chalktalk3` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2091 | `t2_bomb_bridge_at_bridge` | – | volume 106822; volume 106823 |
| 2092 | `t2_bomb_bridge_lower1` | prop 106825 | job 2089, when the bomb is on the point (its method 1277) |
| 2093 | `t2_bomb_bridge_lower2` | prop 106826 | job 2089, when the bomb is on the point (its method 1277) |
| 2094 | `t2_bomb_bridge_lower3` | prop 106827 | job 2089, when the bomb is on the point (its method 1277) |
| 2095 | `t2_bomb_bridge_lower4` | prop 106828 | job 2089, when the bomb is on the point (its method 1277) |
| 2096 | `t2_bomb_bridge_lower5` | prop 106829 | job 2089, when the bomb is on the point (its method 1277) |
| 2097 | `t2_bomb_bridge_lower6` | prop 106830 | job 2089, when the bomb is on the point (its method 1277) |
| 2098 | `t2_bomb_bridge_lower7` | prop 106831 | job 2089, when the bomb is on the point (its method 1277) |
| 2099 | `t2_bomb_bridge_lower8` | prop 106832 | job 2089, when the bomb is on the point (its method 1277) |
| 2100 | `t2_bomb_bridge_lower9` | prop 106833 | job 2089, when the bomb is on the point (its method 1277) |
| 2102 | `t2_bomb_bridge_lower_collapse` | at once | volume 106823 |
| 2104 | `t2_bomb_bridge_lower_complete` | at once | own script, on becoming current |
| 2105 | `t2_bomb_bridge_upper1` | prop 106836 | job 2089, when the bomb is on the point (its method 1277) |
| 2106 | `t2_bomb_bridge_upper2` | prop 106837 | job 2089, when the bomb is on the point (its method 1277) |
| 2107 | `t2_bomb_bridge_upper3` | prop 106838 | job 2089, when the bomb is on the point (its method 1277) |
| 2108 | `t2_bomb_bridge_upper4` | prop 106839 | job 2089, when the bomb is on the point (its method 1277) |
| 2109 | `t2_bomb_bridge_upper5` | prop 106840 | job 2089, when the bomb is on the point (its method 1277) |
| 2110 | `t2_bomb_bridge_upper6` | prop 106841 | job 2089, when the bomb is on the point (its method 1277) |
| 2111 | `t2_bomb_bridge_upper7` | prop 106842 | job 2089, when the bomb is on the point (its method 1277) |
| 2112 | `t2_bomb_bridge_upper8` | prop 106843 | job 2089, when the bomb is on the point (its method 1277) |
| 2114 | `t2_bomb_bridge_complete` | at once; volume 106980 | sequence 2115 |
| 2117 | `t2_heist_dance_opening` | at once; sequence 2115 | sequence 1957 |
| 2118 | `t2_heist_dance_complete` | at once | sequence 1968 |
| 2121 | `t2_heist_cover_murray` | at once | sequence 2125 |
| 2127 | `t2_heist_complete` | at once | sequence 2128 |
| 2130 | `t2_done` | – | never: end marker |

## 3. Episode 3

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 2167 | `t3_grinder_tntbarrel_door` | – | prop 18444 breaking |
| 2168 | `t3_intro` | – | sequence 2169 (→ 3) |
| 2171 | `t3_recon_intro` | marker 49688; placement 49688 | sequence 2131; own script, on becoming current |
| 2172 | `t3_recon_enter_pipe` | spot 97740 | sequence 2173 |
| 2174 | `t3_recon_int_intro` | sequence 95336 | sequence 2132; own script, on becoming current |
| 2175 | `t3_recon_teach_rail_slide` | volume 95412 | sequence 2133; own script, on becoming current |
| 2176 | `t3_recon_spy_entrance` | sequence 95449 | sequence 2177 |
| 2178 | `t3_recon_spytarget_heart` | – | photo 95419 |
| 2179 | `t3_recon_spytarget_mechanics` | – | photo 95417 |
| 2180 | `t3_recon_spytarget_entrance` | – | photo 95421 |
| 2181 | `t3_recon_spytarget_rajan` | – | photo 95415 |
| 2182 | `t3_recon_spycam_complete` | at once; sequence 95447 | own script, on a task event |
| 2183 | `t3_recon_complete` | at once | sequence 2184 |
| 2186 | `t3_chalktalk1` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2188 | `t3_waterbug_intro` | marker 97742; placement 97742 | sequence 2147; sequence 2148 |
| 2189 | `t3_waterbug_deposit` | – | spot 96124 |
| 2190 | `t3_waterbug_complete` | at once | sequence 2191 |
| 2195 | `t3_free_elephant_intro` | marker 97746; placement 97746 | own script, on becoming current |
| 2197 | `t3_free_elephant_spice1` | spot 97580 | sequence 2198; own script, on becoming current |
| 2199 | `t3_free_elephant_spice2` | spot 97581 | sequence 2200; own script, on becoming current |
| 2201 | `t3_free_elephant_spice3` | spot 97582 | sequence 2202; own script, on becoming current |
| 2203 | `t3_free_elephant_spice4` | spot 97583 | sequence 2204; own script, on becoming current |
| 2205 | `t3_free_elephant_spice5` | spot 97584 | sequence 2206; own script, on becoming current |
| 2207 | `t3_free_elephant_spice6` | spot 97585 | sequence 2208; own script, on becoming current |
| 2209 | `t3_free_elephant_spice_complete` | at once | own script, on becoming current |
| 2210 | `t3_free_elephant_deposit_spice` | – | spot 97747 |
| 2211 | `t3_free_elephant_complete` | at once | sequence 2212 |
| 2214 | `t3_heartneela_intro` | marker 97772; placement 97772 | sequence 2215; sequence 2216 |
| 2219 | `t3_heartneela_at_door` | – | script of object 60243 |
| 2220 | `t3_heartneela_open_door` | volume 97777; placement 95677; placement 95698; placement 95702 | sequence 2221 |
| 2224 | `t3_heartneela_int_checkpoint` | – | sequence 2137; own script, on becoming current |
| 2225 | `t3_heartneela_key_1` | – | item 22020; own script, on becoming current |
| 2226 | `t3_heartneela_key_2` | – | item 22013; own script, on becoming current |
| 2228 | `t3_heartneela_drop_heart` | spot 96081 | sequence 2229 |
| 2230 | `t3_heartneela_complete` | spot 96106 | sequence 2231 |
| 2239 | `t3_lead_rajan_intro` | marker 97784; placement 97784 | sequence 2146; own script, on becoming current |
| 2240 | `t3_lead_rajan_sleep1` | volume 97602 | sequence 2241 |
| 2243 | `t3_lead_rajan_retrieve1` | spot 97789 | sequence 2244 |
| 2245 | `t3_lead_rajan_item1_complete` | at once | own script, on becoming current |
| 2246 | `t3_lead_rajan_sleep2` | volume 97603 | sequence 2247 |
| 2249 | `t3_lead_rajan_retrieve2` | spot 97795 | sequence 2250 |
| 2251 | `t3_lead_rajan_item2_complete` | at once | own script, on becoming current |
| 2252 | `t3_lead_rajan_sleep3` | volume 97604 | sequence 2253 |
| 2255 | `t3_lead_rajan_retrieve3` | spot 97801 | sequence 2256 |
| 2257 | `t3_lead_rajan_item3_complete` | at once | own script, on becoming current |
| 2258 | `t3_lead_rajan_complete` | script of job 2232 | sequence 2262 |
| 2265 | `t3_tntbarrel_intro_ext` | marker 97803; placement 97803 | own script, on becoming current |
| 2266 | `t3_tntbarrel_fence1` | – | script of placement 95840 |
| 2267 | `t3_tntbarrel_fence2` | – | script of placement 95838 |
| 2268 | `t3_tntbarrel_fence3` | – | script of placement 95836 |
| 2269 | `t3_tntbarrel_fence4` | – | script of placement 95744 |
| 2270 | `t3_tntbarrel_intro_int` | sequence 95303 | sequence 2149; own script, on becoming current |
| 2271 | `t3_tntbarrel_grinder` | volume 95740 | sequence 2150; own script, on becoming current |
| 2272 | `t3_tntbarrel_reminder` | volume 95716 | own script, on becoming current |
| 2273 | `t3_tntbarrel_complete` | own script, on a task event | sequence 2274 |
| 2279 | `t3_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2283 | `t3_turret_intro` | marker 17609; placement 17609 | sequence 2151; own script, on becoming current |
| 2284 | `t3_turret_complete` | prop 97628 | sequence 2285 |
| 2287 | `t3_steal_ruby_intro` | marker 97816; placement 97816; placement 97818 | sequence 2138; sequence 2139 |
| 2288 | `t3_steal_ruby_intro_murray` | placement 97818 | sequence 2140; sequence 2141 |
| 2289 | `t3_steal_ruby_trainer` | volume 97821 | sequence 2142; sequence 2143 |
| 2290 | `t3_steal_ruby_return1` | sequence 97639 | sequence 2144 |
| 2291 | `t3_steal_ruby_return1_complete` | at once | own script, on becoming current |
| 2292 | `t3_steal_ruby_return2` | – | sequence 97643 |
| 2293 | `t3_steal_ruby_complete` | at once | sequence 2145 |
| 2295 | `t3_chalktalk3` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2297 | `t3_heist_intro` | marker 33924; placement 33924 | sequence 1891 |
| 2298 | `t3_heist1_intro` | sequence 1891 | sequence 2299; sequence 2300 |
| 2302 | `t3_heist1_murray_get_to_mouth` | volume 97840 | own script, on a task event |
| 2303 | `t3_heist2_start_lift` | spot 97841 | sequence 2304 |
| 2305 | `t3_heist3_intro` | at once | sequence 2306; sequence 2307 |
| 2308 | `t3_heist3_protect_murray` | at once; placement 97662 | sequence 2311 |
| 2312 | `t3_heist4_intro` | sequence 2311 | sequence 2316 |
| 2317 | `t3_heist4_lift` | – | sequence 2318 |
| 2319 | `t3_heist5_intro` | at once | sequence 2320 |
| 2321 | `t3_heist5_destructo` | own script, on a task event | sequence 2322 |
| 2327 | `t3_boss_intro` | sequence 2322 | sequence 2328; sequence 2330 |
| 2331 | `t3_boss_lightning` | – | script of volume 97880 |
| 2332 | `t3_boss_sly_capture` | script of volume 97880 | sequence 2334; sequence 2338 |
| 2339 | `t3_boss_pool` | – | own script, on a task event |
| 2342 | `t3_boss_complete` | at once | sequence 2343 |
| 2350 | `t3_complete` | – | never: end marker |

## 4. Episode 4

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 2388 | `t4_intro` | script of sequence 27254 | sequence 2389 (→ 3) |
| 2399 | `t4_recon_intro` | marker 49688; placement 49688 | sequence 2351; own script, on becoming current |
| 2400 | `t4_recon_hit1` | – | sequence 2398 at its end, for the attack in progress |
| 2401 | `t4_recon_hit2` | – | sequence 2398 at its end, for the attack in progress |
| 2402 | `t4_recon_hit3` | – | sequence 2398 at its end, for the attack in progress |
| 2403 | `t4_recon_hit4` | – | sequence 2398 at its end, for the attack in progress |
| 2404 | `t4_recon_outro` | at once | sequence 2358 |
| 2405 | `t4_recon_complete` | at once | sequence 1997 |
| 2412 | `t4_hack_intro` | marker 60442; placement 60442 | sequence 2359; sequence 2360 |
| 2414 | `t4_hack_station1` | – | docking the hack ship: sequence 2411 at its end |
| 2415 | `t4_hack_path2` | at once | nothing; counts as done at once (1271) |
| 2416 | `t4_hack_station2` | – | docking the hack ship: sequence 2411 at its end |
| 2417 | `t4_hack_path3` | at once | nothing; counts as done at once (1271) |
| 2418 | `t4_hack_station3` | – | docking the hack ship: sequence 2411 at its end |
| 2419 | `t4_hack_path4` | at once | nothing; counts as done at once (1271) |
| 2420 | `t4_hack_station4` | – | docking the hack ship: sequence 2411 at its end |
| 2421 | `t4_hack_path5` | at once | nothing; counts as done at once (1271) |
| 2422 | `t4_hack_station5` | – | docking the hack ship: sequence 2411 at its end |
| 2423 | `t4_hack_path6` | at once | nothing; counts as done at once (1271) |
| 2424 | `t4_hack_station6` | – | docking the hack ship: sequence 2411 at its end |
| 2425 | `t4_hack_complete` | at once | sequence 2426 |
| 2430 | `t4_rc_chopper_intro` | marker 49770; placement 49770 | sequence 2362; sequence 2363 |
| 2431 | `t4_rc_chopper_guard1` | – | job 2427, when that guard is knocked out (event 23 or 24) |
| 2432 | `t4_rc_chopper_guard2` | – | job 2427, when that guard is knocked out (event 23 or 24) |
| 2433 | `t4_rc_chopper_guard3` | – | job 2427, when that guard is knocked out (event 23 or 24) |
| 2434 | `t4_rc_chopper_guard4` | – | job 2427, when that guard is knocked out (event 23 or 24) |
| 2435 | `t4_rc_chopper_guard5` | – | job 2427, when that guard is knocked out (event 23 or 24) |
| 2436 | `t4_rc_chopper_guard6` | – | job 2427, when that guard is knocked out (event 23 or 24) |
| 2437 | `t4_rc_chopper_guard7` | – | job 2427, when that guard is knocked out (event 23 or 24) |
| 2438 | `t4_rc_chopper_guards_dead` | at once | sequence 2439 |
| 2440 | `t4_rc_chopper_sly_escape` | sequence 2439 | volume 77426 |
| 2441 | `t4_rc_chopper_complete` | at once | sequence 2069 |
| 2443 | `t4_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2445 | `t4_brawl_intro_ext` | marker 77428; placement 77428 | sequence 2366; sequence 2367 |
| 2446 | `t4_brawl_intro_int` | script of arrival point 80948 | sequence 2447; sequence 2448 |
| 2449 | `t4_brawl_beatdown` | placement 17343; own script, on a task event | own script, on a task event |
| 2451 | `t4_brawl_complete` | at once | sequence 2452 |
| 2455 | `t4_lightning_intro` | marker 77451; placement 77451 | sequence 2371; sequence 2372 |
| 2456 | `t4_lightning_puzzle1` | placement 77205 | sequence 2457 |
| 2458 | `t4_lightning_puzzle1_complete` | sequence 2457 | own script, on becoming current |
| 2459 | `t4_lightning_puzzle2` | placement 77206 | sequence 2460 |
| 2461 | `t4_lightning_puzzle2_complete` | sequence 2460 | own script, on becoming current |
| 2462 | `t4_lightning_puzzle3` | placement 77207 | sequence 2463 |
| 2464 | `t4_lightning_puzzle3_complete` | sequence 2463 | own script, on becoming current |
| 2465 | `t4_lightning_puzzle4` | placement 77208 | sequence 2466 |
| 2467 | `t4_lightning_puzzle4_complete` | sequence 2466 | own script, on becoming current |
| 2468 | `t4_lightning_puzzle5` | placement 77140 | sequence 2469 |
| 2470 | `t4_lightning_puzzle5_complete` | sequence 2469 | own script, on becoming current |
| 2471 | `t4_lightning_complete` | at once | sequence 2472 |
| 2475 | `t4_bomb_bridge_intro` | marker 77466; placement 77466 | sequence 1953; sequence 2373 |
| 2476 | `t4_bomb_bridge_under` | at once | sequence 2477 |
| 2478 | `t4_bomb_bridge_bentley_relocate` | at once | sequence 2479 |
| 2480 | `t4_bomb_bridge_on_top` | at once | own script, when its last enemy is knocked out |
| 2483 | `t4_bomb_bridge_complete` | at once | sequence 2484 |
| 2487 | `t4_spycam_intro` | marker 77486; placement 77486 | sequence 2374; sequence 2375 |
| 2488 | `t4_spycam_pickpocket0` | – | item 88655 |
| 2489 | `t4_spycam_picture0` | placement 77488; script of object 77302 | photo 77141 |
| 2492 | `t4_spycam_picture0_complete` | at once | own script, on becoming current |
| 2493 | `t4_spycam_pickpocket1` | – | item 88636 |
| 2494 | `t4_spycam_picture1` | placement 77495; script of object 77305 | photo 77494 |
| 2497 | `t4_spycam_picture1_complete` | at once | own script, on becoming current |
| 2498 | `t4_spycam_pickpocket2` | – | item 88622 |
| 2499 | `t4_spycam_picture2` | placement 77500; script of object 77308 | photo 77499 |
| 2502 | `t4_spycam_picture2_complete` | at once | own script, on becoming current |
| 2503 | `t4_spycam_pickpocket3` | – | item 88606 |
| 2504 | `t4_spycam_picture3` | placement 77506; script of object 77311 | photo 77504 |
| 2507 | `t4_spycam_picture3_complete` | at once | own script, on becoming current |
| 2508 | `t4_spycam_complete` | at once | sequence 2509 |
| 2517 | `t4_pickpocket_intro` | marker 60387; placement 60387 | sequence 2518; sequence 2519 |
| 2524 | `t4_pickpocket_item_1` | – | item 88192 |
| 2525 | `t4_pickpocket_item_1_complete` | at once | sequence 2516 at its end |
| 2526 | `t4_pickpocket_item_2` | at once | item 88179 |
| 2527 | `t4_pickpocket_item_2_complete` | at once | sequence 2516 at its end |
| 2528 | `t4_pickpocket_item_3` | at once | item 88164 |
| 2529 | `t4_pickpocket_item_3_complete` | at once | sequence 2516 at its end |
| 2530 | `t4_pickpocket_complete` | at once | sequence 2531 |
| 2533 | `t4_chalktalk3` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2536 | `t4_heist_intro` | marker 33924; placement 33924 | sequence 1891 |
| 2537 | `t4_heist1_intro` | sequence 1891 | sequence 2299 |
| 2538 | `t4_heist1_get_tank` | sequence 2299 | sequence 2539 |
| 2540 | `t4_heist2_sly_hide_under_tank` | sequence 2539 | sequence 2542 |
| 2543 | `t4_heist3_intro` | volume 77535 | own script, on becoming current |
| 2546 | `t4_heist3_elevator` | – | own script, on becoming current |
| 2549 | `t4_heist3_disable_gate` | spot 77545; sequence 2550 | sequence 2550 |
| 2551 | `t4_heist3_get_to_gate` | at once | volume 77553 |
| 2553 | `t4_heist4_intro` | at once | sequence 2313; sequence 2314 |
| 2558 | `t4_heist4_get_to_keypad1` | volume 77559 | sequence 2559 |
| 2560 | `t4_heist4_hack1` | sequence 2559 | docking the hack ship: sequence 2557 at its end |
| 2561 | `t4_heist4_keypad1` | at once | sequence 2573, 2574 or 2575 at its end |
| 2563 | `t4_heist4_get_to_keypad2` | volume 77566 | sequence 2564 |
| 2565 | `t4_heist4_hack2` | sequence 2564 | docking the hack ship: sequence 2557 at its end |
| 2566 | `t4_heist4_keypad2` | at once | sequence 2573, 2574 or 2575 at its end |
| 2568 | `t4_heist4_get_to_keypad3` | volume 77570 | sequence 2569 |
| 2570 | `t4_heist4_hack3` | sequence 2569 | docking the hack ship: sequence 2557 at its end |
| 2571 | `t4_heist4_keypad3` | at once | sequence 2573, 2574 or 2575 at its end |
| 2576 | `t4_heist4_complete` | at once | sequence 2318 |
| 2577 | `t4_heist5_intro` | at once | sequence 2320 |
| 2579 | `t4_heist5_speaker1` | – | the speaker breaks: placement 77561 |
| 2580 | `t4_heist5_speaker2` | – | the speaker breaks: placement 77568 |
| 2581 | `t4_heist5_speaker3` | – | the speaker breaks: placement 77572 |
| 2582 | `t4_heist5_speaker4` | – | the speaker breaks: placement 77580 |
| 2583 | `t4_heist5_complete` | at once | sequence 2588 |
| 2590 | `t4_heist6_intro` | sequence 2588 | sequence 2591 |
| 2592 | `t4_heist6_murray_lift1` | – | the gear lift is up: its own script |
| 2593 | `t4_heist6_murray_lift2` | – | the gear lift is up: its own script |
| 2594 | `t4_heist6_complete` | at once | sequence 2595 |
| 2597 | `t4_heist7_intro` | script of arrival point 77593 | sequence 2598; sequence 2599 |
| 2600 | `t4_heist7_chase` | at once | script of object 77370 |
| 2601 | `t4_heist7_complete` | at once; script of arrival point 77611 | sequence 2603 |
| 2605 | `t4_complete` | – | never: end marker |

## 5. Episode 5

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 2624 | `t5_intro` | – | sequence 2625 |
| 2627 | `t5_recon_intro` | marker 49688; placement 49688 | sequence 2606; own script, on becoming current |
| 2628 | `t5_recon_spytarget_1` | – | photo 75111; own script, on becoming current |
| 2629 | `t5_recon_spytarget_2` | – | photo 75108; own script, on becoming current |
| 2630 | `t5_recon_spytarget_3` | – | photo 75105; own script, on becoming current |
| 2631 | `t5_recon_spytarget_4` | – | photo 75102; own script, on becoming current |
| 2632 | `t5_recon_enter_tower` | at once | volume 60300 |
| 2633 | `t5_recon_interior_intro` | volume 60300; sequence 2607 | sequence 2607; own script, on becoming current |
| 2634 | `t5_recon_spytarget_5` | – | photo 60304 |
| 2635 | `t5_recon_spytarget_6` | – | photo 60065 |
| 2636 | `t5_recon_spytarget_7` | – | photo 60305 |
| 2637 | `t5_recon_spytarget_8` | – | photo 60306 |
| 2638 | `t5_recon_spytarget_9` | – | photo 60307 |
| 2639 | `t5_recon_spycam_complete` | at once | own script, on a task event |
| 2640 | `t5_recon_complete` | at once | sequence 1997 |
| 2642 | `t5_chalktalk1` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2644 | `t5_ghost_intro` | marker 60308; placement 60308 | own script, on becoming current |
| 2645 | `t5_ghost_enter_tomb` | sequence 62981 | own script, on becoming current |
| 2646 | `t5_ghost_free_them_all` | volume 60312 | sequence 2647 |
| 2649 | `t5_ghost_take_pictures` | sequence 2612; sequence 2648 | sequence 2612; own script, on becoming current |
| 2650 | `t5_ghost_spytarget_1` | – | photo 60304; own script, on becoming current |
| 2651 | `t5_ghost_spytarget_3` | – | photo 60305; own script, on becoming current |
| 2652 | `t5_ghost_spytarget_4` | – | photo 60306; own script, on becoming current |
| 2653 | `t5_ghost_spytarget_5` | – | photo 60307; own script, on becoming current |
| 2654 | `t5_ghost_spytarget_6` | – | photo 75032; own script, on becoming current |
| 2655 | `t5_ghost_spytarget_7` | – | photo 75017; own script, on becoming current |
| 2656 | `t5_ghost_spytarget_8` | – | photo 74999; own script, on becoming current |
| 2657 | `t5_ghost_spytarget_9` | – | photo 60289; own script, on becoming current |
| 2658 | `t5_ghost_spytarget_10` | – | photo 74970; own script, on becoming current |
| 2660 | `t5_ghost_spytargets_complete` | at once | own script, on becoming current |
| 2661 | `t5_ghost_drop` | at once | spot 60345 |
| 2662 | `t5_ghost_complete` | at once | sequence 2663 |
| 2669 | `t5_ewok_trap_intro` | marker 60367; placement 60367 | own script, on becoming current |
| 2670 | `t5_ewok_trap_trainer` | sequence 34530 | sequence 2671 |
| 2672 | `t5_ewok_trap_hall_door` | sequence 2671 | spot 60370 |
| 2673 | `t5_ewok_trap_hall` | spot 60370 | sequence 2674 |
| 2675 | `t5_ewok_trap_tomb_door` | sequence 2674 | spot 60374 |
| 2676 | `t5_ewok_trap_tomb` | spot 60374 | sequence 2677 |
| 2678 | `t5_ewok_trap_water_door` | sequence 2677 | spot 60378 |
| 2679 | `t5_ewok_trap_water` | spot 60378 | sequence 2680 |
| 2681 | `t5_ewok_trap_complete` | – | sequence 2680 |
| 2683 | `t5_kidnap_intro` | marker 60380; placement 60380 | own script, on becoming current |
| 2684 | `t5_kidnap_initial_grab` | – | the General enters state 22 (held) |
| 2685 | `t5_kidnap_carry_to_safehouse` | at once | script of volume 73681 |
| 2686 | `t5_kidnap_complete` | at once | sequence 2689 |
| 2691 | `t5_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2693 | `t5_pickpocket_intro` | marker 60387; placement 60387 | own script, on becoming current |
| 2694 | `t5_pickpocket_guardbreak_key_1` | – | item 75250; own script, on becoming current |
| 2695 | `t5_pickpocket_guardbreak_key_2` | – | item 75248; own script, on becoming current |
| 2697 | `t5_pickpocket_guardbreak_door` | at once | sequence 75221 |
| 2698 | `t5_pickpocket_guardbreak_interior` | sequence 75221 | sequence 2699 |
| 2700 | `t5_pickpocket_guardsneak_intro` | sequence 63869 | own script, on becoming current |
| 2701 | `t5_pickpocket_guardsneak_key_1` | – | item 75246; own script, on becoming current |
| 2702 | `t5_pickpocket_guardsneak_key_2` | – | item 75244; own script, on becoming current |
| 2704 | `t5_pickpocket_guardsneak_door` | at once | sequence 75206 |
| 2705 | `t5_pickpocket_guardsneak_interior` | sequence 75206 | sequence 2706 |
| 2707 | `t5_pickpocket_waterrails_intro` | sequence 63905 | own script, on becoming current |
| 2708 | `t5_pickpocket_waterrails_key_1` | – | item 75242; own script, on becoming current |
| 2709 | `t5_pickpocket_waterrails_key_2` | – | item 75240; own script, on becoming current |
| 2711 | `t5_pickpocket_waterrails_door` | at once | sequence 75189 |
| 2712 | `t5_pickpocket_waterrails_interior` | sequence 75189 | sequence 2713 |
| 2714 | `t5_pickpocket_complete` | at once | sequence 2531 |
| 2716 | `t5_battlezone_intro` | marker 60430; placement 60430 | own script, on becoming current |
| 2717 | `t5_battlezone_kill_tank_1` | – | script of placement 60157 |
| 2718 | `t5_battlezone_kill_tank_2` | – | script of placement 60158 |
| 2719 | `t5_battlezone_kill_tank_3` | – | script of placement 60159 |
| 2720 | `t5_battlezone_kill_tank_4` | – | script of placement 60160 |
| 2721 | `t5_battlezone_kill_tank_5` | – | script of placement 60161 |
| 2722 | `t5_battlezone_kill_tank_6` | – | script of placement 60162 |
| 2723 | `t5_battlezone_complete` | at once | sequence 2725 |
| 2729 | `t5_hack_intro` | marker 60442; placement 60442 | own script, on becoming current |
| 2730 | `t5_hack_battery` | sequence 65773 | sequence 2731 |
| 2732 | `t5_hack_station1` | placement 60446 | sequence 2733 |
| 2734 | `t5_hack_path2` | at once | sequence 2735 |
| 2736 | `t5_hack_station2` | placement 60453 | sequence 2737 |
| 2738 | `t5_hack_path3` | at once | sequence 2739 |
| 2740 | `t5_hack_station3` | placement 60459 | sequence 2741 |
| 2742 | `t5_hack_complete` | at once | sequence 2426 |
| 2744 | `t5_chalktalk3` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2745 | `t5_paraglide_purchase` | at a world start; at once | own script, once the player owns the Paraglide, item 27 (→ 3) |
| 2747 | `t5_heist_intro` | marker 33924; placement 33924 | sequence 1891 |
| 2748 | `t5_heist_paraglide_to_blimp` | sequence 1891 | sequence 2754 |
| 2755 | `t5_heist_free_carmelita_intro` | sequence 2754 | sequence 2760 |
| 2761 | `t5_heist_free_carmelita_hack` | sequence 2760 | sequence 2763 |
| 2765 | `t5_heist_free_carmelita_freed` | sequence 2763 | sequence 2770 |
| 2771 | `t5_heist_free_carmelita_complete` | sequence 2770 | sequence 2772 |
| 2773 | `t5_heist_neela_chase_intro` | sequence 2772 | sequence 2774 |
| 2775 | `t5_heist_neela_chase_keep_up` | sequence 2774 | volume 60555 |
| 2776 | `t5_heist_neela_chase_complete` | at once | sequence 2777 |
| 2780 | `t5_heist_turret_intro` | sequence 2777 | sequence 2782 |
| 2784 | `t5_heist_turret_destroy_planes` | – | own script, by its own rule |
| 2786 | `t5_heist_turret_complete` | – | sequence 2789 |
| 2790 | `t5_heist_boss_1_intro` | at once | sequence 2791; sequence 2792 |
| 2795 | `t5_heist_boss_1_battle` | at once | own script, on a task event |
| 2798 | `t5_heist_boss_1_complete` | at once | sequence 2804 |
| 2808 | `t5_heist_tank_chase_intro` | at once | sequence 2809 |
| 2810 | `t5_heist_tank_chase_follow` | – | script of the Contessa's tank, placement 60165 |
| 2812 | `t5_heist_tank_chase_complete` | – | sequence 2814 |
| 2815 | `t5_heist_boss_2_intro` | at once | sequence 2816; sequence 2817 |
| 2818 | `t5_heist_boss_2_battle` | at once | own script, on a task event |
| 2819 | `t5_heist_boss_2_complete` | at once | sequence 2821 |
| 2825 | `t5_complete` | – | never: end marker |

## 6. Episode 6

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 2842 | `t6_intro` | – | sequence 2843 |
| 2845 | `t6_recon_intro` | marker 49688; placement 49688 | own script, on becoming current |
| 2846 | `t6_recon_enter_jb_cabin` | sequence 2827 | sequence 2827; own script, on becoming current |
| 2847 | `t6_recon_spytarget_1` | – | photo 49692 |
| 2848 | `t6_recon_spytarget_2` | – | photo 49693 |
| 2849 | `t6_recon_spytarget_3` | – | photo 49694 |
| 2850 | `t6_recon_spytargets_complete` | at once | sequence 2862 |
| 2852 | `t6_recon_get_blueprint_1` | sequence 2862 | sequence 52780 |
| 2853 | `t6_recon_complete_blueprint_1` | sequence 52728 | own script, on becoming current |
| 2854 | `t6_recon_get_blueprint_2` | – | sequence 52768 |
| 2855 | `t6_recon_complete_blueprint_2` | – | sequence 52717; own script, on becoming current |
| 2856 | `t6_recon_get_blueprint_3` | – | sequence 52756 |
| 2858 | `t6_recon_complete_blueprint_3` | – | sequence 52706; own script, on becoming current |
| 2859 | `t6_recon_blueprints_complete` | at once | own script, on becoming current |
| 2860 | `t6_recon_goto_satellite` | at once | sequence 56329 |
| 2861 | `t6_recon_complete` | at once | sequence 1997 |
| 2865 | `t6_chalktalk1` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2866 | `t6_bison_pa` | – | script of volume 49716 (→ 3) |
| 2868 | `t6_paraglide_intro` | marker 49720; placement 49720 | own script, on becoming current |
| 2869 | `t6_paraglide_opened_red_train` | – | sequence 2878 at its end, for the open train; also 2873, 2874 |
| 2870 | `t6_paraglide_opened_blue_train` | – | sequence 2878 at its end, for the open train; also 2873, 2874 |
| 2871 | `t6_paraglide_opened_yellow_train` | – | sequence 2878 at its end, for the open train |
| 2872 | `t6_paraglide_need_3_trains` | script of task 2868 | sequence 2878 at its end |
| 2873 | `t6_paraglide_need_2_trains` | own script, on a state change | sequence 2878 at its end |
| 2874 | `t6_paraglide_need_1_train` | own script, on a state change | sequence 2878 at its end |
| 2875 | `t6_paraglide_complete` | at once | sequence 2887 |
| 2889 | `t6_train_red_intro` | marker 49742; placement 49742 | own script, on becoming current |
| 2890 | `t6_train_red_interior` | script of spot 49682 | volume 48517; own script, on becoming current |
| 2891 | `t6_train_red_complete` | volume 48517 | sequence 2892 |
| 2896 | `t6_carmelita_intro` | marker 49746; placement 49746 | own script, on becoming current |
| 2897 | `t6_carmelita_follow` | script of object 56596 | own script, on becoming current |
| 2900 | `t6_carmelita_follow_complete` | script of task 2897 | sequence 2901 |
| 2902 | `t6_carmelita_pickpocket_1_intro` | sequence 2901 | own script, on becoming current |
| 2905 | `t6_carmelita_key_1` | – | item 56669 |
| 2906 | `t6_carmelita_pickpocket_1` | – | job 2893, 5 s after Carmelita was pickpocketed (its method 1514) |
| 2907 | `t6_carmelita_pickpocket_2_intro` | at once | own script, on becoming current |
| 2908 | `t6_carmelita_key_2` | – | item 56667 |
| 2909 | `t6_carmelita_pickpocket_2` | – | job 2893, 5 s after Carmelita was pickpocketed (its method 1514) |
| 2910 | `t6_carmelita_pickpocket_3_intro` | at once | own script, on becoming current |
| 2911 | `t6_carmelita_key_3` | – | item 56665 |
| 2912 | `t6_carmelita_pickpocket_3` | – | job 2893, 5 s after Carmelita was pickpocketed (its method 1514) |
| 2913 | `t6_carmelita_free_murray` | at once | spot 49758 |
| 2914 | `t6_carmelita_complete` | at once | sequence 2915 |
| 2917 | `t6_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2919 | `t6_rc_chopper_intro` | marker 49770; placement 49770 | own script, on becoming current |
| 2920 | `t6_rc_chopper_battle_intro` | script of spot 49684 | own script, on becoming current |
| 2922 | `t6_rc_chopper_battle` | sequence 2921; script of task 2920 | script of job 2918 |
| 2923 | `t6_rc_chopper_complete` | at once | sequence 2069 |
| 2925 | `t6_train_blue_intro` | marker 49776; placement 49776 | own script, on becoming current |
| 2926 | `t6_train_blue_interior` | script of spot 49686 | volume 49780; own script, on becoming current |
| 2927 | `t6_train_blue_complete` | volume 49780 | sequence 2929 |
| 2931 | `t6_kidnap_bearcubs_intro` | marker 49790; placement 49790 | own script, on becoming current |
| 2932 | `t6_kidnap_bearcubs_grab1` | – | the cub enters its state: script of placement 49625 |
| 2933 | `t6_kidnap_bearcubs_throw_in_cage1` | at once | volume 56714 |
| 2936 | `t6_kidnap_bearcubs_throw_in_cage1_complete` | at once | own script, on becoming current |
| 2937 | `t6_kidnap_bearcubs_enter_cave` | volume 56686 | own script, on becoming current |
| 2938 | `t6_kidnap_bearcubs_grab2` | at once | the cub enters its state: script of placement 49626 |
| 2939 | `t6_kidnap_bearcubs_throw_in_cage2` | at once | volume 56708 |
| 2940 | `t6_kidnap_bearcubs_complete` | at once | sequence 2941 |
| 2947 | `t6_chalktalk3` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 2951 | `t6_heist_intro` | marker 33924; placement 33924 | sequence 1891 |
| 2953 | `t6_heist_train_1_intro` | sequence 1891 | sequence 2954; own script, on becoming current |
| 2955 | `t6_heist_train_1` | volume 49829 | volume 49830 |
| 2957 | `t6_heist_rc_chopper_1_intro` | volume 49830 | sequence 2958; own script, on becoming current |
| 2960 | `t6_heist_rc_chopper_1` | sequence 2958; script of task 2957 | the helicopter's script, when it is shot down |
| 2961 | `t6_heist_rc_chopper_1_complete` | at once | sequence 2962 |
| 2963 | `t6_heist_train_2_intro` | sequence 2962 | own script, on becoming current |
| 2964 | `t6_heist_train_2` | – | volume 49846 |
| 2965 | `t6_heist_rc_chopper_2_intro` | volume 49846 | sequence 2966; own script, on becoming current |
| 2967 | `t6_heist_rc_chopper_2` | sequence 2966; script of task 2965 | the helicopter's script, when it is shot down |
| 2968 | `t6_heist_complete` | at once | sequence 2128 |
| 2970 | `t6_complete` | – | never: end marker |

## 7. Episode 7

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 3022 | `t7_intro` | – | sequence 3023 (→ 3) |
| 3024 | `t7_ice_wall_trainer` | sequence 27254 | sequence 2971 (→ 3) |
| 3026 | `t7_recon_intro` | marker 33680; placement 33680 | sequence 2351; sequence 2972 |
| 3027 | `t7_recon_spytarget_jeans_house` | – | photo 44313; own script, on becoming current |
| 3028 | `t7_recon_spytarget_boat` | – | photo 44310; own script, on becoming current |
| 3029 | `t7_recon_spytarget_bear` | – | photo 44316; own script, on becoming current |
| 3030 | `t7_recon_spytarget_sawmill_blades` | – | photo 44307; own script, on becoming current |
| 3031 | `t7_recon_outside_done` | at once | sequence 3032 |
| 3033 | `t7_recon_inside_lighthouse` | sequence 35874 | own script, on becoming current |
| 3034 | `t7_recon_spytarget_battery` | – | photo 33692 |
| 3035 | `t7_recon_spytarget_door` | – | photo 33693 |
| 3036 | `t7_recon_spytarget_spinner` | – | photo 33694 |
| 3037 | `t7_recon_spytarget_one_more` | at once | sequence 3038 |
| 3039 | `t7_recon_spytarget_jean` | – | photo 33439 |
| 3040 | `t7_recon_bison_confront` | own script, on a task event | sequence 2973 |
| 3041 | `t7_recon_complete` | at once | sequence 1997 |
| 3043 | `t7_chalktalk1` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 3045 | `t7_bearcave_intro_ext` | marker 33695; placement 33695 | sequence 2975; own script, on becoming current |
| 3046 | `t7_bearcave_intro_int` | sequence 34530 | sequence 2976; own script, on becoming current |
| 3047 | `t7_bearcave_radio1` | – | item 34403 |
| 3048 | `t7_bearcave_radio2` | – | item 34411 |
| 3049 | `t7_bearcave_radio3` | – | item 34409 |
| 3050 | `t7_bearcave_radio4` | – | item 34407 |
| 3051 | `t7_bearcave_radio5` | – | item 34405 |
| 3052 | `t7_bearcave_radio6` | – | item 34391 |
| 3054 | `t7_bearcave_radio_collect_complete` | at once | own script, on becoming current |
| 3055 | `t7_bearcave_back_outside` | sequence 44415 | sequence 2977; own script, on becoming current |
| 3056 | `t7_bearcave_place_radio1` | spot 33700 | sequence 3057 |
| 3058 | `t7_bearcave_place_radio2` | spot 33706 | sequence 3059 |
| 3060 | `t7_bearcave_place_radio3` | spot 33712 | sequence 3061 |
| 3062 | `t7_bearcave_place_radio4` | spot 33718 | sequence 3063 |
| 3064 | `t7_bearcave_place_radio5` | spot 33724 | sequence 3065 |
| 3066 | `t7_bearcave_place_radio6` | spot 33730 | sequence 3067 |
| 3069 | `t7_bearcave_complete` | at once | sequence 3070 |
| 3075 | `t7_robot_war_intro_ext` | marker 33736; placement 33736 | sequence 2988; sequence 2989 |
| 3076 | `t7_robot_war_intro_int` | – | sequence 2991; sequence 2992 |
| 3077 | `t7_robot_war_murray_hide` | sequence 44137 | script of placement 33674 |
| 3078 | `t7_robot_war_sly_get_costume` | at once | sequence 3080 |
| 3081 | `t7_robot_war` | sequence 3080 | script of placement 33465 |
| 3083 | `t7_robot_war_complete` | at once | sequence 3089 |
| 3091 | `t7_laser_intro` | marker 33756; placement 33756 | own script, on becoming current |
| 3092 | `t7_laser_intro_int` | sequence 37912 | sequence 2980; sequence 2981 |
| 3093 | `t7_laser_burn_pa` | volume 33758 | sequence 2982 |
| 3094 | `t7_laser_turn_on` | spot 37902 | sequence 3095 |
| 3096 | `t7_laser_outside` | sequence 44643 | sequence 3097; sequence 3098 |
| 3099 | `t7_laser_crystal1` | spot 33767 | sequence 3100 |
| 3101 | `t7_laser_crystal2` | – | sequence 3102 |
| 3103 | `t7_laser_crystal3` | spot 33774 | sequence 3104 |
| 3105 | `t7_laser_crystal4` | spot 33778 | sequence 3106 |
| 3107 | `t7_laser_crystal5` | spot 33782 | sequence 3108 |
| 3109 | `t7_laser_crystal6` | spot 33786 | sequence 3110 |
| 3111 | `t7_laser_crystal7` | – | sequence 3112 |
| 3113 | `t7_laser_crystal8` | spot 33792 | sequence 3114 |
| 3115 | `t7_laser_complete` | at once | sequence 3116 |
| 3118 | `t7_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 3121 | `t7_lighthouse_intro_ext` | marker 33809; placement 33809 | sequence 2983; sequence 2984 |
| 3122 | `t7_lighthouse_on_top` | volume 33812 | sequence 3123 |
| 3124 | `t7_lighthouse_intro_int` | sequence 36138 | sequence 2985 |
| 3125 | `t7_lighthouse_bison_pa` | volume 33814 | sequence 3126 |
| 3127 | `t7_lighthouse_open_door` | – | sequence 3128; sequence 3129 |
| 3131 | `t7_lighthouse_battery` | spot 18592 | sequence 3132 |
| 3133 | `t7_lighthouse_complete` | at once | sequence 3134 |
| 3138 | `t7_bear_intro` | marker 33843; placement 33843 | sequence 2978; sequence 2979 |
| 3139 | `t7_bear_station1` | placement 33503 | own script, on becoming current |
| 3140 | `t7_bear_station2` | placement 33504 | own script, on becoming current |
| 3141 | `t7_bear_station3` | placement 33505 | own script, on becoming current |
| 3142 | `t7_bear_station4` | placement 33506 | own script, on becoming current |
| 3143 | `t7_bear_complete` | at once | sequence 3144 |
| 3147 | `t7_boat_hack_intro` | marker 33854; placement 33854 | sequence 2986; sequence 2987 |
| 3148 | `t7_boat_hack_throw1` | – | nothing; counts as done at once (1271) |
| 3152 | `t7_boat_hack_station1` | – | docking the hack ship: sequence 2411 at its end |
| 3153 | `t7_boat_hack_grapple1` | at once | volume 33522 at its end point |
| 3157 | `t7_boat_hack_station1_complete` | at once | sequence 3158 |
| 3159 | `t7_boat_hack_throw2` | volume 33871 | nothing; counts as done at once (1271) |
| 3161 | `t7_boat_hack_station2` | – | docking the hack ship: sequence 2411 at its end |
| 3162 | `t7_boat_hack_grapple2` | at once | volume 33525 at its end point |
| 3165 | `t7_boat_hack_station2_complete` | at once | sequence 3166 |
| 3167 | `t7_boat_hack_throw3` | volume 33885 | nothing; counts as done at once (1271) |
| 3169 | `t7_boat_hack_station3` | – | docking the hack ship: sequence 2411 at its end |
| 3170 | `t7_boat_hack_grapple3` | at once | volume 33528 at its end point |
| 3173 | `t7_boat_hack_station3_complete` | at once | sequence 3174 |
| 3175 | `t7_boat_hack_complete` | at once | sequence 3176 |
| 3179 | `t7_thermals_intro` | marker 33903; placement 33903 | sequence 2997; sequence 2998 |
| 3180 | `t7_thermals_get_height` | – | reaching the hot-air column 33540 |
| 3181 | `t7_thermals_eagle_attack` | volume 33914 | sequence 3182 |
| 3183 | `t7_thermals_get_egg` | spot 33918 | sequence 3184 |
| 3185 | `t7_thermals_return_to_safehouse` | at once | volume 33922 |
| 3186 | `t7_thermals_complete` | at once | sequence 3187 |
| 3189 | `t7_chalktalk3` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 3190 | `t7_alarmclock_purchase` | at a world start; at once | own script, once the player owns the Alarm Clock, item 26 (→ 3) |
| 3197 | `t7_heist0_intro` | marker 33924; placement 33924 | sequence 3199 |
| 3200 | `t7_heist0_get_to_bison` | at once | volume 33931 |
| 3202 | `t7_heist0_complete` | at once | sequence 3203 |
| 3204 | `t7_heist1_intro` | at once | sequence 2299 |
| 3205 | `t7_heist1_power_chop` | at once; sequence 3210 | sequence 3209 |
| 3211 | `t7_heist1_complete` | at once | sequence 3212 |
| 3213 | `t7_heist2_intro` | at once | sequence 3214 |
| 3216 | `t7_heist2_power_chop_cheat` | at once; sequence 3221; sequence 3222 | own script, by its own rule |
| 3227 | `t7_heist2_complete` | at once | sequence 3228 |
| 3229 | `t7_heist3_intro` | at once | sequence 2306 |
| 3230 | `t7_heist3_wall_hook` | at once; sequence 3232 | own script, by its own rule |
| 3233 | `t7_heist3_complete` | at once | sequence 2311 |
| 3234 | `t7_heist4_intro` | at once | sequence 2313 |
| 3236 | `t7_heist4_wall_hook_cheat` | at once; sequence 3243 | own script, by its own rule |
| 3249 | `t7_heist4_complete` | at once | sequence 2318 |
| 3250 | `t7_heist5_intro` | at once | sequence 2320 |
| 3251 | `t7_heist5_log_flume` | at once; sequence 3253 | own script, by its own rule |
| 3254 | `t7_heist5_complete` | at once | sequence 2588 |
| 3255 | `t7_heist6_intro` | at once | sequence 2591 |
| 3256 | `t7_heist6_alarmclock_reminder` | – | script of volume 34004 (→ 3) |
| 3258 | `t7_heist6_log_flume_cheat` | at once | own script, by its own rule |
| 3271 | `t7_heist6_complete` | at once | sequence 2595 |
| 3278 | `t7_boss_intro` | sequence 2595 | sequence 3279 |
| 3280 | `t7_boss_battle` | sequence 3279 | own script, on becoming current |
| 3282 | `t7_boss_battle_phase1` | script of job 3274 | sequence 3003 |
| 3283 | `t7_boss_battle_phase2` | script of job 3274 | sequence 3004 |
| 3284 | `t7_boss_battle_phase3` | script of job 3274 | sequence 3005 |
| 3285 | `t7_boss_battle_phase4` | script of job 3274 | sequence 3286 |
| 3287 | `t7_boss_battle_complete` | sequence 3286 | sequence 3288 |
| 3290 | `t7_boss_get_to_battery` | sequence 3288 | volume 34019 |
| 3291 | `t7_boss_complete` | at once | sequence 2343 |
| 3293 | `t7_complete` | – | never: end marker |

## 8. Episode 8

| Task | Name | Becomes current by | Completed (→ 2) by |
|---:|---|---|---|
| 3339 | `t8_intro` | – | sequence 3340 (→ 3) |
| 3343 | `t8_recon_intro_ext` | marker 17472; placement 17472 | sequence 3294; sequence 3295 |
| 3344 | `t8_recon_vent_ext` | – | script of placement 17254 |
| 3345 | `t8_recon_intro_int_entrance` | – | sequence 22210 |
| 3346 | `t8_recon_intro_int` | at once | sequence 3296; sequence 3297 |
| 3347 | `t8_recon_spytarget_eggs` | – | photo 17478 |
| 3348 | `t8_recon_spytarget_clockwerk` | – | photo 17480 |
| 3349 | `t8_recon_spytarget_platform` | – | photo 17481; photo 17482; photo 17483; photo 17484 |
| 3350 | `t8_recon_spycam_checkpoint` | at once | sequence 3351; sequence 3352 |
| 3353 | `t8_recon_spycam_spot_neyla` | – | sequence 3354 |
| 3355 | `t8_recon_spytarget_neyla` | – | photo 17487 |
| 3356 | `t8_recon_spytarget_arpeggio` | – | photo 17488 |
| 3357 | `t8_recon_spycam_complete` | own script, on a task event | sequence 2862; sequence 3298 |
| 3359 | `t8_recon_pickpocket1` | – | item 22020; own script, on becoming current |
| 3360 | `t8_recon_pickpocket2` | – | item 22013; own script, on becoming current |
| 3361 | `t8_recon_pickpocket3` | – | item 22004; own script, on becoming current |
| 3362 | `t8_recon_pickpocket4` | – | item 21990; own script, on becoming current |
| 3363 | `t8_recon_switch_slowdown` | spot 17490 | sequence 3364; own script, on becoming current |
| 3366 | `t8_recon_switch1` | spot 17497 | sequence 3367; own script, on becoming current |
| 3368 | `t8_recon_switch2` | spot 17500 | sequence 3369; own script, on becoming current |
| 3370 | `t8_recon_switch3` | spot 17501 | sequence 3371; own script, on becoming current |
| 3372 | `t8_recon_switch4` | spot 17502 | sequence 3373; own script, on becoming current |
| 3374 | `t8_recon_complete` | at once | sequence 1997 |
| 3376 | `t8_post_recon_confront_int` | script of task 3374 | sequence 3299 |
| 3378 | `t8_chalktalk1` | at a world start (briefing); sequence 3299 | own script, on becoming current (→ 3) |
| 3380 | `t8_tntbarrel_intro` | marker 17505; placement 17505 | sequence 3311; sequence 3312 |
| 3382 | `t8_tntbarrel_checkpoint1` | volume 27510 | own script, on becoming current |
| 3383 | `t8_tntbarrel_checkpoint2` | volume 27504 | own script, on becoming current |
| 3384 | `t8_tntbarrel_checkpoint3` | volume 27485 | own script, on becoming current |
| 3385 | `t8_tntbarrel_destroy_engine_room` | at once | own script, on becoming current |
| 3386 | `t8_tntbarrel_complete` | own script, on a task event | sequence 3387 |
| 3392 | `t8_engine_room_jt_intro` | marker 17524; placement 17524 | sequence 3313; sequence 3314 |
| 3393 | `t8_engine_room_jt_throw1` | placement 17288 | own script, on becoming current |
| 3394 | `t8_engine_room_jt_throw2` | placement 17292 | own script, on becoming current |
| 3395 | `t8_engine_room_jt_throw3` | placement 17296 | own script, on becoming current |
| 3396 | `t8_engine_room_jt_throw4` | placement 17297 | own script, on becoming current |
| 3397 | `t8_engine_room_jt_throw5` | placement 17301 | own script, on becoming current |
| 3398 | `t8_engine_room_jt_lift` | – | the door in its top state |
| 3399 | `t8_engine_room_jt_open_door` | at once; sequence 18818 | own script, on becoming current |
| 3401 | `t8_engine_room_jt_lower` | at once | volume 17550 |
| 3402 | `t8_engine_room_jt_upper` | at once | nothing; counts as done at once (1271) |
| 3403 | `t8_engine_room_jt_complete` | placement 17521 | sequence 3404 |
| 3408 | `t8_engine_room_bentley_intro` | marker 17555; placement 17555 | sequence 3315; sequence 3316 |
| 3409 | `t8_engine_room_bentley_pickpocket1` | – | item 28121; own script, on becoming current |
| 3410 | `t8_engine_room_bentley_pickpocket2` | – | item 28114; own script, on becoming current |
| 3411 | `t8_engine_room_bentley_pickpocket3` | – | item 28107; own script, on becoming current |
| 3412 | `t8_engine_room_bentley_pickpocket4` | – | item 28100; own script, on becoming current |
| 3413 | `t8_engine_room_bentley_pickpocket5` | – | item 28097; own script, on becoming current |
| 3414 | `t8_engine_room_bentley_open_door` | spot 17561; sequence 18818 | own script, on becoming current |
| 3416 | `t8_engine_room_bentley_bulbs` | at once | job 3405, when the last one is gone |
| 3417 | `t8_engine_room_bentley_boxes` | volume 17567 | job 3405, when the last one is gone |
| 3418 | `t8_engine_room_bentley_complete` | placement 17521 | sequence 3419 |
| 3422 | `t8_engine_room_murray_intro` | marker 17570; placement 17570 | sequence 3317; sequence 3318 |
| 3423 | `t8_engine_room_murray_hack_station1` | – | docking the hack ship: sequence 2411 at its end |
| 3424 | `t8_engine_room_murray_hack_path2` | at once | nothing; counts as done at once (1271) |
| 3425 | `t8_engine_room_murray_hack_station2` | – | docking the hack ship: sequence 2411 at its end |
| 3426 | `t8_engine_room_murray_hack_path3` | at once | nothing; counts as done at once (1271) |
| 3427 | `t8_engine_room_murray_hack_station3` | – | docking the hack ship: sequence 2411 at its end |
| 3428 | `t8_engine_room_murray_open_door` | at once; sequence 18818 | own script, on becoming current |
| 3430 | `t8_engine_room_murray_start_lift` | at once | own script, on becoming current |
| 3431 | `t8_engine_room_murray_lift1` | – | the cylinder 17030 in its top state |
| 3432 | `t8_engine_room_murray_lift2` | – | the cylinder 17356 in its top state |
| 3433 | `t8_engine_room_murray_lift3` | – | the cylinder 17357 in its top state |
| 3434 | `t8_engine_room_murray_lift4` | – | the cylinder 17358 in its top state |
| 3435 | `t8_engine_room_murray_lift5` | – | the cylinder 17359 in its top state |
| 3436 | `t8_engine_room_murray_lift6` | – | the cylinder 17360 in its top state |
| 3437 | `t8_engine_room_murray_lift7` | – | the cylinder 17361 in its top state |
| 3438 | `t8_engine_room_murray_lift8` | – | the cylinder 17362 in its top state |
| 3439 | `t8_engine_room_murray_lift_complete` | at once | own script, on becoming current |
| 3440 | `t8_engine_room_murray_flop1` | – | the cylinder 17030 is knocked in |
| 3441 | `t8_engine_room_murray_flop2` | – | the cylinder 17356 is knocked in |
| 3442 | `t8_engine_room_murray_flop3` | – | the cylinder 17357 is knocked in |
| 3443 | `t8_engine_room_murray_flop4` | – | the cylinder 17358 is knocked in |
| 3444 | `t8_engine_room_murray_flop5` | – | the cylinder 17359 is knocked in |
| 3445 | `t8_engine_room_murray_flop6` | – | the cylinder 17360 is knocked in |
| 3446 | `t8_engine_room_murray_flop7` | – | the cylinder 17361 is knocked in |
| 3447 | `t8_engine_room_murray_flop8` | – | the cylinder 17362 is knocked in |
| 3448 | `t8_engine_room_murray_destroy_switches` | at once | own script, on becoming current |
| 3449 | `t8_engine_room_murray_complete` | placement 17521 | sequence 3450 |
| 3452 | `t8_chalktalk2` | at a world start (briefing) | own script, on becoming current (→ 3) |
| 3455 | `t8_megajump_intro` | marker 17589; placement 17589 | sequence 3319; sequence 3320 |
| 3456 | `t8_megajump_switch1` | placement 17592 | sequence 3457 |
| 3458 | `t8_megajump_switch2` | placement 17595 | sequence 3459 |
| 3460 | `t8_megajump_switch3` | placement 17598 | sequence 3461 |
| 3462 | `t8_megajump_switch4` | placement 17601 | sequence 3463 |
| 3464 | `t8_megajump_complete` | at once | sequence 3465 |
| 3468 | `t8_turret_intro` | marker 17609; placement 17609 | sequence 3321; sequence 3322 |
| 3469 | `t8_turret_shoot_clockwerk` | at once | script of job 3466 |
| 3470 | `t8_turret_complete` | at once | sequence 2019 |
| 3472 | `t8_debris_fall_intro` | sequence 2019 | sequence 3323; sequence 3324 |
| 3473 | `t8_debris_fall_chase` | at once | volume 11874 |
| 3475 | `t8_debris_fall_on_back` | at once | sequence 3325; sequence 3327 |
| 3476 | `t8_debris_bash_head` | at once | script of task 3476 |
| 3477 | `t8_debris_fall_complete` | at once | sequence 3478 |
| 3481 | `t8_open_head_intro` | at once | sequence 3482; sequence 3483 |
| 3484 | `t8_murray_open_head` | – | sequence 3485 |
| 3488 | `t8_bentley_activate_destruction` | sequence 8161 | sequence 3490 |
| 3492 | `t8_heist_done` | at once | sequence 3493 |
| 3495 | `t8_complete` | – | never: end marker |
