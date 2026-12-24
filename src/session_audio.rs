//! Session audio setup for the community build.
//!
//! The community build plays only sounds from the loaded OpenRails content.
//! It has no built-in audio bank, so the session needs only the OpenRails SMS
//! resource that `sound_engine::update_sms_audio` reads every frame.

use bevy::{audio::AudioSource, prelude::*};

use crate::{
    route::TrackPath, settings::Settings, sound_engine, train::TrainState, world::RouteFolder,
};

/// Build the session's OpenRails SMS audio and register it for playback.
pub fn setup_sms_session(
    mut commands: Commands,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    state: Res<TrainState>,
    track: Res<TrackPath>,
    folder: Res<RouteFolder>,
    settings: Res<Settings>,
) {
    let sms_audio = sound_engine::setup_sms_audio(
        &mut commands,
        &mut audio_sources,
        &state,
        &track,
        folder.0.as_deref(),
        &settings,
    );
    commands.insert_resource(sms_audio);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::CameraRig;
    use crate::settings::Paused;
    use crate::testdata;

    #[test]
    fn session_setup_registers_sms_audio_before_update() {
        let track = testdata::track();
        let state = TrainState::new(track.length, testdata::train_spec());
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<Assets<AudioSource>>();
        app.insert_resource(track);
        app.insert_resource(state);
        app.insert_resource(RouteFolder(Some(testdata::fixture_route())));
        app.insert_resource(Settings::default());
        app.insert_resource(Paused::default());
        app.insert_resource(CameraRig::default());
        app.insert_resource(ButtonInput::<KeyCode>::default());
        // Same order as the community session: setup inserts the resource,
        // then the playing update system validates its ResMut<SmsAudio>.
        app.add_systems(
            Update,
            (setup_sms_session, sound_engine::update_sms_audio).chain(),
        );
        app.update();
        assert!(app.world().contains_resource::<sound_engine::SmsAudio>());
    }
}
