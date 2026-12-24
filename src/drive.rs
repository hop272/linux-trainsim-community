//! Explore Route driving: pick any start point and direction on any route.
//! OpenRails Explore mode works the same way: free driving, no schedule.

use serde::{Deserialize, Serialize};

use crate::{
    route::TrackPath,
    settings::Settings,
    train::{MAX_BRAKE, Reverser, TrainState},
};

/// How the session is run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DriveMode {
    /// Free drive: no timetable, any start point and direction.
    #[default]
    Explore,
}

impl DriveMode {
    pub fn label(self) -> &'static str {
        match self {
            DriveMode::Explore => "Explore Route",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            DriveMode::Explore => "Explore",
        }
    }

    pub fn from_key(_key: &str) -> Self {
        DriveMode::Explore
    }
}

/// Number of steps used to pick a start point on a route.
pub const START_STEPS: i32 = 8;

/// Distance along the route for the front of the locomotive at the chosen
/// start fraction (0.0 to 1.0) and direction. Zero is always the point where
/// the whole train is on the route and can run the full length.
pub fn explore_start_s(track: &TrackPath, state: &TrainState, fraction: f32, reverse: bool) -> f32 {
    let low = state.lower_bound().min(track.length);
    let span = (track.length - low).max(0.0);
    let fraction = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if reverse {
        track.length - fraction * span
    } else {
        low + fraction * span
    }
}

/// Put a new train at the chosen Explore Route start point and direction.
/// The train starts parked with the brake fully applied, so it holds on a
/// gradient; release it with A / Left, then open the throttle.
pub fn apply_explore_start(
    state: &mut TrainState,
    track: &TrackPath,
    fraction: f32,
    reverse: bool,
) {
    state.s_front = explore_start_s(track, state, fraction, reverse);
    state.speed_mps = 0.0;
    state.throttle = 0;
    state.brake = MAX_BRAKE;
    state.reverser = if reverse {
        Reverser::Reverse
    } else {
        Reverser::Forward
    };
}

/// Short text for the chosen start fraction.
pub fn start_label(fraction: f32) -> String {
    let f = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if f <= 0.001 {
        "Start of line".to_string()
    } else if f >= 0.999 {
        "End of line".to_string()
    } else {
        format!("{:.0}% along", f * 100.0)
    }
}

/// Change the start fraction by whole steps and clamp it to 0..1.
pub fn cycle_start(settings: &mut Settings, step: i32) {
    let steps = (settings.explore_start * START_STEPS as f32).round() as i32;
    let next = (steps + step).clamp(0, START_STEPS);
    settings.explore_start = next as f32 / START_STEPS as f32;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_track() -> TrackPath {
        TrackPath::from_parts(
            "Test".to_string(),
            String::new(),
            vec![("line".to_string(), 1000.0, 0.0, 0.0)],
        )
        .unwrap()
    }

    #[test]
    fn drive_mode_keeps_explore_for_saved_keys() {
        assert_eq!(DriveMode::from_key("Explore"), DriveMode::Explore);
        assert_eq!(DriveMode::from_key("Timetable"), DriveMode::Explore);
        assert_eq!(DriveMode::default().label(), "Explore Route");
    }

    #[test]
    fn start_steps_cycle_both_ways_and_clamp() {
        let mut settings = Settings::default();
        cycle_start(&mut settings, 1);
        assert!((settings.explore_start - 1.0 / START_STEPS as f32).abs() < 1e-6);
        cycle_start(&mut settings, -1);
        assert_eq!(settings.explore_start, 0.0);
        for _ in 0..20 {
            cycle_start(&mut settings, 1);
        }
        assert_eq!(settings.explore_start, 1.0);
        assert_eq!(start_label(0.0), "Start of line");
        assert_eq!(start_label(1.0), "End of line");
        assert_eq!(start_label(0.5), "50% along");
        let track = test_track();
        let state = TrainState::new(track.length, crate::testdata::train_spec());
        assert!(explore_start_s(&track, &state, 0.0, false) > 0.0);
    }
}
