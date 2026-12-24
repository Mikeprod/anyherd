# Anyherd: design

This file describes the system as it is built. It does not record how it got there.

- **Decisions** are in `docs/adr/`. Each section below links the records that govern it.
  The index is `docs/adr/README.md`.
- **Status and plans** are in `docs/ROADMAP.md`: what is built, what is waiting, and what
  has not run live.
- **API facts** are in `docs/API-REFERENCE.md` (every route the code uses, and where the backend
  differs from the spec) and `docs/API-NOTES.md` (live evidence). Every route has an entry in
  the reference (CLAUDE.md rule 6).
- **Open questions** are in `docs/OPEN-QUESTIONS.md`, with the same numbers the code comments use.
- Items marked **[verify]** are not confirmed. Do not implement against them until
  `docs/API-NOTES.md` records the answer.

Sections keep their numbers, so references such as "section 7, step 2" stay valid.

## 1. Goals and non-goals

Goals

- Keyboard-driven browsing of spaces, types and objects.
- Filtering by type, property, name and text, with a visible filter bar.
- Multi-select and bulk actions: edit a property, move, delete from the Bin.
- Move objects between spaces, carrying their dependencies, with a review step before
  anything changes (ADR-0008).
- Every destructive operation is previewed, logged, backed up, and gated on a passing
  verify (ADR-0017, ADR-0018, ADR-0019).

Non-goals (v1)

- Editing object bodies in the TUI.
- Real-time sync with the desktop app.
- Multi-user or remote access.
- Windows support is best-effort; Linux and macOS are the targets.
- CI/CD pipelines are in scope from 2026-12-12, as ADR-0033 records; it amends ADR-0022, which deferred CI until after v1. GitHub Actions runs the checks in section 10 on pull requests and on `main`. A `v*.*.*` tag builds binaries for Linux (x86-64, musl and ARM), macOS (Intel and Apple silicon) and Windows, publishes them as a GitHub Release with a software bill of materials and build provenance, and then publishes the six crates to crates.io. The docs site is deployed from `main`, and a nightly build and a weekly dependency audit run on a schedule. See `docs/RELEASE.md` and ADR-0039. The live `#[ignore]` tests never run in CI.

## 2. Architecture

The UI never talks to Anytype directly.

```
anyherd/
  crates/
    core/      domain types, filter language, move planner (pure, no IO)
    backend/   Backend trait and the HTTP implementation
    move/      move executor, move log, backup, and the copy run
    cli/       command-line library: list, move, profiles, setup, config (no TUI, ADR-0035)
    tui/       ratatui app: state, update loop, rendering, runtime
  bin/anyherd/ main.rs: the command-line parsing; wires the CLI and the TUI together
  docs/        this design, the decision records, the roadmap, the API reference and notes, user docs
```

Dependencies point one way: `tui -> move -> backend -> core` and `cli -> move -> backend
-> core`. The binary may depend on `cli` and `tui`. `cli` never depends on `tui`
(ADR-0035). `core` depends on no internal crate. The rules are checked by
`scripts/check_architecture.py` (ADR-0001, ADR-0035).

**Backend.** The `Backend` trait is in `crates/backend/src/lib.rs`, which is the source
of truth for its methods. The methods are grouped as follows. The list is a summary; the trait has more methods.

- Reads: spaces, object lists (with paging), the Bin of a space, types, properties, one
  object's values, one object as the planner needs it, whether an object is archived, and
  Markdown reads.
- Writes: creating and archiving objects, setting property values, writing blocks, placing
  body links, creating and archiving types and properties, creating templates, copying
  files, and creating collections and queries.

Methods return futures without `async-trait`. The HTTP implementation is `HttpBackend`.
Every request sends `Anytype-Version: 2025-11-08`, which is mandatory on the routes tested
live (ADR-0002). The desktop app listens on `127.0.0.1:31009`, the headless server on
`127.0.0.1:31012`. A gRPC backend is not built (ADR-0002).

Errors: `thiserror` in the libraries, `anyhow` in the binary. The TUI library returns
`TuiError` (ADR-0024). Backend errors reach the UI as text, and copy and move errors name
their objects from a lookup (ADR-0031).

Crates in use are the approved list (ADR-0003).

## 3. Domain model

The types below are in `anyherd-core`, `crates/core/src/lib.rs`.

```rust
pub struct Space { pub id: SpaceId, pub name: String }

pub struct ObjectType { pub key: String, pub name: String }
// The type row has no id in the spec, so the key identifies it (API-NOTES).

pub struct ObjectSummary {
    pub id: ObjectId,
    pub space: SpaceId,
    pub name: String,
    pub type_key: String,        // empty when the list row did not say
    pub template_for: Option<String>, // templates only: the type they apply to
    pub template_default: bool,       // templates only: default of their type
}
```

Notes have no name in the API. Their label is the first line of the body (ADR-0025).
Templates are their own kind and are not returned by the normal object search (ADR-0014).

Object values and outgoing references are read through the backend. The planner reads only
the node it is given (`ObjectNode`), so changes to how links are stored stay local
(ADR-0012).

## 4. Filter language

Space-separated terms, all ANDed. Unknown keys are errors, shown in the filter bar.

```
type:task  name:roadmap  -archived  space:Work  type=task
```

- `key:value` is a substring match; `key=value` an exact match; `-key:value` a negation.
- Values with spaces are quoted: `name:"road map"`.
- `type` is matched against type keys and names, with the ranking in ADR-0005.
- `archived` shows the Bin. `tag` and `status` parse but the bar rejects them until the API
  location of that data is confirmed (ROADMAP).
- The selection is always a subset of the visible objects. Bulk actions never act on hidden
  objects.

The same filter string drives the filter bar and `anyherd list --filter` (ADR-0005). The
parser is in `anyherd_core::filter` and is covered by table tests.

## 5. Screens and keybindings

Layout: three panes. Types sits under Spaces on the left.

```
+-----------+---------------------------+----------------------+
| Spaces    | Objects  [filter bar]     | Preview              |
| Types     |  > item one        task   |  name, props,        |
|           |  [x] item two      note   |  outgoing links      |
+-----------+---------------------------+----------------------+
| status bar: active profile, selection, ?=help (ADR-0027)     |
+--------------------------------------------------------------+
```

The Types pane starts with a Bin row, above the types. It shows even while types load or
fail (ADR-0007).

Keys

- `tab` / `shift-tab`: move focus between Spaces, Objects and Preview. Types is not in the cycle.
- `t`: focus the Types pane.
- `j` `k` / arrows: move in a list. In Preview they scroll a line at a time. `PgUp` `PgDn`
  scroll a page. The preview scroll resets when the selection changes.
- `/`: focus the filter bar. `esc` leaves it. Enter applies, Esc discards the draft.
- `space`: in Objects, toggle selection of the highlighted object; in Types, filter by the
  highlighted type; in Spaces and Preview, nothing. `a` selects all visible, `A` clears.
- `F`: clear the filter bar.
- `enter`: open detail.
- `e`: edit one property of the highlighted object. `g`: set one property on the selection.
  Both open the bulk edit flow (ADR-0028).
- `m`: move the selection to another space; starts the move wizard (section 7).
- `d`: delete the selection, with a typed count, outside the Bin.
- `l`: add the selection to a list.
- `R` and `D` in the Bin view: restore, and permanently delete, the selected Bin objects or
  the highlighted one (ADR-0007). Outside the Bin they show a notice.
- `L`: the move log viewer (ADR-0019).
- `p`: switch profile (ADR-0021). A prod profile asks for its name first.
- Clicking the move log path in the status line opens the file. The mouse is captured, so
  Shift-drag selects text in most terminals.
- `r`: reload from the backend.
- `?`: help overlay. `Ctrl+Q`: quit, on the main list only (ADR-0027).

Keys for the copy screen, the approval screen and the review are shown in those screens.
Their rules are in section 7.

### Command line

`anyherd move` runs the same planner and executor as the TUI, without the screens
(ADR-0006).

- `anyherd move --from <space> --to <space> <object-id>... --dry-run` prints the plan and
  writes nothing.
- Without `--dry-run`, it needs `--confirm N`, where N is the number of objects the plan
  moves.
- `--permanent` deletes the originals for good (ADR-0019). `--ids-file <path>` or
  `--ids-file -` reads the ids.
- `anyherd list [--filter <FILTER>]` lists objects, one tab-separated line each
  (space, id, name).

## 6. State and update loop

Elm-style. One `AppState`, one `Msg` enum, one pure `update(state, msg) -> (state, Vec<Cmd>)`.
Side effects run as `Cmd`s on tokio tasks and report back as `Msg`s. `render` is a pure
function of state. No IO in `update` or `render` (ADR-0004).

```rust
enum Msg {
    Key(KeyEvent),
    SpacesLoaded(Result<Vec<Space>, String>),
    ObjectsLoaded { /* space, type, generation, offset, result */ },
    CopyProgress { /* target, done, total */ },
    CopyFinished { /* target, log, result */ },
    // ...
}
```

The exact variants are in `crates/tui/src/update/msg.rs`.

## 7. Move flow

The planner (`anyherd_core::plan`) and the executor (`anyherd_move`) are separate. The
planner never performs IO. Step numbers are the ones the code comments cite, so keep them.

1. **Select.** Select objects, press `m`, then pick the target space.
2. **Plan.** The planner computes what moves, what is already in the target, and the
   dependencies that need a decision, each with a suggestion (ADR-0008). A dependency is
   suggested as Move, except a template reached through `source_object`, which has no
   default (ADR-0014). A reference is offered only where ADR-0009 allows it.
3. **Review.** A table lists each pending dependency with its origin space, type, suggested
   action and reason. Set Move, Reference or Drop per row, or in bulk. Each answer re-plans.
   Enter opens the approval for step 5, step 0, when a type or property must be created.
4. **Confirm.** A summary shows the counts of move, reference, drop and already present.
   The user types the number of objects to move. The typed count is the gate, as on the copy
   screen and in the bulk edit (ADR-0020). Typing the target name was tried and rejected.
5. **Execute,** in this order. Every question is asked before the first write (ADR-0010,
   ADR-0014, ADR-0015), in the order below. The run starts after the last answer, so a cancel
   writes nothing.
   0. **Types and properties.** For each type a moved object uses, and each type of a link
      target, the user approves any type or property the target must create. A type that
      cannot be created, or whose formats clash, is held out: its objects are not copied, the
      approval and the copy screen list them, and the rest of the move goes on. Creation uses
      `core::schema::creation_steps` and `backend::apply_schema_steps` (ADR-0010).
   1. **Custom types and relations** that move are created first, so properties resolve.
   2. **Templates** of the moved types are copied, or reused when the target has an identical
      one, with `template_for` set to the type key. A same-name template with different
      content is shown as a diff for the user to choose. The source default becomes the
      target default only when it is the source's default (ADR-0014, ADR-0015). A default that
      would replace a different target default is confirmed in its own dialog.
   2a. **Icon.** An emoji icon is copied with its object. Named and image icons are not copied
      yet (ADR-0013).
   2b. **File in a body.** A file block points at a file object. The file is a dependency with
      Move or Drop. A moved file is copied first, and the block is written with the copy's id
      (ADR-0013).
   3. **Files and media.** Each moved file is downloaded from the source and uploaded to the
      target. The copy gets a new id (ADR-0013), except that Anytype returns the existing file's id
      for the same bytes (ADR-0037). A moved file with a same-named target file of the same bytes
      is reused and not uploaded (logged `reuse`); one with other bytes is a duplicate the user
      answers (ADR-0037).
   4. **Objects.** Copies are created with `template: "none"`, with the body written as blocks,
      not markdown (ADR-0011). Each old id and new id is logged before the write that uses it
      (ADR-0016). An object already in the target with the same content is reused and logged as
      `reuse`. A moved object that duplicates a target object is listed on the copy screen, and
      the run refuses it until the user presses `c` (copy anyway) or `h` (hold it out). A
      confirmed object is copied even when the target holds an equal one (ADR-0037).
   5. **Collections** are created after their members, with `items` mapped through the id map
      (ADR-0013).
   6. **Queries** are recreated from their stored filters (ADR-0013).
   7. **Links.** Mentions and body links are rewritten to the copies, or dropped, and logged. A
      link from an object that stays in the source to a moved one is not rewritten across
      spaces, and its original is kept (ADR-0012).
   8. **Verify** re-reads the targets, compares values and body, and checks links, counts and
      collection members (ADR-0018). It runs once, after all copies and rewrites.
   9. **Source deletion** runs only after a passing verify, as the move action the user
      chose: archive into the source Bin (`m`, the default), delete for good (`P`), or keep the
      originals (`k`) (ADR-0019). Originals that a source object outside the move still links
      to are kept and reported.
6. **Report.** Success, or the first failure, with the path to the move log. The report has
   no rollback hint: rollback is not built (ADR-0019).

**Failure handling.** Each step is idempotent: re-running a move skips objects already in the
log as copied. On failure the run stops, keeps the source objects, and shows the log with the
message "nothing was deleted". Sources are never deleted after a failed verify. An unfinished
copy found on the next run is recovered as ADR-0016 describes.

**Move log.** JSON lines in `$XDG_DATA_HOME/anyherd/moves/`, one record per action, each
synced before its side effect, created with `create_new` (ADR-0016). The log viewer lists the
moves, newest first, and reads one log's records.

## 8. Safety rules

- Dry run is the default for every bulk action. Showing the plan is not optional.
- No move or delete without a typed confirmation. The command line uses `--confirm N`.
- Source deletion requires a passing verify in the same run (ADR-0018).
- A permanent delete is never the default. It is `P` on the copy screen and `--permanent` on
  the command line.
- A backup is always taken before a move and before a permanent delete. It has no off switch
  (ADR-0017).
- The API key is read from `ANYHERD_API_KEY` or a key file, never logged, and redacted in
  `tracing` output (ADR-0020, ADR-0021).
- Integration tests touch only the scratch space named in `ANYHERD_TEST_SPACE` (ADR-0020).

## 9. Configuration

`$XDG_CONFIG_HOME/anyherd/config.toml`. The first run writes the file with every value set.
A missing value stops Anyherd with an error naming the table and the key. The code has no
defaults for these values (ADR-0021).

```toml
default_profile = "prod"      # used without --profile; unset means [backend]

[backend]
kind = "http"                 # http | grpc (grpc is not built)
url = "http://127.0.0.1:31009"
api_version = "2025-11-08"    # [verify] the v2 header value; v1 is not supported (ADR-0023)
key_file = "~/.config/anyherd/key"

[profiles.test]
url = "http://127.0.0.1:31012"
key_file = "~/.config/anyherd/key_test"   # default: key_<name> next to config.toml

[profiles.prod]
url = "http://127.0.0.1:31009"
prod = true                   # switching to it asks for its name

[move]
default_on_missing_dependency = "ask"  # ask | move | reference | drop

[ui]
theme = "dark"
```

Key resolution: `ANYHERD_API_KEY` (default profile only), then the profile's key file, then
first-run pairing when stdin is a terminal (ADR-0021). A profile takes `url`, `kind`,
`api_version` and `prod` from `[backend]` unless it sets them. `key_file` is never inherited.

## 10. Testing strategy

| Layer | Tool | What |
|---|---|---|
| filter parser | unit, table tests | valid and invalid strings |
| planner | unit with an in-memory graph | cycles, already-in-target, decisions, re-plan |
| executor | unit with `FakeBackend` | ordering, idempotence, failure stops, verify gate |
| HTTP backend | request building, parsing, local test server | request shape, error mapping |
| TUI | `update` unit tests, `insta` snapshots | keys, focus, selection, wizard screens |
| end to end | scratch space, `#[ignore]` tests | a real move round trip |

Local checks are `scripts/check.ps1` (Windows PowerShell) and `scripts/check.sh`
(bash or zsh on Linux and macOS), which run the same steps: formatting, clippy with
`-D warnings` on all targets (ADR-0036), the test suite, the module-map drift check, the
layering check, the decision-record check (ADR-0022) and the link and anchor check of the
user docs (ADR-0034). The live `#[ignore]` tests run only on request, against the scratch
spaces (`docs/LIVE-TESTS.md`).

CI (`.github/workflows/ci.yml`) runs the local checks on every pull request and on `main`; the test job runs on Linux, Windows and macOS. Release (`.github/workflows/release.yml`) reruns CI on the tagged commit and then publishes the GitHub Release and the crates (ADR-0039). The release profile in `Cargo.toml` strips symbols and uses thin LTO for every shipped binary (ADR-0043).

## 11. Milestones

**V1** delivers section 1: browse, filter, select, bulk-edit, and move objects between spaces,
with review, verify, the move log, and the source deleted only after a passing verify (ADR-0023).
V1 ends with M7.

Milestone IDs, with their status in `docs/ROADMAP.md`:

- **M0** API spike: endpoints, link storage, ID behaviour. Findings in `docs/API-NOTES.md`; the routes are in `docs/API-REFERENCE.md`.
- **M1** Read-only TUI.
- **M2** Filtering and selection (ADR-0005).
- **M3** Bulk property edit (ADR-0028).
- **M4** Planner (ADR-0008).
- **M5** Executor on a scratch space: copy, links, verify, log (ADR-0011, 0012, 0018).
- **M5B** Body links and recovery of unfinished copies (ADR-0012, ADR-0016).
- **M6** Source deletion as the move action, and the log viewer (ADR-0019).
- **M7** Polish: help overlay, errors, performance on large spaces (ADR-0024, 0025, 0026).
- **M8** Create objects (after V1).
- **M9** Create properties (after V1; needs a spike; changes a type's definition).

Later work, not blocking V1, is listed in `docs/ROADMAP.md` under "After V1".

