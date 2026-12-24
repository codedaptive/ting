use super::client_key::client_key;
use super::client_state::ClientState;
use super::BuildEvent;
use ::builder::BuilderPush;
use ::builder::BuilderReply;
use ::builder::BuilderToServer;
use ::watch_sync::WatchSyncError;

pub(super) fn apply_message(state: &mut ClientState, message: BuilderToServer) -> bool {
    match message {
        BuilderToServer::Reply(reply) => {
            if let Some(slot @ None) = state.pending.get_mut(&reply.id) {
                *slot = Some(result_of(reply, &mut state.ceilings));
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
                buffered.push(BuildEvent::Progress(progress.into()));
            }
            false
        }
        BuilderToServer::Push(BuilderPush::Queued { request, jobs_ahead }) => {
            if let Some(buffered) = state.progress.get_mut(&request) {
                buffered.push(BuildEvent::Queued { jobs_ahead });
            }
            false
        }
    }
}

fn result_of(
    reply: BuilderReply,
    ceilings: &mut std::collections::HashMap<u64, super::OverCeiling>,
) -> Result<Option<serde_json::Value>, WatchSyncError> {
    if reply.ok {
        return Ok(reply.result);
    }
    let message = reply.error.unwrap_or_default();
    match reply.error_name.as_deref() {
        Some("LockUnavailableError") => Err(WatchSyncError::LockUnavailable(message)),
        Some("NotHeldError") => Err(WatchSyncError::NotHeld(message)),
        Some("LineageCeilingError") => {
            if let Some(over) = reply.result.and_then(|value| serde_json::from_value(value).ok()) {
                ceilings.insert(reply.id, over);
            }
            Err(WatchSyncError::Failed(message))
        }
        _ => Err(WatchSyncError::Failed(message)),
    }
}
