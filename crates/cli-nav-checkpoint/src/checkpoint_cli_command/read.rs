use tool_protocol::ProjectHandle;
use super::*;

/// The checkpoint and the state of the index it counted, read in one state (SPEC-ting-server rule 54): without
/// `--fresh` the pending count is measured inside the read (`measure_pending`, a store read), then the revision and
/// dirty hash are read from git once (`read_checkpoint`). With `--fresh`, the receiver of a sync still running too.
pub(super) fn checkpoint_read(
    call: &CliCommandCall<'_>,
    project: &dyn ProjectHandle,
    fresh: bool,
) -> Result<(StateRead<AnswerCheckpoint>, Settled), String> {
    let vcs = project.vcs();
    if fresh {
        let (checkpoint, settled) = waited_checkpoint(call, project, vcs.as_ref())?;
        // The wait syncs the index between its counts, so it cannot run inside one state; the state is read once
        // after it ends.
        let read = project.read_state(|_| Ok(())).map_err(|error| error.to_string())?;
        let read = match read {
            StateRead::Read { states, .. } => StateRead::Read { value: checkpoint, states },
            StateRead::Unsettled { states } => StateRead::Unsettled { states },
        };
        return Ok((read, settled));
    }
    let read = project.read_state(|p| Ok(measure_pending(p.graph(), || p.count_changes()))).map_err(|error| error.to_string())?;
    let read = match read {
        StateRead::Read { value: pending, states } => {
            StateRead::Read { value: read_checkpoint(&call.index_root, vcs.as_ref(), || pending), states }
        }
        StateRead::Unsettled { states } => StateRead::Unsettled { states },
    };
    Ok((read, None))
}

/// The `--fresh` hold and wait through `call.fresh_sync`, bounded by the request's CCTING_FRESH_TIMEOUT_MS
/// (`fresh_checkpoint`); a call with no fresh-sync handle is `READ_ONLY_SYNC_ERROR`.
fn waited_checkpoint(
    call: &CliCommandCall<'_>,
    project: &dyn ProjectHandle,
    vcs: &dyn Vcs,
) -> Result<(AnswerCheckpoint, Settled), String> {
    let fresh_sync = call.fresh_sync.as_deref().ok_or(READ_ONLY_SYNC_ERROR)?;
    let timeout = resolve_fresh_timeout_ms(call.request.env.get("CCTING_FRESH_TIMEOUT_MS").map(String::as_str));
    let started = Instant::now();
    fresh_checkpoint(
        &call.index_root,
        vcs,
        &mut || measure_pending(project.graph(), || project.count_changes()),
        fresh_sync,
        timeout,
        &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| std::thread::sleep(Duration::from_millis(ms)),
    )
}
