# RunCat 365, Rust edition

A cat runs in your Windows taskbar. The busier your PC, the faster it runs.

<img src="./docs/images/demo.gif" width="600" height="200" alt="A cat running in the Windows taskbar, speeding up as CPU load rises" />

This is an unofficial version of [RunCat 365](https://github.com/runcat-dev/RunCat365) by Takuto Nakamura and contributors, rewritten in Rust. It shows more, and it is one small file that needs nothing else. For the official app, use the [Microsoft Store](https://apps.microsoft.com/detail/9nw5lpnvwfwj).

## What it does

| Action | Result |
|---|---|
| Hover over the cat | A compact panel: CPU, the busiest app, GPU, memory, every drive, network speed, temperature and fan speeds |
| Right-click | The same panel, plus runners and settings |
| Double-click | Opens Task Manager |

- An alert appears when the CPU stays at 90% or more for about 30 seconds.
- Choose a cat, a parrot or a horse, or make your own runner from PNG pictures.
- The panel follows Windows' light, dark and high-contrast modes, and works in 8 languages.
- The cat pauses while the screen is locked.
- There is a small game, too.

## Install

You need 64-bit Windows 10 version 2004 or later.

1. Download `RunCat365-win-x64.zip` from the [latest release](https://github.com/AyushAgarwal526/runcat/releases/latest).
2. Unzip it into a folder you'll keep, such as `%LOCALAPPDATA%\Programs\RunCat365`.
3. Run `RunCat 365.exe`.
4. To start it at login, right-click the cat and choose **Settings > Launch at startup**.

If you can't see the cat, look behind the `^` arrow near the clock and drag it onto the taskbar.

The `.exe` isn't code-signed, so Windows may show a SmartScreen warning. Each release lists a SHA-256 checksum you can compare with `Get-FileHash`.

**Coming from version 3?** Exit RunCat and replace the old `.exe`. Your settings and custom runners carry over.

### Build from source

Install [Rust](https://rustup.rs), then run this in the project folder:

```powershell
cargo build --release
```

The app is `target\release\runcat.exe`. You don't need Visual Studio.

## Compared with the .NET version

Measured on the same laptop (16 threads):

| | Version 3 (.NET) | Version 4 (Rust) |
|---|---|---|
| File size | 137 MB | 0.8 MB |
| Memory | 31 MB | 6 MB |
| Icon appears after | about 900 ms | about 130 ms |
| CPU, side by side | 0.32% of one core | 0.25% of one core |

## Good to know

- RunCat makes no internet requests and doesn't need administrator rights.
- GPU stats refresh every 5 seconds, or every second when the cat's speed follows the GPU.
- The temperature comes from a Windows counter. On some PCs it reports a fixed value instead of a real sensor.
- Windows has no standard way to read fan speeds. RunCat asks the ASUS driver, read-only. On other laptops the fan row doesn't appear.
- Network drives aren't listed, because one that is offline would freeze the readings.
- Settings are in `%LOCALAPPDATA%\RunCat365`.

## Development

Start with `src/main.rs`; [CLAUDE.md](CLAUDE.md) has a map of the other files. `cargo test` runs the tests. One of them loads half your CPU for 1.5 seconds.

To publish a release, push an annotated version tag such as `v4.0.1`. GitHub Actions then tests, builds and uploads the app, with the tag's message as the release notes.

## Credits and license

RunCat was created by [Takuto Nakamura](https://github.com/Kyome22) and is maintained by the [RunCat 365 contributors](https://github.com/runcat-dev/RunCat365/graphs/contributors). The artwork, the translations and the original design are theirs.

Licensed under the [Apache License 2.0](LICENSE), the same as the original. Please report problems with this version here, not to the original project.
