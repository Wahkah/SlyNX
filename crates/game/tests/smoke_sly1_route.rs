//! The long Sly 1 route on the player's own disc (`SLYNX_DISC_SLY1`; skipped without it): every world in story order,
//! from Paris to the ending, counting what had to be placed and what had to be forced (`sly1_route`).
//! `SLYNX_SLY1_EPISODES` limits it ("1,3").

mod sly1_route;

use harness::golden::{Game, require_disc};
use sly1_route::{HEAD, Route, line};

/// Steps the route has to force today. Lower it as the game gets there; it must never go up.
const FORCED: u32 = 18;

#[test]
fn every_world_from_paris_to_the_ending() {
    let Some(disc) = require_disc(Game::Sly1, "every_world_from_paris_to_the_ending") else { return };
    let episodes: Vec<u32> = match std::env::var("SLYNX_SLY1_EPISODES") {
        Ok(v) => v.split(',').filter_map(|e| e.trim().parse().ok()).collect(),
        Err(_) => (1..=5).collect(),
    };
    let mut a = Route::new(&disc);
    // `SLYNX_SLY1_WORLD` plays one world by itself, while working on it.
    match std::env::var("SLYNX_SLY1_WORLD").ok().and_then(|w| w.parse().ok()) {
        Some(w) => return a.one(w),
        None => a.run(&episodes),
    }
    println!("{HEAD}");
    for r in &a.rows {
        println!("{}", line(r));
    }
    let forced: u32 = a.rows.iter().map(|r| r.forced).sum();
    let placed: u32 = a.rows.iter().map(|r| r.placed).sum();
    println!("{} rows, {placed} placed, {forced} forced", a.rows.len());
    let unsaved: Vec<&str> = a.rows.iter().filter(|r| !r.saved).map(|r| r.name.as_str()).collect();
    assert!(unsaved.is_empty(), "progress lost by a save and reload: {unsaved:?}");
    if episodes.len() == 5 {
        assert_eq!(forced, FORCED, "forced steps");
    }
}

#[test]
fn a_lost_turn_of_the_rhythm_duel_restarts_at_its_checkpoint() {
    let Some(disc) = require_disc(Game::Sly1, "a_lost_turn_of_the_rhythm_duel_restarts_at_its_checkpoint") else {
        return;
    };
    Route::new(&disc).lose_a_turn();
}
