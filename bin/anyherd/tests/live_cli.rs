//! Live checks of the two read-only commands: `anyherd list --filter` and
//! `anyherd move --dry-run`. Each test runs the built binary against the scratch
//! spaces, as a user runs it, and reads what it prints. Nothing is written to
//! Anytype.
//!
//! Ignored by default. Load the live environment first (docs/LIVE-TESTS.md):
//!   . .\scripts\live-env.ps1        (bash or zsh: . ./scripts/live-env.sh)
//!   . .\scripts\live-fixtures.ps1   (bash or zsh: . ./scripts/live-fixtures.sh)
//!   cargo test -p anyherd --test live_cli -- --ignored --test-threads=1
//!
//! A test whose variable is unset is skipped, with a SKIPPED line.

use std::path::PathBuf;
use std::process::{Command, Output};

type Failure = Box<dyn std::error::Error>;
type TestResult = Result<(), Failure>;

/// The scratch spaces by name, as `scripts/live/probe_anytype.py` finds them. The names come
/// from the environment, so each developer can use their own scratch spaces.
fn source_name() -> String {
    std::env::var("ANYHERD_TEST_SPACE_NAME").unwrap_or_else(|_| "anyherd-test-source".into())
}

fn target_name() -> String {
    std::env::var("ANYHERD_TARGET_SPACE_NAME").unwrap_or_else(|_| "anyherd-test-target".into())
}

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .map_err(|_| format!("{name} is unset: load the live environment, see docs/LIVE-TESTS.md"))
}

/// A config file that points the binary at the live URL. Each test gets its own
/// file, and the user's own config is never read, so it cannot change the result.
fn config_file(test: &str) -> Result<PathBuf, Failure> {
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let dir = std::env::temp_dir().join(format!("anyherd-live-cli-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("config.toml");
    std::fs::write(
        &path,
        format!(
            "[backend]\nkind = \"http\"\nurl = \"{url}\"\napi_version = \"2025-11-08\"\nprod = false\n"
        ),
    )?;
    Ok(path)
}

fn anyherd(config: &PathBuf, args: &[&str]) -> Result<Output, Failure> {
    Ok(Command::new(env!("CARGO_BIN_EXE_anyherd"))
        .arg("--config")
        .arg(config)
        .args(args)
        .output()?)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Runs `anyherd list --filter <filter>` and returns its output, which must succeed.
fn list(config: &PathBuf, filter: &str) -> Result<String, Failure> {
    let output = anyherd(config, &["list", "--filter", filter])?;
    assert!(
        output.status.success(),
        "list {filter:?} failed: {}",
        text(&output.stderr)
    );
    Ok(text(&output.stdout))
}

fn non_empty_lines(output: &str) -> Vec<&str> {
    output.lines().filter(|line| !line.is_empty()).collect()
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn list_by_name_prints_the_fixture_once_with_its_space() -> TestResult {
    if skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_API_KEY",
        "ANYHERD_BACKUP_ROOT",
    ]) {
        return Ok(());
    }
    let config = config_file("list-name")?;
    let backup_root = required("ANYHERD_BACKUP_ROOT")?;

    let found = list(&config, "name:anyherd-fixture-backup-root")?;
    let source = source_name();

    assert_eq!(
        non_empty_lines(&found),
        vec![format!(
            "{source}\t{backup_root}\tanyherd-fixture-backup-root"
        )],
        "one line, in the source space"
    );
    Ok(())
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn list_with_a_type_term_resolves_the_type_in_each_space() -> TestResult {
    if skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY", "ANYHERD_BIN_ROOT"]) {
        return Ok(());
    }
    let config = config_file("list-type")?;
    let root = required("ANYHERD_BIN_ROOT")?;

    let found = list(&config, "type:task name:anyherd-fixture-bin-root")?;
    let source = source_name();

    assert_eq!(
        non_empty_lines(&found),
        vec![format!("{source}\t{root}\tanyherd-fixture-bin-root")]
    );
    Ok(())
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn list_archived_shows_the_bin_and_the_active_list_does_not() -> TestResult {
    if skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_API_KEY",
        "ANYHERD_BIN_TARGET",
    ]) {
        return Ok(());
    }
    let config = config_file("list-archived")?;
    let bin_target = required("ANYHERD_BIN_TARGET")?;

    let in_bin = list(&config, "archived name:anyherd-fixture-bin-target")?;
    let active = list(&config, "name:anyherd-fixture-bin-target")?;

    let source = source_name();
    assert_eq!(
        non_empty_lines(&in_bin),
        vec![format!(
            "{source}\t{bin_target}\tanyherd-fixture-bin-target"
        )],
        "the Bin lists the archived fixture"
    );
    assert!(
        non_empty_lines(&active).is_empty(),
        "the active list leaves out the archived fixture"
    );
    Ok(())
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn list_refuses_a_type_that_no_space_has() -> TestResult {
    if skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let config = config_file("list-no-type")?;

    let output = anyherd(&config, &["list", "--filter", "type:anyherd-no-such-type"])?;

    assert!(!output.status.success(), "a missing type is an error");
    assert!(
        !text(&output.stderr).trim().is_empty(),
        "the error is printed"
    );
    Ok(())
}

/// The dry run's plan: the header, the counts, the root as selected, and no ids
/// (they are shown only with `--show-ids`).
fn check_dry_run_plan(plan: &str, root: &str, bin_target: &str) {
    let (source, target) = (source_name(), target_name());
    assert!(
        plan.contains(&format!(
            "Dry run from \"{source}\" to \"{target}\". Nothing is written."
        )),
        "the header names both spaces: {plan}"
    );
    assert!(
        plan.contains("Ready: 1 object to move."),
        "one object moves: {plan}"
    );
    assert!(
        plan.contains("  anyherd-fixture-bin-root  task  selected"),
        "the root moves as selected: {plan}"
    );
    assert!(
        !plan.contains(root),
        "ids stay out of the plan without --show-ids: {plan}"
    );
    assert!(
        plan.contains("In the source Bin, not moved: 1"),
        "the archived link is left out: {plan}"
    );
    assert!(
        !plan.contains(bin_target),
        "its id stays out without --show-ids: {plan}"
    );
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn dry_run_plans_the_root_by_name_and_writes_nothing() -> TestResult {
    if skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_API_KEY",
        "ANYHERD_BIN_ROOT",
        "ANYHERD_BIN_TARGET",
    ]) {
        return Ok(());
    }
    let config = config_file("dry-run-names")?;
    let root = required("ANYHERD_BIN_ROOT")?;
    let bin_target = required("ANYHERD_BIN_TARGET")?;
    let (source, target) = (source_name(), target_name());
    let target_filter = format!("space:\"{target}\"");
    let target_before = list(&config, &target_filter)?;

    let output = anyherd(
        &config,
        &[
            "move",
            "--from",
            &source,
            "--to",
            &target,
            "--dry-run",
            &root,
        ],
    )?;

    assert!(
        output.status.success(),
        "the dry run runs: {}",
        text(&output.stderr)
    );
    check_dry_run_plan(&text(&output.stdout), &root, &bin_target);
    assert_eq!(
        list(&config, &target_filter)?,
        target_before,
        "the target is unchanged by a dry run"
    );
    assert!(
        non_empty_lines(&list(
            &config,
            &format!("{target_filter} name:anyherd-fixture-bin-root")
        )?)
        .is_empty(),
        "no copy of the root exists in the target"
    );
    Ok(())
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn dry_run_accepts_space_ids_as_well_as_names() -> TestResult {
    if skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
        "ANYHERD_BIN_ROOT",
    ]) {
        return Ok(());
    }
    let config = config_file("dry-run-ids")?;
    let root = required("ANYHERD_BIN_ROOT")?;
    let source_id = required("ANYHERD_TEST_SPACE")?;
    let target_id = required("ANYHERD_TARGET_SPACE")?;

    let output = anyherd(
        &config,
        &[
            "move",
            "--from",
            &source_id,
            "--to",
            &target_id,
            "--dry-run",
            &root,
        ],
    )?;

    assert!(output.status.success(), "{}", text(&output.stderr));
    let plan = text(&output.stdout);
    let (source, target) = (source_name(), target_name());
    assert!(
        plan.starts_with(&format!("Dry run from \"{source}\" to \"{target}\"")),
        "ids resolve to the same spaces as names: {plan}"
    );
    Ok(())
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn a_move_without_confirm_is_refused_before_any_write() -> TestResult {
    if skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY", "ANYHERD_BIN_ROOT"]) {
        return Ok(());
    }
    let config = config_file("no-confirm")?;
    let root = required("ANYHERD_BIN_ROOT")?;

    let (source, target) = (source_name(), target_name());
    let output = anyherd(
        &config,
        &["move", "--from", &source, "--to", &target, &root],
    )?;

    assert!(!output.status.success(), "a move without --confirm fails");
    assert!(
        text(&output.stderr).contains("Add --confirm"),
        "the refusal asks for the typed count: {}",
        text(&output.stderr)
    );
    Ok(())
}

#[test]
#[ignore = "needs the live environment and a running Anytype (docs/LIVE-TESTS.md)"]
fn dry_run_refuses_a_space_that_does_not_exist() -> TestResult {
    if skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY", "ANYHERD_BIN_ROOT"]) {
        return Ok(());
    }
    let config = config_file("dry-run-unknown")?;
    let root = required("ANYHERD_BIN_ROOT")?;

    let output = anyherd(
        &config,
        &[
            "move",
            "--from",
            &source_name(),
            "--to",
            "anyherd-no-such-space",
            "--dry-run",
            &root,
        ],
    )?;

    assert!(!output.status.success(), "an unknown target is an error");
    assert!(
        text(&output.stderr).contains("no space is named or has the id anyherd-no-such-space"),
        "{}",
        text(&output.stderr)
    );
    Ok(())
}

fn skip_unless_set(names: &[&str]) -> bool {
    use std::io::Write as _;
    let missing: Vec<&str> = names
        .iter()
        .copied()
        .filter(|name| std::env::var(name).map_or(true, |value| value.is_empty()))
        .collect();
    if missing.is_empty() {
        return false;
    }
    let _ = writeln!(
        std::io::stderr(),
        "SKIPPED, not set: {} (docs/LIVE-TESTS.md)",
        missing.join(", ")
    );
    true
}
