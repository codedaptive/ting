use crate::restart::builder_exited;
use crate::state::{ClientShared, ClientState};
use crate::tracking::{client_key, ensure_with, resend_asks};
use builder_protocol::{BuilderPush, BuilderReply, BuilderToServer};
use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdout};
use std::sync::Arc;
use std::time::Instant;
use watch_sync_errors::WatchSyncError;

/// The reader thread of the child of `generation`: each stdout line that is a `BuilderToServer` message goes into
/// the state while this is still the current child (`apply_message`); other lines are not the protocol and are
/// skipped. On `ready` every held root and build is asked for again, each `ensure` on a thread of its own (its
/// reply comes through this thread). When stdout ends the child is waited for and its exit handled
/// (`builder_exited`), which schedules the next builder.
pub(crate) fn read_builder(shared: Arc<ClientShared>, mut child: Child, stdout: ChildStdout, generation: u64) {
    for line in BufReader::new(stdout).split(b'\n') {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_slice::<BuilderToServer>(line.trim_ascii()) else { continue };
        let mut state = shared.lock();
        if state.child.as_ref().map(|child| child.generation) != Some(generation) {
            continue;
        }
        let asks = if apply_message(&mut state, message) { resend_asks(&mut state) } else { Vec::new() };
        drop(state);
        shared.notify();
        for ask in asks {
            let resending = shared.clone();
            let resend = move || {
                ensure_with(&resending, ask);
            };
            if let Err(e) = std::thread::Builder::new().name("tessera-builder-resend".into()).spawn(resend) {
                shared.log(&format!("could not send a root to the new index builder: {e}"));
            }
        }
    }
    let status = child.wait();
    let pid = child.id();
    let mut state = shared.lock();
    let stopping = state.stopping;
    let exited = builder_exited(&mut state, generation, Instant::now(), &shared.options.timings);
    drop(state);
    shared.notify();
    if exited && !stopping {
        let how = status.map_or_else(|e| format!("unknown: {e}"), |status| status.to_string());
        shared.log(&format!("index builder (pid {pid}) exited ({how}); restarting"));
    }
}

/// The fork's `onMessage`. A reply answers its waiting request (`ok` with its result; otherwise `LockUnavailable`
/// for the error name `LockUnavailableError`, `NotHeld` for `NotHeldError`, else `Failed`, the message kept); a reply
/// nobody waits for is dropped.
/// `ready` marks the builder up and returns true: the caller sends the held roots and builds again. `freshness` is
/// kept under its root and the push's folder whether or not that hold is held yet (the first push arrives before the
/// `ensure` reply that makes it held). `released` forgets its root in the push's folder only; the root's holds in
/// other folders stay. `progress` is buffered after the earlier progress of its request when that request's caller
/// takes progress (it has an entry in `progress`), and dropped otherwise.
pub(crate) fn apply_message(state: &mut ClientState, message: BuilderToServer) -> bool {
    match message {
        BuilderToServer::Reply(reply) => {
            if let Some(slot @ None) = state.pending.get_mut(&reply.id) {
                *slot = Some(result_of(reply));
            }
            false
        }
        BuilderToServer::Push(BuilderPush::Ready { .. }) => {
            state.up = true;
            true
        }
        BuilderToServer::Push(BuilderPush::Freshness { state: freshness, folder }) => {
            state.fresh.insert(client_key(&freshness.root, folder.as_deref()), freshness);
            false
        }
        BuilderToServer::Push(BuilderPush::Released { root, folder }) => {
            let key = client_key(&root, folder.as_deref());
            state.held.remove(&key);
            state.fresh.remove(&key);
            false
        }
        BuilderToServer::Push(BuilderPush::Progress { request, progress }) => {
            if let Some(buffered) = state.progress.get_mut(&request) {
                buffered.push(progress);
            }
            false
        }
    }
}

fn result_of(reply: BuilderReply) -> Result<Option<serde_json::Value>, WatchSyncError> {
    if reply.ok {
        return Ok(reply.result);
    }
    let message = reply.error.unwrap_or_default();
    match reply.error_name.as_deref() {
        Some("LockUnavailableError") => Err(WatchSyncError::LockUnavailable(message)),
        Some("NotHeldError") => Err(WatchSyncError::NotHeld(message)),
        _ => Err(WatchSyncError::Failed(message)),
    }
}
