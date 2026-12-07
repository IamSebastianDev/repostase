# Contributing

## Setup

You need macOS, stable Rust, Node.js and git.

```sh
npm install                                   # tooling and git hooks
npx playwright install webkit                 # once, for the UI tests
npm run build                                 # needed before compiling the desktop shell
npm run tauri dev -w @bytewinter/desktop      # run the app with live reload
```

## Layout

| Path                      | Contents                                          |
| ------------------------- | ------------------------------------------------- |
| `crates/bytewinter-core`  | Scanner, statistics, sweep engine, schedule, data |
| `crates/bytewinter-cli`   | The `bytewinter` command                          |
| `apps/desktop`            | The Tauri app                                     |
| `packages/@bytewinter/ui` | Interface components and theme                    |

## Checks

CI runs these. The git hooks format what you commit.

```sh
npm run lint
npm run format:check
npm run typecheck
npm test
npm run build
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Conventions

Coding and testing conventions are in [AGENTS.md](AGENTS.md). Behaviour is described in [SPEC.md](SPEC.md).

Interface text is short and factual.

## Adding a toolchain

1. Add a row to `crates/bytewinter-core/src/sweep/built_in_ecosystems.rs`: name, marker files, folders, recipe, and whether it is on by default.
2. If the folders can be rebuilt, add a recipe in `crates/bytewinter-core/src/rebuild/recipes`. Otherwise use `no_recipe`.
3. Add a test that scans a repository with that output.

To try a folder without changing the code, add it under Build output in the settings.

## Safety

Changes to what gets deleted need tests. Try them on throwaway repositories, not your own.
