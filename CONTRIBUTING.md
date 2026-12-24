# Contributing

Bug reports and pull requests are welcome.

- Report a bug with your Windows version, what you did and what happened.
- Keep each pull request to one change.
- Run `cargo clippy` and `cargo test` before you send it.
- New text needs all eight languages in `src/strings.rs`.
- Review every line yourself, whether you or an AI assistant wrote it.

The code is licensed under Apache-2.0.

## Before you change something

- The app's state lives in `thread_local` cells. Never hold a borrow while calling something that waits for the user or sends messages, because Windows calls back in.
- `assets/runcat.res` is built from `runcat.rc` with `windres -O res runcat.rc runcat.res`. The version is in `Cargo.toml`, `runcat.rc` and `runcat.manifest`.
- The mutex name, the `RunCat 365` startup entry and the `CustomRunners` folder are shared with the older .NET versions. Keep them.
- `cargo test pictures -- --ignored` redraws the panel pictures in the README.
