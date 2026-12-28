# Developing Anyherd

This page lists what a developer needs on their machine, how to set it up on Windows, Linux or macOS, or in the dev container, and how to check the setup works. The design is in `docs/DESIGN.md`; the live tests are in `docs/LIVE-TESTS.md`.

## Tools

| Tool | Version | Needed for | Install |
| --- | --- | --- | --- |
| Rust toolchain: `rustup`, `cargo`, `rustc` | stable (Rust 1.99 was used for the last full run) | building, tests, clippy, fmt | [rustup.rs](https://rustup.rs). The repo's `rust-toolchain.toml` adds `rustfmt`, `clippy` and `llvm-tools-preview`. |
| C linker (Windows only) | MSVC build tools | linking on Windows | The "Desktop development with C++" workload of Visual Studio Build Tools. `rustup` offers it during install. |
| `cargo-insta` | 1.x | `cargo insta review` after an intentional UI change | `cargo binstall -y cargo-insta` (or `cargo install cargo-insta --locked`) |
| `cargo-llvm-cov` | 0.9 (0.9.4 was used) | line coverage (`scripts/coverage.*`) | `cargo binstall -y cargo-llvm-cov` (or `cargo install cargo-llvm-cov --locked`) |
| `cargo-deny` | 0.22 | the licence and advisory check in `docs/RELEASE.md` | `cargo binstall -y cargo-deny` (or `cargo install cargo-deny --locked`) |
| Python | 3.11 or newer | the drift, decision-record and link checks in `scripts/checks/check_*.py` | Windows: [python.org](https://www.python.org/downloads/) or `winget install Python.Python.3.13`. Linux and macOS: the system `python3`, or your package manager. |
| `uv` | any recent | runs ruff without a Python environment (`uv tool run ruff`) | [docs.astral.sh/uv](https://docs.astral.sh/uv/), or `python3 -m pip install --user uv` |
| `ruff` | 0.17.8 (the version CI runs) | Python lint and format of `scripts/` and `.devcontainer/`, settings in `pyproject.toml` | `uv tool install ruff==0.17.8` |
| `shellcheck` | any recent | shell lint, settings in `.shellcheckrc` | `sudo apt-get install shellcheck`, or `brew install shellcheck` |
| `shfmt` | any recent | shell format, settings in `.editorconfig` | `sudo apt-get install shfmt`, or `brew install shfmt` |
| `PSScriptAnalyzer` | 1.x | PowerShell lint, settings in `PSScriptAnalyzerSettings.psd1` | `Install-Module PSScriptAnalyzer -Scope CurrentUser` |
| PowerShell | 5.1 (built into Windows 10 and 11) | the `.ps1` scripts on Windows | Already installed. |
| bash, curl | any recent | the `.sh` scripts on Linux and macOS | Already installed on most systems. |
| Git | any recent | the repo, branches, commits | [git-scm.com](https://git-scm.com) |
| Anytype desktop app | current | the live integration tests only | [anytype.io](https://anytype.io). It must run on the same computer. |
| Docker | current | the dev container only | [docs.docker.com](https://docs.docker.com/get-docker/) |

You do not need the Anytype app to build, test or run the checks. Only the `#[ignore]` live tests call it.

The cargo tools below are installed with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), which downloads a prebuilt binary instead of compiling the tool. Install it once with `cargo install cargo-binstall --locked` (this step compiles). If a tool has no prebuilt binary for your platform, `cargo binstall` compiles it from source, as `cargo install` does. Without cargo-binstall, use `cargo install <tool> --locked` for each tool.

## Setup on Windows

1. Install rustup and the Visual Studio C++ build tools (see the table). Open a new PowerShell window afterwards.
2. From the repo root, install the two cargo tools:

   ```powershell
   cargo binstall -y cargo-insta cargo-llvm-cov
   ```

3. Check that Python is on the path as `python`. `scripts/check.ps1` calls `python`, not `python3`:

   ```powershell
   python --version
   ```

4. Check the setup:

   ```powershell
   cargo build --workspace
   powershell -ExecutionPolicy Bypass -File scripts\check.ps1
   ```

## Setup on Linux and macOS

1. Install rustup (`curl https://sh.rustup.rs -sSf | sh`) and restart the shell, or source `~/.cargo/env`.
2. Make sure `python3` (3.11 or newer), `curl` and `bash` are available. On macOS, `python3` may come from the Xcode command line tools.
3. Install the two cargo tools:

   ```sh
   cargo binstall -y cargo-insta cargo-llvm-cov
   ```

4. Check the setup:

   ```sh
   cargo build --workspace
   scripts/check.sh
   ```

`PYTHON` overrides the Python used by `check.sh`, `coverage.sh` and the live scripts, for example `PYTHON=python3.13 scripts/check.sh`.

## Dev container

`.devcontainer/` holds a container with every tool above except the Anytype app. It works with VS Code and the Dev Containers extension, or with the `devcontainer` CLI.

1. Open the repo and choose **Reopen in Container**.
2. The first start builds the image, adds Python 3.13, and runs `.devcontainer/post-create.sh`. That script installs `cargo-insta` and `cargo-llvm-cov`, which takes several minutes, then builds the workspace.
3. Run the checks inside the container:

   ```sh
   scripts/check.sh
   ```

The container cannot run the live tests. Anytype's local API listens on `127.0.0.1` on the host, which the container cannot reach. Run the live tests on the host, with the Windows or Unix steps above.

## What to run when

| Task | Command |
| --- | --- |
| Build | `cargo build --workspace` |
| Unit and snapshot tests | `cargo test --workspace` |
| All local checks | `scripts\check.ps1` or `scripts/check.sh` |
| Review changed UI snapshots | `cargo insta review` |
| Line coverage | `scripts\coverage.ps1` or `scripts/coverage.sh` |
| Live tests (only when asked) | see `docs/LIVE-TESTS.md` |

## Environment variables

| Variable | Used by | Default |
| --- | --- | --- |
| `PYTHON` | `check.sh`, `coverage.sh`, `live-env.sh`, `live-fixtures.sh`, `clear-live-fixtures.sh` | `python3` |
| `ANYHERD_URL` | live scripts and tests | `http://127.0.0.1:31009` |
| `ANYHERD_KEY_FILE` | live scripts and tests | `~/.config/anyherd/key` |
| `ANYHERD_TEST_SPACE_NAME`, `ANYHERD_TARGET_SPACE_NAME` | live probe | `anyherd-test-source`, `anyherd-test-target` |
| `ANYHERD_ENV_FILE` | live-env scripts | `.env.live` (optional, git-ignored; copy `.env.live.example`) |
| `ANYHERD_TEST_SPACE`, `ANYHERD_TARGET_SPACE` and the fixture variables | live tests | set by `live-env` and `live-fixtures` |

Never put the API key in a variable or a file in the repo. The live scripts read it from the key file.

## Keeping the pinned toolchain

`rust-toolchain.toml` uses `stable`, so everyone builds with the newest stable release. To pin a version for everyone, set `channel = "1.99.1"` (or any version you have tested) and commit the change in its own commit. Update `rust-toolchain.toml`, this page and the version in the table together.
