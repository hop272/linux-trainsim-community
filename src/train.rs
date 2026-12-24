//! Train physics and the state the player controls.
//!
//! Trains come only from OpenRails `.eng`, `.wag` and `.con` files. Vehicles
//! draw their own OpenRails shapes (see `train_shape.rs`).

use bevy::prelude::*;

use crate::physics::{TrainRuntime, Weather};
use crate::route::TrackPath;
use crate::trains::TrainSpec;

pub const MAX_THROTTLE: i32 = 8;
pub const MAX_BRAKE: i32 = 5;
const GRAVITY: f32 = 9.806_65;
const ROLL_C0: f32 = 0.0065;
const ROLL_C1: f32 = 0.00012;
const ROLL_C2: f32 = 0.000_012;
const START_MARGIN_M: f32 = 30.0;
const COUPLER_GAP_M: f32 = 0.9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reverser {
    Forward,
    Neutral,
    Reverse,
}

impl Reverser {
    pub fn sign(self) -> f32 {
        match self {
            Reverser::Forward => 1.0,
            Reverser::Neutral => 0.0,
            Reverser::Reverse => -1.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Reverser::Forward => "FWD",
            Reverser::Neutral => "N",
            Reverser::Reverse => "REV",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Reverser::Forward => Reverser::Neutral,
            Reverser::Neutral => Reverser::Reverse,
            Reverser::Reverse => Reverser::Forward,
        }
    }
}

/// Driving state kept across a live route rebuild (a switch change while
/// driving).
#[derive(Debug, Clone, Copy)]
pub struct KeepState {
    pub s_front: f32,
    pub speed_mps: f32,
    pub throttle: i32,
    pub brake: i32,
    pub reverser: Reverser,
}

/// Set just before a live route rebuild; read and cleared by the session
/// start so the train stays where it was.
#[derive(Resource, Default, Debug)]
pub struct ReloadKeep(pub Option<KeepState>);

/// All state the player controls, plus the train's place on the route.
///
/// `s_front` is the distance from the route start to the front of the
/// locomotive. `speed_mps` is signed: positive means moving in the direction
/// of increasing `s_front`.
#[derive(Resource, Debug, Clone)]
pub struct TrainState {
    pub s_front: f32,
    pub speed_mps: f32,
    pub throttle: i32,
    pub brake: i32,
    pub reverser: Reverser,
    pub train: TrainSpec,
    pub consist_length: f32,
    pub loco_center_offset: f32,
    pub mass_kg: f32,
    pub power_w: f32,
    pub max_traction_n: f32,
    pub max_brake_n: f32,
    pub max_speed_mps: f32,
    /// Per-car OpenRails-compatible physics runtime.
    pub runtime: TrainRuntime,
}

impl TrainState {
    pub fn new(route_length: f32, train: TrainSpec) -> Self {
        let consist_length = train.consist_length_m();
        let minimum_s = consist_length.min(route_length);
        let start_s = (consist_length + START_MARGIN_M)
            .min(route_length)
            .max(minimum_s);
        let loco_center_offset = train.loco_center_offset();
        let mass_kg = train.mass_kg.max(1000.0);
        let power_w = train.power_kw * 1000.0;
        let max_traction_n = train.max_tractive_kn * 1000.0;
        let max_brake_n = train.max_brake_kn * 1000.0;
        let max_speed_mps = train.max_speed_kmh / 3.6;
        let mut runtime = TrainRuntime::new(train.vehicle_physics_list());
        runtime.set_positions(start_s - loco_center_offset);
        Self {
            s_front: start_s,
            speed_mps: 0.0,
            throttle: 0,
            brake: 0,
            reverser: Reverser::Forward,
            train,
            consist_length,
            loco_center_offset,
            mass_kg,
            power_w,
            max_traction_n,
            max_brake_n,
            max_speed_mps,
            runtime,
        }
    }

    pub fn throttle_fraction(&self) -> f32 {
        self.throttle.clamp(0, MAX_THROTTLE) as f32 / MAX_THROTTLE as f32
    }

    pub fn brake_fraction(&self) -> f32 {
        self.brake.clamp(0, MAX_BRAKE) as f32 / MAX_BRAKE as f32
    }

    pub fn speed_kmh(&self) -> f32 {
        self.speed_mps.abs() * 3.6
    }

    pub fn speed_mph(&self) -> f32 {
        self.speed_mps.abs() * 2.236_936
    }

    /// Lowest allowed front position: keeps the whole consist on the track.
    pub fn lower_bound(&self) -> f32 {
        self.consist_length
    }
}

impl TrainState {
    /// Empty placeholder used before a train is loaded from OpenRails content.
    pub fn placeholder() -> Self {
        let spec = TrainSpec {
            name: String::new(),
            number: String::new(),
            description: String::new(),
            kind: crate::trains::TrainKind::DieselLoco,
            mass_kg: 1000.0,
            power_kw: 0.0,
            max_tractive_kn: 0.0,
            max_brake_kn: 0.0,
            max_speed_kmh: 1.0,
            vehicles: Vec::new(),
        };
        Self::new(1.0, spec)
    }
}

/// Advance the train by `dt` seconds on track with the given grade.
///
/// One-dimensional train model: tractive effort is torque-limited at low
/// speed and power-limited at high speed, gravity acts along the grade,
/// rolling and air resistance rise with speed, the brake applies a constant
/// force while the wheels turn, and at a standstill brakes and rolling
/// resistance hold the train until the drive force is larger than they are.
pub fn step_physics(state: &mut TrainState, grade_percent: f32, route_length: f32, dt: f32) {
    if !dt.is_finite() || dt <= 0.0 || route_length <= 0.0 {
        return;
    }
    // Compatibility wrapper: the real simulation runs on per-car physics.
    // Build a straight, constant-grade track of the requested length.
    let track = TrackPath::from_parts(
        "legacy-step".to_string(),
        String::new(),
        vec![(
            "line".to_string(),
            route_length.max(1.0),
            0.0,
            grade_percent,
        )],
    );
    if let Ok(track) = track {
        step_physics_on_track(state, &track, dt);
    }
}

/// Advance the train using the per-car physics on the real track.
///
/// The player controls (throttle, brake, reverser) are applied to the whole
/// train. The leading vehicle's position and speed are copied back into
/// `TrainState` so the HUD, audio, camera and save code keep working.
pub fn step_physics_on_track(state: &mut TrainState, track: &TrackPath, dt: f32) {
    if !dt.is_finite() || dt <= 0.0 || track.length <= 0.0 {
        return;
    }
    let dt = dt.clamp(0.0, 0.25);

    // Keep the runtime in step with externally changed saved/explore state.
    if state.runtime.car_count() != state.train.vehicles.len() {
        state.runtime = TrainRuntime::new(state.train.vehicle_physics_list());
        state
            .runtime
            .set_positions(state.s_front - state.loco_center_offset);
    }
    if let Some(lead) = state.runtime.cars.first() {
        let lead_s = lead.s_m;
        let lead_v = lead.speed_mps;
        let expected_front = lead_s + state.loco_center_offset;
        if (expected_front - state.s_front).abs() > 0.05 {
            let shift = state.s_front - expected_front;
            for car in &mut state.runtime.cars {
                car.s_m += shift;
            }
        }
        if (lead_v - state.speed_mps).abs() > 0.05 {
            state.runtime.set_speeds(state.speed_mps);
        }
    }

    let throttle = state.throttle_fraction();
    let brake = state.brake_fraction();
    let direction = state.reverser.sign();
    state.runtime.step(dt, track, throttle, direction, brake);

    // Keep the whole train on the route: clamp the leading position to the
    // old bounds and stop the train if it touches an end.
    let lower = state.lower_bound().min(track.length);
    let new_front = state
        .runtime
        .cars
        .first()
        .map(|c| c.s_m + state.loco_center_offset)
        .unwrap_or(state.s_front);
    let clamped = new_front.clamp(lower, track.length);
    if (clamped - new_front).abs() > 1e-4 {
        let shift = clamped - new_front;
        for car in &mut state.runtime.cars {
            car.s_m += shift;
        }
        if (new_front < lower && state.runtime.mean_speed_mps() < 0.0)
            || (new_front > track.length && state.runtime.mean_speed_mps() > 0.0)
        {
            state.runtime.set_speeds(0.0);
            if let Some(lead) = state.runtime.cars.first_mut() {
                lead.speed_mps = 0.0;
            }
        }
    }

    if let Some(lead) = state.runtime.cars.first() {
        state.s_front = (lead.s_m + state.loco_center_offset).clamp(lower, track.length);
        state.speed_mps = lead.speed_mps;
    }
}

/// Set the weather used by adhesion and the forces HUD.
pub fn set_weather(state: &mut TrainState, weather: Weather) {
    state.runtime.weather = weather;
}

// --- Vehicle roots ----------------------------------------------------------

/// Marks a vehicle root. `center_offset` is the distance from the front of the
/// train back to the centre of this vehicle.
#[derive(Component)]
pub struct Vehicle {
    pub center_offset: f32,
    /// Index into `TrainState.runtime.cars`.
    pub car_index: usize,
}

/// A code-built bogie frame or wheelset. It follows its own bogie or axle
/// frame on the track instead of the body frame.
#[derive(Component, Clone)]
pub struct RollingPart {
    pub car_index: usize,
    /// Bogie index (for a bogie part) or the bogie that owns this axle.
    pub bogie: usize,
    /// Axle index for a wheelset, `None` for a bogie frame.
    pub axle: Option<usize>,
    /// Offset from the anchor point (bogie or axle centre at rail top +
    /// 0.275 m) in the part's own frame.
    pub local_offset: Vec3,
    /// Mesh orientation inside the part frame.
    pub base_rot: Quat,
    /// For a shape bogie part: the rest pivot in vehicle-root local space.
    /// The part turns about this point relative to the body, as OpenRails
    /// does when it replaces the bogie matrix.
    pub root_pivot: Option<Vec3>,
    /// Rest orientation of the bogie matrix in the shape frame.
    pub rest_rot: Quat,
    /// Rotation of a builder parent group that wraps the part (for example
    /// a reversed vehicle). The other fields are in the vehicle-root frame.
    pub group_rot: Quat,
}

/// Place every vehicle on the track every frame.
pub fn update_vehicle_transforms(
    track: Res<TrackPath>,
    state: Res<TrainState>,
    mut vehicles: Query<(&Vehicle, &mut Transform), Without<RollingPart>>,
    mut rolling: Query<(&RollingPart, &mut Transform)>,
) {
    use crate::physics::REFERENCE_HEIGHT_M;
    let identity_m = Mat4::IDENTITY;
    let _ = identity_m;
    for (vehicle, mut transform) in &mut vehicles {
        let frame = state
            .runtime
            .cars
            .get(vehicle.car_index)
            .and_then(|c| c.frame.as_ref());
        if let Some(frame) = frame {
            // The root sits on the rail top at the fitted vehicle centre.
            transform.translation = frame.position - frame.up * REFERENCE_HEIGHT_M;
            transform.rotation = frame.body_rotation();
        } else {
            let sample = track.sample(state.s_front - vehicle.center_offset);
            transform.translation = sample.position;
            transform.rotation = Quat::from_rotation_y(sample.heading);
        }
    }
    for (part, mut transform) in &mut rolling {
        let Some(car) = state.runtime.cars.get(part.car_index) else {
            continue;
        };
        let Some(frame) = car.frame.as_ref() else {
            continue;
        };
        let body_rot = frame.body_rotation();
        let root_origin = frame.position - frame.up * REFERENCE_HEIGHT_M;
        if let Some(pivot) = part.root_pivot {
            let Some(bogie) = frame.bogies.get(part.bogie).or_else(|| frame.bogies.last()) else {
                continue;
            };
            let bogie_rot = Quat::from_mat4(&Mat4::from_cols(
                bogie.side.extend(0.0),
                bogie.up.extend(0.0),
                bogie.forward.extend(0.0),
                Vec4::W,
            ));
            // New bogie matrix rotation relative to the body, then remove
            // the bogie matrix's own rest rotation (OpenRails replaces the
            // matrix instead of adding to it). The pivot stays at its rest
            // position in the body frame.
            let delta = body_rot.inverse() * bogie_rot * part.rest_rot.inverse();
            let inv_group = part.group_rot.inverse();
            transform.translation = inv_group * (pivot - delta * pivot);
            transform.rotation = inv_group * (delta * part.base_rot);
            continue;
        }
        let (anchor_pos, anchor_rot) = if let Some(axle_index) = part.axle {
            let Some(axle) = frame.axles.get(axle_index) else {
                continue;
            };
            let rot = Quat::from_rotation_y(axle.heading) * Quat::from_rotation_z(-axle.roll_rad);
            (axle.position, rot)
        } else {
            let Some(bogie) = frame.bogies.get(part.bogie).or_else(|| frame.bogies.last()) else {
                continue;
            };
            let rot = Quat::from_mat4(&Mat4::from_cols(
                bogie.side.extend(0.0),
                bogie.up.extend(0.0),
                bogie.forward.extend(0.0),
                Vec4::W,
            ));
            (bogie.position, rot)
        };
        let desired = anchor_pos + anchor_rot * part.local_offset;
        let inv_group = part.group_rot.inverse();
        transform.translation = inv_group * (body_rot.inverse() * (desired - root_origin));
        transform.rotation = inv_group * (body_rot.inverse() * anchor_rot * part.base_rot);
    }
}

// --- Spawning ---------------------------------------------------------------

#[path = "train_shape.rs"]
mod shape;

pub use shape::spawn_train;
