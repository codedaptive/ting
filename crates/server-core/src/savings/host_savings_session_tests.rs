// codechi:test rit
use super::{HostSavings, SavingsSession};
use shared::test_support::TempDir;
use std::fs;
use std::path::Path;

fn host(session: &str) -> HostSavings {
    HostSavings { state_dir: None, session: session.into(), line: false, memory: Default::default() }
}

#[test]
fn counts_only_safe_keys() {
    for (session, expected) in [("", false), ("a/b", false), ("s", true)] {
        assert_eq!(host(session).counts(), expected);
    }
}

#[test]
fn line_uses_switch_independently_of_counts() {
    assert!(!host("s").line_on());
    assert!(HostSavings { line: true, ..host("") }.line_on());
}

#[test]
fn shares_disk_credit_only_with_a_safe_key_and_state() {
    for (session, state, disk) in [("s", true, true), ("", true, false), ("a:b", true, false), ("s", false, false)] {
        let tmp = TempDir::new("credit");
        let h = HostSavings { state_dir: state.then(|| tmp.path.clone()), ..host(session) };
        let files = [("a".into(), "1".into()), ("a".into(), "1".into()), ("b".into(), "2".into())];
        assert_eq!(h.credit(&files), ["a", "b"]);
        assert!(h.credit(&files).is_empty());
        assert_eq!(tmp.join("sessions/s.keys").exists(), disk);
        assert_eq!(h.memory.lock().unwrap().is_empty(), disk);
    }
}

#[test]
fn records_zero_baseline_without_a_line_and_omits_unsafe_keys() {
    for (session, expected) in [("s", "s"), ("a/b", ""), ("", "")] {
        let tmp = TempDir::new("record");
        let h = HostSavings { state_dir: Some(tmp.path.clone()), ..host(session) };
        h.record(Path::new("/repo"), "search", 8, 0);
        let row: serde_json::Value = serde_json::from_slice(&fs::read(tmp.join("savings.jsonl")).unwrap()).unwrap();
        assert_eq!(row["session"], expected);
        assert_eq!(row["baseline_tokens"], 0);
        assert_eq!(row["output_tokens"], 8);
        assert_eq!(row["verb"], "search");
    }
}

#[test]
fn credits_a_file_once_in_memory_across_concurrent_calls() {
    let h = host("");
    let gate = std::sync::Barrier::new(8);
    let files = [("a".to_owned(), "1".to_owned())];
    let credited: usize = std::thread::scope(|scope| {
        let calls: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| {
                gate.wait();
                h.credit(&files).len()
            }))
            .collect();
        calls.into_iter().map(|call| call.join().unwrap()).sum()
    });
    assert_eq!(credited, 1);
}
