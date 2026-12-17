use cli_index_holder::LockRepair;
use cli_index_holder::removal_outcome;
use ::ccsrv_lock::lockfile::LockRemoval;
use shared::PROGRAM_NAME;
use std::path::Path;

#[test]
fn changed_and_busy_locks_report_the_contention_and_advise_retrying() {
    assert_eq!(removal_outcome(Path::new("/project/.ccting/ccting.lock"), LockRemoval::Changed), LockRepair::Contended { lock_path: "/project/.ccting/ccting.lock".into(), message: format!("/project/.ccting/ccting.lock changed while it was being checked, so a process may have taken it; nothing removed. Run `{PROGRAM_NAME} unlock` again.") });
    assert_eq!(removal_outcome(Path::new("/project/.ccting/ccting.lock"), LockRemoval::Busy), LockRepair::Contended { lock_path: "/project/.ccting/ccting.lock".into(), message: format!("/project/.ccting/ccting.lock is being taken over by another process; nothing removed. Run `{PROGRAM_NAME} unlock` again.") });
}
