# linux-trainsim (community edition)

A free, open-source, OpenRails-compatible train simulator for Linux, written
in Rust with Bevy 0.20.1 and Vulkan. It is only the code that reads
OpenRails / MSTS content and runs it the way OpenRails does. It ships no
routes, trains, sounds, fonts or other content of its own. Pick the folder
that holds your OpenRails content, pick a route, activity, locomotive and
consist, and drive. There is no account, no network and no server.

This repository is the community edition. It is licensed under the GNU
General Public License v3 (see [LICENSE](LICENSE)).

## Features

- **OpenRails / MSTS content only.** Real `ROUTES` / `TRAINS` folder layouts
  load: `.trk`, `.tdb`, `tsection.dat`, `.w` world files, text and binary
  SIMISA `.s` shapes, `.sd`, `.ace` / `.dds` / `.png` textures, `.eng` /
  `.wag` trains, `.con` consists, `.act` activities and `.sms` / `.wav`
  sounds.
- **Slim launcher.** Point at an OpenRails content folder, pick route,
  activity, locomotive and consist, start or quit. Settings hold only sound
  volume and the content folder. If no routes are found, the main screen says
  `No routes found. Point the folder at your OpenRails content.`
- **Sound from content only.** Sound plays only from `.sms` lists and `.wav`
  files in the route and train folders the player loads. A missing sound is
  silent.
- **Signals and speed limits.** Block signals with aspects, and speed limits
  from the route. Overspeed only warns; nothing stops the train.
- **Weather and time from the route.** Activities set the start time and
  weather. Clear / overcast with rain / fog / snow comes from the activity
  weather table; the route `.env` sets the sky when present.
- **Save and resume.** Pause menu **Save your game** (`F6`), main menu
  **Resume / Replay...** (`F9`). Format version 1; bad saves are refused with
  a reason.
- **Cameras.** `1`..`6`: cab (OpenRails CVF cab view when the train has one),
  chase, side, overhead, trackside, free.
- **Log window.** What loaded and what failed is printed to the terminal.

## Build and run on Linux

Tested on CachyOS (Arch-based) with a Radeon RX 7600. The game is Linux-only
and needs a working Vulkan driver.

### CachyOS / Arch

```sh
sudo pacman -S --needed base-devel clang pkgconf rustup \
    libxkbcommon wayland libx11 libxcursor libxi libxrandr libxinerama \
    alsa-lib vulkan-radeon
rustup default stable
git clone https://github.com/hop272/linux-trainsim-community.git
cd linux-trainsim-community
cargo run --release
```

On other AMD cards use `vulkan-radeon`; on Intel use `vulkan-intel`; on
NVIDIA use `vulkan-nvidia`.

**Sound needs `alsa-lib`.** Install it with `sudo pacman -S alsa-lib`. Without
it, Bevy audio cannot open a sound device and the game runs silently.
PipeWire or PulseAudio with ALSA support also works, because Bevy audio uses
the ALSA interface.

### Ubuntu / Debian

```sh
sudo apt install build-essential pkg-config libasound2-dev \
    libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxi-dev \
    libxrandr-dev libxinerama-dev libvulkan-dev libvulkan1 \
    mesa-vulkan-drivers
rustup default stable
git clone https://github.com/hop272/linux-trainsim-community.git
cd linux-trainsim-community
cargo run --release
```

### Checks

```sh
cargo fmt --all --check
cargo test --release --offline
cargo build --release --offline
```

The tests use synthetic data and one small OpenRails-format test fixture
under `tests/fixtures` (`SampleLine` route and `Trains/Sample` trainset,
written for this project, CC0). It is for tests only and is never loaded by
the game. In a container without root and system libraries, run the checks
through the helper script, which fetches the needed Ubuntu libraries into a
temporary folder:

```sh
tools/proof_display.sh cargo test --release --offline
```

## How to use OpenRails content

1. Start the game. Go to **Settings** (`F2`), then click **Browse...** in the
   OpenRails content folder row (or press `B`).
2. The folder browser opens at the saved folder, or at your home folder if
   none is saved. Click a folder to open it, `.. (up one folder)` or
   **Up one level** to go up, or press `Enter` on a folder.
3. Point the browser at the folder that holds `ROUTES` and `TRAINS` (for
   example the OpenRails content root), or at one route folder that holds a
   `.trk` file. A folder with a `.trk` inside is marked
   `[route found here]`; one with a `ROUTES` sub-folder is marked
   `[Routes folder]`.
4. Click **Use this folder** (or press `Space`). The line at the top shows
   what was found, for example `Found 2 route(s) and 1 train(s) in ...`, or
   an error line such as `No .trk route file found ...`.
5. Click **Cancel** or press `Esc` to go back to Settings. The folder is
   saved in `settings.ron` and is loaded again at the next start (`F5`
   reloads it).
6. Go back to the main menu. The route list shows every route found in the
   folder, by its real route name. Click a route to select it, then click an
   activity (or **Explore Route**), a locomotive and a consist. Trains from
   the folder are marked `(OpenRails)`.
7. Press **Start** (or `Enter`).
8. While driving, press `Esc` to pause, save, load, read the key commands or
   restart. The log window shows what loaded and what failed.

No MSTS or OpenRails content is shipped with the game. The loader only reads
files the user already has on their own computer.

### What is read from OpenRails / MSTS content

- `ROUTES` / `TRAINS` layouts. `.trk` files are found at any depth under the
  picked folder (up to eight folder levels, hidden folders skipped), so
  `ROUTES/<Route>/<Route>.trk` and `ROUTES/<Route>/Sub/<Route>.trk` both
  work. Route names come from the `.trk` `Name` block.
- `.trk`, `.tdb`, `tsection.dat` and `.w`: UTF-16LE/BE, UTF-8, and
  `SIMISA@F` compressed text. `tsection.dat` is read from
  `OpenRails/tsection.dat`, the route folder, `GLOBAL/tsection.dat` next to
  the routes folder, and local `*tsection*.dat` files.
- `.w` world files: `Static` scenery objects are drawn from their `.s`
  shapes with their position, facing and scale when the shape can be read
  (first 110 objects near the line, within 150 m to the side and 420 m
  along). `TrackObj` and `RoadObj` stay counted in the log.
- `.s` shapes: text shapes and binary SIMISA shapes (`SIMISA@@` with a
  binary sub-header, or `SIMISA@F` compressed). Binary shapes read points,
  UV points, normals, matrices and the matrix hierarchy, images, textures,
  primitive states, vertex states, the first distance level, sub-objects,
  vertices and `indexed_trilist` primitives. Each texture uses its own mesh
  and material.
- `.sd` descriptor files are scanned for shape names; the shape itself is
  looked up by file name recursively under the route folder, `Shapes`
  folders, `GLOBAL/Shapes`, and (for trains) the train folder and the route
  folder.
- `.ace` textures: `SIMISA@F` compressed, `SIMISA@@` uncompressed, or raw
  body; channel table; `RawData` DXT1, DXT3, DXT5, BGR565, BGRA5551 and
  BGRA4444 (full-size mip); and structured channel data (1-bit or 8-bit
  Red / Green / Blue / Alpha / Mask channels). Missing or unreadable
  textures draw as a visible magenta and grey checker pattern and add a line
  to the log. `.dds` (DXT1/3/5 or 32-bit) and `.png` (8/16-bit,
  non-interlaced) are read too. `.ppm` is only used in a folder with a
  `CC0.txt` marker (the test fixture uses this).
- `.eng` / `.wag`: mass, power, tractive effort, maximum speed, brake force,
  `WagonShape` (or `Shape`) and `Size ( width height length )`. Each vehicle
  with a shape draws the shape's own meshes and textures, fitted to the
  vehicle length. When a shape is missing or has no triangles, a plain
  untextured box is drawn and the log gives the reason.
- `.con` consists and `.act` activities: consist vehicles, start time,
  weather and the activity list per route.
- Sounds: `.sms` sound lists, `.wav` files in the train and route folders.
  The horn (`Space`) and bell (`H`) play the train's own SMS horn and bell
  sounds when the content has them.
- Cab views: OpenRails CVF cab views when the train has one. Without a CVF
  cab the game uses the chase view and says so.

### Sound check on a desktop

1. Install `alsa-lib` (`sudo pacman -S alsa-lib` on CachyOS).
2. In Settings, set **Sound volume** above 0 (default is 80%).
3. Start a session with OpenRails content that has `.sms` and `.wav` sound
   files. You hear only the sounds those files define.
4. Toggle mute with `O`; change volume with `-` and `=`.
5. If you hear nothing, check the log window for the sound lines. A missing
   sound stays silent.

## Controls

The game shows this list on the Key Commands page (`F1`).

### Driving

| Key | Action |
| --- | --- |
| `W` / `Up` | Throttle up |
| `S` / `Down` | Throttle down |
| `D` / `Right` | Brake apply |
| `A` / `Left` | Brake release |
| `R` | Reverser |
| `Space` | Horn (train SMS sound) |
| `H` | Bell (train SMS sound) |
| `O` | Mute sound |
| `-` / `=` | Sound volume down / up |
| `F6` | Save session |
| `F9` | Load saved session |

### Views

| Key | Action |
| --- | --- |
| `1` | Cab |
| `2` | Chase |
| `3` | Side |
| `4` | Overhead |
| `5` | Trackside |
| `6` | Free |
| `C` | Switch cab / chase |
| `B` | Snap chase camera behind train |
| `T` | Next trackside spot |
| Right mouse | Look / orbit |
| Mouse wheel | Zoom / move free camera |

Free camera: `I` / `K` move along the line, `J` / `L` strafe, `Q` / `E`
lower / raise, `Shift` move faster, `N` next station, `M` next speed limit
sign.

### Menus

| Key | Action |
| --- | --- |
| `F2` or `Tab` | Settings (main menu) |
| `F5` | Reload the OpenRails content folder |
| `Esc` | Pause / continue playing |
| `Enter` | Continue playing (paused) |
| `F1` | Key Commands |
| `Backspace` | Restart (paused) |

### Content browser

| Key | Action |
| --- | --- |
| Up / Down | Pick folder |
| `PageUp` / `PageDown` | Page |
| `Enter` | Open folder |
| `Space` | Use this folder |
| `Backspace` | Up one folder |
| `Esc` | Cancel |

## Project status: a starting base

This repository is an early base for contributors, not a finished simulator.
The code is written to load and run OpenRails content. The unit tests cover
the loaders, physics and helpers with synthetic data and the small test
fixture; they do not prove that every screen or every real route works.

What works today:

- Loading OpenRails route folders (`ROUTES`, `TRAINS`, `.trk`, `.tdb`,
  `tsection.dat`, `.w`, `.s`, `.ace` and other textures, `.eng`, `.wag`,
  `.con`, `.act`, `.sms` and `.wav`) from a folder the player picks.
- Directory-based driving: physics from `.eng` / `.wag` values, block
  signals, route speed limits, save and resume, and the listed cameras,
  including CVF cab views when the train has one.
- The slim launcher and the empty-content message.

What is rough today (good places to start):

- **Terrain:** the binary OpenRails `.t` terrain reader is not written.
  Heightfield terrain comes only from `terrain.ron` in the route folder, or
  the ground is a flat plane. Real routes such as BNSF therefore draw over
  flat ground.
- **Train shapes:** a vehicle whose `.s` shape is missing or unreadable is
  drawn as a plain untextured box. Shape and texture coverage has gaps (see
  Known limits).
- **Sound:** sound comes only from the route and train `.sms` / `.wav` files.
  There is no fallback sound, so missing sound is silent. Sound output has
  not been checked on every desktop.
- **Launcher:** only content folder, route, activity, locomotive, consist,
  start, quit and sound volume. There are no weather, time or graphics
  controls.
- **Real content:** real content such as BNSF can load and run, with rough
  edges. It is not verified for every route, activity or train.
- **Checks:** the automated tests do not start the game window. Check new
  work in the running game as well as with the tests.

## Known limits

- `.s` shapes: lod level 0 only, `indexed_trilist` primitives only, no
  animations, no skinning, no interlaced PNG, no ACE formats outside the
  list above. Text `.s` files with `matrix` blocks are not transformed.
- `.w` files must be text (UTF-16 or `SIMISA@F` compressed text); binary
  world files are not read. Scenery is kept only near the loaded track line
  (about 150 m to the side, 420 m along) and is capped at 110 objects. Roads
  and track shapes from `.w` files stay counted only.
- Terrain: Open Rails binary `.t` terrain files are not read. Heightfield
  terrain comes from `terrain.ron` in the route folder; without it the ground
  is a plain plane. Real routes therefore draw their own shapes over a flat
  ground.
- Textures that are missing or unreadable show the checker pattern, not a
  plain colour. A shape whose texture is a different file type (for example
  `.bmp` or `.tga`) needs conversion to `.png` or `.dds`.
- `.con` consists: the locomotive and a limited number of wagons from the
  consist are used. All OpenRails trains use one fixed internal physics model
  built from the `.eng` / `.wag` values.
- Signal logic is simple block logic; there is no interlocking. Signals
  never stop the train.
- Weather is taken from the activity (Clear, Overcast with rain, Fog, Snow);
  there is no manual weather or time control.
- Audio needs a working ALSA / PipeWire device. Without one the game runs
  silently (`No audio device found` in the log).

## Credits

See [CREDITS.md](CREDITS.md) and [THIRD_PARTY.md](THIRD_PARTY.md). The
repository ships no game content: no routes, trains, sounds, fonts or
textures, apart from one interface shader. No copyrighted MSTS/OpenRails
content is included.

## Licence

linux-trainsim (community edition) is free software: you can redistribute it
and/or modify it under the terms of the GNU General Public License as
published by the Free Software Foundation, version 3 of the License.

This program is distributed in the hope that it will be useful, but WITHOUT
ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with
this program. If not, see <https://www.gnu.org/licenses/>. The full text is
in [LICENSE](LICENSE).

Third-party parts keep their own licences; see [CREDITS.md](CREDITS.md) and
[THIRD_PARTY.md](THIRD_PARTY.md). See [CONTRIBUTING.md](CONTRIBUTING.md) for
how to contribute and the contributor licence agreement.
