use serde_json::Value;
use server_savings::Account;
use std::fs;
use std::path::Path;
use tempfile::tempdir;
use tool_protocol::{contracts, SavingsSession};

fn open(state: &Path, key: &str) -> Account {
    Account::new(state, None, Some(key), false)
}

fn log(state: &Path) -> Vec<Value> {
    fs::read_to_string(state.join("savings.jsonl")).unwrap()
        .lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

fn credit(account: &Account) -> Vec<String> {
    account.credit(&[("a.rs".into(), "abc".into())])
}

#[test]
fn contract() {
    let dir = tempdir().unwrap();
    let state = dir.path();
    contracts::savings_session(&open(state, "team"), true, true, || {
        log(state).iter().map(|v| {
            assert_eq!(v["session"], "team");
            assert!(chrono::DateTime::parse_from_rfc3339(v["time"].as_str().unwrap()).is_ok());
            (v["folder"].as_str().unwrap().into(), v["verb"].as_str().unwrap().into(),
             v["output_tokens"].as_u64().unwrap(), v["baseline_tokens"].as_u64().unwrap())
        }).collect()
    });
}

#[test]
fn anonymous() {
    let dir = tempdir().unwrap();
    for key in ["", "x/y", "a:b", "x\\a", "..", "a..b", "a\0b"] {
        let account = open(dir.path(), key);
        assert!(!account.counts());
        assert!(!account.line_on());
        assert_eq!(credit(&account), ["a.rs"]);
        assert!(credit(&account).is_empty());
        account.record(dir.path(), "node", 10, 0);
        assert_eq!(log(dir.path()).last().unwrap()["session"], "");
    }
    assert!(!dir.path().join("sessions").exists());
}

#[test]
fn switch() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let on = |key, env| Account::new(dir.path(), Some(&path), key, env).line_on();
    assert!(on(None, true));
    assert!(!on(None, false));
    fs::write(&path, "savings_line = false # override").unwrap();
    assert!(!on(Some("key"), true));
    fs::write(&path, "savings_line=true").unwrap();
    assert!(on(None, false));
    for bad in ["bad", "unknown = true", "savings_line=false\nsavings_line=false", "savings_line=x"] {
        fs::write(&path, bad).unwrap();
        assert!(on(None, true));
        assert!(!on(None, false));
    }
}

#[test]
fn persistent() {
    let dir = tempdir().unwrap();
    let account = || open(dir.path(), "client");
    assert_eq!(credit(&account()), ["a.rs"]);
    assert!(credit(&account()).is_empty());
    assert_eq!(account().credit(&[("a.rs".into(), "changed".into())]), ["a.rs"]);
    assert!(credit(&account()).is_empty());
    assert_eq!(credit(&open(dir.path(), "other")), ["a.rs"]);
}

#[test]
fn concurrent() {
    let dir = tempdir().unwrap();
    let workers: Vec<_> = (0..6).map(|_| {
        let account = open(dir.path(), "one");
        std::thread::spawn(move || credit(&account).len())
    }).collect();
    assert_eq!(workers.into_iter().map(|w| w.join().unwrap()).sum::<usize>(), 1);
}

#[test]
fn unavailable() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let account = open(file.path(), "key");
    assert_eq!(credit(&account), ["a.rs"]);
    account.record(file.path(), "search", 1, 2);
    assert_eq!(file.as_file().metadata().unwrap().len(), 0);
}

#[test]
fn rotation() {
    let dir = tempdir().unwrap();
    let state = dir.path();
    fs::File::create(state.join("savings.jsonl")).unwrap().set_len(16 << 20).unwrap();
    open(state, "key").record(state, "node", 1, 2);
    assert_eq!(log(state).len(), 1);
    assert_eq!(state.join("savings.jsonl.1").metadata().unwrap().len(), 16 << 20);
}

#[cfg(unix)]
#[test]
fn links() {
    let dir = tempdir().unwrap();
    let state = dir.path();
    let target = tempfile::NamedTempFile::new().unwrap();
    fs::create_dir(state.join("sessions")).unwrap();
    for file in ["savings.jsonl", "sessions/key.keys"] {
        std::os::unix::fs::symlink(target.path(), state.join(file)).unwrap();
    }
    let account = open(state, "key");
    assert_eq!(credit(&account), ["a.rs"]);
    account.record(state, "node", 1, 2);
    assert_eq!(target.as_file().metadata().unwrap().len(), 0);
}

#[test]
fn expiry() {
    let dir = tempdir().unwrap();
    let state = dir.path();
    credit(&open(state, "old"));
    let old = state.join("sessions/old.keys");
    fs::File::open(&old).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
    credit(&open(state, "new"));
    assert!(!old.exists());
    assert!(state.join("sessions/new.keys").exists());
}

#[test]
fn returning_after_expiry() {
    let dir = tempdir().unwrap();
    let state = dir.path();
    assert_eq!(credit(&open(state, "old")), ["a.rs"]);
    let file = fs::File::open(state.join("sessions/old.keys")).unwrap();
    file.set_modified(std::time::UNIX_EPOCH).unwrap();
    drop(file);
    assert_eq!(credit(&open(state, "old")), ["a.rs"]);
    assert!(credit(&open(state, "old")).is_empty());
}
