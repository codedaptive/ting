use std::time::Duration;

use watcher_policy::WatchOptions;

/// The only test in the crate that touches `CCTING_WATCH_DEBOUNCE_MS`, so setting it here races nothing.
#[test]
fn applies_an_accepted_override_and_ignores_a_bad_one() {
    std::env::set_var("CCTING_WATCH_DEBOUNCE_MS", "750");
    assert_eq!(WatchOptions::from_env().debounce, Duration::from_millis(750));
    std::env::set_var("CCTING_WATCH_DEBOUNCE_MS", "5");
    assert_eq!(WatchOptions::from_env().debounce, Duration::from_millis(2000));
    std::env::remove_var("CCTING_WATCH_DEBOUNCE_MS");
    assert_eq!(WatchOptions::from_env().debounce, Duration::from_millis(2000));
}

#[test]
fn scan_callback_returns_the_shared_settings() {
    use shared_model::ScanConfig;
    use std::sync::Arc;
    let mut options = WatchOptions::default();
    assert!(options.scan_config.is_none());
    let scan = ScanConfig {
        overrides: [(".extra".into(), shared_model::Language::Rust)].into(),
        ..Default::default()
    };
    let expected = scan.clone();
    options.scan_config = Some(Arc::new(move || scan.clone()));
    assert_eq!(options.clone().scan_config.unwrap()(), expected);
}
