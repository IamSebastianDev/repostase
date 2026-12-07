# Bytewinter: spec v0.1

A macOS menu bar app that scans a drive for git repositories, reports statistics about them, and periodically removes regenerable build output (`target/`, `node_modules`, …) from repos that have gone quiet. Swept repos can be rebuilt with one click.

Mockups (sample data): https://claude.ai/artifact/HHjaBvJxypJEJeeqhwXS2g

## 1. Problem

- Repos pile up on the laptop and keep growing.
- Inactive repos don't clean up after themselves; cleanup is manual.
- Deleting whole repos and re-cloning loses uncommitted work.
- Rust `target/` directories are the biggest offenders.

## 2. Scope

**v1 (tier 1 only):** scan, statistics, sweep regenerable artifacts, rebuild on demand, menu bar UI, scheduled sweeps.

**Not in v1:** archiving whole repos ("dehydrate": snapshot refs, bundles, clone-and-restore). The data model should leave room for it; see §10. A repository can be deleted by hand, without a way back (§6a).

**Non-goals** for a sweep: touching tracked files, uncommitted changes, or ignored files the app does not recognise (e.g. `.env`). Cross-platform support: the app is **macOS only**.

## 3. Core concepts

- **Repo:** a directory containing `.git` (file or directory, so worktrees and submodules are detected). The scanner does not descend into known artifact directories or into nested `.git` internals.
- **Last activity:** the later of the HEAD commit date and the newest mtime among tracked files. Shown in the UI as "N days ago". Stale means last activity is older than the threshold (default 90 days).
- **Regenerable artifact:** a directory that (a) matches the allowlist, (b) sits next to its marker file, (c) is git-ignored and untracked. See §5.
- **States:** `Active`, `Stale`, `Pinned`, `Swept`.
  - Pinned repos are never touched.
  - Active repos are never swept automatically. The user can pick them in the review.
  - Swept means the artifacts were removed by the app and a rebuild is possible.

## 4. Scanner

- Input: one or more root paths (default: user-chosen; the author's repos live on `/Volumes/Repositories`).
- Walk with the `ignore`/`walkdir` family, in parallel; skip `.git` internals, `node_modules`, `target`, `Library`, and `.Trash`.
- Per repo, collect:
  - **Activity:** last commit date, last file mtime, commit count, branch count.
  - **Size:** `.git`, tracked source, regenerable artifacts, other ignored files. Use allocated size (`st_blocks`), not logical size, because APFS clones and sparse files make logical size misleading.
  - **Code:** file count and LOC per language via the `tokei` crate as a library.
  - **State:** dirty, unpushed commits, pinned, swept.
- Git data comes from shelling out to the `git` binary (more faithful than libgit2, easier to debug).
- Results are stored as a snapshot in SQLite after every scan.
- Every scan reads every repository, and can be cancelled. Skipping unchanged ones is not worth it: a new build or an uncommitted edit does not show in HEAD, the index or the root folder, so sizes and last activity would be wrong.

## 5. Sweep engine

### Allowlist (marker → directories → rebuild)

| Marker                                | Removed                                             | Rebuild                                               |
| ------------------------------------- | --------------------------------------------------- | ----------------------------------------------------- |
| `Cargo.toml`                          | `target/`                                           | `cargo build`                                         |
| `package.json`                        | `node_modules/`, `.next/`, `.nuxt/`, `.svelte-kit/` | `npm ci` (if `package-lock.json`), else `npm install` |
| `pyproject.toml` / `requirements.txt` | `.venv/`, `__pycache__/`, `.pytest_cache/`          | recreate venv + install                               |
| `Package.swift`                       | `.build/`                                           | `swift build`                                         |
| `build.gradle(.kts)`                  | `build/`, `.gradle/`                                | `./gradlew build`                                     |

Each row can be switched off in the settings, and the user can add rules of their own (a folder name and the file next to it). Off by default: `dist/` and `build/` next to a `package.json`, and CMake build dirs next to a `CMakeLists.txt`. These and custom rules have no rebuild command. The safety invariants apply to every rule.

### Safety invariants (never relaxed by settings)

1. Only delete a path that `git check-ignore` confirms is ignored **and** contains no tracked files (`git ls-files` empty under it).
2. Only delete directories on the allowlist, next to their marker.
3. Never follow symlinks. Never resolve outside the repo root. A sweep never deletes a repo root, its `.git`, or the scan root. A repository cloned inside an artifact directory goes with it only if it holds no local-only work (uncommitted or untracked files, a stash, unpushed commits). Otherwise, or if git cannot tell, the directory is kept and the plan says why.
4. Skip a repo if it is pinned, or any file inside an artifact directory was modified in the last 10 minutes (build or install likely running). A repo more recent than the threshold is never swept unattended: only when the user picks it in the review.
5. Dirty repos may be swept (only ignored artifacts are removed), but uncommitted files are shown as "kept" in the review screen.
6. Dry-run is the default mode; every real sweep is preceded by a computed plan, and every sweep is logged (repo, path, bytes, time).
7. A directory holding anything the app may not delete (permissions, locked files) is kept, and the plan says why. If a removal fails anyway, the result says whether the directory was partly deleted, and the freed space is counted and logged.
8. Deletion is permanent (`remove_dir_all`), not Trash, because the content is regenerable and the point is to free space. Revisit if this proves too scary (see §10).

### Manifest

Before deleting, store per repo: which artifact dirs existed, their sizes, and which profiles were present (for example `target/debug` vs `target/release`), plus the detected toolchain. The rebuild uses this so "restore" matches what was there.

## 6. Restore (rebuild)

- Button on any Swept repo. Runs the rebuild command from the manifest in the repo root, streaming output into the UI; cancellable.
- Shows elapsed time. Rebuilds can be slow, which is the trade-off of tier 1.
- On success the repo returns to Active and its sizes are rescanned.

## 6a. Deleting a repository

An `rm -rf` of one repository, only on request: never scheduled, not in the CLI.

- Before confirming, list what would be lost for good: uncommitted files, unpushed commits, stashes, a missing remote, ignored files that are not build output, work in repositories inside, and worktrees elsewhere that depend on it. If anything is listed, it has to be accepted separately.
- Refused: pinned repositories (and ones containing or inside one), a scan folder or a folder containing one, anything outside the scan folders or unknown to the last scan, symlinks.
- Refused before anything is touched if any part cannot be removed (permissions, locked files).
- Everything is checked again on confirmation. If what would be lost has changed, nothing is deleted.
- Permanent, not Trash. Logged in History.

## 7. Scheduler

- Runs inside the app process; the app starts at login (macOS login item / LaunchAgent via the Tauri autostart plugin).
- Default: scan daily, sweep stale repos after the scan.
- **First-run default is "review first":** the scheduled run produces a plan and a notification ("41.8 GB ready to reclaim") and waits. The user can switch to automatic sweeping in settings.
- Automatic sweeps send a macOS notification summarising what was freed.
- Pause/resume in the settings.

## 8. UI (see mockups)

1. **Tray popover:** reclaimable total, Sweep now / Review, next run, Dashboard, Settings. The menu of the icon has Open dashboard and Quit.
2. **Dashboard:** laid out as a desktop tool in the manner of [DevToys](https://github.com/DevToys-app/DevToys), light and dark following the system, in cold blue-greys after Nord.
   - Navigation pane on the left, open with labels or folded to icons: search, Overview, all repositories, one per state, History, Settings.
   - Overview, shown first: scan folders and time, Rescan, the sweep button, and ring charts of disk space (stale build output, active build output, other ignored, `.git`, source), repository states, build output by repository and languages by LOC, each with a legend that leads on.
   - Repository table: name, state, kind, lines, last activity, build output, size, Sweep/Restore, Pin and Delete, with the sweep button above and the disk space bar below.
   - History: every sweep with the folders it removed.
   - Repository details, opened from its name: code, comment and blank lines, files, commits, branches, uncommitted and unpushed work, languages, disk usage and every build output folder; Show in Finder and Open in editor.
3. **Sweep review (dry run):** stale repos (checked) and active repos (unchecked) in two tabs, with exactly which folders go and how large they are; uncommitted files marked as kept; pinned and building repos listed as skipped; confirm button shows the total.
4. **Settings:** scan folders (one or more), schedule, build output rules, editor, pinned repositories.

## 9. Architecture

- **Shell:** Tauri 2 (menu bar extra via the tray API, notifications, autostart). UI in webview, proposed: Nørd.
- **Core (Rust):** scanner, stats, sweep engine, rebuild runner, scheduler, SQLite access (`rusqlite`). The core is a library crate with a thin CLI (`bytewinter scan`, `bytewinter plan`, `bytewinter sweep`) so it can be tested without the GUI.
- **Storage:** SQLite in `~/Library/Application Support/Bytewinter/`: tables for `roots`, `repos`, `scans`, `repo_stats`, `sweeps`, `sweep_items`, `manifests`, `settings`.
- **IPC:** Tauri commands and events; long jobs (scan, sweep, rebuild) emit progress events and are cancellable.
- **Package manager for the UI:** standard npm.

## 10. macOS notes and open points

- **Permissions:** scanning Documents/Desktop/Downloads and external or network volumes may trigger TCC prompts; the app needs guidance for Full Disk Access if the user scans protected locations. Volumes under `/Volumes` need to be mounted: handle "root unavailable" gracefully, never as "everything was deleted". Folders the scan may not read are listed on the overview with a button to that settings pane; an unreadable root fails the scan.
- **Spotlight/Time Machine:** worth considering `.metadata_never_index` and Time Machine exclusions for artifact dirs. Out of scope for v1, noted for later.
- **Distribution:** local build first; signing/notarization only if the app is ever shared.
- **Open question: Trash vs permanent delete** (currently permanent).
- **Open question: sweep during active hours?** Maybe only when on AC power / idle.
- **Future (tier 2, "dehydrate"):** snapshot uncommitted and untracked state into hidden refs, bundle local-only commits/branches, archive unrecognised ignored files, remove the working tree, restore by clone + apply. Needs handling for submodules, worktrees, LFS and repos without remotes. Keep `sweeps` and `manifests` schemas general enough to host it.

## 11. Milestones

1. **M1: core + CLI:** scanner, stats, SQLite snapshots, `plan` as a dry-run report. Verified against real repos before anything is deleted.
2. **M2: sweep + rebuild** in the core, with all §5 invariants covered by tests (temporary repos with tracked/ignored/symlinked/dirty fixtures).
3. **M3: Tauri shell:** tray popover, dashboard, review screen, notifications.
4. **M4: scheduler, settings, pins, sweep history.**
