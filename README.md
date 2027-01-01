# Learn to Fly: Rust port

![Learn to Fly cover art](docs/capsule.jpg)

Learn to Fly (2009) as a normal desktop game for Windows, macOS and Linux. It is an unofficial, free, non-commercial port to Rust and [Bevy](https://bevy.org), made from the [ActionScript source](#the-original-source) that Light Bringer Games released.

## Play

### Download

**[Windows](https://github.com/CaminoPresley/learn-to-fly/releases/latest/download/learn-to-fly-windows-x64.exe)** · **[macOS](https://github.com/CaminoPresley/learn-to-fly/releases/latest/download/learn-to-fly-macos-universal.zip)** · **[Linux](https://github.com/CaminoPresley/learn-to-fly/releases/latest/download/learn-to-fly-linux-x64.tar.gz)**

Open the file you downloaded. The game is one file with everything inside. It isn't signed, so your system may ask about it the first time:

- **Windows:** choose **More info**, then **Run anyway**.
- **macOS:** unzip it, move the app to **Applications** and open it once. Then go to **System Settings > Privacy & Security** and choose **Open Anyway**.
- **Linux:** extract the archive and open `learn-to-fly` inside. It needs a 64-bit PC with Ubuntu 22.04 or newer, or similar.

If you change your headphones or speakers while playing and the sound stops, restart the game.

### Or use one command

It downloads the game, adds it to your apps and starts it.

macOS or Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/CaminoPresley/learn-to-fly/main/rust-port/install.sh | sh
```

Windows PowerShell:

```powershell
irm https://raw.githubusercontent.com/CaminoPresley/learn-to-fly/main/rust-port/install.ps1 | iex
```

### Updates

The game keeps itself up to date. When it starts, it looks for a new version on GitHub and installs it in the background, ready for the next time you play. To decide yourself, turn off **Automatic updates** in the options and choose **Check for updates** whenever you like.

## What's in this repository

| Folder | What it is |
| --- | --- |
| [`rust-port/`](rust-port) | **The port.** All of the new code, art and sound |
| [`rust-port/crates/core`](rust-port/crates/core) | The game's rules: flight, prices, progression and saves |
| [`rust-port/crates/game`](rust-port/crates/game) | The Bevy app: screens, drawing, sound and input |
| [`rust-port/crates/updater`](rust-port/crates/updater) | Installs new versions |
| [`rust-port/assets`](rust-port/assets) | Art, sound and fonts, built into the game. See the [credits](rust-port/CREDITS.md) |
| [`rust-port/packaging`](rust-port/packaging) | How the downloads are built and released |
| [`scripts/`](scripts) | The original ActionScript, unchanged |
| [`docs/`](docs) | The original author's guides, unchanged |

The rules follow the original code: same numbers, same formulas, same quirks. The ramp shapes, sounds and some of the art were never published, so those were rebuilt for this port and differ from the original.

### Build it yourself

Install [Rust](https://rustup.rs) and, on Linux, Bevy's [system libraries](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md). Then:

```sh
cd rust-port
cargo run --release
cargo test --workspace
```

## The original source

This is the README from [Light Bringer Games' release](https://github.com/JeanMariePrevost/learn-to-fly-source), in the author's own words.

ActionScript 2 source for Learn to Fly (2009), from the last build, version 3.54 (2017). All of the exported code came from the Flash project. It was written on the main timeline and on frames and instances inside library symbols.

I used scripts, AI agents and some manual edits to remove platform integrations, clean up the scripts that called them, and put together the docs. The guides link to the code so you can check the details yourself.

### Mechanics

The [mechanics guide](docs/mechanics.md) follows a flight from the ramp to the water, including gliding, rocket thrust, and water bounces. It also covers flight payouts, gear upgrades, and stage goals.

### Artwork renders

[Preview](docs/art-renders/preview.png) · [Asset manifest](docs/art-renders/manifest.csv). The full pack contains transparent 256 × 256 and 1024 × 1024 PNGs in `learn-to-fly-art-renders.zip` for [Releases](https://github.com/JeanMariePrevost/learn-to-fly-source/releases).

### What's here

This release is for reading the source. I left out the Flash project file and the original art and sound.

`scripts/` holds code exported from the Flash project file:

1. `Main timeline.as`: the code on the game's main timeline.
2. `Library/`: one file per library symbol that has code, in the same folders as the project's library.

Each block starts with a comment saying where it sits, for example `// ---- layer "Control", frame 4 ("init")`, or the instance it's attached to for `on (...)` and `onClipEvent (...)` code.

### License

This project is licensed under the [LBG-NCNC License v1.0](LICENSE.md).

**Short version:** Do whatever, but give credit, don’t make money from it, don’t compete with me, and don’t hurt my business. (See the license for the actual terms.)

Light Bringer Games reserves its rights in the game's name, art, and sound. Third-party files have their own licenses.
