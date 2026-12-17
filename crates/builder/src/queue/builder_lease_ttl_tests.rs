// codechi:test zut
use std::time::Duration;

use super::BUILDER_LEASE_TTL;

#[test]
fn the_lease_lapses_inside_the_forks_worst_case_backoff() {
    assert_eq!(BUILDER_LEASE_TTL, Duration::from_secs(3));
    assert!(BUILDER_LEASE_TTL < ::builder_process::BuilderClientTimings::default().restart_max);
}
