//! Helpers shared by the backend live tests (docs/LIVE-TESTS.md, ADR-0020).

/// Prints why a live test is skipped and returns true when one of `names` is unset
/// or empty. The line goes to stderr, so it shows without `--nocapture`.
pub fn skip_unless_set(names: &[&str]) -> bool {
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
