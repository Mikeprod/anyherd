//! Every settings file a release has written must still load (ADR-0050). `settings/` holds
//! the first-run file of each release.

use std::path::Path;

use anyherd_cli::config;

#[test]
fn every_sample_loads() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/settings");
    let mut seen = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let loaded = config::parse(&text).and_then(|config| config::validate(&config));
        assert!(loaded.is_ok(), "{}: {loaded:?}", path.display());
        seen += 1;
    }
    assert!(seen > 0, "no sample settings files");
}
