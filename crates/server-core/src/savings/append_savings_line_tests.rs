// codechi:test zit
use super::{append_savings_line, append_savings_line::LOG_NAMES};
use host_lock::log_file::append_bounded;
use shared::test_support::TempDir;
use std::fs;

#[test]
fn rotates_only_past_the_bound_and_replaces_previous_backup() {
    let tmp = TempDir::new("rotate");
    let dir = tmp.join("state");
    let log = dir.join("savings.jsonl");
    let backup = dir.join("savings.jsonl.1");
    append_savings_line(&dir, "a\n");
    #[cfg(unix)]
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&log.metadata().unwrap().permissions()) & 0o777, 0o600);
    fs::write(&backup, "old").unwrap();
    for (line, current, older) in [("b\n", "a\nb\n", "old"), ("c\n", "c\n", "a\nb\n")] {
        append_bounded(&dir, LOG_NAMES, line, 4).unwrap();
        assert_eq!(fs::read_to_string(&log).unwrap(), current);
        assert_eq!(fs::read_to_string(&backup).unwrap(), older);
    }
    #[cfg(unix)]
    {
        fs::remove_file(&log).unwrap();
        std::os::unix::fs::symlink(&backup, &log).unwrap();
        append_savings_line(&dir, "d\n");
        assert_eq!(fs::read_to_string(backup).unwrap(), "a\nb\n");
    }
}
