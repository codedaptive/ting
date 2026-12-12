use std::io::Write;
use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::client_shared::ClientShared;
use super::client_state::ClientState;
use super::when_up::when_up;
use super::BuildEvent;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

const NO_DEADLINE_RECHECK: Duration = Duration::from_secs(1);

type Answered = Result<Option<serde_json::Value>, WatchSyncError>;

pub(super) fn client_rpc_with_progress(
    shared: &ClientShared,
    make: impl FnOnce(u64) -> BuilderRequest,
    timeout: Option<Duration>,
    progress: Option<&mut dyn FnMut(&BuildEvent)>,
) -> Answered {
    let (mut state, up) = when_up(shared, shared.lock(), shared.options.timings.up_wait);
    let stdin = match state.child.as_ref().and_then(|child| child.stdin.clone()) {
        Some(stdin) if up => stdin,
        _ => return Err(not_running()),
    };
    let id = state.next_id;
    state.next_id += 1;
    state.pending.insert(id, None);
    if progress.is_some() {
        state.progress.insert(id, Vec::new());
    }
    drop(state);

    let mut line = serde_json::to_string(&make(id)).unwrap_or_default();
    line.push('\n');
    let written = {
        let mut stdin = stdin.lock().unwrap_or_else(|e| e.into_inner());
        stdin.write_all(line.as_bytes()).and_then(|()| stdin.flush())
    };
    drop(stdin);
    let (mut state, answer) = match written {
        Err(e) => {
            let mut state = shared.lock();
            state.pending.remove(&id);
            (state, Err(WatchSyncError::Failed(format!("cannot write to the index builder: {e}"))))
        }
        Ok(()) => wait_for_answer(shared, shared.lock(), id, timeout, progress),
    };
    state.progress.remove(&id);
    answer
}

fn not_running() -> WatchSyncError {
    WatchSyncError::Failed("the index builder is not running".into())
}

fn wait_for_answer<'a>(
    shared: &'a ClientShared,
    mut state: MutexGuard<'a, ClientState>,
    id: u64,
    timeout: Option<Duration>,
    mut progress: Option<&mut dyn FnMut(&BuildEvent)>,
) -> (MutexGuard<'a, ClientState>, Answered) {
    let deadline = timeout.map(|timeout| (Instant::now() + timeout, timeout));
    loop {
        let events = state.progress.get_mut(&id).map(std::mem::take).unwrap_or_default();
        if let (false, Some(progress)) = (events.is_empty(), progress.as_mut()) {
            drop(state);
            events.iter().for_each(|event| progress(event));
            state = shared.lock();
            continue;
        }
        match state.pending.get(&id) {
            Some(Some(_)) => {
                let answer = state.pending.remove(&id).flatten().unwrap_or_else(|| Err(not_running()));
                return (state, answer);
            }
            Some(None) => {}
            None => return (state, Err(not_running())),
        }
        let wait = match deadline {
            Some((at, timeout)) => {
                let now = Instant::now();
                if now >= at {
                    state.pending.remove(&id);
                    let ms = timeout.as_millis();
                    let failure = format!("the index builder did not answer within {ms} ms");
                    return (state, Err(WatchSyncError::Failed(failure)));
                }
                at - now
            }
            None => NO_DEADLINE_RECHECK,
        };
        state = shared.wait(state, wait);
    }
}
