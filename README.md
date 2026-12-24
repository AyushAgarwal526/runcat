<div align="center">

# RunCat 365, Rust edition

**A cat runs in your Windows taskbar. The busier your PC, the faster it runs.**

<img src="docs/images/demo.gif" width="480" alt="A cat running in the Windows taskbar, speeding up as CPU load rises" />

[![Latest release](https://img.shields.io/github/v/release/AyushAgarwal526/runcat)](https://github.com/AyushAgarwal526/runcat/releases/latest)
[![License](https://img.shields.io/github/license/AyushAgarwal526/runcat)](LICENSE)

[Download](https://github.com/AyushAgarwal526/runcat/releases/latest) · [Install](#install) · [Good to know](#good-to-know) · [Development](#development)

</div>

One 0.8 MB file. No installer, no administrator rights and no internet connection needed.

This is an unofficial version of [RunCat 365](https://github.com/runcat-dev/RunCat365) by Takuto Nakamura and contributors, rewritten in Rust with more to see. For the official app, use the [Microsoft Store](https://apps.microsoft.com/detail/9nw5lpnvwfwj).

## See what your PC is doing

<p>
<img src="docs/images/panel_dark.png" width="250" alt="Dark panel with CPU, busiest app, GPU, memory, drives, network speed, temperature and fan speeds" />
<img src="docs/images/panel_light.png" width="250" alt="The same panel in light mode" />
</p>

| Do this | Get this |
|---|---|
| **Hover** over the cat | The panel above |
| **Right-click** | The same panel, plus runners and settings |
| **Double-click** | Task Manager |

- **Everything at a glance:** CPU, the busiest app, GPU, memory, every drive, network speed, temperature and fan speeds.
- **Colour only when it matters:** a bar turns orange at 90% or more.
- **An alert when it lasts:** you get one notification if the CPU stays at 90% or more for about 30 seconds.
- **Fits in:** it follows Windows' light, dark and high-contrast modes, and speaks 8 languages.
- **Knows when to rest:** the cat stops while your screen is locked.

## Make it yours

Choose a cat, a parrot or a horse, or build your own runner from PNG pictures. The cat can follow the CPU, the GPU or memory, at up to 40 frames per second.

<img src="docs/images/runners.png" width="480" alt="Window for making a runner, with a list of runners, its frames and a preview" />

There's also a small game for when your PC is busy and you aren't.

<img src="docs/images/game.png" width="480" alt="Endless Game: a white cat running along a road" />

## Install

You need 64-bit Windows 10 version 2004 or later.

1. Download `RunCat365-win-x64.zip` from the [latest release](https://github.com/AyushAgarwal526/runcat/releases/latest).
2. Unzip it into a folder you'll keep, such as `%LOCALAPPDATA%\Programs\RunCat365`.
3. Run `RunCat 365.exe`.
4. To start it at login, right-click the cat and choose **Settings > Launch at startup**.

**Can't see the cat?** Look behind the `^` arrow near the clock and drag it onto the taskbar.

**Windows shows a warning?** The file isn't code-signed. GitHub lists a SHA-256 checksum next to each download, which you can compare with `Get-FileHash`. You can also [build it yourself](#build-from-source).

**Coming from version 3?** Exit RunCat and replace the old `.exe`. Your settings and custom runners carry over.

**Uninstall:** turn off **Launch at startup**, exit RunCat, then delete the `.exe` and the folder `%LOCALAPPDATA%\RunCat365`.

## Why Rust?

Version 3 used .NET. Both were measured on the same laptop with 16 threads:

| | Version 3 (.NET) | Version 4 (Rust) |
|---|---|---|
| File size | 137 MB | **0.8 MB** |
| Memory | 31 MB | **6 MB** |
| Icon appears after | about 900 ms | **about 130 ms** |
| CPU, side by side | 0.32% of one core | **0.25%** |

## Good to know

- **How often it updates:** CPU every second. Everything else every 5 seconds, or the GPU every second when the cat follows it.
- **Temperature:** it comes from a Windows counter. On some PCs that reports a fixed value instead of a real sensor.
- **Fan speeds:** Windows has no standard way to read them. RunCat asks the ASUS driver, read-only. On other laptops the fan row doesn't appear.
- **Network drives** aren't listed, because one that is offline would freeze the readings.
- **Privacy:** RunCat sends nothing anywhere. Your settings stay in `%LOCALAPPDATA%\RunCat365`.

## Development

### Build from source

Install [Rust](https://rustup.rs), then run this in the project folder. This toolchain brings its own linker, so you don't need Visual Studio.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnullvm
cargo +stable-x86_64-pc-windows-gnullvm build --release
```

The app is `target\release\runcat.exe`.

### Find your way around

| File in `src/` | What it does |
|---|---|
| `main.rs` | The app's state, the menu's content and the message loop |
| `metrics.rs` | Reads the PC, on its own thread |
| `panel.rs`, `hover.rs`, `menu.rs` | The stats panel and the two places it appears |
| `runners.rs`, `runner_window.rs` | Custom runners |
| `game.rs` | Endless Game |
| `strings.rs` | Every text in 8 languages |

`cargo test` runs the tests. One of them loads half your CPU for 1.5 seconds. See [CONTRIBUTING.md](CONTRIBUTING.md) before you send a change.

To publish a release, push an annotated version tag such as `v4.0.1`. GitHub Actions then tests, builds and uploads the app, with the tag's message as the release notes.

## Credits and license

RunCat was created by [Takuto Nakamura](https://github.com/Kyome22) and is maintained by the [RunCat 365 contributors](https://github.com/runcat-dev/RunCat365/graphs/contributors). The artwork, most translations and the original design are theirs.

Licensed under the [Apache License 2.0](LICENSE), the same as the original. Please report problems with this version [here](https://github.com/AyushAgarwal526/runcat/issues), not to the original project.
