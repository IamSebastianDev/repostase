# Bytewinter

A macOS menu bar app that finds the git repositories in your folders, shows what they take up on disk, and deletes the build output (`target/`, `node_modules/`, …) of the ones you have not worked on for a while. A swept repository can be rebuilt from the app.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/overview-dark.png">
  <img alt="The overview screen, with sample data" src="docs/screenshots/overview-light.png">
</picture>

## Features

- Disk usage, activity, lines of code and git status for every repository.
- Sweeps stale repositories after a review, or on a schedule. Active ones only when you select them.
- Rebuilds a swept repository with the commands its toolchain uses.
- Rust, Node, Python, Swift and Gradle are built in. `dist`, `build`, CMake and your own folders can be added in the settings.
- Deletes a whole repository on request, after showing what exists only on your Mac.
- A history of what was removed.
- The same engine as a command line tool.

## What it deletes

Deletion is permanent. A sweep deletes a folder only if all of this is true:

- It is on the allowlist and sits next to its marker file, such as `target/` next to `Cargo.toml`.
- Git ignores it and it contains no tracked files.
- It is not a symlink and lies inside the repository.
- Any repository cloned inside it has no uncommitted files, stashes or unpushed commits.

Pinned repositories and ones that are building are skipped. The settings change which folders count, not these checks. See [SPEC.md](SPEC.md#5-sweep-engine).

Deleting a whole repository is a separate action that you start yourself. It removes everything, including uncommitted work, after listing it. See [SPEC.md](SPEC.md#6a-deleting-a-repository).

## Install

There are no downloads yet, so build it from source. You need macOS, stable Rust, Node.js and git.

```sh
npm install
npm run tauri build -w @bytewinter/desktop
```

The app is written to `target/release/bundle/macos/Bytewinter.app`.

If you scan folders that macOS protects, such as Documents or Desktop, turn on Full Disk Access for Bytewinter in System Settings.

## Command line

```sh
cargo run -p bytewinter-cli -- scan <folder>      # statistics, saved as a snapshot
cargo run -p bytewinter-cli -- plan <folder>      # what a sweep would delete
cargo run -p bytewinter-cli -- sweep <folder>     # the same; add --yes to delete
cargo run -p bytewinter-cli -- restore <repo>     # rebuild a swept repository
```

## Principles

1. **Free.** No price, no account, no telemetry.
2. **Open source.** MIT licensed. Everything the app does to your disk is readable code.
3. **Flexible.** You choose the folders, thresholds, schedule and what counts as build output. The safety checks are not configurable.
4. **Extendible.** A new toolchain is a row in the allowlist, not a change to the engine. The core is a library, so other tools can use it.
5. **Beautiful.** A clear interface that can be themed by overriding tokens.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
