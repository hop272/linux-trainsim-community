# Third-party notices

linux-trainsim (community edition) is free software under the GNU General
Public License v3. See [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md).

Some parts come from third parties and keep their own licences.

## Bevy and the Rust crates

- Bevy 0.20.1 (`bevy`, `bevy_ui`): MIT OR Apache-2.0.
- ron 0.12.3, serde 1.0.230 and image 0.25.10: MIT OR Apache-2.0.
- The Rust standard library and the other crates Bevy pulls in: each crate
  has its own licence. Most use MIT OR Apache-2.0; some use other licences
  such as BSD or Zlib.
- Fira Mono (subset), the default font inside the `bevy_text` crate:
  SIL Open Font License 1.1. The font file is inside that crate, not in this
  repository. The interface uses it through Bevy's `default_font` feature.

`Cargo.lock` is not in this repository, so the versions above come from
`Cargo.toml`. Check each crate's licence file before a release.

## Test fixture files

The files under `tests/fixtures` (`SampleLine` and `Trains/Sample`) were
written for this project and are dedicated to the public domain under
CC0 1.0. They are used only by the unit tests, never by the game at run time.
`tests/fixtures/SampleLine/textures/CC0.txt` is a loader requirement and
states the CC0 1.0 dedication for the two self-made `.ppm` textures in that
folder (`brick.ppm` and `foliage.ppm`). The loader checks that this file
exists before it uses `.ppm` textures.
