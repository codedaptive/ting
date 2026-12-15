use shared_model::{ParsedConfig, ScanConfig};

#[test]
fn defaults() {
    let config = ScanConfig::default();
    assert!(config.include.is_empty() && config.exclude.is_empty() && config.include_ignored.is_empty());
    assert!(config.overrides.is_empty());
    assert_eq!(config.index_folder, ".ccting");
    let settings = ParsedConfig::default();
    assert_eq!(settings.scan, ScanConfig::default());
    assert!(settings.deprioritize.is_empty());
}
