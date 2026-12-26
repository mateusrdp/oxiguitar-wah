# oxiguitar-wah

The wah-wah plugin for [OxiGuitar](https://github.com/mateusrdp/oxiguitar), a free, open-source guitar tablature and score viewer, editor and player for Windows, macOS and Linux. It writes and plays wah-wah marks, and all of it is the plugin's: OxiGuitar itself has no wah tool, editor or filter.

In plain words: a wah-wah pedal sweeps a single resonant peak up and down as you rock it, so the guitar seems to say "wah". Tabs mark it with an "o" (open) and a "+" (closed); this plugin writes those marks, lets you draw how the pedal moves across a beat, and plays them through a model of a Dunlop Cry Baby. The [manual](https://mateusrdp.github.io/oxiguitar-wah/) shows how.

![The wah-wah editor: the mark, its Q and the pedal's curve across the beat](docs/images/editor.png)

Hear it: [two bars of chords, the second with open and closed marks](docs/sounds/wah.mp3) (a plucked string of our own through the pedal; `cargo run --example sound -- wah.wav` makes it).

- Plugin file `wah.oxp`, id `oxiguitar.wah`, shown as **Wah-wah**.
- **Two tools on the palette**, under Effects: **Closed Wah-Wah** ("+") and **Open Wah-Wah** ("o"). Each opens the **wah-wah editor** for the caret's beat or the selected beats: the mark (none, open or closed), the filter's **Q** (4 is a Cry Baby's; higher is more nasal) and the pedal across the beat, from heel to toe, as a curve whose points you drag. On a beat without a mark the editor opens on the mark you clicked, so OK adds it. One step for Undo.
- **It follows the score.** An open mark takes the pedal from the heel to the toe over the first half of its beat ("wah"), a closed one back; marks that alternate rock it back and forth; a mark with a curve of its own plays that. On beats without a mark the pedal is off and the track passes untouched.
- **A Cry Baby by default**: Julius O. Smith's digital model of the Dunlop pedal, one resonance swept from 450 Hz (heel down, narrow) to 2.2 kHz (toe down, wide).
- In the Track tab's section **Wah-wah**: the same editor, on the caret's beat (or the selected beats), changed in place, one Undo step a change; the red X removes the mark.
- **Plugins > Wah-Wah Pedal…**, the pedal every track plays: **Heel**, where the sweep starts (200 to 800 Hz), and **Sweep**, how far the toe takes it (1 to 3.5 octaves); **Cry Baby** sets both back (450 Hz, 2.3 octaves). A song that is playing keeps the pedal it started with.
- Every track plays its marks while the plugin is on.
- On any track: guitars, basses, keys. It runs before the amp (the NAM plugin) and the equalizer, as a pedal in front of an amplifier, unless the Track tab moves it.
- No latency, and nothing allocated while it plays. The pedal comes in and goes out over 10 ms, so nothing clicks.

## Where things are kept

- The open or closed mark is the score's own: Guitar Pro files hold it, and OxiGuitar draws it with or without this plugin.
- A mark's curve and Q are the plugin's data on that beat (`{"q": 6, "points": [[0, 0], [0.5, 100], [1, 50]]}`: time across the beat from 0 to 1, the pedal from 0, heel, to 100, toe). They follow the beat when it is copied or moved. No score format holds them, so OxiGuitar saves them in the `.oxg` file beside the song, with the score.

## How it uses OxiGuitar's plugin interface

Everything here is plugin interface 3, and a plugin of yours can do the same ([the plugin guide](https://github.com/mateusrdp/oxiguitar/tree/develop/docs/plugins/src)):

| What | How |
| --- | --- |
| The palette's two buttons | `palette` on each tool of `manifest.json`: the section and a symbol of the music font |
| The editor | A window view, `WahWindow` in `ui/wah.slint` (`src/editor.rs`), opened by the tools with `Host::set_view` and `Host::show_view`: two combo boxes, the grid and curve as Slint paths, a touch area for dragging, and its own OK and Cancel |
| The Track tab's section | A track view, `WahSection` in `ui/wah.slint` (`src/section.rs`), the window's `MarkEditor` on the caret's beat; it follows the `selection` and `score` events and writes with `Host::apply` |
| The pedal | A window view, `PedalWindow` (`src/pedal.rs`), opened by the Plugins menu's tool; kept with `Host::set_settings` |
| The caret's beat | `Host::selection` when a tool runs |
| Writing the mark | `Host::score` and `Host::apply`: the mark is the beat's `effects.wah`, the curve and Q the plugin's entry in the beat's `plugins` |
| Playing it | An effect with `follows_score`: `Effect::prepare` gets the track's marked beats as they play (`prepare.beats`), each with its marks and data (`src/curve.rs` makes one curve of them), and `Processor::process_at` the score's time with each block |
| Before the amp | `order: 100` on the effect |
| Automation | `options` schemas on the two mark tools and the pedal's, and a `hidden` tool `remove` (`src/automation.rs`): other plugins and OxiGuitar's command line write and remove marks and set the pedal without a window; places are read with the SDK's `automation::Where`, as the core's tools read them |

## How it makes its sound

The filter is one second-order resonance with a zero at 0 Hz, as in Julius O. Smith's ["Digital CryBaby"](https://ccrma.stanford.edu/realsimple/faust_strings/Digital_CryBaby_Faust.html) (*Making Virtual Electric Guitars and Associated Effects Using Faust*, CCRMA, Stanford), which fits a measured Cry Baby: with the pedal at `w` from 0 (heel) to 1 (toe), the resonance is at 450 · 2^(2.3 w) Hz, its Q is 2^(2 (1 − w) + 1) and its gain 0.1 · 4^w. The code is our own, written from those formulas (`src/wah.rs`), with no other library. A mark's Q scales the pedal's own Q, 4 being the Cry Baby's with the pedal half way.

## Manual

The manual is at <https://mateusrdp.github.io/oxiguitar-wah/>. Its source is in [docs/manual](docs/manual). It covers what the plugin is for, how it works, what it needs and how to install it.

## Install

Every [release](https://github.com/mateusrdp/oxiguitar-wah/releases) holds a zip per system (Linux x86_64 and ARM64, Windows x86_64 and ARM64, macOS), a `.deb`, an `.rpm` and a Flatpak for Linux, a per-user Windows installer (no administrator needed), a macOS `.pkg`, and a `SHA256SUMS` file. The [manual's install page](https://mateusrdp.github.io/oxiguitar-wah/install.html) says which one to use and how to keep it updated. On Debian, Ubuntu and Fedora with OxiGuitar's package repository set up, the package is `oxiguitar-wah`. The plugin needs OxiGuitar 1.0 or later.

On macOS, Homebrew installs it too, from [our tap](https://github.com/mateusrdp/homebrew-oxiguitar): `brew install --cask oxiguitar-wah`.

## Build and test

Rust 1.99 or later from [rustup](https://rustup.rs). The plugin SDK comes from OxiGuitar's repository, at the tag `v1.0.0`; nothing of OxiGuitar's is on crates.io.

```sh
cargo test          # unit tests (the pedal's response against the model's numbers, the curve, the editor), the contract suite on the built .oxp file, and the real-time checks
./build-oxp.sh      # dist/wah-VERSION-SYSTEM-ARCH.oxp
python3 scripts/test-all.py   # every test, as the manual's Testing page says
```

## Credits

The filter is our own code, written from Julius O. Smith's measured model of the Cry Baby in [*Making Virtual Electric Guitars and Associated Effects Using Faust*](https://ccrma.stanford.edu/realsimple/faust_strings/) (CCRMA, Stanford). Built on OxiGuitar's plugin SDK. Cry Baby is a trademark of Dunlop Manufacturing. The manual's [Credits](https://mateusrdp.github.io/oxiguitar-wah/credits.html) page lists every project with its authors and licence. Thank you to all of them.

## Licence

GPL-3.0-or-later. See LICENSE. Contributions are welcome under the same terms; see [CONTRIBUTING.md](CONTRIBUTING.md).
