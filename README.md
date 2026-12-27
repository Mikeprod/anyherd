<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/brand/anyherd-lockup-white.svg">
    <img src="docs/media/brand/anyherd-lockup-ink.svg" alt="Anyherd" width="398">
  </picture>
</h1>

**Round up your Anytype objects.**
A fast, keyboard-driven terminal app for [Anytype](https://anytype.io).
Browse, filter, bulk-edit and move objects between spaces, with a dry run before each bulk change and a backup before every move.

Unofficial. Not affiliated with Anytype.

[![CI](https://github.com/Mikeprod/anyherd/actions/workflows/ci.yml/badge.svg)](https://github.com/Mikeprod/anyherd/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/Mikeprod/anyherd?color=FF6B0F)](https://github.com/Mikeprod/anyherd/releases)
[![crates.io](https://img.shields.io/crates/v/anyherd?color=FF6B0F)](https://crates.io/crates/anyherd)
![Anytype API v2](https://img.shields.io/badge/Anytype%20API-v2-10192B)
![Rust stable](https://img.shields.io/badge/Rust-stable-10192B?logo=rust&logoColor=white)
![Licence MIT](https://img.shields.io/badge/licence-MIT-10192B)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-10192B)

[Quick start](#quick-start) · [Keys](docs/user/keys.md) · [Safety](#safe-by-design) · [User guide](docs/user/index.md) · [Developing](#for-developers) · [Contributing](#contributing)

</div>

---

Anyherd was called **anyterm** before version 0.2.0. If you used it, see [Coming from anyterm](docs/user/install-and-pair.md#coming-from-anyterm).

## Why Anyherd

- **Browse** the spaces, types and objects of Anytype in one screen, with a Markdown preview of the selected object.
- **Filter** with one short syntax, in the app and on the command line: `type:task -archived`.
- **Select and edit in bulk**: change a property on many objects at once, after a dry run that counts them.
- **Move safely** between spaces, with the objects each one links to. You review the plan, then choose to move (archive the originals), delete them for good, or only copy.
- **Script it**: `anyherd list` and `anyherd move` print plain text and read ids from a pipe.

## Preview

The terminal app is three panes and a filter bar. Press `?` for every key.

```text
┌ Spaces ──────┐╔ Objects ═════════════════════╗┌ Preview ─────────────────────┐
│> Work        │║/ to filter                   ║│Write the spike               │
│  Personal    │║> [ ] [T] Write the spike     ║│o1  ·  space s1               │
│              │║  [ ] [T] (untitled)          ║│                              │
│              │║                              ║│Done: [ ]                     │
│              │║                              ║│Links to: Task two            │
└──────────────┘║                              ║│Linked from: Project Alpha    │
┌ Types ───────┐║                              ║│                              │
│  Bin         │║                              ║│Description: Write the spike. │
│  Task        │║                              ║│                              │
│  Note        │║                              ║│First check the API.          │
└──────────────┘╚══════════════════════════════╝└──────────────────────────────┘
 m move highlighted to other space | ?=help                     object count: 2
```

### Demos

<details>
<summary>Watch the demos</summary>

**The terminal app: browse, filter, select, and open the move review**

![The terminal app: browse, filter, select, and open the move review](docs/media/tui.gif)

**A complete move in the terminal app: select, choose the target, review, copy**

![A complete move in the terminal app: select, choose the target, review, copy](docs/media/move.gif)

**The command line: list objects and a dry run of a move**

![The command line: list objects and a dry run of a move](docs/media/cli.gif)

</details>





## Install

You need the **Anytype desktop app** running on the same computer.

Install from crates.io, with the **Rust toolchain** (stable, from [rustup](https://rustup.rs)):

```sh
cargo install anyherd
```

Or download a prebuilt binary from the [latest release](https://github.com/Mikeprod/anyherd/releases). Binaries are published for Linux (x86-64, a static musl build, and ARM), macOS (Intel and Apple silicon) and Windows, with `SHA256SUMS.txt`, a software bill of materials and build provenance attestations.

To build from source, clone the repository and run `cargo install --path bin/anyherd`.

## Quick start

```sh
anyherd auth        # approve the request in the Anytype app, then type the 4-digit code
anyherd             # open the terminal app
```

On the command line:

```sh
anyherd list --filter "type:task -archived"
anyherd move --from Work --to Personal --dry-run obj-id-1 obj-id-2
```

Run the move again with `--confirm <N>` (the count the dry run prints) to do it.

## Keys at a glance

| Key | Does |
|---|---|
| `tab` / `shift+tab` | Move between Spaces, Objects and Preview |
| `/` | Filter the list (`enter` applies, `esc` leaves) |
| `space` | Select or deselect an object (on a type: filter by it) |
| `a` / `A` | Select all visible / clear the selection |
| `e` / `g` | Edit a property of the highlighted object / of every selected object |
| `m` | Move the selected objects to another space |
| `L` | Open the move log |
| `?` | Show every key |
| `ctrl+q` | Quit (from the main list) |

The full list, with the Bin, the review and the copy screen, is in [Keys](docs/user/keys.md).

## Safe by design

Moving and deleting objects is the risky part, so Anyherd is built around it:

- **Dry run first.** A move with no `--confirm` writes nothing. In the app, the review screen shows the whole plan before you continue.
- **A backup before any copy.** The originals are written to a backup file first. If the backup cannot be written and checked, no object is copied or removed. This cannot be turned off.
- **Every copy is checked.** Before an original is archived, its copy's name, type, property values and text are compared with it. A mismatch stops the original from being touched.
- **Archive by default.** Originals go to the source space's Bin, where you can restore them. Deleting for good (`P` in the app, `--permanent` on the command line) needs a typed count.
- **A log of every run** in the moves folder: `%USERPROFILE%\.local\share\anyherd\moves` on Windows, `$XDG_DATA_HOME/anyherd/moves` (or `~/.local/share/anyherd/moves`) elsewhere.
- **Secrets stay secret.** The API key is read from the environment or a key file, and it is redacted in logs.

Read [Moving objects between spaces](docs/user/move.md) before your first move, and use a test space.

## Documentation

| Guide | For |
|---|---|
| [Install and pair](docs/user/install-and-pair.md) | Setting up the Anytype connection |
| [Configuration](docs/user/config.md) | The config file, profiles and their keys |
| [The terminal app](docs/user/tui.md) | The screen, panes and status bar |
| [Keys](docs/user/keys.md) | Every key, by screen |
| [Filters](docs/user/filters.md) | The filter syntax |
| [Command line](docs/user/cli.md) | `auth`, `list`, `move` and `profile` |
| [Moving objects](docs/user/move.md) | What a move copies, checks and removes |
| [Troubleshooting](docs/user/troubleshooting.md) | Messages and their fixes |
| [Glossary](docs/user/glossary.md) | Spaces, types, the Bin and other terms |

## For developers

Anyherd is a Cargo workspace. The dependencies point one way, so the UI never talks to Anytype directly:

```text
bin/anyherd  ──►  tui  ──►  move  ──►  backend  ──►  core
             └──►  cli  ──►  move  ──►  backend  ──►  core
```

| Crate | Holds |
|---|---|
| `core` | Domain types, the filter language and the move planner. Pure: no I/O |
| `backend` | The `Backend` trait and the HTTP implementation (Anytype API v2) |
| `move` | The move executor, move log, backup, and the copy run |
| `cli` | The command line as a library: `list`, `move`, `profile`, `auth` |
| `tui` | The ratatui app: state, update loop, rendering, runtime |
| `bin/anyherd` | `main.rs`, which wires the CLI and the TUI together |

### Build and check

```sh
cargo build --workspace
cargo test --workspace                     # unit and snapshot tests, no Anytype needed
cargo clippy --workspace -- -D warnings
cargo fmt --all --check
scripts/check.sh                           # or scripts\check.ps1 on Windows: all of the above, plus the doc checks
```

Snapshot tests use [insta](https://insta.rs): after an intentional UI change, run `cargo insta review`. Coverage: `scripts/coverage.sh` (needs `cargo-llvm-cov`).

Live integration tests are `#[ignore]`. They need the Anytype desktop app, and `ANYHERD_TEST_SPACE` set to a **scratch** space. They never run in CI and never touch a real space. See [`docs/LIVE-TESTS.md`](docs/LIVE-TESTS.md).

### Where to read next

- [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md): toolchain setup for Windows, Linux and macOS. The dev container is in [`.devcontainer/`](.devcontainer/devcontainer.json).
- [`docs/DESIGN.md`](docs/DESIGN.md): the architecture and the safety rules. Each crate's part is in its own design: [core](crates/core/DESIGN.md), [backend](crates/backend/DESIGN.md), [move](crates/move/DESIGN.md), [cli](crates/cli/DESIGN.md) and [tui](crates/tui/DESIGN.md).
- [`docs/adr/`](docs/adr/README.md): one record per decision.
- [`docs/MODULES.md`](docs/MODULES.md): where each module and function lives.
- [`docs/API-REFERENCE.md`](docs/API-REFERENCE.md): the Anytype routes the backend uses, and where it differs from the spec.
- [`docs/API-NOTES.md`](docs/API-NOTES.md): live evidence, spike results and open questions for the API.
- [`docs/ROADMAP.md`](docs/ROADMAP.md): status of milestones M0 to M7 and the open manual checks.
- [GitHub milestones](https://github.com/Mikeprod/anyherd/milestones): what is planned next, by release.

## Status

The terminal app, filters, bulk property edit, move with backup and verify, the Bin, the move log and the command line are built and tested. The remaining manual checks are recorded in [`docs/ROADMAP.md`](docs/ROADMAP.md). Planned, not built yet (see the GitHub milestones): backup commands, restore from a backup, export of spaces, and creating objects.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first: it covers the checks to run, the changelog rule and the sign-off (DCO) that every commit needs. Report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Licence

Anyherd is released under the [MIT licence](LICENSE). Unofficial. Not affiliated with Anytype.

Made by [Mikeprod](https://github.com/Mikeprod).
