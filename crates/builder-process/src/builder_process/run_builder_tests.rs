// codechi:test rit
//! Uses `unsafe` 9 times: pre_exec, libc::signal and libc::raise; std has no signal-disposition or signal-raising API.
use std::io::{Cursor, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::time::Instant;
use std::process::{Child, Command};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use super::state_lock::BUILDER_LOCK_FILE;
use super::{run_builder, BuilderProcessOptions};
use ::host_lock::lockfile::process_start_time;
use ::repo_state::git::temp_dir;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn messages(&self) -> Vec<Value> {
        let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }
}

fn options(state_dir: &std::path::Path) -> BuilderProcessOptions {
    let mut options = BuilderProcessOptions::new(state_dir);
    options.service.log = Arc::new(|_: &str| {});
    options.stop_signal = Some(Arc::new(|| false));
    options.exit_grace = Duration::from_secs(5);
    // No test here replaces the watch options, so they hold the temporary home for as long as the service runs.
    let home = temp_dir("run-builder-home");
    options.service.home = Some(home.to_path_buf());
    let watch_options = options.service.watch_options.clone();
    options.service.watch_options = Arc::new(move || {
        let _keep_home = &home;
        watch_options()
    });
    options
}

/// `forward` with a hold: the first `job start maintain-pins` line is passed on and then `hold` runs. The runner writes
/// that line without the service lock, right before it runs the job, so the leased pins job is running while `hold`
/// blocks.
fn holding_job_log(
    forward: Arc<dyn Fn(&str) + Send + Sync>,
    hold: impl Fn() + Send + Sync + 'static,
) -> Arc<dyn Fn(&str) + Send + Sync> {
    let held = AtomicBool::new(false);
    Arc::new(move |line: &str| {
        forward(line);
        if line.contains(" job start maintain-pins ") && !held.swap(true, std::sync::atomic::Ordering::SeqCst) {
            hold();
        }
    })
}

// The actual process handlers are exercised only in disposable child test processes.
#[cfg(unix)]
fn signal_handler_child(name: &str) {
    use std::os::unix::process::CommandExt;
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", name, "--ignored", "--nocapture"]);
    if name == "builder_process::run_builder_tests::integration::signal_guards_child" {
        // Launched as a gate may launch it, with both signals ignored: ignored dispositions survive exec, so the
        // child must set the defaults it checks itself.
        // SAFETY: the child calls only async-signal-safe signal before exec.
        unsafe {
            command.pre_exec(|| {
                libc::signal(libc::SIGINT, libc::SIG_IGN);
                libc::signal(libc::SIGTERM, libc::SIG_IGN);
                Ok(())
            });
        }
    }
    // The child's output goes to a file, kept out of the parent's output and read after it exits to prove that
    // exactly one test ran. A file, not a pipe: nothing drains a pipe while the loop polls, so a full one could hang
    // the child.
    let dir = temp_dir("signal-child");
    let output_path = dir.join("output");
    let output = std::fs::File::create(&output_path).unwrap();
    command.stdout(output.try_clone().unwrap()).stderr(output);
    let mut child = Other(command.spawn().unwrap());
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() { break status; }
        if Instant::now() >= deadline {
            panic!("signal handler child did not exit\n{}", std::fs::read_to_string(&output_path).unwrap());
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    let text = std::fs::read_to_string(&output_path).unwrap();
    assert!(status.success(), "signal handler child failed: {status}\n{text}");
    // libtest exits 0 when --exact matches no test, so a misspelt name would pass on the status alone.
    assert!(text.contains("test result: ok. 1 passed; 0 failed"), "signal handler child {name} did not run exactly one test\n{text}");
}

struct Other(Child);

impl Drop for Other {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

mod integration {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn rit_queue_empty_requests_do_not_postpone_idle_exit() {
        let dir = temp_dir("run-builder-idle-queries");
        let mut settings = options(&dir);
        settings.idle_exit = Duration::from_millis(200);
        let (reader, mut writer) = UnixStream::pair().unwrap();
        let out = Captured::default();
        let stdout = out.clone();
        let (done, exit) = mpsc::channel();
        let process = std::thread::spawn(move || {
            done.send(run_builder(reader, stdout, settings)).unwrap();
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut id = 0_u64;
        let code = loop {
            id += 1;
            if writeln!(writer, "{}", json!({"op": "queueEmpty", "id": id})).is_err() {
                break exit.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            match exit.recv_timeout(Duration::from_millis(20)) {
                Ok(code) => break code,
                Err(mpsc::RecvTimeoutError::Timeout) => assert!(Instant::now() < deadline),
                Err(error) => panic!("{error}"),
            }
        };
        process.join().unwrap();
        assert_eq!(code, crate::builder_process::exit_idle::EXIT_IDLE);
        assert!(out.messages().iter().filter(|message| message.get("id").is_some()).count() >= 2);
    }

    #[test]
    fn a_state_folder_that_cannot_be_made_is_exit_two() {
        let dir = temp_dir("run-builder-no-folder");
        std::fs::write(dir.join("file"), "").unwrap();
        let out = Captured::default();
        assert_eq!(run_builder(Cursor::new(Vec::new()), out.clone(), options(&dir.join("file").join("state"))), 2);
        assert!(out.messages().is_empty());
    }

    #[test]
    fn zit_a_builder_on_a_fresh_state_folder_makes_it_owner_only() {
        let dir = temp_dir("run-builder-private");
        let state = dir.join("state");
        assert!(!state.exists());
        assert_eq!(run_builder(Cursor::new(Vec::new()), Captured::default(), options(&state)), 0);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&state).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "state folder mode: {mode:o}");
        }
        #[cfg(windows)]
        {
            use ::host_lock::owner_only::{current_user_sid, path_owner_and_dacl};
            let sid = current_user_sid().unwrap();
            let (owned_by_user, dacl) = path_owner_and_dacl(&state);
            let expected = [
                format!("D:P(A;OICI;GA;;;{sid})"),
                format!("D:P(A;OICI;FA;;;{sid})"),
                format!("D:P(A;;FA;;;{sid})(A;OICIIO;GA;;;{sid})"),
            ];
            assert!(owned_by_user, "state folder owner is not current user {sid}");
            assert!(expected.contains(&dacl), "state folder DACL: {dacl}");
        }
    }

    #[test]
    fn rit_a_closed_pipe_after_ready_exits_zero_and_lets_the_folder_go() {
        let dir = temp_dir("run-builder-closed");
        let out = Captured::default();
        let code = run_builder(Cursor::new(Vec::new()), out.clone(), options(&dir));
        assert_eq!(code, 0);
        assert_eq!(out.messages(), vec![json!({ "op": "ready", "pid": std::process::id() })]);
        assert!(!dir.join(BUILDER_LOCK_FILE).exists(), "builder.pid is removed on a clean exit");
    }

    // Only the builder thread sees the signal, forcing the close's source read to select zero before the watcher can.
    #[test]
    fn rit_a_signal_recorded_before_the_close_is_handled_selects_zero_grace() {
        use ::builder::builder::take_stop_graces;
        let me = std::thread::current().id();
        let dir = temp_dir("run-builder-signal-before-close");
        let mut opts = options(&dir);
        opts.exit_grace = Duration::from_secs(13);
        opts.stop_signal = Some(Arc::new(move || std::thread::current().id() == me));
        take_stop_graces();
        let code = run_builder(Cursor::new(Vec::new()), Captured::default(), opts);
        let graces = take_stop_graces();
        assert_eq!(code, 0);
        assert_eq!(graces.iter().map(|entry| entry.grace).collect::<Vec<_>>(), [Duration::ZERO]);
    }

    // The close's source read returns false and makes later reads true, without letting the watcher signal first.
    #[test]
    fn rit_a_signal_after_the_close_is_ignored_and_keeps_the_exit_grace() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use ::builder::builder::take_stop_graces;
        let me = std::thread::current().id();
        let dir = temp_dir("run-builder-signal-after-close");
        let mut opts = options(&dir);
        opts.exit_grace = Duration::from_secs(13);
        let grace = opts.exit_grace;
        let signalled = AtomicBool::new(false);
        opts.stop_signal = Some(Arc::new(move || {
            if std::thread::current().id() == me {
                signalled.swap(true, Ordering::SeqCst)
            } else {
                signalled.load(Ordering::SeqCst)
            }
        }));
        take_stop_graces();
        let code = run_builder(Cursor::new(Vec::new()), Captured::default(), opts);
        let graces = take_stop_graces();
        assert_eq!(code, 0);
        assert_eq!(graces.iter().map(|entry| entry.grace).collect::<Vec<_>>(), [grace]);
    }

    #[test]
    fn rit_every_request_read_before_the_close_is_answered() {
        let dir = temp_dir("run-builder-requests");
        let out = Captured::default();
        let input = "{\"id\":1,\"op\":\"caughtUp\",\"root\":\"/nowhere\"}\n{\"id\":2,\"op\":\"nonsense\"}\nnot json\n";
        let code = run_builder(Cursor::new(input.as_bytes().to_vec()), out.clone(), options(&dir));
        assert_eq!(code, 0);
        let messages = out.messages();
        assert_eq!(messages[0]["op"], "ready");
        let reply = |id: u64| messages.iter().find(|m| m["id"] == id).cloned().unwrap_or(Value::Null);
        assert_eq!(reply(1), json!({ "id": 1, "ok": true }));
        assert_eq!(reply(2)["ok"], false);
        assert_eq!(reply(2)["errorName"], "Error");
        assert_eq!(messages.len(), 3, "the line with no id is only logged: {messages:?}");
    }

    #[cfg(unix)]
    #[test]
    fn rit_closing_with_a_request_past_grace_removes_builder_pid() {
        const LONG: Duration = Duration::from_secs(60);
        // Hang guard for the pins-job and return waits, far above load: 60 s can be missed at load 80–100;
        // no timing assertion depends on it.
        const HANG: Duration = Duration::from_secs(600);
        let dir = Arc::new(temp_dir("run-builder-close-busy"));
        let mut opts = options(&dir);
        opts.exit_grace = Duration::from_millis(50);
        let keep_dir = dir.clone();
        opts.service.log = Arc::new(move |_: &str| { let _ = &keep_dir; });
        let (entered, heard) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        opts.service.job_log = holding_job_log(opts.service.job_log.clone(), move || {
            entered.send(()).unwrap();
            let _ = blocked.lock().unwrap().recv();
        });
        let (reader, mut writer) = UnixStream::pair().unwrap();
        let out = Captured::default();
        let (done, finished) = mpsc::channel();
        let runner = std::thread::spawn(move || { done.send(run_builder(reader, out, opts)).unwrap(); });
        writeln!(writer, "{}", json!({"id": 1, "op": "runMaintenance"})).unwrap();
        heard.recv_timeout(HANG).expect("hang guard: the maintenance job did not reach its pins job within 600 s");
        drop(writer);
        let returned = finished.recv_timeout(HANG);
        let pid_removed = !dir.join(BUILDER_LOCK_FILE).exists();
        let _ = release.send(());
        let code = returned.expect("run_builder returned after the pipe close while the job was blocked");
        runner.join().unwrap();
        let deadline = Instant::now() + LONG;
        while Arc::strong_count(&dir) != 1 {
            assert!(Instant::now() < deadline, "worker did not release its temp directory");
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(code, 0);
        assert!(pid_removed, "builder.pid must be removed even with a request past grace");
    }

    #[cfg(unix)]
    #[test]
    fn rit_injected_stop_signal_uses_zero_grace_and_removes_builder_pid() {
        use std::sync::atomic::{AtomicBool, Ordering};
        const LONG: Duration = Duration::from_secs(60);
        let dir = Arc::new(temp_dir("run-builder-signal-busy"));
        let mut opts = options(&dir);
        opts.exit_grace = LONG + LONG;
        let signal = Arc::new(AtomicBool::new(false));
        let source = signal.clone();
        opts.stop_signal = Some(Arc::new(move || source.load(Ordering::SeqCst)));
        let keep_dir = dir.clone();
        opts.service.log = Arc::new(move |_: &str| { let _ = &keep_dir; });
        let (entered, heard) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        opts.service.job_log = holding_job_log(opts.service.job_log.clone(), move || {
            entered.send(()).unwrap();
            let _ = blocked.lock().unwrap().recv_timeout(LONG + LONG);
        });
        let (reader, mut writer) = UnixStream::pair().unwrap();
        let (done, finished) = mpsc::channel();
        let runner = std::thread::spawn(move || { done.send(run_builder(reader, Captured::default(), opts)).unwrap(); });
        writeln!(writer, "{}", json!({"id": 1, "op": "runMaintenance"})).unwrap();
        heard.recv_timeout(LONG).unwrap();
        signal.store(true, Ordering::SeqCst);
        let result = finished.recv_timeout(LONG);
        let pid_removed = !dir.join(BUILDER_LOCK_FILE).exists();
        release.send(()).unwrap();
        drop(writer);
        runner.join().unwrap();
        let deadline = Instant::now() + LONG;
        while Arc::strong_count(&dir) != 1 {
            assert!(Instant::now() < deadline, "worker did not release its temp directory");
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(result.unwrap(), 0, "signal must return before the longer exit grace");
        assert!(pid_removed, "signal shutdown must remove builder.pid");
    }

    #[cfg(unix)]
    #[test]
    fn rit_a_running_job_keeps_the_queue_after_its_runner_returns() {
        const LONG: Duration = Duration::from_secs(60);
        // Hang guard for the pins-job and return waits, far above load: 60 s can be missed at load 80–100;
        // no timing assertion depends on it.
        const HANG: Duration = Duration::from_secs(600);
        let dir = Arc::new(temp_dir("run-builder-queue-guard"));
        let mut opts = options(&dir);
        opts.exit_grace = Duration::from_millis(50);
        let keep_dir = dir.clone();
        opts.service.log = Arc::new(move |_: &str| { let _ = &keep_dir; });
        let (entered, heard) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        opts.service.job_log = holding_job_log(opts.service.job_log.clone(), move || {
            entered.send(()).unwrap();
            let _ = blocked.lock().unwrap().recv();
        });
        let (reader, mut writer) = UnixStream::pair().unwrap();
        let (done, finished) = mpsc::channel();
        let runner = std::thread::spawn(move || { done.send(run_builder(reader, Captured::default(), opts)).unwrap(); });
        writeln!(writer, "{}", json!({"id": 1, "op": "runMaintenance"})).unwrap();
        heard.recv_timeout(HANG).expect("hang guard: the maintenance job did not reach its pins job within 600 s");
        drop(writer);
        let returned = finished.recv_timeout(HANG);
        let pid_removed = !dir.join(BUILDER_LOCK_FILE).exists();
        let mut second_opts = options(&dir);
        second_opts.queue_busy_wait = Duration::from_millis(50);
        second_opts.queue_retry = Duration::from_millis(10);
        let second = run_builder(Cursor::new(Vec::new()), Captured::default(), second_opts);
        let _ = release.send(());
        let first = returned.expect("run_builder returned after the pipe close while the job was blocked");
        runner.join().unwrap();
        let deadline = Instant::now() + LONG;
        while Arc::strong_count(&dir) != 1 {
            assert!(Instant::now() < deadline, "worker did not release its temp directory");
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(first, 0);
        assert!(pid_removed, "the second builder must be blocked by the queue, not builder.pid");
        assert_eq!(second, 2, "a running job still owns the in-process queue");
    }

    #[cfg(unix)]
    #[test]
    fn rit_closing_rejects_a_queued_request_without_starting_its_job() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use ::builder::QueueClock;
        use ::builder::SystemClock;

        struct EnqueueClock {
            armed: Arc<AtomicBool>,
            entered: mpsc::Sender<()>,
        }
        impl QueueClock for EnqueueClock {
            fn now_ms(&self) -> u64 {
                if self.armed.swap(false, Ordering::SeqCst) {
                    let _ = self.entered.send(());
                }
                SystemClock.now_ms()
            }
        }
        const LONG: Duration = Duration::from_secs(60);
        let dir = Arc::new(temp_dir("run-builder-queued-close"));
        let mut opts = options(&dir);
        opts.exit_grace = Duration::from_millis(50);
        let keep_dir = dir.clone();
        opts.service.log = Arc::new(move |_: &str| { let _ = &keep_dir; });
        let jobs = Arc::new(Mutex::new(Vec::<String>::new()));
        let lines = jobs.clone();
        opts.service.job_log = Arc::new(move |line| lines.lock().unwrap().push(line.to_string()));
        let armed = Arc::new(AtomicBool::new(false));
        let (queued, saw_enqueue) = mpsc::channel();
        opts.service.clock = Arc::new(EnqueueClock { armed: armed.clone(), entered: queued });
        let (entered, heard) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        opts.service.job_log = holding_job_log(opts.service.job_log.clone(), move || {
            let _ = entered.send(());
            let _ = blocked.lock().unwrap().recv_timeout(LONG);
        });
        let (reader, mut writer) = UnixStream::pair().unwrap();
        let out = Captured::default();
        let output = out.clone();
        let (done, finished) = mpsc::channel();
        let runner = std::thread::spawn(move || { done.send(run_builder(reader, output, opts)).unwrap(); });
        writeln!(writer, "{}", json!({"id": 1, "op": "runMaintenance"})).unwrap();
        heard.recv_timeout(LONG).unwrap();
        armed.store(true, Ordering::SeqCst);
        writeln!(writer, "{}", json!({"id": 2, "op": "runMaintenance"})).unwrap();
        // The runner is blocked at the pins job; this clock call is made under the queue lock by the second enqueue.
        saw_enqueue.recv_timeout(LONG).unwrap();
        drop(writer);
        let code = finished.recv_timeout(LONG).unwrap();
        release.send(()).unwrap();
        drop(release);
        runner.join().unwrap();
        let deadline = Instant::now() + LONG;
        while Arc::strong_count(&dir) != 1 {
            assert!(Instant::now() < deadline, "worker did not release its temp directory");
            std::thread::sleep(Duration::from_millis(25));
        }
        let messages = out.messages();
        let second = messages.iter().find(|message| message["id"] == 2).cloned().unwrap_or(Value::Null);
        let cleanup_starts = jobs.lock().unwrap().iter().filter(|line| line.contains(" job start maintain-clean-up ")).count();
        assert_eq!(code, 0);
        assert_eq!(second["ok"], false, "queued request must be rejected: {second}");
        assert_eq!(second["error"], "the index builder is stopping");
        assert_eq!(cleanup_starts, 1, "only the first window's cleanup job may start");
    }

    // The held queue stays busy until the signal is observed; LONG is only the hang guard.
    #[test]
    fn rit_signal_interrupts_the_startup_queue_wait() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use ::builder::BuilderQueue;
        use ::builder::SystemClock;

        const LONG: Duration = Duration::from_secs(60);
        let dir = temp_dir("run-builder-signal-startup");
        let held = BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap();
        let mut opts = options(&dir);
        opts.queue_busy_wait = LONG + LONG;
        opts.queue_retry = Duration::from_millis(50);
        let fired = Arc::new(AtomicBool::new(false));
        let flag = fired.clone();
        opts.stop_signal = Some(Arc::new(move || flag.load(Ordering::SeqCst)));
        let out = Captured::default();
        let written = out.clone();
        let (done, finished) = mpsc::channel();
        let runner = std::thread::spawn(move || {
            let _ = done.send(run_builder(Cursor::new(Vec::new()), written, opts));
        });
        let deadline = Instant::now() + LONG;
        while !dir.join(BUILDER_LOCK_FILE).exists() {
            assert!(Instant::now() < deadline, "builder did not claim the state folder");
            std::thread::sleep(Duration::from_millis(25));
        }
        fired.store(true, Ordering::SeqCst);
        let result = finished.recv_timeout(LONG);
        let pid_removed = !dir.join(BUILDER_LOCK_FILE).exists();
        let messages = out.messages();
        drop(held);
        runner.join().unwrap();
        assert_eq!(result.ok(), Some(0), "signal must end startup before the queue busy wait expires");
        assert!(pid_removed, "startup signal removes builder.pid");
        assert!(messages.is_empty(), "startup interrupted before ready: {messages:?}");
    }

    // The 1 s grace is the behavior under test, after the maintenance job starts.
    #[cfg(unix)]
    #[test]
    fn rit_pipe_close_grants_the_running_job_its_grace() {
        use std::sync::atomic::{AtomicBool, Ordering};
        const LONG: Duration = Duration::from_secs(60);
        let grace = Duration::from_secs(1);
        let dir = Arc::new(temp_dir("run-builder-grace-order"));
        let mut opts = options(&dir);
        opts.exit_grace = grace;
        let keep_dir = dir.clone();
        opts.service.log = Arc::new(move |_: &str| { let _ = &keep_dir; });
        let job_done = Arc::new(AtomicBool::new(false));
        let ended = job_done.clone();
        let (entered, heard) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        opts.service.job_log = holding_job_log(opts.service.job_log.clone(), move || {
            entered.send(()).unwrap();
            let _ = blocked.lock().unwrap().recv_timeout(LONG + LONG);
            ended.store(true, Ordering::SeqCst);
        });
        let (reader, mut writer) = UnixStream::pair().unwrap();
        let (done, finished) = mpsc::channel();
        let runner = std::thread::spawn(move || { done.send(run_builder(reader, Captured::default(), opts)).unwrap(); });
        writeln!(writer, "{}", json!({"id": 1, "op": "runMaintenance"})).unwrap();
        heard.recv_timeout(LONG).unwrap();
        let started = Instant::now();
        drop(writer);
        let code = finished.recv_timeout(LONG).unwrap();
        let elapsed = started.elapsed();
        let ended_before_return = job_done.load(Ordering::SeqCst);
        release.send(()).unwrap();
        runner.join().unwrap();
        let deadline = Instant::now() + LONG;
        while Arc::strong_count(&dir) != 1 {
            assert!(Instant::now() < deadline, "worker did not release its temp directory");
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(code, 0);
        assert!(elapsed >= grace, "pipe close must allow the whole grace: {elapsed:?}");
        assert!(!ended_before_return, "the running job remained blocked through exit");
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "isolated signal-handler child"]
    fn signal_guards_child() {
        use super::super::install_stop_signals::install_stop_signals;
        for signal in [libc::SIGTERM, libc::SIGINT] {
            // SAFETY: the disposable child sets its own signal dispositions before installing handlers.
            unsafe { libc::signal(signal, libc::SIG_DFL) };
        }
        let (first, _) = install_stop_signals();
        let (second, second_source) = install_stop_signals();
        drop(first);
        for signal in [libc::SIGTERM, libc::SIGINT] {
            // SAFETY: the isolated child temporarily inspects and restores its own signal disposition.
            let previous = unsafe { libc::signal(signal, libc::SIG_IGN) };
            unsafe { libc::signal(signal, previous) };
            assert_ne!(previous, libc::SIG_DFL, "a live guard must keep the handler installed");
            assert_ne!(previous, libc::SIG_IGN, "a live guard must not ignore the signal");
        }
        // SAFETY: the second guard is live in this disposable child process.
        assert_eq!(unsafe { libc::raise(libc::SIGTERM) }, 0);
        assert!(second_source(), "the remaining guard receives signals");
        drop(second);
        for signal in [libc::SIGTERM, libc::SIGINT] {
            // SAFETY: the isolated child checks and restores its own signal disposition.
            let previous = unsafe { libc::signal(signal, libc::SIG_IGN) };
            unsafe { libc::signal(signal, previous) };
            assert_eq!(previous, libc::SIG_DFL, "the last guard restores the default");
        }
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "isolated signal-handler child"]
    fn signal_delivery_child() {
        use super::super::install_stop_signals::install_stop_signals;
        let (_first, first_source) = install_stop_signals();
        // SAFETY: the handler was just installed in this disposable child process.
        assert_eq!(unsafe { libc::raise(libc::SIGTERM) }, 0);
        assert!(first_source(), "the first run observes its signal");
        let (_second, second_source) = install_stop_signals();
        assert!(first_source(), "starting a second run must not erase the first run's signal");
        // SAFETY: both guards are still live in this disposable child process.
        assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        assert!(first_source() && second_source(), "a signal reaches every active run");
    }

    #[cfg(unix)]
    #[test]
    fn handlers_keep_installed_until_the_last_drop() {
        signal_handler_child("builder_process::run_builder_tests::integration::signal_guards_child");
    }

    #[cfg(unix)]
    #[test]
    fn handlers_second_install_does_not_erase_a_signal() {
        signal_handler_child("builder_process::run_builder_tests::integration::signal_delivery_child");
    }

    #[cfg(unix)]
    #[test]
    fn rit_injected_signal_passes_zero_grace_to_service_stop() {
        use ::builder::builder::take_stop_graces;
        const LONG: Duration = Duration::from_secs(60);
        let dir = temp_dir("run-builder-observed-signal-grace");
        let out = Captured::default();
        let ready = out.clone();
        let mut opts = options(&dir);
        opts.exit_grace = Duration::from_secs(13);
        opts.stop_signal = Some(Arc::new(move || {
            ready.0.lock().unwrap().windows(b"\"op\":\"ready\"".len()).any(|part| part == b"\"op\":\"ready\"")
        }));
        let (reader, writer) = UnixStream::pair().unwrap();
        let (done, released) = mpsc::channel::<()>();
        // LONG is a hang guard: closing the input unblocks a runner that misses its signal.
        let guard = std::thread::spawn(move || { let _ = released.recv_timeout(LONG); drop(writer); });
        take_stop_graces();
        let code = run_builder(reader, out.clone(), opts);
        let graces = take_stop_graces();
        let _ = done.send(());
        guard.join().unwrap();
        assert_eq!(code, 0);
        assert!(out.messages().iter().any(|message| message["op"] == "ready"));
        assert_eq!(graces.iter().map(|entry| entry.grace).collect::<Vec<_>>(), [Duration::ZERO], "a signal passes zero grace to stop");
        assert!(graces.iter().all(|entry| entry.teardown_wait <= Duration::from_secs(2)), "the teardown wait is bounded");
    }

    #[test]
    fn rit_pipe_close_passes_exit_grace_to_service_stop() {
        use ::builder::builder::take_stop_graces;
        let dir = temp_dir("run-builder-observed-close-grace");
        let mut opts = options(&dir);
        opts.exit_grace = Duration::from_secs(13);
        let grace = opts.exit_grace;
        take_stop_graces();
        let code = run_builder(Cursor::new(Vec::new()), Captured::default(), opts);
        let graces = take_stop_graces();
        assert_eq!(code, 0);
        assert_eq!(graces.iter().map(|entry| entry.grace).collect::<Vec<_>>(), [grace], "pipe close passes its configured grace to stop");
        assert!(graces.iter().all(|entry| entry.teardown_wait <= Duration::from_secs(2)), "the teardown wait is bounded");
    }

    #[test]
    fn rit_a_folder_another_live_builder_holds_is_exit_two_with_nothing_written() {
        let dir = temp_dir("run-builder-busy");
        let other = Other(Command::new("sleep").arg("30").spawn().unwrap());
        let pid = other.0.id();
        let body = json!({ "pid": pid, "serverPid": 1, "startTime": process_start_time(pid) }).to_string();
        std::fs::write(dir.join(BUILDER_LOCK_FILE), &body).unwrap();
        let logged = Arc::new(Mutex::new(Vec::new()));
        let mut options = options(&dir);
        let sink = logged.clone();
        options.service.log = Arc::new(move |line: &str| sink.lock().unwrap().push(line.to_string()));
        let out = Captured::default();
        assert_eq!(run_builder(Cursor::new(Vec::new()), out.clone(), options), 2);
        assert!(out.messages().is_empty(), "no ready");
        assert!(logged.lock().unwrap().iter().any(|l| l.contains(&format!("pid {pid}"))));
        assert_eq!(std::fs::read_to_string(dir.join(BUILDER_LOCK_FILE)).unwrap(), body);
    }
}
