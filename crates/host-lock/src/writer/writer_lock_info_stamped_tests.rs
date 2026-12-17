// codechi:test zit
use super::test_project::project;
use super::{read_index_identity, WriterLockInfo};
use crate::lockfile::process_start_time;

#[test]
fn stamps_the_root_the_index_and_this_process() {
    let (_tmp, root) = project("stamped", "p");
    let info = WriterLockInfo::stamped(&root, "builder", 77);
    let id = read_index_identity(&root).unwrap();
    assert_eq!(info.pid, std::process::id());
    assert_eq!(info.mode, "builder");
    assert_eq!(info.started_at, 77);
    assert_eq!(info.ready, Some(false));
    let real = std::fs::canonicalize(&root).unwrap();
    assert_eq!(info.root.as_deref(), real.to_str());
    assert_eq!(info.dir_id, Some(id.dir_id));
    assert_eq!(info.db_id, Some(id.db_id));
    assert_eq!(info.pid_start, process_start_time(std::process::id()));
}
