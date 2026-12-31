// codechi:test rit
use std::time::{Duration, Instant};

use super::changes_since_index_options::ChangesSinceIndexOptions;
use ::source_files::ScanConfig;

#[test]
fn the_default_is_the_forks_eight_second_probe_on_the_system_clock() {
    let options = ChangesSinceIndexOptions::default();
    assert_eq!(options.timeout, Duration::from_millis(8_000));
    assert_eq!(options.scan, ScanConfig::default());
    let before = Instant::now();
    let read = (options.clock)();
    assert!(read >= before && read <= Instant::now());
}
