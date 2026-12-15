use crate::rpc::client_rpc;
use crate::state::{BuildAsk, ClientShared, ClientState};
use builder_folder::folder_key;
use builder_protocol::{BuilderRequest, EnsureOutcome};
use shared_paths::canonical_path;
use std::path::Path;
use watch_sync_errors::WatchSyncError;

/// The fork's `canonicalProjectRoot` paired with the folder part of the builder's hold key (SPEC rule 39): the
/// root's real path, as text, and `folder_key` of `folder` there (None for the default folder, however it is named).
/// The client keys `held`, `building` and `fresh` by it, as the builder keys its holds.
pub(crate) fn client_key(root: &str, folder: Option<&str>) -> (String, Option<String>) {
    let root = canonical_path(Path::new(root));
    let folder = folder_key(&root, folder);
    (root.to_string_lossy().into_owned(), folder)
}

/// The fork's `ensure`: asks the builder for `ask`'s path in its index folder (with the session's anchor root when
/// the call has one) and records the answer under that folder for a restarted builder (`record_outcome`). Never
/// fails: a builder that is down past the up wait, exits, does not answer within the ensure timeout, or answers
/// something unreadable is logged and answers `none`.
pub(crate) fn ensure_with(shared: &ClientShared, ask: BuildAsk) -> EnsureOutcome {
    let request = |id| BuilderRequest::Ensure {
        id,
        project_path: ask.project_path.clone(),
        anchor_root: ask.anchor_root.clone(),
        folder: ask.folder.clone(),
    };
    let answer = client_rpc(shared, request, Some(shared.options.timings.ensure_timeout)).and_then(|result| {
        serde_json::from_value::<EnsureOutcome>(result.unwrap_or_default())
            .map_err(|e| WatchSyncError::Failed(format!("an unreadable answer: {e}")))
    });
    match answer {
        Ok(outcome) => {
            record_outcome(&mut shared.lock(), &outcome, ask);
            outcome
        }
        Err(e) => {
            shared.log(&format!("ensure of {} failed: {}", ask.project_path, e.message()));
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}

/// The fork's `MAX_BUILDING_ROOTS`: a server asked about many worktrees never remembers more builds than this.
const MAX_BUILDING_ROOTS: usize = 256;

/// The fork's `record`, under the index folder the `ensure` named (`folder`; the outcome carries none): a `ready`
/// root is held in that folder (and no longer building there); a `building` root is remembered with the call's path,
/// anchor and folder, moved to the newest end, the oldest dropped past 256; `none` changes nothing. Nothing is
/// recorded once the client stops.
pub(crate) fn record_outcome(state: &mut ClientState, outcome: &EnsureOutcome, ask: BuildAsk) {
    if state.stopping {
        return;
    }
    match outcome {
        EnsureOutcome::Ready { root } => {
            let key = client_key(root, ask.folder.as_deref());
            state.building.retain(|(k, _)| k != &key);
            state.held.insert(key, (root.clone(), ask.folder));
        }
        EnsureOutcome::Building { root } => {
            let key = client_key(root, ask.folder.as_deref());
            state.building.retain(|(k, _)| k != &key);
            state.building.push((key, ask));
            if state.building.len() > MAX_BUILDING_ROOTS {
                state.building.remove(0);
            }
        }
        EnsureOutcome::NoIndex { .. } => {}
    }
}

/// The fork's `resendRoots`: every held root and folder (asked for by the root itself, in that folder), then every
/// build the old builder was asked for, oldest first, each with its folder. The builds are forgotten here: the
/// `ensure` sent for each records its new answer.
pub(crate) fn resend_asks(state: &mut ClientState) -> Vec<BuildAsk> {
    let mut held: Vec<&(String, Option<String>)> = state.held.values().collect();
    held.sort();
    let mut asks: Vec<BuildAsk> = held
        .into_iter()
        .map(|(root, folder)| BuildAsk { project_path: root.clone(), anchor_root: None, folder: folder.clone() })
        .collect();
    asks.extend(state.building.drain(..).map(|(_, ask)| ask));
    asks
}
