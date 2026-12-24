# RunCat 365, custom build

A cat runs in your Windows taskbar. The busier your PC, the faster it runs.

<img src="./docs/images/demo.gif" width="600" height="200" alt="A cat running in the Windows taskbar, speeding up as CPU load rises" />

This is an unofficial build based on [RunCat 365](https://github.com/runcat-dev/RunCat365) 3.6.0 by Takuto Nakamura and contributors. It adds more system details and uses less CPU. For the official app, use the [Microsoft Store](https://apps.microsoft.com/detail/9nw5lpnvwfwj).

## What you see

Hover over the cat for a small panel with CPU, the busiest app, GPU, memory, every internal and plugged-in drive, network speed, temperature and fan speeds. Right-click for the same panel plus a short menu.

| Action | Result |
|---|---|
| Hover | Compact live stats |
| Double-click | Opens Task Manager |
| Right-click | The same stats, plus runners and settings |

## What this build changes

**Added**

- GPU, memory, network speed and the busiest process when you hover
- CPU and GPU fan speeds on ASUS laptops
- A compact, minimal panel for hover and right-click, in light and dark. Bars turn orange at 90% or more.
- An alert when the CPU stays at 90% or more for about 30 seconds, shown once per spike
- Task Manager on double-click

**Improved**

- The cat's speed changes with every 1% of load. In 3.6.0 it was the same from 0% to 5%.
- Animation reaches about 39 fps at full load, up from about 32
- CPU stats refresh every second instead of every five
- Network stats follow you when you switch adapters
- The cat pauses while the screen is locked
- GPU polling costs about a tenth of what it did
- Runs on .NET 10

**Fixed**

- Editing a saved custom runner no longer crashes or loses its frames
- Custom runner names and profiles can no longer delete files outside their own folder
- A damaged settings file no longer stops the app from starting
- Changing the theme no longer replaces your custom runner
- The default temperature unit follows your Windows region
- The mini-game no longer writes to disk continuously after a new record

On the development laptop (16 threads, under heavy load) the app settles at about 0.85% of one core and 30 MB of RAM.

## Install

You need 64-bit Windows 10 version 2004 or later. .NET is included.

1. Download `RunCat365-win-x64.zip` from the [latest release](https://github.com/AyushAgarwal526/runcat/releases/latest).
2. Unzip it into a folder you'll keep, such as `%LOCALAPPDATA%\Programs\RunCat365`.
3. Run `RunCat 365.exe`.
4. To start it at login, right-click the cat and choose **Settings > Launch at startup**.

The `.exe` isn't code-signed, so Windows may show a SmartScreen warning. Each release lists a SHA-256 checksum you can compare with `Get-FileHash`. If you'd rather not run a downloaded file, build it yourself.

If you can't see the cat, look behind the `^` arrow near the clock and drag it onto the taskbar.

### Build from source

Install the .NET 10 SDK:

```powershell
winget install Microsoft.DotNet.SDK.10
```

From the project folder, build a standalone `.exe`:

```powershell
dotnet publish RunCat365/RunCat365.csproj -c Release -r win-x64 -p:Platform=x64 `
  --self-contained -p:PublishSingleFile=true `
  -p:IncludeNativeLibrariesForSelfExtract=true -p:DebugType=none `
  -o "$env:LOCALAPPDATA\Programs\RunCat365"
```

To update, exit RunCat, pull the latest code and run the same command again.

## Good to know

- RunCat makes no internet requests and doesn't need administrator rights.
- The `.exe` is about 137 MB because it includes .NET. That copy of .NET is only updated when you install a newer build.
- GPU stats refresh every 5 seconds, or every second when the cat's speed follows the GPU.
- The temperature comes from a Windows counter that often reports a fixed value instead of a real sensor. Later versions of RunCat 365 removed it.
- Windows has no standard way to read fan speeds. RunCat asks the ASUS driver, read-only and without administrator rights. On other laptops the fan row doesn't appear.
- Only one copy of RunCat can run at a time.

## Development

| Path | Contents |
|---|---|
| `RunCat365/` | The app. Start with `Program.cs`. |
| `RunCat365/*Repository.cs` | One file per metric: CPU, GPU, memory, network, storage, temperature, processes, fans |
| `RunCat365.Tests/` | Console self-check |
| `WapForStore/` | Microsoft Store packaging from the original project |

Run the self-check, which uses about half your CPU for 1.5 seconds:

```powershell
dotnet run --project RunCat365.Tests -p:Platform=x64
```

To publish a release, push an annotated version tag such as `v3.6.0-custom.2`. GitHub Actions then runs the self-check, builds the app and uploads it, using the tag's message as the release notes.

Coding rules are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits and license

RunCat was created by [Takuto Nakamura](https://github.com/Kyome22) and is maintained by the [RunCat 365 contributors](https://github.com/runcat-dev/RunCat365/graphs/contributors). The artwork and most of the code are theirs.

Licensed under the [Apache License 2.0](LICENSE), the same as the original. Please report problems with this build here, not to the original project.
