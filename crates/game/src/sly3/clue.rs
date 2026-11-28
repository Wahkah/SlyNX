//! The clue screen (class 71, `v_apt_disguise`; specs/sly3/missions.md 4.1a, "Class 71, stage 1"): a screen the
//! player reads and closes, activated by a script's `0x12` with a character as the run's target.
//!
//! - **Activation** stores the user, gives player 0's control to the class-71 object (`World::shared.driving`, as
//!   `0x13` hands control over) and shows its screen object (option 1255, a class-158 screen, through the 2D layer as
//!   `0x1A` shows one).
//! - **While open** it watches Triangle and Circle (the pad mask `0x30`). On a press it stores whether Triangle
//!   (`0x10`) was pressed as its 1189 (`World::shared.sly3_failed`: Triangle backs out, so the script retries; Circle
//!   goes on), gives control back to the user and hides the screen.
//! - While it is open it is busy (`World::shared.sly3_busy`) for the scripts' wait on it.
//! - Working choice [I]: the mask's 0.15 s is read as a delay before the first press counts.
//!
//! The screen probably shows the safe's combination (missions.md 4.1a, interpretation).

use engine::game::systems::FrameInput;
use engine::object::Handle;
use engine::world::World;
use platform_api::Buttons;

/// The clue screen's class.
pub const CLASS: i16 = 71;
/// Its screen object (a class-158 screen).
pub const SCREEN: u16 = 1255;
/// Seconds before a press counts (the pad test's 0.15 s, working choice).
pub const PRESS_DELAY: f32 = 0.15;

/// An open clue screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Clue {
    /// The class-71 object.
    pub handle: Handle,
    /// Its screen object's ID (option 1255), if any.
    pub screen: Option<i32>,
    /// Seconds open.
    pub open: f32,
}

impl Clue {
    /// Opens clue screen `handle`: control goes to it; returns it with the screen to show.
    pub fn start(handle: Handle, world: &mut World) -> Clue {
        world.shared.driving = Some(handle);
        if let Some(s) = world.slot(handle) {
            world.shared.sly3_busy.insert(s);
            world.shared.sly3_failed.remove(&s);
        }
        let screen = world.options(handle).and_then(|o| o.i32(SCREEN)).filter(|&id| id > 0);
        Clue { handle, screen, open: 0.0 }
    }

    /// One frame with the pad `input`; true when the screen closed (control back, the 1189 flag set).
    pub fn update(&mut self, input: &FrameInput, dt: f32, world: &mut World) -> bool {
        self.open += dt;
        if self.open < PRESS_DELAY {
            return false;
        }
        let triangle = input.just_pressed(Buttons::X);
        if !triangle && !input.just_pressed(Buttons::A) {
            return false;
        }
        if world.shared.driving == Some(self.handle) {
            world.shared.driving = None;
        }
        if let Some(s) = world.slot(self.handle) {
            world.shared.sly3_busy.remove(&s);
            if triangle {
                world.shared.sly3_failed.insert(s);
            }
        }
        true
    }
}
