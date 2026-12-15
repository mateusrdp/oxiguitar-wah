# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Security

- **serde_json 1.0.157** (RUSTSEC-2026-0649, RUSTSEC-2026-0650): a JSON value from untrusted input could overflow the stack, and a `RawValue` read from a map skipped validation.
- **serde 1.0.230**: the version we used (serde 1.0.229, with serde_core and serde_derive) was yanked from crates.io.

## [0.6.1] - 2026-12-07

### Added

- **The manifest names the manual** (mateusrdp/oxiguitar-ai#29): its new `manual` key gives the address of this plugin's manual, https://mateusrdp.github.io/oxiguitar-wah/, where OxiGuitar's AI assistant reads how to use the plugin. Older versions of OxiGuitar ignore the key. The SDK is at its tag, `v0.29.0` (plugin interface 3.3), whose manifest check knows the key; the plugin still asks for interface 3.2.

## [0.6.0] - 2026-12-02

### Added

- **Automation** (mateusrdp/oxiguitar-ai#26): other plugins (such as the AI assistant) and OxiGuitar's command line can write wah marks with their curve and Q on the beats they name, take marks off (a new tool, `remove`, in no menu) and set the pedal's heel and sweep, all without a window and each as one change Undo takes back. Places are named as the core's tools name them: a track by number, name or "all", bars, beats and a voice, or the selection. Needs OxiGuitar with plugin interface 3.2 (the SDK is pinned to mateusrdp/oxiguitar#373's commit until its release).

## [0.5.1] - 2026-11-30

### Changed

- **The Track tab's Wah-wah section is the mark editor** (mateusrdp/oxiguitar#353): the Wah-Wah window's mark and Q lists and its curve, on the caret's beat or the selected beats, written as they change (one Undo step each), and a red X that removes the mark. The lists lost their "Mark" and "Sharpness" captions, and the marks are Off, Open and Close (were "No wah-wah", "Open wah-wah", "Closed wah-wah") and the window its hint line; it says "3 beats" for a selection. The drawing shrinks to the room it has.
- **One pedal for every track**: Heel, Sweep and Cry Baby moved to a window of their own, Plugins > Wah-Wah Pedal…, kept in the plugin's settings. The per-track pedal that 0.5 saved beside a song is no longer read.
- **Every track plays its marks**: the section's "Play the score's wah-wah marks" is gone; the plugin being on is enough.

## [0.5.0] - 2026-11-29

### Changed

- **Plugin interface 3.0** (mateusrdp/oxiguitar#358): the manifest asks for `"3.0"` and the SDK is at its tag, `v0.25.0`. Interface 3.0 keeps one version of every message and nothing for older plugins. The mark is the beat's `effects.wah` and the shape the plugin's entry in the beat's `plugins`, where the score version 2 had extensions; the effect reads the marked beats from `prepare.beats`; its track section is a view of place `track`. It needs OxiGuitar 0.25 or later, which no longer loads plugins built for interface 2.

## [0.4.0] - 2026-11-29

### Changed

- **Plugin interface 2.0** (mateusrdp/oxiguitar#346): the manifest asks for `"2.0"` and the SDK is at the tag `v0.24.0`. Interface 2.0 is 1.16 without the plugin UI OxiGuitar drew itself; nothing else changes for this plugin. It needs OxiGuitar 0.24 or later, which no longer loads plugins built for interface 1.

## [0.3.0] - 2026-11-25

### Changed

- **The Wah-Wah window and the Track tab's section are Slint views** (mateusrdp/oxiguitar#346): `ui/wah.slint` draws both, with the same mark, Sharpness, curve, Heel, Sweep and Cry Baby as before. The window has its own OK and Cancel; the grid and the curve are Slint paths, dragged with a touch area. The plugin no longer uses OxiGuitar's dialog tabs, widgets, canvas or track sections drawn by the core, which OxiGuitar 1.0 retires. Needs OxiGuitar 0.23.0 or later (interface 1.16).

## [0.2.0] - 2026-11-25

### Changed

- **The plugin file is a tar archive** (mateusrdp/oxiguitar#347): `build-oxp.sh` packs `manifest.json` first and the library second (`plugin.so`, `plugin.dll` or `plugin.dylib`), as OxiGuitar 0.23 and later read plugin files, which older OxiGuitars can't load. The SDK is at OxiGuitar v0.23.0 (interface 1.16); the curve ignores the pointer moving over it without a button and leaving it (interface 1.14's pointer kinds), and the contract test names no display system (`NO_DISPLAY`). `scripts/test-all.py` 1.1.0, as in every repository.

### Added

- **Every test with one command** (mateusrdp/oxiguitar#273): `scripts/test-all.py` builds and runs all of this repository's tests, and tests the plugin against the newest OxiGuitar release, with a progress bar, a summary to paste into an issue and a log to diagnose from. The manual has a Features page naming the tests of every feature (CI checks it) and a Testing page.

### Changed

- **CI outlasts a slow Ubuntu mirror**: it installs packages with `scripts/apt-install.sh`, the same file as in every OxiGuitar repository. apt is stopped only when its downloads have not grown for 2 minutes, then tried again on the next mirror; while they grow, it may take as long as it needs (24 Nov 2026: fixed 5-minute tries failed jobs on mirrors at 80 to 185 kB/s).
- **The manual explains the ideas behind the plugin** (its overview, with pictures), shows how to use it with screenshots, says in Architecture and strategy what it can't do yet, what is left out on purpose and where help is wanted, and has a Credits page listing every project it uses, with links and thanks. The README has a plain-words introduction and a Credits section.

## [0.1.0] - 2026-11-16

### Added

- The palette's **Closed Wah-Wah** and **Open Wah-Wah** (mateusrdp/oxiguitar#250,
  #293), which OxiGuitar itself no longer has: each opens the plugin's
  **wah-wah editor** for the caret's beat or the selected beats, with the
  mark (none, open, closed), the filter's Q and the pedal's curve across
  the beat, whose points are dragged. OK writes them as one step for Undo.
  The mark is the score's own; the curve and the Q are the plugin's data on
  the beat, which OxiGuitar saves in the `.oxg` file beside the song.
- The effect `wah`: a wah pedal on any track that follows the score (plugin
  interface 1.8). It is given every beat its track plays and makes one curve
  of their marks: an open mark takes the pedal from heel to toe over the
  first half of its beat, a closed one back, a mark with a curve of its own
  plays that. Where no mark's beat plays, the pedal is off and the track
  passes untouched. It comes in and goes out over 10 ms, has no latency and
  allocates nothing while it plays. It runs before amp models and
  equalizers unless the Track tab moves it.
- The pedal is Julius O. Smith's digital Cry Baby (CCRMA, "Digital
  CryBaby"), our own code from its formulas: one resonance from 450 Hz with
  the heel down (Q 8) to 2.2 kHz with the toe down (Q 2), its gain
  following the pedal. A mark's Q scales the pedal's own (4 is the Cry
  Baby's with the pedal half way).
- The Track tab's section **Wah-wah**, for every track: whether the
  track plays the score's marks (it does unless switched off), **Heel**
  (where the sweep starts, 200 to 800 Hz), **Sweep** (how far the toe takes
  it, 1 to 3.5 octaves) and **Cry Baby**, which sets the two back. Kept per
  track in the song's `.oxg` file under `oxiguitar.wah`; a change reaches
  the running pedal while the song plays.
- An example sound and the example that renders it
  (`cargo run --example sound`), and a screenshot of the editor.
- `build-oxp.sh`, the contract test and the real-time checks through
  OxiGuitar's plugin host (`tests/contract.rs`), and the release and publish
  workflows (oxiguitar-packages' `plugin-release.yml` and
  `plugin-publish.yml`).
