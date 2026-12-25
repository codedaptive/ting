// codechi:test rit
use std::io::Write;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::apply_message::apply_message;
use super::client_rpc_with_progress::client_rpc_with_progress;
use super::client_shared::ClientShared;
use super::running_builder::RunningBuilder;
use super::{BuildEvent, BuilderClientOptions};
use ::builder::{BuildProgress, BuilderPush, BuilderReply, BuilderRequest, BuilderToServer};
use ::index::{IndexPhase, IndexProgress};
use ::watch_sync::WatchSyncError;

use super::builder_exited::builder_exited;
use super::stand_in_builder::LIMIT;

struct Builder {
    shared: Weak<ClientShared>,
    messages: Option<Vec<BuilderToServer>>,
    registered: Arc<Mutex<Option<bool>>>,
}

impl Write for Builder {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let shared = self.shared.upgrade().unwrap();
        let mut state = shared.lock();
        let Some(messages) = self.messages.take() else {
            builder_exited(&mut state, 1, Instant::now(), &shared.options.timings, false);
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        };
        *self.registered.lock().unwrap() = Some(state.progress.contains_key(&1));
        for message in messages {
            apply_message(&mut state, message);
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A client whose builder is up and is the `Builder` of `messages`; `up_wait` 1 ms. Also whether request 1 had
/// progress registered when it was written (`None`: it was not written).
fn up(messages: Option<Vec<BuilderToServer>>) -> (Arc<ClientShared>, Arc<Mutex<Option<bool>>>) {
    let mut options = BuilderClientOptions::new("/nonexistent");
    options.timings.up_wait = Duration::from_millis(1);
    let shared = Arc::new(ClientShared::new(options));
    let registered = Arc::new(Mutex::new(None));
    let stdin = Builder { shared: Arc::downgrade(&shared), messages, registered: registered.clone() };
    let mut state = shared.lock();
    let stdin: Box<dyn Write + Send> = Box::new(stdin);
    state.child = Some(RunningBuilder { pid: 9, generation: 1, stdin: Some(Arc::new(Mutex::new(stdin))), started_at: Instant::now() });
    state.up = true;
    drop(state);
    (shared, registered)
}

fn sync(id: u64) -> BuilderRequest {
    BuilderRequest::Sync { id, root: "/r".into(), folder: None }
}

fn pushed(request: u64, phase: IndexPhase, current: usize) -> BuilderToServer {
    let progress = BuildProgress { phase, current, total: 40, current_file: Some("src/a.rs".into()) };
    BuilderToServer::Push(BuilderPush::Progress { request, progress })
}

fn reply(id: u64) -> BuilderToServer {
    BuilderToServer::Reply(BuilderReply { id, ok: true, result: Some(json!({ "filesChanged": 3 })), error: None, error_name: None })
}

fn report(phase: IndexPhase, current: usize) -> BuildEvent {
    BuildEvent::Progress(IndexProgress { phase, current, total: 40, current_file: Some("src/a.rs".into()) })
}

fn run(
    messages: Option<Vec<BuilderToServer>>,
    taking: bool,
    timeout: Option<Duration>,
) -> (Result<Option<Value>, WatchSyncError>, Vec<(BuildEvent, bool)>, Option<bool>, bool) {
    let (shared, registered) = up(messages);
    let mut handed = Vec::new();
    let mut take = |report: &BuildEvent| handed.push((report.clone(), shared.state.try_lock().is_ok()));
    let callback: Option<&mut dyn FnMut(&BuildEvent)> = taking.then_some(&mut take);
    let answer = client_rpc_with_progress(&shared, sync, timeout, callback);
    let state = shared.lock();
    let left = !state.pending.is_empty() || !state.progress.is_empty();
    drop(state);
    let registered = *registered.lock().unwrap();
    (answer, handed, registered, left)
}

struct Pipe(std::sync::mpsc::Sender<Vec<u8>>, bool);

impl Write for Pipe {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.send(bytes.to_vec()).unwrap();
        if self.1 {
            return Err(std::io::ErrorKind::BrokenPipe.into());
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn child(generation: u64, broken: bool) -> (RunningBuilder, std::sync::mpsc::Receiver<Vec<u8>>) {
    let (tx, rx) = std::sync::mpsc::channel();
    let stdin: Box<dyn Write + Send> = Box::new(Pipe(tx, broken));
    let stdin = Some(Arc::new(Mutex::new(stdin)));
    (RunningBuilder { pid: 9, generation, stdin, started_at: Instant::now() }, rx)
}

#[test]
fn an_idle_exit_resends_the_same_line_and_returns_the_next_builders_answer() {
    for (broken, delayed) in [(false, false), (true, false), (false, true)] {
        let mut options = BuilderClientOptions::new("/nonexistent");
        options.timings.up_wait = Duration::from_millis(5);
        let shared = Arc::new(ClientShared::new(options));
        let (first, original) = child(1, broken);
        let (second, resent) = child(2, false);
        let mut state = shared.lock();
        state.child = Some(first);
        state.up = true;
        drop(state);
        let caller = shared.clone();
        let rpc = std::thread::spawn(move || client_rpc_with_progress(&caller, sync, Some(LIMIT), None));
        let line = original.recv_timeout(LIMIT).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&line).unwrap(), json!({"op":"sync","id":1,"root":"/r"}));
        let mut state = shared.lock();
        assert!(builder_exited(&mut state, 1, Instant::now(), &shared.options.timings, true));
        if delayed {
            state.restart_at = None;
            shared.notify();
            let deadline = Instant::now() + LIMIT;
            while state.restart_at.is_none() {
                assert!(Instant::now() < deadline);
                state = shared.wait(state, deadline.saturating_duration_since(Instant::now()));
            }
            drop(state);
            std::thread::sleep(Duration::from_millis(25));
            state = shared.lock();
        }
        state.child = Some(second);
        state.up = true;
        drop(state);
        shared.notify();
        assert_eq!(resent.recv_timeout(LIMIT).unwrap(), line);
        shared.lock().pending.insert(1, Some(Ok(Some(json!(42)))));
        shared.notify();
        assert_eq!(rpc.join().unwrap(), Ok(Some(json!(42))));
        assert!(shared.lock().pending.is_empty());
    }
}

#[test]
fn an_idle_exit_answers_a_waiting_remove_index_with_the_stopping_line_and_never_resends_it() {
    let mut options = BuilderClientOptions::new("/nonexistent");
    options.timings.up_wait = Duration::from_millis(5);
    let shared = Arc::new(ClientShared::new(options));
    let (first, original) = child(1, false);
    let (second, resent) = child(2, false);
    let mut state = shared.lock();
    state.child = Some(first);
    state.up = true;
    drop(state);
    let caller = shared.clone();
    let remove = |id| BuilderRequest::RemoveIndex { id, root: "/r".into(), folder: None };
    let rpc = std::thread::spawn(move || client_rpc_with_progress(&caller, remove, Some(LIMIT), None));
    let line = original.recv_timeout(LIMIT).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&line).unwrap(), json!({"op":"removeIndex","id":1,"root":"/r"}));
    let mut state = shared.lock();
    assert!(builder_exited(&mut state, 1, Instant::now(), &shared.options.timings, true));
    state.child = Some(second);
    state.up = true;
    drop(state);
    shared.notify();
    assert_eq!(
        rpc.join().unwrap(),
        Err(WatchSyncError::Failed("the index builder is stopping, nothing was removed, run uninit again".into()))
    );
    assert!(resent.try_recv().is_err(), "the next builder was never asked to remove the index");
    assert!(shared.lock().pending.is_empty());
}

#[test]
fn progress_before_the_reply_is_handed_over_and_the_registration_goes() {
    let arrived = || {
        Some(vec![pushed(1, IndexPhase::Scanning, 3), pushed(2, IndexPhase::Parsing, 9), pushed(1, IndexPhase::Parsing, 12), reply(1)])
    };
    let answered = Ok(Some(json!({ "filesChanged": 3 })));
    let broken = Err(WatchSyncError::Failed("the index builder exited".into()));
    let both = vec![(report(IndexPhase::Scanning, 3), true), (report(IndexPhase::Parsing, 12), true)];
    let rows = [
        ("taking", arrived(), true, answered.clone(), both, Some(true)),
        ("not taking", arrived(), false, answered, Vec::new(), Some(false)),
        ("broken pipe", None, true, broken, Vec::new(), None),
    ];
    for (name, messages, taking, answer, reports, registered) in rows {
        let (got, handed, was_registered, left) = run(messages, taking, None);
        assert_eq!(got, answer, "{name}");
        assert_eq!(handed, reports, "{name}");
        assert_eq!(was_registered, registered, "{name}");
        assert!(!left, "{name}: nothing pending or registered");
    }
}

mod integration {
    use super::*;

    #[test]
    fn progress_is_handed_over_and_the_registration_goes_after_a_timeout() {
        let (got, handed, _, left) = run(Some(vec![pushed(1, IndexPhase::Storing, 2)]), true, Some(Duration::from_millis(5)));
        assert_eq!(got, Err(WatchSyncError::Failed("the index builder did not answer within 5 ms".into())));
        assert_eq!(handed, vec![(report(IndexPhase::Storing, 2), true)]);
        assert!(!left, "nothing pending or registered");
    }
}
