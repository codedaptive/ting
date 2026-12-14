//! Parsing process arguments and finding servers of an unused state directory.

use crate::process::stop_servers::{environment_bytes_from_procargs2, servers_of};

fn validation_procargs2_returns_exact_environment_entries() {
    let mut buf = 2_i32.to_ne_bytes().to_vec();
    buf.extend_from_slice(b"/usr/bin/ccting\0\0\0ccting\0serve\0");
    buf.extend_from_slice(
        b"CCTING_DAEMON_INTERNAL=1\0CCTING_STATE_DIR=/tmp/state=one\0NOTE=space CCTING_STATE_DIR=/other\0\0ignored=after-terminator\0",
    );
    assert_eq!(
        environment_bytes_from_procargs2(&buf),
        Some(vec![
            b"CCTING_DAEMON_INTERNAL=1".to_vec(),
            b"CCTING_STATE_DIR=/tmp/state=one".to_vec(),
            b"NOTE=space CCTING_STATE_DIR=/other".to_vec(),
        ])
    );
}

fn validation_procargs2_rejects_truncated_arguments() {
    let mut buf = 2_i32.to_ne_bytes().to_vec();
    buf.extend_from_slice(b"/usr/bin/ccting\0\0ccting\0serv");
    assert_eq!(environment_bytes_from_procargs2(&buf), None);
}

fn validation_procargs2_keeps_non_utf8_entries_byte_exact() {
    let mut buf = 1_i32.to_ne_bytes().to_vec();
    buf.extend_from_slice(b"/usr/bin/ccting\0\0ccting\0");
    buf.extend_from_slice(b"X=\xff\0CCTING_DAEMON_INTERNAL=1\0CCTING_STATE_DIR=/tmp/s\0");
    assert_eq!(
        environment_bytes_from_procargs2(&buf),
        Some(vec![
            b"X=\xff".to_vec(),
            b"CCTING_DAEMON_INTERNAL=1".to_vec(),
            b"CCTING_STATE_DIR=/tmp/s".to_vec(),
        ])
    );
}

fn validation_unused_state_directory_has_no_servers() {
    let repo = crate::repo::Repo::new("unused-server-state");
    let state = repo.dir.join("unused-state");
    assert!(!state.exists());
    assert!(servers_of(&state).is_empty());
}

pub(super) fn server_process_identification() {
    check_cases![
        validation_procargs2_returns_exact_environment_entries,
        validation_procargs2_rejects_truncated_arguments,
        validation_procargs2_keeps_non_utf8_entries_byte_exact,
        validation_unused_state_directory_has_no_servers,
    ];
}
