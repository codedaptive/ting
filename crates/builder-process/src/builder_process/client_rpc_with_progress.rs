use std::io::Write;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::client_shared::ClientShared;
use super::client_state::ClientState;
use super::when_up::when_up;
use super::BuildEvent;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

const NO_DEADLINE_RECHECK: Duration = Duration::from_secs(1);

type Answered = Result<Option<serde_json::Value>, WatchSyncError>;
type Input = Arc<Mutex<Box<dyn Write + Send>>>;

struct Request {
    id: u64,
    line: String,
    generation: u64,
    deadline: Option<(Instant, Duration)>,
}

pub(super) fn client_rpc_with_progress(
    shared: &ClientShared,
    make: impl FnOnce(u64) -> BuilderRequest,
    timeout: Option<Duration>,
    progress: Option<&mut dyn FnMut(&BuildEvent)>,
) -> Answered {
    let deadline = timeout.map(|limit| (Instant::now() + limit, limit));
    let up_wait = shared.options.timings.up_wait;
    let (mut state, _) = when_up(shared, shared.lock(), timeout.unwrap_or(up_wait).min(up_wait));
    let (generation, stdin) = target(&state).ok_or_else(not_running)?;
    let id = state.next_id;
    state.next_id += 1;
    state.pending.insert(id, None);
    if progress.is_some() {
        state.progress.insert(id, Vec::new());
    }
    drop(state);

    let mut line = serde_json::to_string(&make(id)).unwrap_or_default();
    line.push('\n');
    send(stdin, &line);
    let request = Request { id, line, generation, deadline };
    let (mut state, answer) = wait_for_answer(shared, request, progress);
    state.pending.remove(&id);
    state.progress.remove(&id);
    answer
}

fn target(state: &ClientState) -> Option<(u64, Input)> {
    let child = state.child.as_ref().filter(|_| state.up && !state.stopping)?;
    Some((child.generation, child.stdin.clone()?))
}

fn send(stdin: Input, line: &str) {
    let mut stdin = stdin.lock().unwrap_or_else(|e| e.into_inner());
    let _ = stdin.write_all(line.as_bytes()).and_then(|()| stdin.flush());
}

fn not_running() -> WatchSyncError {
    WatchSyncError::Failed("the index builder is not running".into())
}

fn remaining(deadline: Option<(Instant, Duration)>) -> Result<Option<Duration>, WatchSyncError> {
    let Some((at, timeout)) = deadline else { return Ok(None) };
    let left = at.saturating_duration_since(Instant::now());
    if left.is_zero() {
        let ms = timeout.as_millis();
        return Err(WatchSyncError::Failed(format!("the index builder did not answer within {ms} ms")));
    }
    Ok(Some(left))
}

fn wait_for_answer<'a>(
    shared: &'a ClientShared,
    mut request: Request,
    mut progress: Option<&mut dyn FnMut(&BuildEvent)>,
) -> (MutexGuard<'a, ClientState>, Answered) {
    let mut state = shared.lock();
    let id = request.id;
    loop {
        let events = state.progress.get_mut(&id).map(std::mem::take).unwrap_or_default();
        if let (false, Some(progress)) = (events.is_empty(), progress.as_mut()) {
            drop(state);
            events.iter().for_each(|event| progress(event));
            state = shared.lock();
            continue;
        }
        match state.pending.get_mut(&id).map(Option::take) {
            Some(Some(answer)) => return (state, answer),
            Some(None) => {}
            None => return (state, Err(not_running())),
        }
        let wait = match remaining(request.deadline) {
            Ok(wait) => wait,
            Err(error) => return (state, Err(error)),
        };
        if state.stopping || state.child.as_ref().is_some_and(|child| child.generation == request.generation) {
            state = shared.wait(state, wait.unwrap_or(NO_DEADLINE_RECHECK));
            continue;
        }
        let up_wait = shared.options.timings.up_wait;
        (state, _) = when_up(shared, state, wait.unwrap_or(up_wait).min(up_wait));
        if !matches!(state.pending.get(&id), Some(None)) {
            continue;
        }
        let next = remaining(request.deadline).and_then(|_| target(&state).ok_or_else(not_running));
        let (generation, stdin) = match next {
            Ok(next) => next,
            Err(error) => return (state, Err(error)),
        };
        drop(state);
        send(stdin, &request.line);
        request.generation = generation;
        state = shared.lock();
    }
}
