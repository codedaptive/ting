// codechi:test rit
use std::io::Write;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::apply_message::apply_message;
use super::client_rpc_with_progress::client_rpc_with_progress;
use super::client_shared::ClientShared;
use super::running_builder::RunningBuilder;
use super::BuilderClientOptions;
use ::builder::{BuildProgress, BuilderPush, BuilderReply, BuilderRequest, BuilderToServer};
use ::index::{IndexPhase, IndexProgress};
use ::watch_sync::WatchSyncError;

/// A builder's stdin that, when the request is written, applies `messages` to the client's state as its reader
/// would (all of them before the call waits), and notes whether the request had progress registered then; with no
/// `messages` the write fails as a broken pipe.
struct Builder {
    shared: Weak<ClientShared>,
    messages: Option<Vec<BuilderToServer>>,
    registered: Arc<Mutex<Option<bool>>>,
}

impl Write for Builder {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let Some(messages) = self.messages.take() else {
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        };
        let shared = self.shared.upgrade().unwrap();
        let mut state = shared.lock();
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

fn report(phase: IndexPhase, current: usize) -> IndexProgress {
    IndexProgress { phase, current, total: 40, current_file: Some("src/a.rs".into()) }
}

/// Runs the call on `messages`, taking progress when `taking`: its answer, the reports handed over (each with
/// whether the client's lock was free then), whether progress was registered at the write, and whether any request
/// is left pending or registered.
fn run(
    messages: Option<Vec<BuilderToServer>>,
    taking: bool,
    timeout: Option<Duration>,
) -> (Result<Option<Value>, WatchSyncError>, Vec<(IndexProgress, bool)>, Option<bool>, bool) {
    let (shared, registered) = up(messages);
    let mut handed = Vec::new();
    let mut take = |report: &IndexProgress| handed.push((report.clone(), shared.state.try_lock().is_ok()));
    let answer = client_rpc_with_progress(&shared, sync, timeout, taking.then_some(&mut take as &mut dyn FnMut(&IndexProgress)));
    let state = shared.lock();
    let left = !state.pending.is_empty() || !state.progress.is_empty();
    drop(state);
    let registered = *registered.lock().unwrap();
    (answer, handed, registered, left)
}

// Progress before the reply reaches the callback in order, lock free, before the answer; another request's does
// not; nothing stays registered after the answer or a failed write; a call taking no progress registers nothing.
#[test]
fn progress_before_the_reply_is_handed_over_and_the_registration_goes() {
    let arrived = || {
        Some(vec![pushed(1, IndexPhase::Scanning, 3), pushed(2, IndexPhase::Parsing, 9), pushed(1, IndexPhase::Parsing, 12), reply(1)])
    };
    let answered = Ok(Some(json!({ "filesChanged": 3 })));
    let broken = Err(WatchSyncError::Failed("cannot write to the index builder: broken pipe".into()));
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
