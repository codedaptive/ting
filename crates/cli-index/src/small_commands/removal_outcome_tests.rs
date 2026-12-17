// codechi:test rit
use super::lock_repair::LockRepair;
use super::removal_outcome::removal_outcome;
use ::host_lock::lockfile::LockRemoval;
use shared::PROGRAM_NAME;
use std::path::Path;

#[test]
fn zut_removed_maps_to_removed() {
    assert_eq!(removal_outcome(Path::new("/project/.ccting/ccting.lock"), LockRemoval::Removed), LockRepair::Removed { lock_path: "/project/.ccting/ccting.lock".into() });
}

#[test]
fn zut_gone_maps_to_none() {
    assert_eq!(removal_outcome(Path::new("/project/.ccting/ccting.lock"), LockRemoval::Gone), LockRepair::None { lock_path: "/project/.ccting/ccting.lock".into() });
}

#[test]
fn zut_changed_reports_contention_and_retry() {
    assert_eq!(removal_outcome(Path::new("/project/.ccting/ccting.lock"), LockRemoval::Changed), LockRepair::Contended { lock_path: "/project/.ccting/ccting.lock".into(), message: format!("/project/.ccting/ccting.lock changed while it was being checked, so a process may have taken it; nothing removed. Run `{PROGRAM_NAME} unlock` again.") });
}

#[test]
fn zut_busy_reports_takeover_and_retry() {
    assert_eq!(removal_outcome(Path::new("/project/.ccting/ccting.lock"), LockRemoval::Busy), LockRepair::Contended { lock_path: "/project/.ccting/ccting.lock".into(), message: format!("/project/.ccting/ccting.lock is being taken over by another process; nothing removed. Run `{PROGRAM_NAME} unlock` again.") });
}
