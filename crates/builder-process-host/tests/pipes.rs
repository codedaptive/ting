use builder_service::take_stop_graces;
use builder_queue::{BuilderQueue, SystemClock};
use builder_process_host::{run_builder, BuilderProcessOptions};
use shared::test_support::TempDir;
use serde_json::Value;
use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Output {
    fn messages(&self) -> Vec<Value> {
        let bytes = self.0.lock().unwrap();
        std::str::from_utf8(&bytes).unwrap().lines().map(|s| serde_json::from_str(s).unwrap()).collect()
    }
}

fn options(dir: &Path) -> BuilderProcessOptions {
    let mut opts = BuilderProcessOptions::new(dir);
    opts.stop_signal = Some(Arc::new(|| false));
    opts.exit_grace = Duration::from_secs(3);
    opts
}

#[test]
fn ready_precedes_replies_and_eof_drains_even_the_unterminated_last_request() {
    let parent = TempDir::new("builder-process");
    let dir = parent.join("new-state");
    let out = Output::default();
    let input = br#"{"id":1,"op":"caughtUp","root":"/a"}
{"id":2,"op":"caughtUp","root":"/b"}"#;
    assert_eq!(run_builder(&input[..], out.clone(), options(&dir)), 0);
    assert!(!dir.join("builder.pid").exists());
    let messages = out.messages();
    assert_eq!(messages[0]["op"], "ready");
    assert_eq!(messages[0]["pid"], std::process::id());
    assert_eq!(messages.len(), 3);
    let mut ids: Vec<_> = messages[1..]
        .iter()
        .map(|m| {
            assert_eq!(m["ok"], true);
            m["id"].as_u64().unwrap()
        })
        .collect();
    ids.sort();
    assert_eq!(ids, [1, 2]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(dir).unwrap().permissions().mode() & 0o077, 0);
    }
}

#[test]
fn a_signal_observed_at_close_overrides_the_normal_pipe_grace() {
    for signalled in [false, true] {
        let dir = TempDir::new("shutdown");
        let mut opts = options(&dir);
        let me = std::thread::current().id();
        opts.stop_signal = Some(Arc::new(move || signalled && std::thread::current().id() == me));
        take_stop_graces();
        assert_eq!(run_builder(io::empty(), io::sink(), opts), 0);
        let graces = take_stop_graces();
        assert_eq!(graces.len(), 1);
        assert_eq!(graces[0].grace, if signalled { Duration::ZERO } else { Duration::from_secs(3) });
        assert!(graces[0].teardown_wait <= Duration::from_secs(2));
    }
}

#[cfg(unix)]
#[test]
fn a_live_foreign_builder_keeps_its_pid_file_and_the_new_process_never_sends_ready() {
    let dir = TempDir::new("foreign-builder");
    let path = dir.join("builder.pid");
    let owner = serde_json::json!({"pid":std::os::unix::process::parent_id()}).to_string();
    fs::write(&path, &owner).unwrap();
    let out = Output::default();
    assert_eq!(run_builder(io::empty(), out.clone(), options(&dir)), 2);
    assert_eq!(fs::read_to_string(path).unwrap(), owner);
    assert!(out.messages().is_empty());
}

#[test]
fn a_stale_pid_is_replaced_and_a_busy_queue_refuses_startup_without_leaking_the_lock() {
    let dir = TempDir::new("busy-queue");
    let queue = BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap();
    let mut opts = options(&dir);
    opts.queue_busy_wait = Duration::ZERO;
    let out = Output::default();
    fs::write(dir.join("builder.pid"), "stale").unwrap();
    assert_eq!(run_builder(io::empty(), out.clone(), opts), 2);
    assert!(out.messages().is_empty());
    assert!(!dir.join("builder.pid").exists());
    drop(queue);
    assert_eq!(run_builder(io::empty(), out.clone(), options(&dir)), 0);
    assert_eq!(out.messages()[0]["op"], "ready");
}

#[test]
fn a_stop_interrupts_the_queue_wait_without_sending_ready() {
    let dir = TempDir::new("busy-stop");
    let _queue = BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap();
    let mut opts = options(&dir);
    opts.stop_signal = Some(Arc::new(|| true));
    let out = Output::default();
    assert_eq!(run_builder(io::empty(), out.clone(), opts), 0);
    assert!(out.messages().is_empty());
    assert!(!dir.join("builder.pid").exists());
}

#[test]
fn rit_a_lock_replaced_by_another_builder_is_not_removed_on_drop() {
    let dir = TempDir::new("state-lock-replaced");
    let lock = builder_process_host::test_support::state_lock(&dir);
    let path = dir.join("builder.pid");
    fs::remove_file(&path).unwrap();
    fs::write(&path, "a newer builder").unwrap();
    drop(lock);
    assert_eq!(fs::read_to_string(path).unwrap(), "a newer builder");
}

#[test]
fn bytes_that_are_not_utf8_are_replaced_and_reading_goes_on() {
    let events = builder_process_host::test_support::events_of(&b"a\xffb\nnext\n"[..]);
    assert_eq!(events, [Some("a\u{fffd}b".into()), Some("next".into()), None]);
}
