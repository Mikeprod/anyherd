//! Every settings file a release has written must still load, or migrate and then load (ADR-0050). `settings/` holds
//! the first-run file of each release, and complete files that set every value in two profiles.

use std::path::Path;

use anyherd_cli::config::{self, migrate, BackendConfig, ConfigWarning, Loaded};
use anyhow::Result;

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
        let planned = migrate::plan(&text, migrate::STEPS, config::CONFIG_VERSION.0).unwrap();
        let text = planned.map_or(text, |planned| planned.text);
        let loaded = config::parse(&text).and_then(|config| config::validate(&config));
        assert!(loaded.is_ok(), "{}: {loaded:?}", path.display());
        seen += 1;
    }
    assert!(seen > 0, "no sample settings files");
}

#[test]
fn the_complete_0_3_0_sample_loads_both_profiles() {
    let loaded = load_sample(include_str!("settings/v0.3.0.toml")).unwrap();
    assert_both_profiles(&loaded).unwrap();
    assert_eq!(loaded.warnings, []);
}

#[test]
fn the_complete_0_2_1_sample_loads_both_profiles() {
    let loaded = load_sample(include_str!("settings/v0.2.1-complete.toml")).unwrap();
    assert_both_profiles(&loaded).unwrap();
    // 0.2.1 reads default_profile at the top of the file. Its place is now [settings].
    assert!(
        matches!(loaded.warnings.as_slice(), [ConfigWarning::Moved { to, .. }] if to == "default_profile in [settings]"),
        "{:?}",
        loaded.warnings
    );
}

/// Migrates the text if its version needs it, then loads and validates it.
fn load_sample(text: &str) -> Result<Loaded> {
    let planned = migrate::plan(text, migrate::STEPS, config::CONFIG_VERSION.0)?;
    let text = planned.map_or(text.to_owned(), |planned| planned.text);
    let loaded = config::load(&text)?;
    config::validate(&loaded.config)?;
    Ok(loaded)
}

fn assert_both_profiles(loaded: &Loaded) -> Result<()> {
    let config = &loaded.config;
    assert_eq!(config::profile_names(config), ["default", "headless"]);
    assert_eq!(config.default_profile.as_deref(), Some("default"));

    let default = config::select(config, None)?;
    assert_eq!(default.name, "default");
    assert!(default.is_default);
    assert_eq!(default.backend, backend("http://127.0.0.1:31009", None));

    let headless = config::select(config, Some("headless"))?;
    assert_eq!(headless.name, "headless");
    assert!(!headless.is_default);
    let key_file = Some("~/.config/anyherd/key_headless");
    assert_eq!(
        headless.backend,
        backend("http://127.0.0.1:31012", key_file)
    );
    Ok(())
}

fn backend(url: &str, key_file: Option<&str>) -> BackendConfig {
    BackendConfig {
        kind: "http".to_owned(),
        url: url.to_owned(),
        api_version: "2025-11-08".to_owned(),
        key_file: key_file.map(Into::into),
        prod: false,
    }
}
