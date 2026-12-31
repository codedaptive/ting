// codechi:test rit
use std::time::{Duration, Instant};

use super::ChangesSinceIndexOptions;
use ::source_files::ScanConfig;

#[test]
fn a_probe_keeps_the_projects_discovery_and_an_injected_deadline_clock() {
    let now = Instant::now();
    let clock = || now;
    let scan = ScanConfig { exclude: vec!["vendor/".into()], ..Default::default() };
    let options = ChangesSinceIndexOptions { scan: scan.clone(), timeout: Duration::ZERO, clock: &clock };
    assert_eq!(options.scan, scan);
    assert_eq!(options.timeout, Duration::ZERO);
    assert_eq!((options.clock)(), now);
}
