# CLAUDE.md

A Windows tray app in Rust: a cat that runs faster as the PC gets busier. No framework, one dependency (`windows`).

## Rules

- Respond in the language the user writes in.
- Commit only when asked, and split unrelated changes.
- Use Windows itself before writing code, and write code before adding a dependency.
- Comment only what the code can't show.
- Any new text needs all eight languages in `src/strings.rs`.

## Map

- `main.rs`: the app's state, the menu's content and the message loop
- `metrics.rs`: reads the PC on its own thread and posts a message when there is news
- `panel.rs`: the stats panel and its colours, used by `hover.rs` and `menu.rs`
- `gfx.rs`: pictures, text and shapes (GDI+ and GDI)
- `tray.rs`, `settings.rs`, `window.rs`: the icon, saved choices, shared window code
- `runners.rs`, `runner_window.rs`: custom runners and the window to make them
- `game.rs`: Endless Game

## Pitfalls

- State lives in `thread_local` cells. Never hold a borrow while calling something that waits for the user or sends messages, because Windows calls back in.
- `assets/runcat.res` is built from `runcat.rc` with `windres -O res runcat.rc runcat.res`. The version is in `Cargo.toml`, `runcat.rc` and `runcat.manifest`.
- The mutex name, the `RunCat 365` startup entry and the `CustomRunners` folder are shared with the older .NET versions. Keep them.

## Commands

- `cargo test` (one test loads half the CPU for 1.5 seconds)
- `cargo test pictures -- --ignored` draws the panel for the README, to `docs/images/panel_*.png`
- `cargo build --release`
