// codechi:test zut
use crate::pick_open_files_soft::pick_open_files_soft;

#[test]
fn zut_pick_open_files_soft() {
    for (row, soft, hard, cap, expected) in [
        ("raise to hard", 256, 4096, None, Some(4096)),
        ("macOS cap below hard", 256, 100000, Some(61440), Some(61440)),
        ("hard below soft", 1024, 512, None, None),
        ("infinite hard with cap", 256, u64::MAX, Some(245760), Some(245760)),
        ("already at hard", 4096, 4096, None, None),
        ("cap below soft", 1024, u64::MAX, Some(512), None),
        ("macOS OPEN_MAX when maxfilesperproc is unreadable", 256, u64::MAX, Some(10240), Some(10240)),
    ] {
        assert_eq!(pick_open_files_soft(soft, hard, cap), expected, "{row}");
    }
}
