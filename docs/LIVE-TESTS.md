# Live tests

The live tests are the `#[ignore]` tests that call a running Anytype. CLAUDE.md
says to run them only when asked. This page is the setup and the run, for any
developer.

They write only to two scratch spaces that you create for them. Nothing else in
Anytype is touched, and the tests delete the objects they make.

## What you need

- The Anytype desktop app, running and signed in.
- A pairing key for Anyherd, written to `~/.config/anyherd/key` (the file the app
  writes when you pair). To pair again, run `anyherd auth`.
- Rust, Python 3.11 or newer, and a shell (see `docs/DEVELOPMENT.md`).

## Create the two scratch spaces

In the Anytype desktop app, create two empty spaces:

| Role | Name in Anytype (default) | Env var that holds the name |
| --- | --- | --- |
| Source (test space) | `anyherd-test-source` | `ANYHERD_TEST_SPACE_NAME` |
| Target | `anyherd-test-target` | `ANYHERD_TARGET_SPACE_NAME` |

The names must be unique: each name must match exactly one space. If you prefer
other names, set the two env vars to them before you load the environment. The
scripts then use your names.

Use these two spaces only for the tests. Do not give them a name that a real
space of yours has, and do not point the variables at a space with content you
need. The tests write and delete objects in both.

The scripts find each space by its name, and they never write an id into the
repository. Nothing else needs changing when you make the spaces.

A setup made before the rename (ADR-0041) has the old names `anyterm-test-source`
and `anyterm-test-target`. Either rename the two spaces in Anytype to the names
above, or keep the old names and set `ANYHERD_TEST_SPACE_NAME=anyterm-test-source`
and `ANYHERD_TARGET_SPACE_NAME=anyterm-test-target` before you load the environment.
The probe reports "No space named ..." for a name it cannot find.

## Load the environment

Run these from the repository root. Each step checks Anytype, then sets the
variables for the current shell. Sourcing (`.` in PowerShell and bash) keeps the
variables in your shell.

PowerShell (Windows):

```powershell
. .\scripts\live-env.ps1          # checks Anytype and the two spaces, sets the env
. .\scripts\live-fixtures.ps1     # creates or reuses the fixtures, sets 3 more vars
```

bash or zsh (Linux, macOS):

```bash
. ./scripts/live-env.sh           # checks Anytype and the two spaces, exports the env
. ./scripts/live-fixtures.sh      # creates or reuses the fixtures, exports 3 more vars
```

To keep your settings between sessions, copy `.env.live.example` to `.env.live` at
the repository root and change the lines you need. The file is git-ignored. Each line
is `NAME=value`, and only `ANYHERD_*` names are read. A variable already set in your
shell wins over the file, except the two space ids, which the probe always sets. Do not put the key in it: `ANYHERD_API_KEY` in the file is
refused, and the key stays in the key file.

`live-env` runs `scripts/live/probe_anytype.py`, which checks these in order and stops
at the first failure with a message that says what to do:

1. the key is present (`ANYHERD_API_KEY`, or the key file);
2. Anytype answers at `ANYHERD_URL` (default `http://127.0.0.1:31009`);
3. the key is accepted;
4. a space named `ANYHERD_TEST_SPACE_NAME` and one named
   `ANYHERD_TARGET_SPACE_NAME` each exist, once, and they are two different spaces.

The probe reads only. The key is never printed.

## Environment variables

| Variable | Default | Meaning |
| --- | --- | --- |
| `ANYHERD_URL` | `http://127.0.0.1:31009` | Anytype API address |
| `ANYHERD_KEY_FILE` | `~/.config/anyherd/key` | Key file, read when `ANYHERD_API_KEY` is not set |
| `ANYHERD_API_KEY` | from the key file | The key. Never print it or put it in a file in the repository |
| `ANYHERD_TEST_SPACE_NAME` | `anyherd-test-source` | Name of the source scratch space |
| `ANYHERD_TARGET_SPACE_NAME` | `anyherd-test-target` | Name of the target scratch space |
| `ANYHERD_TEST_SPACE` | set by `live-env` | Id of the source space, found by name |
| `ANYHERD_TARGET_SPACE` | set by `live-env` | Id of the target space, found by name |
| `PYTHON` | `python` (PowerShell), `python3` (bash) | Interpreter for the scripts |
| `ANYHERD_ENV_FILE` | `.env.live` | Optional file of `NAME=value` lines, read before the probe. See above |

Two notes for Windows:

- In bash on Windows, `python` can be a `.bat` shim that breaks the scripts. Set
  `PYTHON` to the real interpreter path, for example
  `PYTHON=/c/path/to/python.exe`.
- The Windows scripts use PowerShell 5.1 or later. The `.sh` scripts need bash or
  zsh and python3.

## Every run

Note the Anytype app version with each run: the file version of `Anytype.exe` (for
example `0.58.0.0`, under `%LOCALAPPDATA%\Programs\anytype`) and when the app was
started. The rate limit and other API behaviour can change between app versions
(`docs/API-NOTES.md`, "Rate limit, live"). Record the version in the run's entry in
`docs/API-NOTES.md`, "Live test runs (history)".

Each block is one shell session. Environment variables do not carry over between
sessions, so load them in the same session as the tests.

PowerShell (Windows):

```powershell
. .\scripts\live-env.ps1
. .\scripts\live-fixtures.ps1
cmd /c "cargo test --workspace --no-fail-fast -- --ignored --test-threads=1 > live-out.txt 2>&1"
Select-String -Path live-out.txt -Pattern 'test result|FAILED|panicked' | ForEach-Object { $_.Line }
```

bash or zsh (Linux, macOS):

```bash
. ./scripts/live-env.sh
. ./scripts/live-fixtures.sh
cargo test --workspace --no-fail-fast -- --ignored --test-threads=1 > live-out.txt 2>&1
grep -E 'test result|FAILED|panicked' live-out.txt
```

Run serially (`--test-threads=1`). Several tests share the scratch spaces and the
copy lock.

Write the output to a file, and read the result from it. Piping cargo's output
straight into a shell can hide the test lines, so the file is the reliable record.

A live test whose variable is unset is skipped, and the run prints a line that starts
with `SKIPPED, not set:` and names the variables (ADR-0020). The test still counts as
ok, so check the run for that line:

```bash
grep SKIPPED live-out.txt
```

A variable that names a space which does not exist is not a skip. The test fails with
the API's error. Load the environment with `live-env` first: its probe reports a missing
space by name before any test runs.

## Slow tests

Writes are paced at one per second after the first 60 (`docs/API-NOTES.md`, "Rate
limit, live"). A test that writes many objects is therefore slow: each create and
each delete takes about a second. These are marked **SLOW** in the table below, so
they can be run on their own:

```powershell
. .\scripts\live-env.ps1
. .\scripts\live-fixtures.ps1
cargo test -p anyherd-backend --test live_paging -- --ignored --nocapture
```

```bash
. ./scripts/live-env.sh
. ./scripts/live-fixtures.sh
cargo test -p anyherd-backend --test live_paging -- --ignored --nocapture
```

- `live_paging`: about 2.5 minutes at the default 101 objects. For the full timing
  run with 500, set `ANYHERD_BENCH_COUNT=500` first (about 16 minutes).
- `live_rate_limit`: about 2.5 minutes for the read benchmark, plus the write
  probe. Run it alone with
  `cargo test -p anyherd-backend --test live_rate_limit -- --ignored --nocapture`.

## Expected result

The live suite is the 61 `#[ignore]` tests in the table below. Each has a reason
in its `#[ignore = "..."]` attribute that names the variables it needs.

A full run passes when the output ends with `test result: ok` for every test
binary, and the count of passed tests matches the table. Results from earlier runs,
with the dates and the branches they ran on, are in `docs/API-NOTES.md`, "Live test
runs".

| Test file | Tests |
| --- | --- |
| `bin/anyherd/tests/live_cli.rs` | 8 |
| `crates/backend/tests/live.rs` | 1 |
| `crates/backend/tests/live_links.rs` | 1 |
| `crates/backend/tests/live_paging.rs` (**SLOW**, about 2.5 minutes: timing benchmark; writes `ANYHERD_BENCH_COUNT` objects, default 101, then deletes them) | 1 |
| `crates/backend/tests/live_rate_limit.rs` (the read test: 500 unpaced reads, fails on any 429; the write test is **SLOW**, several minutes, and is the only place a 429 is expected) | 2 |
| `crates/backend/tests/live_schema.rs` | 3 |
| `crates/backend/tests/live_types.rs` | 1 |
| `crates/backend/tests/live_write.rs` | 1 |
| `crates/move/tests/live_backup.rs` | 1 |
| `crates/move/tests/live_bin.rs` | 2 |
| `crates/move/tests/live_body_cross.rs` | 3 |
| `crates/move/tests/live_body_link.rs` | 1 |
| `crates/move/tests/live_crash.rs` | 3 |
| `crates/move/tests/live_decisions.rs` | 4 |
| `crates/move/tests/live_delete.rs` | 1 |
| `crates/move/tests/live_file_reuse.rs` | 1 |
| `crates/move/tests/live_file_upload.rs` | 1 |
| `crates/move/tests/live_files.rs` | 3 |
| `crates/move/tests/live_kinds.rs` | 3 |
| `crates/move/tests/live_list_after_delete.rs` | 1 |
| `crates/move/tests/live_mention.rs` | 2 |
| `crates/move/tests/live_move.rs` | 1 |
| `crates/move/tests/live_reuse.rs` | 2 |
| `crates/move/tests/live_templates.rs` | 3 |
| `crates/move/tests/live_verify.rs` | 1 |
| `crates/tui/src/runtime/live_tests/bin_actions_live.rs` | 2 |
| `crates/tui/src/runtime/live_tests/copy_live.rs` | 3 |
| `crates/tui/src/runtime/live_tests/edit_live.rs` | 1 |
| `crates/tui/src/runtime/live_tests/log_live.rs` | 1 |
| `crates/tui/src/runtime/live_tests/permanent_live.rs` | 1 |
| `crates/tui/src/runtime/live_tests/preview_live.rs` | 2 |
| Total | 61 |

Each test deletes the objects it made, with a sweep by name marker and then a
permanent delete. Objects that were in the scratch spaces before a run are not
touched. Still, check the spaces before a run, and delete anything you do not need.

## Fixtures

`scripts/live-fixtures.ps1` (or `live-fixtures.sh`) makes these objects in the
source space, and reuses them by name when they already exist.

| Env var | Object name | What it is |
| --- | --- | --- |
| `ANYHERD_BACKUP_ROOT` | `anyherd-fixture-backup-root` | An ordinary task, the root of the backup test. |
| `ANYHERD_BIN_TARGET` | `anyherd-fixture-bin-target` | A task archived into the Bin. |
| `ANYHERD_BIN_ROOT` | `anyherd-fixture-bin-root` | A task whose body mentions the archived task. |

The fixtures script looks only at the first 100 objects of each list. If a space
holds more objects with a fixture name, the tests that look a fixture up by name
will see more than one and fail. Keep one copy of each fixture in the source space.

If a fixture is permanently deleted by hand, its id returns `410`. Run the
fixtures script again to make a new one.

To remove the fixtures, run the clear script after loading the environment. Without
a flag it only lists the `anyherd-fixture-*` objects in the source space, active and
in the Bin:

```bash
./scripts/clear-live-fixtures.sh          # list only
./scripts/clear-live-fixtures.sh --yes    # delete permanently
```

```powershell
.\scripts\clear-live-fixtures.ps1         # list only
.\scripts\clear-live-fixtures.ps1 -Yes    # delete permanently
```

It refuses any space other than the one `live-env` verified, and touches only
objects whose name starts with `anyherd-fixture-`. The deletion is permanent. The
fixtures script makes them again on the next run.

## Troubleshooting

The probe's messages name the cause. Each one is printed once, and the scripts stop.

- **`Anytype is not answering at ...`**: the desktop app is not running, or
  `ANYHERD_URL` is wrong. Start the app. If it listens on another address, set
  `ANYHERD_URL`.
- **`No key at ...`**: the app has not been paired on this machine. Run `anyherd auth`,
  or set `ANYHERD_KEY_FILE` to the key file.
- **`rejected the key (HTTP 401)` or `(HTTP 403)`**: the key is wrong or was revoked.
  Run `anyherd auth` again.
- **`No space named '...'`**: create an empty space with that name, or set
  `ANYHERD_TEST_SPACE_NAME` or `ANYHERD_TARGET_SPACE_NAME` to the name of your space.
- **`N spaces are named '...'`**: two spaces share a scratch name. Rename or remove
  the extra one. Each name must match one space.
- **`are the same space`**: the source and target names point at one space. Use two
  different spaces.
- **`ANYHERD_TEST_SPACE is not the source scratch space`** (from the fixtures or clear
  script): load the environment again with `live-env`. Do not set the id by hand.
- **A test fails on a type that already exists**: an earlier run left schema in the
  target space. Look for `move_live_*` types in both spaces, and delete them by hand
  after checking the names. Probe keys are stamped per run, so only leftovers from
  earlier runs need deleting.

## Known gaps

- Reading an archived **file** (its bytes) for the Bin backup is live-tested
  (`live_files.rs`).
- Permanent delete of Bin objects is live-tested only on a probe the test creates
  and archives itself (`bin_actions_live.rs`).
- The `403 not_created_by_this_key` response for an object made in the app is
  checked by hand, not by a test. `docs/API-NOTES.md` records the body.
- The fixtures are recreated by `scripts/live-fixtures.ps1` (or `.sh`) on each run.
