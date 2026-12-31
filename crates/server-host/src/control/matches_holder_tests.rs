use super::matches_holder::matches_holder;
use crate::daemon::ServerLock;

#[test]
fn holder_matches_only_both_identity_fields_and_an_unchanged_lock() {
    let lock = ServerLock {
        pid: 42,
        version: "1.2.3".into(),
        socket_path: "pipe".into(),
        started_at: 1,
        state_dir: "state".into(),
        state_id: "state-id".into(),
    };
    let rows = [
        ("same holder", 42, "1.2.3", true, true),
        ("different pid", 43, "1.2.3", true, false),
        ("different version", 42, "1.2.4", true, false),
        ("both different", 43, "1.2.4", true, false),
        ("changed lock", 42, "1.2.3", false, false),
    ];
    for (name, pid, version, unchanged, expected) in rows {
        assert_eq!(matches_holder(&lock, pid, version, unchanged), expected, "{name}");
    }
}
