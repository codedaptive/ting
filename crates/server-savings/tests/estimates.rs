use server_savings::{read_estimates, Account};
use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tempfile::tempdir;
use tool_protocol::SavingsSession;

#[test]
fn both_generations_include_the_endpoints_and_skip_invalid_lines() {
    let dir = tempdir().unwrap();
    let line = |hour, baseline| format!(
        r#"{{"time":"1970-01-01T{hour}:00:00Z","folder":"/repo","verb":"node","baseline_tokens":{baseline},"output_tokens":2,"session":""}}"#
    );
    let before = [line("00", 33), line("01", 10), line("02", 0)].join("\n");
    fs::write(dir.path().join("savings.jsonl.1"), before).unwrap();
    let current = [line("xx", 3), line("02", -1), line("03", 6), line("04", 7)].join("\n");
    let bytes = [b"bad json\n\xff\n{}\n".as_slice(), current.as_bytes()].concat();
    fs::write(dir.path().join("savings.jsonl"), bytes).unwrap();
    let mut seen = vec![];
    read_estimates(dir.path(), UNIX_EPOCH + Duration::from_secs(10800), Duration::from_secs(7200),
        &mut |folder, n| seen.push((folder, n))).unwrap();
    assert_eq!(seen, [("/repo".into(), 8), ("/repo".into(), 0), ("/repo".into(), 4)]);
}

#[test]
fn absent_logs_create_nothing_and_disabled_accounts_still_count() {
    let dir = tempdir().unwrap();
    let state = dir.path().join("missing");
    let read = |seen: &mut Vec<_>| read_estimates(&state, SystemTime::now(), Duration::from_secs(60),
        &mut |folder, n| seen.push((folder, n))).unwrap();
    let mut seen = vec![];
    read(&mut seen);
    assert!(seen.is_empty() && !state.exists());
    let account = Account::new(&state, None, None, false);
    assert!(!account.line_on());
    account.record(dir.path(), "node", 3, 8);
    read(&mut seen);
    assert_eq!(seen, [(dir.path().display().to_string(), 5)]);
    assert!(!state.join("savings.jsonl.1").exists());
}

#[test]
fn invalid_log_file_is_a_read_error() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("savings.jsonl")).unwrap();
    assert!(read_estimates(dir.path(), SystemTime::now(), Duration::ZERO, &mut |_, _| panic!()).is_err());
}
