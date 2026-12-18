// codechi:test zit
use super::read_savings_log;
use shared::test_support::TempDir;
use std::fs;

#[test]
fn reads_available_records_oldest_first() {
    let tmp = TempDir::new("read-savings");
    assert_eq!(read_savings_log(&tmp.path), "");
    fs::write(tmp.join("savings.jsonl"), b"\xff\nnew\n").unwrap();
    assert_eq!(read_savings_log(&tmp.path), "new\n");
    fs::write(tmp.join("savings.jsonl.1"), "old\n").unwrap();
    assert_eq!(read_savings_log(&tmp.path), "old\nnew\n");
}
