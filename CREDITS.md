# Credits and licences

linux-trainsim (community edition) is free software: you can redistribute it
and/or modify it under the terms of the GNU General Public License as
published by the Free Software Foundation, version 3 of the License. See
[LICENSE](LICENSE) and [THIRD_PARTY.md](THIRD_PARTY.md).

Copyright (c) 2026 Struan Mountford and contributors.

The project owner licenses this code under GPLv3 in this repository. The
project owner also keeps the right to use the project owner's code in other
builds under other terms (dual licensing). See [CONTRIBUTING.md](CONTRIBUTING.md).

Some third-party parts keep their own licences. They are listed below.

## Code and libraries

| Project | Licence | Use |
| --- | --- | --- |
| [Bevy](https://bevyengine.org) 0.20.1 (`bevy`, `bevy_ui`) | MIT OR Apache-2.0 | Engine: rendering, UI, audio, input, windowing |
| [ron](https://github.com/ron-rs/ron) 0.12.3 | MIT OR Apache-2.0 | Route and save data files |
| [serde](https://serde.rs) 1.0.230 | MIT OR Apache-2.0 | Data file decoding |
| [image](https://github.com/image-rs/image) 0.25.10 | MIT OR Apache-2.0 | Texture decoding |
| Rust standard library and the crates Bevy pulls in | MIT OR Apache-2.0 (see each crate) | Build and run time |
| Fira Mono (subset), the default font inside the `bevy_text` crate | SIL Open Font License 1.1 | Interface text; the file is not in this repository |

The repository does not include `Cargo.lock`. The versions above come from
`Cargo.toml`. Each crate that Bevy pulls in has its own licence file. Most use
MIT OR Apache-2.0; some use other licences such as BSD or Zlib. Check each
crate before a release.

The game links against system libraries (Vulkan loader, X11, Wayland, ALSA,
libxkbcommon). These are not bundled with this repository.

## Shaders

- `assets/shaders/terrain_overlay.wesl`: written for this project in WGSL.
  It uses the OpenRails terrain idea (base terrain colour multiplied by a
  detail overlay). No OpenRails shader code is copied.

## Game content

This repository ships no routes, trains, sounds, fonts, textures or other
game content. The interface uses the font that Bevy draws by default.

The only content-like files are in `tests/fixtures`: the `SampleLine` route
and the `Sample` trainset, written for this project and placed in the public
domain under CC0 1.0. They follow the *format* of MSTS/OpenRails text files
and exist only for the unit tests. No MSTS or OpenRails files, shapes, routes
or trains are redistributed. The file `tests/fixtures/SampleLine/textures/CC0.txt`
is a marker that the loader checks; it states the CC0 1.0 dedication for the
two self-made `.ppm` fixture textures. The fixture texts and textures are our
own work.

## OpenRails and MSTS

OpenRails and MSTS content is not shipped with the game. No MSTS or OpenRails
routes, trains, sounds, shapes, textures or other content is included or
downloaded. The loader only reads files the user already has on their own
computer.

Our code follows OpenRails behaviour and formulas. No OpenRails GPL code is
copied or linked into this game, and the game is not derived from OpenRails
source. The OpenRails source (`github.com/openrails/openrails`, GPL-3.0) was
read as a format and behaviour reference, for example `SBR.cs`, `TokenID.cs`,
`STFReader.cs`, `ShapeFile.cs`, `AceFile.cs`, `WorldFile.cs`, `EngineFile.cs`,
`WagonFile.cs` and `MSTSWagon.cs`.

Microsoft Train Simulator, OpenRails and railway company names and logos are
the property of their owners.
