//! Menu unit tests (included as the `tests` child module of menu.rs).
use super::actions::{apply_activity, cycle_activity, cycle_route, cycle_train};
use super::combo::{ComboField, ComboState, apply_combo_pick};
#[allow(unused_imports)]
use super::*;
use crate::{
    route::{ActivityInfo, RouteCatalog, RouteInfo, RouteSource},
    settings::{Settings, Weather},
    testdata,
    trains::{TrainCatalog, TrainInfo},
};
use std::path::PathBuf;

fn test_routes() -> RouteCatalog {
    RouteCatalog {
        routes: vec![RouteInfo {
            name: "Sample OpenRails Line".to_string(),
            description: "Fixture route.".to_string(),
            source: RouteSource::OpenRails(testdata::fixture_route()),
            activities: vec![ActivityInfo {
                name: "1. Test Run".to_string(),
                description: "Desc".to_string(),
                start_hours: 6.5,
                weather_index: 3,
                consist_name: Some("Test Train".to_string()),
            }],
        }],
    }
}

fn test_trains() -> TrainCatalog {
    let spec = testdata::train_spec();
    TrainCatalog {
        trains: vec![
            TrainInfo {
                name: "Test Train".to_string(),
                description: spec.description.clone(),
                spec: spec.clone(),
            },
            TrainInfo {
                name: "Other Train".to_string(),
                description: "Second synthetic train.".to_string(),
                spec,
            },
        ],
    }
}

#[test]
fn menu_cycles_stay_in_range() {
    let routes = test_routes();
    let trains = test_trains();
    let mut settings = Settings::default();
    cycle_route(&mut settings, &routes, -1);
    assert_eq!(settings.selected_route, routes.routes.len() - 1);
    cycle_route(&mut settings, &routes, 1);
    assert_eq!(settings.selected_route, 0);
    cycle_train(&mut settings, &trains, 1);
    assert_eq!(settings.selected_train, 1 % trains.trains.len());
}

#[test]
fn folder_browser_lists_only_sorted_subfolders_with_parent_first() {
    let dir = std::env::temp_dir().join(format!("lts_browser_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("zeta")).unwrap();
    std::fs::create_dir_all(dir.join("Alpha")).unwrap();
    std::fs::create_dir_all(dir.join(".hidden")).unwrap();
    std::fs::write(dir.join("note.txt"), "x").unwrap();
    std::fs::write(dir.join("route.trk"), "x").unwrap();
    let entries = list_dir(&dir).unwrap();
    assert!(entries[0].is_parent);
    assert_eq!(entries[1].name, "Alpha");
    assert_eq!(entries[2].name, "zeta");
    assert_eq!(entries.len(), 3);
    assert!(
        !entries
            .iter()
            .any(|e| e.name == ".hidden" || e.name == "note.txt")
    );
    // Selecting the folder marks it as a route folder.
    assert!(dir_has_trk(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn folder_browser_moves_selection_and_keeps_it_visible() {
    let mut browser = FolderBrowser::default();
    browser.entries = (0..30)
        .map(|i| BrowseEntry {
            name: format!("dir{i}"),
            path: PathBuf::from(format!("/dir{i}")),
            is_parent: false,
            has_trk: false,
            has_routes: false,
        })
        .collect();
    browser.go_up(); // "/" has no parent: resets selection
    assert_eq!(browser.selected, 0);
    browser.move_selection(20);
    assert_eq!(browser.selected, 20);
    assert!(browser.scroll <= browser.selected);
    assert!(browser.selected < browser.scroll + BROWSER_ROWS);
    browser.move_selection(-100);
    assert_eq!((browser.selected, browser.scroll), (0, 0));
    browser.move_selection(100);
    assert_eq!(browser.selected, 29);
    assert_eq!(browser.scroll, 20);
    browser.move_selection(5);
    assert_eq!(browser.selected, 29);
}

#[test]
fn activity_cycles_between_explore_and_route_activities() {
    let routes = test_routes();
    let trains = test_trains();
    let mut settings = Settings::default();
    cycle_activity(&mut settings, &routes, &trains, 1);
    assert_eq!(settings.selected_activity, 1);
    assert!((settings.time_of_day - 6.5).abs() < 0.01);
    assert_eq!(settings.weather, Weather::Rain);
    assert_eq!(trains.trains[settings.selected_train].name, "Test Train");
    cycle_activity(&mut settings, &routes, &trains, 1);
    assert_eq!(settings.selected_activity, 0);
    settings.selected_activity = 9;
    apply_activity(&mut settings, &routes, &trains);
    assert_eq!(settings.selected_activity, 0);
}

#[test]
fn combo_lists_every_choice_and_picks_a_route() {
    let routes = test_routes();
    let trains = test_trains();
    let mut settings = Settings::default();
    let mut combos = ComboState::default();
    combos.sync(&settings, &routes, &trains);
    assert_eq!(combos.items(ComboField::Route).len(), 1);
    assert_eq!(combos.items(ComboField::Activity).len(), 2);
    assert_eq!(combos.items(ComboField::Train).len(), 2);
    assert!(!combos.items(ComboField::Start).is_empty());
    combos.open(ComboField::Activity, &settings);
    combos.move_selection(1);
    assert!(apply_combo_pick(
        &mut combos,
        1,
        &mut settings,
        &routes,
        &trains
    ));
    assert_eq!(settings.selected_activity, 1);
    assert_eq!(combos.open, None);
}

#[test]
fn empty_content_leaves_empty_route_and_train_lists() {
    let routes = RouteCatalog::default();
    let trains = TrainCatalog::default();
    let settings = Settings::default();
    let mut combos = ComboState::default();
    combos.sync(&settings, &routes, &trains);
    assert!(combos.items(ComboField::Route).is_empty());
    assert!(combos.items(ComboField::Train).is_empty());
    assert_eq!(combos.items(ComboField::Activity).len(), 1);
    assert!(combos.start_label(&settings).is_none());
}

#[test]
fn key_list_uses_the_real_bindings() {
    for needle in [
        "W / Up",
        "A / Left",
        "R .....................",
        "Space",
        "1 .....................",
        "6 .....................",
        "C .....................",
        "B .....................",
        "T .....................",
        "F6",
        "F1",
        "Backspace",
        "F2 or Tab",
        "F9",
        "F5",
    ] {
        assert!(CONTROLS_TEXT.contains(needle), "missing key help: {needle}");
    }
    for gone in ["F10", "F12", "F7 / F8", "F3", "F4"] {
        assert!(!CONTROLS_TEXT.contains(gone), "key help still lists {gone}");
    }
}
