//! Synthetic data shared by the unit tests. No game content is shipped for
//! tests except the small OpenRails-format fixture under `tests/fixtures`.

use crate::route::{SpeedLimit, Station, TrackPath};
use crate::trains::{TrainKind, TrainSpec, VehicleKind, VehiclePhysicsSpec, VehicleSpec};

/// Synthetic 4.5 km track with a left curve, a right curve, speed limits and
/// three stations.
pub fn track() -> TrackPath {
    TrackPath::from_parts_profile(
        "Test Line".to_string(),
        "synthetic".to_string(),
        vec![
            ("Depot Straight".to_string(), 420.0, 0.0, 0.0),
            ("Bank Curve".to_string(), 760.0, 1.0 / 520.0, 1.0),
            ("Right Curve".to_string(), 820.0, -1.0 / 600.0, -0.4),
            ("Terminus Approach".to_string(), 2500.0, 0.0, -0.5),
        ],
        100.0,
        vec![
            SpeedLimit {
                at_m: 0.0,
                limit_kmh: 40.0,
                label: "station".to_string(),
                direction: 0,
                resume: false,
            },
            SpeedLimit {
                at_m: 260.0,
                limit_kmh: 100.0,
                label: "line".to_string(),
                direction: 0,
                resume: false,
            },
            SpeedLimit {
                at_m: 1600.0,
                limit_kmh: 60.0,
                label: "curve".to_string(),
                direction: 0,
                resume: false,
            },
            SpeedLimit {
                at_m: 3000.0,
                limit_kmh: 110.0,
                label: "line".to_string(),
                direction: 0,
                resume: false,
            },
        ],
        vec![
            Station {
                name: "First Halt".to_string(),
                at_m: 95.0,
            },
            Station {
                name: "Second Halt".to_string(),
                at_m: 2520.0,
            },
            Station {
                name: "Terminus".to_string(),
                at_m: 4420.0,
            },
        ],
    )
    .unwrap()
}

fn vehicle(kind: VehicleKind, length_m: f32, label: &str) -> VehicleSpec {
    VehicleSpec {
        kind,
        length_m,
        label: label.to_string(),
        shape: None,
        shape_folder: None,
        physics: VehiclePhysicsSpec::default(),
        sound_sms: Vec::new(),
        cab: None,
    }
}

/// Synthetic train: one locomotive and one coach.
pub fn train_spec() -> TrainSpec {
    TrainSpec {
        name: "Test Train".to_string(),
        number: "1001".to_string(),
        description: "Synthetic test train.".to_string(),
        kind: TrainKind::DieselLoco,
        mass_kg: 120_000.0,
        power_kw: 2000.0,
        max_tractive_kn: 250.0,
        max_brake_kn: 180.0,
        max_speed_kmh: 160.0,
        vehicles: vec![
            vehicle(VehicleKind::Loco, 18.0, "Loco"),
            vehicle(VehicleKind::Coach, 20.0, "Coach"),
        ],
    }
}

/// Path of the small OpenRails-format test fixture route.
pub fn fixture_route() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/SampleLine")
}

/// Path of the small OpenRails-format test fixture trainset.
pub fn fixture_trains() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/Trains/Sample")
}
