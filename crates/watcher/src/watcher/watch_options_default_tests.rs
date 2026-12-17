// codechi:test zit
use std::time::Duration;

use super::WatchOptions;

#[test]
fn two_second_debounce_and_root_default_settings() {
    let options = WatchOptions::default();
    assert_eq!(options.debounce, Duration::from_millis(2000));
    assert!(options.scan_config.is_none());
    assert!(options.on_degraded.is_none());
    assert!(options.probe.env.is_none() && options.probe.is_wsl.is_none());
}
