//! Main menu, settings screen, OpenRails folder browser and pause menu.
//! Mouse and keyboard both work. Every screen is laid out to fit a
//! 1280x720 window (the game's logical size): 720, 1080 and 1440 tall
//! displays all show the same layout without cutting anything off.

use bevy::prelude::*;
pub use bevy::ui::BorderColor;
use std::path::{Path, PathBuf};

use crate::{
    route::RouteCatalog, save::SaveSlotState, settings::Settings, trains::TrainCatalog, ui_theme::*,
};

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuScreen {
    #[default]
    Main,
    Settings,
    /// Filesystem folder browser for the OpenRails content folder.
    Browser,
    /// Key Commands page.
    Help,
}

#[derive(Resource, Default, Debug)]
pub struct MenuDirty(pub bool);

/// Result text of the last OpenRails folder scan.
#[derive(Resource, Default, Debug)]
pub struct OpenRailsScan(pub String);

/// Kept so older resource registration stays valid; folder paths are now
/// picked with the folder browser (`FolderBrowser`), not typed in.
#[derive(Resource, Default, Debug)]
pub struct FolderEdit {
    pub active: bool,
    pub text: String,
}

/// One row in the folder browser list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowseEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_parent: bool,
    /// The folder directly holds a `.trk` route file.
    pub has_trk: bool,
    /// The folder holds a `Routes` / `ROUTES` sub-folder.
    pub has_routes: bool,
}

/// Folder browser state. Kept in a resource so it survives menu rebuilds.
#[derive(Resource, Debug)]
pub struct FolderBrowser {
    pub dir: PathBuf,
    pub entries: Vec<BrowseEntry>,
    pub selected: usize,
    pub scroll: usize,
    pub error: String,
    pub message: String,
}

impl Default for FolderBrowser {
    fn default() -> Self {
        Self {
            dir: PathBuf::from("/"),
            entries: Vec::new(),
            selected: 0,
            scroll: 0,
            error: String::new(),
            message: String::new(),
        }
    }
}

/// Pause menu Key Commands page state.
#[derive(Resource, Default, Debug)]
pub struct ReportPage {
    /// Key Commands page shown from the pause menu.
    pub help_open: bool,
}

const LIST_ROWS: usize = 5;
const BROWSER_ROWS: usize = 10;

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct PauseRoot;

#[derive(Component)]
pub struct MenuCamera;

#[derive(Debug, Clone, Copy)]
enum MenuAction {
    CycleRoute(i32),
    SelectRoute(usize),
    OpenCombo(combo::ComboField),
    PickCombo(usize),
    CloseCombo,
    DismissCombo,
    CycleTrain(i32),
    SelectTrain(usize),
    CycleActivity(i32),
    CycleStart(i32),
    ToggleDirection,
    Screen(MenuScreen),
    Volume(f32),
    BrowseFolder,
    ReloadFolder,
    BrowserUp,
    BrowserEnter(usize),
    BrowserSelect,
    BrowserPage(i32),
    BrowserCancel,
    SaveFolder,
    CancelFolder,
    Start,
    ResumeSaved,
    SaveSession,
    Resume,
    Restart,
    BackToMenu,
    Quit,
    ToggleHelp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ButtonStyle {
    Button,
    Primary,
    Field,
    Row,
    /// Invisible full-screen click catcher under an open drop-down.
    Backdrop,
}

#[derive(Component)]
pub struct MenuButton {
    action: MenuAction,
    style: ButtonStyle,
    selected: bool,
}

/// Button drawn in the black OpenRails pause window style.
#[derive(Component)]
pub struct PauseButton;

#[derive(Component, Clone, Copy)]
pub enum MenuLabel {
    RouteName,
    RouteDesc,
    TrainName,
    TrainDesc,
    ActivityName,
    DetailsRouteTitle,
    DetailsRouteDesc,
    DetailsActivityTitle,
    DetailsActivityDesc,
    DetailsTrainTitle,
    DetailsTrainDesc,
    DetailsTrainSpecs,
    DetailsPath,
    DetailsContent,
    StartPoint,
    Direction,
    Volume,
    OpenRails,
    FolderInput,
    ResumeInfo,
    SaveNoticeLabel,
    BrowserPath,
    BrowserMessage,
}

// Colours come from the OpenRails reference: Windows Forms grey/white on the
// start screen and Options, and OpenRails' own outlined text in the cab.
// (BG, PANEL, ... are imported from `ui_theme`.)

/// The real key bindings, used by the Help page and the Options screen.
pub const CONTROLS_TEXT: &str = "\
DRIVING
  W / Up ................ Throttle up
  S / Down .............. Throttle down
  D / Right ............. Brake apply
  A / Left .............. Brake release
  R ..................... Reverser
  Space ................. Horn (train SMS sound)
  H ..................... Bell (train SMS sound)
  O ..................... Mute sound
  - / = ................. Sound volume down / up
  F6 .................... Save session
  F9 .................... Load saved session

VIEWS
  1 ..................... Cab
  2 ..................... Chase
  3 ..................... Side
  4 ..................... Overhead
  5 ..................... Trackside
  6 ..................... Free
  C ..................... Switch cab / chase
  B ..................... Snap chase camera behind train
  T ..................... Next trackside spot
  Right mouse ........... Look / orbit
  Mouse wheel ........... Zoom / move free camera
  Free camera:
    I / K ............... Move along the line
    J / L ............... Strafe left / right
    Q / E ............... Lower / raise
    Shift ............... Move faster
    N ................... Next station
    M ................... Next speed limit sign

PAUSE MENU
  Esc ................... Pause / continue playing
  Enter ................. Continue playing
  F6 .................... Save your game
  F9 .................... Load saved session
  F1 .................... Key Commands
  Backspace ............. Restart

MAIN MENU
  Left / Right .......... Route
  Up / Down ............. Locomotive / consist
  M ..................... Activity
  [ / ] ................. Start point
  V ..................... Direction
  Enter ................. Start
  F9 .................... Resume/ Replay...
  F2 or Tab ............. Options
  F1 .................... Key Commands
  Esc ................... Quit

OPTIONS
  B ..................... Browse content folder
  - / = ................. Sound volume
  F5 .................... Reload content folder
  Esc or Backspace ...... Back

CONTENT BROWSER
  Up / Down ............. Pick folder
  PageUp / PageDown ..... Page
  Enter ................. Open folder
  Space ................. Use this folder
  Backspace ............. Up one folder
  Esc ................... Cancel";

/// Split the key list into two columns for the Help page: driving/views on
/// the left, pause/menu/options/browser on the right.
pub fn key_column_texts() -> (String, String) {
    let mut left = String::new();
    let mut right = String::new();
    let mut in_right = false;
    for line in CONTROLS_TEXT.lines() {
        if line.starts_with("PAUSE MENU") {
            in_right = true;
        }
        if in_right {
            right.push_str(line);
            right.push('\n');
        } else {
            left.push_str(line);
            left.push('\n');
        }
    }
    (left, right)
}

// --- Lifecycle --------------------------------------------------------------

pub fn enter_menu(
    mut commands: Commands,
    mut settings: ResMut<Settings>,
    routes: Res<RouteCatalog>,
    trains: Res<TrainCatalog>,
    mut screen: ResMut<MenuScreen>,
    mut dirty: ResMut<MenuDirty>,
    mut slot: ResMut<SaveSlotState>,
    mut report: ResMut<ReportPage>,
) {
    commands.init_resource::<combo::ComboState>();
    slot.refresh();
    report.help_open = false;
    settings.sanitize();
    if !routes.routes.is_empty() {
        settings.selected_route %= routes.routes.len();
    }
    if !trains.trains.is_empty() {
        settings.selected_train %= trains.trains.len();
    }
    let activity_count = routes
        .routes
        .get(settings.selected_route)
        .map(|route| route.activities.len())
        .unwrap_or(0);
    if settings.selected_activity > activity_count {
        settings.selected_activity = 0;
    }
    *screen = MenuScreen::Main;
    dirty.0 = true;
    commands.spawn((MenuCamera, Camera2d));
}

pub fn exit_menu(
    mut commands: Commands,
    roots: Query<Entity, Or<(With<MenuRoot>, With<MenuCamera>)>>,
    mut dirty: ResMut<MenuDirty>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    dirty.0 = false;
}

// --- Folder browser helpers -------------------------------------------------

fn default_start_dir() -> PathBuf {
    std::env::var("HOME")
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| PathBuf::from("/"))
}

fn dir_has_trk(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("trk"))
        {
            return true;
        }
    }
    false
}

fn dir_has_routes(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir()
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("routes"))
        {
            return true;
        }
    }
    false
}

fn parent_entry(dir: &Path) -> Option<BrowseEntry> {
    let parent = dir.parent()?;
    Some(BrowseEntry {
        name: ".. (up one folder)".to_string(),
        path: parent.to_path_buf(),
        is_parent: true,
        has_trk: false,
        has_routes: false,
    })
}

/// List the sub-folders of `dir`: parent link first, then folders sorted by
/// name (hidden folders skipped). Files are not listed. Unreadable folders
/// give an error line.
fn list_dir(dir: &Path) -> Result<Vec<BrowseEntry>, String> {
    let mut entries = Vec::new();
    if let Some(parent) = parent_entry(dir) {
        entries.push(parent);
    }
    let read = std::fs::read_dir(dir).map_err(|e| format!("Cannot read {}: {e}", dir.display()))?;
    let mut dirs: Vec<(String, PathBuf)> = Vec::new();
    for entry in read.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        dirs.push((name, path));
    }
    dirs.sort_by(|a, b| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()));
    dirs.truncate(500);
    for (name, path) in dirs {
        entries.push(BrowseEntry {
            has_trk: dir_has_trk(&path),
            has_routes: dir_has_routes(&path),
            name,
            path,
            is_parent: false,
        });
    }
    Ok(entries)
}

impl FolderBrowser {
    /// Open the browser at the saved folder (or its nearest existing parent),
    /// else the home folder, else `/`.
    pub fn open(&mut self, saved: &str) {
        self.message.clear();
        self.error.clear();
        let candidate = saved.trim();
        let mut dir = if candidate.is_empty() {
            default_start_dir()
        } else {
            PathBuf::from(candidate)
        };
        if dir.is_file() {
            if let Some(parent) = dir.parent() {
                dir = parent.to_path_buf();
            }
        }
        let mut probe = dir.clone();
        loop {
            if probe.is_dir() {
                dir = probe;
                break;
            }
            match probe.parent() {
                Some(parent) => probe = parent.to_path_buf(),
                None => {
                    dir = default_start_dir();
                    break;
                }
            }
        }
        self.enter(dir);
    }

    pub fn enter(&mut self, dir: PathBuf) {
        self.dir = dir;
        self.selected = 0;
        self.scroll = 0;
        match list_dir(&self.dir) {
            Ok(entries) => {
                self.entries = entries;
                self.error.clear();
            }
            Err(error) => {
                self.error = error;
                self.entries = parent_entry(&self.dir).into_iter().collect();
            }
        }
    }

    pub fn go_up(&mut self) {
        if let Some(parent) = self.dir.parent() {
            self.enter(parent.to_path_buf());
        } else {
            self.selected = 0;
            self.scroll = 0;
        }
    }

    pub fn move_selection(&mut self, delta: i32) {
        if self.entries.is_empty() {
            self.selected = 0;
            self.scroll = 0;
            return;
        }
        let max = self.entries.len() as i64 - 1;
        let next = self.selected as i64 + delta as i64;
        self.selected = next.clamp(0, max) as usize;
        self.keep_visible(BROWSER_ROWS);
    }

    fn keep_visible(&mut self, visible: usize) {
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if self.selected >= self.scroll + visible {
            self.scroll = self.selected + 1 - visible;
        }
        let max_scroll = self.entries.len().saturating_sub(visible);
        if self.scroll > max_scroll {
            self.scroll = max_scroll;
        }
    }
}

/// First row shown for a list of `len` items keeping `selected` in a window
/// of `visible` rows.
pub fn list_window_start(selected: usize, len: usize, visible: usize) -> usize {
    if len <= visible || visible == 0 {
        return 0;
    }
    selected.saturating_sub(visible / 2).min(len - visible)
}

// --- Building the UI --------------------------------------------------------

pub fn refresh_menu(
    mut commands: Commands,
    mut dirty: ResMut<MenuDirty>,
    screen: Res<MenuScreen>,
    settings: Res<Settings>,
    routes: Res<RouteCatalog>,
    trains: Res<TrainCatalog>,
    browser: Res<FolderBrowser>,
    mut combos: ResMut<combo::ComboState>,
    roots: Query<Entity, With<MenuRoot>>,
) {
    if !dirty.0 {
        return;
    }
    combos.sync(&settings, &routes, &trains);
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(8),
                padding: UiRect::all(px(8)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .with_children(|root| match *screen {
            MenuScreen::Main => build_main(root, &settings, &routes, &trains, &combos),
            MenuScreen::Settings => build_settings(root),
            MenuScreen::Browser => build_browser(root, &browser),
            MenuScreen::Help => build_help(root),
        });
    // The rebuilt tree stays on screen until something marks it dirty again.
    dirty.0 = false;
}

impl MenuDirty {
    fn changed(&mut self) {
        self.0 = true;
    }
}

// --- Submodules -------------------------------------------------------------

#[path = "menu_actions.rs"]
pub(crate) mod actions;
#[path = "menu_combo.rs"]
pub(crate) mod combo;
#[path = "menu_pause.rs"]
mod pause;
#[path = "menu_settings_ui.rs"]
mod settings_ui;
#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
#[path = "menu_ui.rs"]
mod ui;

use self::settings_ui::{build_browser, build_help, build_settings};
use self::ui::build_main;

#[allow(unused_imports)]
pub use actions::{
    SessionRefs, labels_visible, menu_keyboard, on_menu_activate, update_button_colors,
    update_menu_labels,
};
pub use combo::ComboState;
pub use pause::{
    driving_keys, pause_keys, sync_pause_ui, toggle_pause, update_pause_button_colors,
};
