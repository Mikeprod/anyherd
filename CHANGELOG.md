# Changelog

All notable changes to Anyherd are recorded here. It was called Anyterm before version 0.2.0, and the older entries keep that name. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

Add entries under `## [Unreleased]` as changes merge. `scripts/release.ps1` moves that section under the new version when you cut a release, and the release workflow publishes that section as the release notes.

## [Unreleased]

### Added

- `-p` is the short form of `--profile`: `anyherd -p test list`. See [Command line](docs/user/cli.md).
- The Spaces pane shows what your key may do in each space as a badge before the name: `[R]` for read, `[W]` for read and write, `[?]` when unknown. A shared space shows your own role under its name. The profile picker shows it for each profile, and `anyherd profile list` has an ACCESS column. See [The terminal app](docs/user/tui.md#the-screen).
- On a space your key can only read, edit, move, restore and delete are refused with a message before anything is written. `anyherd move` also refuses it, with `--dry-run` too. See [Moving objects](docs/user/move.md).
- `PgUp` and `PgDn` move through the object list a page at a time. They used to work in the preview only. See [Keys](docs/user/keys.md).
- `i` shows or hides the IDs in the preview: the type's key and ID, the keys of the object's properties, and the ID of each linked object. The object ID and space are hidden with the other IDs, off at start. See [Keys](docs/user/keys.md).
- The configuration file has a `[settings]` table with a `version` number. A file without it still loads. A file from a newer release that this one cannot read stops Anyherd with a message, and is not changed. See [Configuration](docs/user/config.md#the-settings-table).

### Changed

- A missing `kind` or `api_version` in the configuration no longer stops Anyherd. It uses a default and shows a warning with the line to add. A missing `url` or `prod` still stops it. See [Configuration](docs/user/config.md#one-instance-the-backend-table).
- `default_profile` is now in the `[settings]` table. At the top of the file it still works, with a warning, and `anyherd profile default` writes the new place. Anyherd 0.2 does not read `[settings]`: if you go back to it, move `default_profile` to the top of the file again.
- Contributors: pull requests are checked more strictly. A dependency with a known vulnerability now fails the check, and so stops a release. The GitHub Actions in the workflows are pinned to exact versions, and the workflow files are linted. The Python, shell and PowerShell scripts get a format and lint report in CI, which does not block a pull request. See [Development](docs/DEVELOPMENT.md) and [Releasing](docs/RELEASE.md).

## [0.2.1] - 2026-12-24

### Changed

- Dependency stabilisation: the `serde` crates are updated from yanked versions to current ones.
- The release binaries are stripped and built with link-time optimisation, so they are about 27% smaller. Their panic backtraces show addresses instead of function names.

## [0.2.0] - 2026-12-24

### Added

- Each crate has a readme, so its page on [crates.io](https://crates.io/crates/anyherd) says what it is and how to install anyherd.

### Changed

- **Breaking:** anyterm is now called **anyherd**. The command is `anyherd`, the crates.io package is `anyherd` and the variable for the key is `ANYHERD_API_KEY`. The configuration and key folder is now `~/.config/anyherd`, and the move logs and backups are in `~/.local/share/anyherd`. anyherd does not read the old folders: move them once, before the first run. See [Coming from anyterm](docs/user/install-and-pair.md#coming-from-anyterm).
- Nightly builds of `main` are published as a new pre-release tagged `nightly-<date>-<sha7>` each time, and the newest 10 are kept. They used to replace one `nightly` pre-release. See [Releasing](docs/RELEASE.md).
- Dependency updates: the terminal library crossterm is now 0.29, and the GitHub Actions used to build, release and publish the documentation are on current major versions. Publishing runs no longer show the Node.js 20 deprecation warning.

## [0.1.0-rc.1] - 2026-12-21

### Added

- Terminal app: browse the objects of a space, select them, and read a preview with the name, links, backlinks, description and task state. Scroll the preview with `j`, `k`, `PgUp` and `PgDn`. See the [terminal app guide](docs/user/tui.md).
- Filters, in the app and in `anyterm list --filter`, with one syntax. See [Filters](docs/user/filters.md).
- Bulk edit of properties, with a dry run before anything is written. See [Keys](docs/user/keys.md).
- The Bin: view the archived objects of a space, restore them, or delete them for good. See [The Bin](docs/user/tui.md#the-bin).
- Move objects to another space with the objects they link to. You review the dependencies, approve any new types and properties, and then copy. Each copy is checked against its original before the original is moved to the Bin, or deleted for good if you choose `P`. A backup is written before any copy. See [Moving objects between spaces](docs/user/move.md).
- Command line: `anyterm auth`, `anyterm list`, `anyterm move` (with `--dry-run`, `--confirm`, `--permanent` and `--ids-file`), and `anyterm profile` to manage profiles. See [Command line](docs/user/cli.md).
- Profiles: several Anytype instances in one configuration file, chosen with `--profile`. See [Configuration](docs/user/config.md).
- Quit with `ctrl+q`. A plain `q` does not quit.
- Release workflow: pushing a `v*.*.*` tag builds binaries for Linux (x86-64, a static musl build, and ARM), macOS (Intel and Apple silicon) and Windows, and publishes a GitHub Release with `SHA256SUMS.txt`, a software bill of materials and build provenance attestations. See [Releasing](docs/RELEASE.md).
- Install from crates.io with `cargo install anyterm`. See [Install and pair](docs/user/install-and-pair.md).
- Documentation site on GitHub Pages: the user guide, the design, the decision records and the API reference, rebuilt on each change to `main`.
- Nightly builds of `main` are published as the `nightly` pre-release for testing.
- Move log: press `L` in the app to read the log of each move, or the last run. See [Keys](docs/user/keys.md#move-log).
- Identical files and templates already in the target are reused, not copied again. The copy screen lists each reused file. See [Moving objects between spaces](docs/user/move.md).
- Copies keep each object's emoji icon, and a file in an object's text is copied with it. See [Moving objects between spaces](docs/user/move.md).
- A backup of the Bin objects is written before a permanent delete. See [Moving objects between spaces](docs/user/move.md).
- The configuration file is created on the first run, and a profile takes its URL from the `[backend]` section. See [Configuration](docs/user/config.md).
- Requests to Anytype are paced, and a rate-limited request is retried after a wait that honours the server's `Retry-After` header. See [Configuration](docs/user/config.md).

## [0.1.0] - 2026-12-21

### Added

- Terminal app: browse the objects of a space, select them, and read a preview with the name, links, backlinks, description and task state. Scroll the preview with `j`, `k`, `PgUp` and `PgDn`. See the [terminal app guide](docs/user/tui.md).
- Filters, in the app and in `anyterm list --filter`, with one syntax. See [Filters](docs/user/filters.md).
- Bulk edit of properties, with a dry run before anything is written. See [Keys](docs/user/keys.md).
- The Bin: view the archived objects of a space, restore them, or delete them for good. See [The Bin](docs/user/tui.md#the-bin).
- Move objects to another space with the objects they link to. You review the dependencies, approve any new types and properties, and then copy. Each copy is checked against its original before the original is moved to the Bin, or deleted for good if you choose `P`. A backup is written before any copy. See [Moving objects between spaces](docs/user/move.md).
- Command line: `anyterm auth`, `anyterm list`, `anyterm move` (with `--dry-run`, `--confirm`, `--permanent` and `--ids-file`), and `anyterm profile` to manage profiles. See [Command line](docs/user/cli.md).
- Profiles: several Anytype instances in one configuration file, chosen with `--profile`. See [Configuration](docs/user/config.md).
- Quit with `ctrl+q`. A plain `q` does not quit.
- Release workflow: pushing a `v*.*.*` tag builds binaries for Linux (x86-64, a static musl build, and ARM), macOS (Intel and Apple silicon) and Windows, and publishes a GitHub Release with `SHA256SUMS.txt`, a software bill of materials and build provenance attestations. See [Releasing](docs/RELEASE.md).
- Install from crates.io with `cargo install anyterm`. See [Install and pair](docs/user/install-and-pair.md).
- Documentation site on GitHub Pages: the user guide, the design, the decision records and the API reference, rebuilt on each change to `main`.
- Nightly builds of `main` are published as the `nightly` pre-release for testing.
- Move log: press `L` in the app to read the log of each move, or the last run. See [Keys](docs/user/keys.md#move-log).
- Identical files and templates already in the target are reused, not copied again. The copy screen lists each reused file. See [Moving objects between spaces](docs/user/move.md).
- Copies keep each object's emoji icon, and a file in an object's text is copied with it. See [Moving objects between spaces](docs/user/move.md).
- A backup of the Bin objects is written before a permanent delete. See [Moving objects between spaces](docs/user/move.md).
- The configuration file is created on the first run, and a profile takes its URL from the `[backend]` section. See [Configuration](docs/user/config.md).
- Requests to Anytype are paced, and a rate-limited request is retried after a wait that honours the server's `Retry-After` header. See [Configuration](docs/user/config.md).
