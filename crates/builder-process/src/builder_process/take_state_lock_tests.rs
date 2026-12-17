// codechi:test rit
use std::fs;
use std::process::{Child, Command};

use super::state_lock::BUILDER_LOCK_FILE;
use super::take_state_lock::take_state_lock;
use ::host_lock::lockfile::process_start_time;
use ::repo_state::git::temp_dir;

/// Another live process, killed when dropped.
struct Other(Child);

impl Other {
    fn start() -> Other {
        Other(Command::new("sleep").arg("30").spawn().unwrap())
    }
    fn pid(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for Other {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn record(pid: u32, start_time: Option<String>) -> String {
    serde_json::json!({ "pid": pid, "serverPid": 1, "startTime": start_time }).to_string()
}

mod integration {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn rit_an_empty_folder_is_taken_and_the_lock_names_this_process() {
        let dir = temp_dir("state-lock-empty");
        let lock = take_state_lock(&dir).unwrap();
        let body: serde_json::Value = serde_json::from_str(&fs::read_to_string(dir.join(BUILDER_LOCK_FILE)).unwrap()).unwrap();
        assert_eq!(body["pid"], std::process::id());
        #[cfg(unix)]
        assert_eq!(body["serverPid"], std::os::unix::process::parent_id());
        #[cfg(not(unix))]
        assert_eq!(body["serverPid"], serde_json::Value::Null);
        assert_eq!(body["startTime"].as_str().map(str::to_string), process_start_time(std::process::id()));
        drop(lock);
        assert!(!dir.join(BUILDER_LOCK_FILE).exists(), "dropping the lock removes it");
    }

    #[test]
    fn rit_a_live_builder_keeps_the_folder() {
        let dir = temp_dir("state-lock-live");
        let other = Other::start();
        let body = record(other.pid(), process_start_time(other.pid()));
        fs::write(dir.join(BUILDER_LOCK_FILE), &body).unwrap();
        let refused = take_state_lock(&dir).unwrap_err();
        assert!(refused.contains(&format!("pid {}", other.pid())), "{refused}");
        assert_eq!(fs::read_to_string(dir.join(BUILDER_LOCK_FILE)).unwrap(), body, "the live lock is untouched");
    }

    #[test]
    fn rit_a_dead_builders_lock_is_taken_over() {
        let dir = temp_dir("state-lock-dead");
        let mut gone = Command::new("true").spawn().unwrap();
        gone.wait().unwrap();
        fs::write(dir.join(BUILDER_LOCK_FILE), record(gone.id(), None)).unwrap();
        let _lock = take_state_lock(&dir).unwrap();
        let body: serde_json::Value = serde_json::from_str(&fs::read_to_string(dir.join(BUILDER_LOCK_FILE)).unwrap()).unwrap();
        assert_eq!(body["pid"], std::process::id());
    }

    #[test]
    fn rit_a_reused_pid_a_leftover_of_this_pid_and_a_malformed_lock_are_stale() {
        let other = Other::start();
        for (name, body) in [
            ("reused", record(other.pid(), Some("1999-01-01T00:00:00Z".into()))),
            ("own", record(std::process::id(), None)),
            ("malformed", "not a record".to_string()),
        ] {
            let dir = temp_dir(&format!("state-lock-{name}"));
            fs::write(dir.join(BUILDER_LOCK_FILE), body).unwrap();
            assert!(take_state_lock(&dir).is_ok(), "{name}");
        }
    }

    #[test]
    fn rit_a_lock_replaced_by_another_builder_is_not_removed_on_drop() {
        let dir = temp_dir("state-lock-replaced");
        let lock = take_state_lock(&dir).unwrap();
        fs::remove_file(dir.join(BUILDER_LOCK_FILE)).unwrap();
        fs::write(dir.join(BUILDER_LOCK_FILE), "a newer builder").unwrap();
        drop(lock);
        assert_eq!(fs::read_to_string(dir.join(BUILDER_LOCK_FILE)).unwrap(), "a newer builder");
    }

    #[test]
    fn rit_a_folder_that_does_not_exist_is_an_error() {
        let base = temp_dir("state-lock-missing");
        let dir = base.join("missing");
        assert!(take_state_lock(&dir).unwrap_err().contains("cannot take"));
    }
}
