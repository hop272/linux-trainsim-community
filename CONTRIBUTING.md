# Contributing

Thank you for your interest in linux-trainsim. This repository is the free,
open-source community edition of the simulator. It is an OpenRails-compatible
train simulator for Linux, written in Rust with Bevy 0.20.1 and Vulkan.

## How to contribute

1. Open an issue first for a new feature or a large change. Say what you want
   to change and why.
2. Fork the repository and make a branch from `main`.
3. Make small, focused commits. Keep each pull request to one topic.
4. Add or update tests for the logic you change.
5. Open a pull request against `main`. Describe what changed and how you
   tested it. Wait for a review before you merge.

## Coding rules

- Follow the style of the code around you. Run `cargo fmt --all` before you
  push.
- Use a library only if the project already uses it.
- Do not add built-in routes, trains, sounds, fonts or other content. The
  simulator only runs OpenRails content the player loads. Never commit
  copyrighted MSTS or OpenRails content.
- Do not add invented sound or fallback sound. If sound is missing, stay
  silent. Do not add extras that OpenRails does not have.
- Keep the simulator free of network calls, accounts and telemetry.
- Write clear comments. Explain why, not what.
- Keep every test passing.

## Test rules

Run these checks before you open a pull request:

```sh
cargo fmt --all --check
cargo test --release --offline
cargo build --release --offline
```

Tests must use only synthetic data or the small self-made OpenRails-format
fixture under `tests/fixtures` (`SampleLine` and `Trains/Sample`, CC0). That
fixture is for tests only: the game must never load it. Delete temporary test
files after use.

If `cargo` fails on missing system libraries, see the build packages in
`README.md`. In a container without root, run the checks through
`tools/proof_display.sh` (for example
`tools/proof_display.sh cargo test --release --offline`).

## Contributor licence agreement

By submitting a pull request or any other contribution to this repository,
you agree to the following terms:

- You keep the copyright on your contribution.
- You grant Struan Mountford a perpetual, worldwide, royalty-free,
  irrevocable right to use, copy, modify, distribute, sublicense and relicense
  your contribution, in source or binary form, including in paid or commercial
  closed-source builds and in other projects.
- You confirm that you wrote the contribution or have the right to submit it,
  and that it does not violate the rights of any third party.
- Your contribution is licensed under the GNU General Public License v3 as
  part of this repository.

## Dual licensing

The project owner's code and every accepted contribution are dual licensed.
They are available under the GNU General Public License v3 in this repository.
The project owner (Struan Mountford) may also use and license them in other
builds, including paid or commercial closed-source builds, under other
licence terms. The GPLv3 licence in `LICENSE` applies to everyone else, so
the community repository stays GPLv3.

## Licence of this repository

The project is licensed under the GNU General Public License v3. See
[LICENSE](LICENSE). Third-party parts keep their own licences; see
[CREDITS.md](CREDITS.md) and [THIRD_PARTY.md](THIRD_PARTY.md).
