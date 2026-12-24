//! Quiet OpenRails-style driving display.
//!
//! OpenRails draws the in-game HUD as small outlined Arial text in the corner
//! of the view, with no boxes or cards. This display does the same: a short
//! left-aligned column in the top-left corner with speed, throttle, brake,
//! direction, clock, position/direction speed limit, next signal, forces and
//! status. One message line at the bottom carries notices such as "Route
//! ready" and "Cab not found" instead of a pop-up window.

use bevy::prelude::*;

use crate::{
    camera::CameraRig,
    route::TrackPath,
    save::SessionClock,
    settings::Settings,
    signals::SignalState,
    train::{MAX_BRAKE, MAX_THROTTLE, Reverser, TrainState},
    trains::TrainKind,
    ui_theme::{bold_font, text_font},
};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct MessageLineRoot;

#[derive(Component)]
pub struct MessageLineText;

#[derive(Component)]
pub(crate) enum HudField {
    Speed,
    Throttle,
    Brake,
    Direction,
    Time,
    Limit,
    Signal,
    Warning,
    Notice,
    Forces,
    Status,
    Electric,
}

/// The single on-screen message line. New messages replace the old one on the
/// same line; it fades away after a few seconds.
#[derive(Resource, Default, Debug, Clone)]
pub struct MessageLine {
    pub text: String,
    pub remaining: f32,
}

impl MessageLine {
    pub fn show(&mut self, text: impl Into<String>, seconds: f32) {
        self.text = text.into();
        self.remaining = seconds;
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.remaining = 0.0;
    }
}

const HUD_TEXT: Color = Color::srgb(1.0, 1.0, 1.0);
const HUD_DIM: Color = Color::srgb(0.82, 0.82, 0.82);
const HUD_AMBER: Color = Color::srgb(1.0, 0.72, 0.20);
const HUD_RED: Color = Color::srgb(1.0, 0.42, 0.36);

fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(1.0, 1.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.85),
    }
}

fn hud_row(parent: &mut ChildSpawnerCommands, caption: &str, value: &str, field: HudField) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        })
        .with_children(|row_cmd| {
            row_cmd.spawn((
                Text::new(caption),
                text_font(12.0),
                TextColor(HUD_DIM),
                shadow(),
                Node {
                    width: px(86),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            row_cmd.spawn((
                Text::new(value),
                bold_font(13.0),
                TextColor(HUD_TEXT),
                shadow(),
                field,
            ));
        });
}

pub fn setup_hud(mut commands: Commands) {
    // One small text column, top left, no background panel.
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(10),
                flex_direction: FlexDirection::Column,
                row_gap: px(1),
                ..default()
            },
            Visibility::Inherited,
        ))
        .with_children(|hud| {
            hud_row(hud, "SPEED", "0 km/h", HudField::Speed);
            hud_row(hud, "THROTTLE", "0 %", HudField::Throttle);
            hud_row(hud, "BRAKE", "0 %", HudField::Brake);
            hud_row(hud, "DIRECTION", "Forward", HudField::Direction);
            hud_row(hud, "TIME", "00:00:00", HudField::Time);
            hud_row(hud, "LIMIT", "--", HudField::Limit);
            hud_row(hud, "SIGNAL", "None", HudField::Signal);
            hud_row(hud, "FORCES", "trac 0 kN  brk 0 kN", HudField::Forces);
            hud_row(
                hud,
                "STATUS",
                "FWD  |  Grade +0.0%  |  Chase cam",
                HudField::Status,
            );
            // Only shown when there is something to say; no blank captions.
            hud.spawn((
                Text::new(""),
                bold_font(13.0),
                TextColor(HUD_RED),
                shadow(),
                HudField::Warning,
            ));
            hud.spawn((
                Text::new(""),
                bold_font(13.0),
                TextColor(HUD_RED),
                shadow(),
                HudField::Electric,
            ));
            hud.spawn((
                Text::new(""),
                text_font(12.0),
                TextColor(HUD_AMBER),
                shadow(),
                HudField::Notice,
            ));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    state: Res<TrainState>,
    track: Res<TrackPath>,
    camera_rig: Res<CameraRig>,
    settings: Res<Settings>,
    signals: Res<SignalState>,
    _clock: Res<SessionClock>,
    mut fields: Query<(&mut Text, &mut TextColor, &HudField)>,
) {
    let speed_kmh = state.speed_kmh();

    // Speed limit: current limit for the position and travel direction, and
    // the next change ahead in that direction. Reads the route speed posts
    // and track speed data.
    let forward = state.reverser != Reverser::Reverse;
    let current_limit = track.speed_limit_for(state.s_front, state.consist_length, forward);
    let next = track.next_limit_for(state.s_front, state.consist_length, forward);
    let excess = speed_kmh - current_limit;

    let speed_text = format!("{speed_kmh:.0} km/h");
    let throttle_on = state.throttle.clamp(0, MAX_THROTTLE);
    let brake_on = state.brake.clamp(0, MAX_BRAKE);
    let throttle_text = format!("{:.0} %", state.throttle_fraction() * 100.0);
    let brake_text = format!("{:.0} %", state.brake_fraction() * 100.0);
    let direction_text = match state.reverser {
        Reverser::Forward => "Forward",
        Reverser::Neutral => "Neutral",
        Reverser::Reverse => "Reverse",
    }
    .to_string();

    // In-game clock as HH:MM:SS, from the F7/F8 time controls and set time.
    let hours = settings.time_of_day.rem_euclid(24.0);
    let secs = (hours * 3600.0).floor() as u32 % (24 * 3600);
    let time_text = format!(
        "{:02}:{:02}:{:02}",
        secs / 3600,
        (secs / 60) % 60,
        secs % 60
    );

    let limit_text = match next {
        Some((distance, limit, _)) if current_limit > 0.0 => format!(
            "{current_limit:.0} km/h  >  {limit:.0} in {:.0} m",
            distance.max(0.0)
        ),
        _ if current_limit > 0.0 => format!("{current_limit:.0} km/h"),
        _ => "--".to_string(),
    };

    let (signal_text, signal_colour) = match (signals.next_index, signals.next_aspect) {
        (Some(_), Some(aspect)) => (
            format!(
                "{}  {:.0} m",
                aspect.label(),
                signals.next_distance_m.max(0.0)
            ),
            aspect.colour(),
        ),
        _ => ("None".to_string(), HUD_DIM),
    };

    let lead_car = state.runtime.cars.first();
    let slip_or_skid = if state.runtime.any_wheel_slip {
        "WHEEL SLIP"
    } else if state.runtime.any_brake_skid {
        "BRAKE SKID"
    } else {
        ""
    };
    let mut warning_text = if excess > 0.5 {
        format!("OVERSPEED  +{excess:.0} km/h")
    } else {
        String::new()
    };
    if !slip_or_skid.is_empty() {
        if warning_text.is_empty() {
            warning_text = slip_or_skid.to_string();
        } else {
            warning_text = format!("{warning_text}  |  {slip_or_skid}");
        }
    }
    let forces_text = if let Some(car) = lead_car {
        let coupler = car.coupler_force_n / 1000.0;
        format!(
            "trac {:.0} kN  brk {:.0} kN  grav {:.0} kN  res {:.0} kN  curve {:.0} kN  cpl {:.0} kN  cyl {:.0}/{:.0} psi  pipe {:.0} psi  {}",
            car.traction_force_n / 1000.0,
            car.brake_force_n / 1000.0,
            car.gravity_force_n / 1000.0,
            car.resistance_force_n / 1000.0,
            car.curve_force_n / 1000.0,
            coupler,
            state.runtime.air.brake_cylinder_psi(0),
            car.physics.max_cylinder_pressure_psi,
            state.runtime.air.brake_pipe_psi(0),
            state.runtime.weather.name(),
        )
    } else {
        "no vehicle".to_string()
    };
    let sample = track.sample((state.s_front - state.loco_center_offset).max(0.0));
    let grade = sample.grade_percent;
    let at_front_limit = state.s_front >= track.length - 0.05;
    let at_rear_limit = state.s_front <= state.lower_bound() + 0.05;
    let status_text = if at_front_limit && state.throttle > 0 && state.reverser != Reverser::Reverse
    {
        format!(
            "END OF LINE  |  {}  |  {}  |  Grade {:+.1}%",
            state.reverser.label(),
            camera_rig.mode.label(),
            grade
        )
    } else if at_rear_limit && state.throttle > 0 && state.reverser != Reverser::Forward {
        format!(
            "START OF LINE  |  {}  |  {}  |  Grade {:+.1}%",
            state.reverser.label(),
            camera_rig.mode.label(),
            grade
        )
    } else {
        format!(
            "{}  |  Grade {:+.1}%  |  {}",
            state.reverser.label(),
            grade,
            camera_rig.mode.label()
        )
    };

    // Electric trains need a route power supply. Use the OpenRails `.trk`
    // Electrified / MaxLineVoltage data.
    let electric_train = state.train.kind == TrainKind::Electric;
    let electric_text = if electric_train && !track.electrified {
        "ELECTRIC: NO POWER".to_string()
    } else {
        String::new()
    };
    let electric_warning = electric_train && !track.electrified;

    let notice_text = signals.notice.clone();

    let speed_colour = if excess > 5.0 {
        HUD_RED
    } else if excess > 0.5 {
        HUD_AMBER
    } else {
        HUD_TEXT
    };
    let limit_colour = if excess > 5.0 {
        HUD_RED
    } else if excess > 0.5 {
        HUD_AMBER
    } else {
        HUD_TEXT
    };
    let throttle_colour = if throttle_on > 0 { HUD_TEXT } else { HUD_DIM };
    let brake_colour = if brake_on > 0 { HUD_TEXT } else { HUD_DIM };

    for (mut text, mut color, field) in &mut fields {
        match field {
            HudField::Speed => {
                text.0 = speed_text.clone();
                color.0 = speed_colour;
            }
            HudField::Throttle => {
                text.0 = throttle_text.clone();
                color.0 = throttle_colour;
            }
            HudField::Brake => {
                text.0 = brake_text.clone();
                color.0 = brake_colour;
            }
            HudField::Direction => {
                text.0 = direction_text.clone();
                color.0 = HUD_TEXT;
            }
            HudField::Time => {
                text.0 = time_text.clone();
                color.0 = HUD_TEXT;
            }
            HudField::Limit => {
                text.0 = limit_text.clone();
                color.0 = limit_colour;
            }
            HudField::Signal => {
                text.0 = signal_text.clone();
                color.0 = signal_colour;
            }
            HudField::Warning => {
                text.0 = warning_text.clone();
                color.0 = if warning_text.is_empty() {
                    Color::NONE
                } else if excess > 5.0 {
                    HUD_RED
                } else {
                    HUD_AMBER
                };
            }
            HudField::Electric => {
                text.0 = electric_text.clone();
                color.0 = if electric_warning { HUD_RED } else { HUD_AMBER };
            }
            HudField::Notice => {
                text.0 = notice_text.clone();
                color.0 = if notice_text.trim().is_empty() {
                    Color::NONE
                } else {
                    HUD_TEXT
                };
            }
            HudField::Forces => {
                text.0 = forces_text.clone();
                color.0 = if state.runtime.any_wheel_slip || state.runtime.any_brake_skid {
                    HUD_AMBER
                } else {
                    HUD_DIM
                };
            }
            HudField::Status => {
                text.0 = status_text.clone();
                color.0 = HUD_DIM;
            }
        }
    }
}

/// Tick the message line timer and hide the text when empty.
pub fn update_message_line(
    time: Res<Time>,
    paused: Res<crate::settings::Paused>,
    mut message: ResMut<MessageLine>,
    mut lines: Query<(&mut Text, &mut Visibility), With<MessageLineText>>,
) {
    if message.remaining > 0.0 {
        message.remaining -= time.delta_secs();
        if message.remaining <= 0.0 {
            message.clear();
        }
    }
    for (mut text, mut visibility) in &mut lines {
        text.0 = message.text.clone();
        *visibility = if message.text.is_empty() || paused.0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}
