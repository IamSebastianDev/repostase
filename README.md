# Bytewinter

A macOS menu bar app that scans a drive for git repositories, reports statistics about them, and periodically removes regenerable build output (`target/`, `node_modules`, …) from repositories that have gone quiet. Swept repositories can be rebuilt with one click.

See [SPEC.md](SPEC.md) for the full specification.

## Principles

1. **Free.** No price, no account, no telemetry.
2. **Open source.** MIT licensed. Everything the app does to your disk is readable code.
3. **Flexible.** Scan roots, thresholds, schedules and the allowlist of what counts as regenerable are yours to change. The safety invariants are the one thing settings never relax.
4. **Extendible.** Support for a new toolchain is a row in the allowlist, not a patch to the engine. The core is a library behind a CLI, so other tools can build on it.
5. **Beautiful.** A calm, precise interface that makes the numbers easy to read, and a look that can be themed by overriding tokens.

## Layout

| Path                           | Contents                                              |
| ------------------------------ | ----------------------------------------------------- |
| `crates/bytewinter-core`       | Scanner, statistics, sweep engine, scheduler, storage |
| `crates/bytewinter-cli`        | The `bytewinter` command                              |
| `packages/@repository/configs` | Shared TypeScript configuration                       |
| `packages/@bytewinter/*`       | UI and desktop shell (arrive with milestone M3)       |

## Development

Requires Rust (stable), Node.js and git.

```sh
npm install                       # installs tooling and the git hooks
cargo test                        # integration tests
cargo run -p bytewinter-cli -- scan <root>      # statistics, saved as a snapshot
cargo run -p bytewinter-cli -- plan <root>      # dry run: what a sweep would remove
cargo run -p bytewinter-cli -- sweep <root>     # dry run too; add --yes to delete, permanently
cargo run -p bytewinter-cli -- restore <repo>   # rebuild a swept repository
```

The desktop app lives in `apps/desktop`, with its shared UI in `packages/@bytewinter/ui`:

```sh
npm run tauri dev -w @bytewinter/desktop     # run the app with live reload
npx playwright install webkit               # once, for the browser tests
npm test                                    # browser tests in WebKit
npm run build                               # build the UI, needed before compiling the shell
```

Commits are formatted by the git hooks (rustfmt and Oxc), so there is no formatting step to run by hand.
