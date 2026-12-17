// codechi:test zit
use crate::discover::ScanConfig;

#[test]
fn defaults_to_nothing_configured() {
    let config = ScanConfig::default();
    assert!(config.include.is_empty() && config.exclude.is_empty() && config.include_ignored.is_empty());
    assert!(config.overrides.is_empty());
}
