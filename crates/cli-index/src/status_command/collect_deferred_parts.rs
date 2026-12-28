use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use super::with_index_facts::with_index_facts;
use ::index::IndexStatusFacts;
use ::repo_state::{PendingChangeCounts, WorktreeIndexMismatch};
use ::server_core::deadline::Deadline;
use ::server_core::projects::StatusLineageRead;
use ::store::StateRead;
use std::sync::mpsc::Receiver;

pub(super) fn collect_deferred_parts(
    deadline: &Deadline,
    facts: &mut StatusFacts,
    counts: Receiver<Result<StateRead<StatusFacts>, String>>,
    files: Receiver<Result<StateRead<IndexStatusFacts>, String>>,
    changes: Receiver<Result<StateRead<Option<PendingChangeCounts>>, String>>,
    worktree: Receiver<Option<WorktreeIndexMismatch>>,
    lineage: Option<Receiver<StatusLineageRead>>,
    builder_late: &[&str],
) -> Result<(), String> {
    if let Some(value) = collect(deadline, facts, StatusPart::Counts, counts)? {
        *facts = value;
    }
    if let Some(index) = collect(deadline, facts, StatusPart::Files, files)? {
        *facts = with_index_facts(std::mem::take(facts), index);
    }
    match collect(deadline, facts, StatusPart::Changes, changes)? {
        Some(Some(counts)) => facts.changes = counts,
        Some(None) => facts.not_read_in_time.push(StatusPart::Changes),
        None => {}
    }
    facts.mismatch = match deadline.wait_for(&worktree) {
        Some(mismatch) => mismatch,
        None => {
            facts.not_read_in_time.push(StatusPart::Worktree);
            None
        }
    };
    facts.collect_lineage(deadline, lineage, builder_late);
    Ok(())
}

fn collect<T>(
    deadline: &Deadline,
    facts: &mut StatusFacts,
    part: StatusPart,
    result: Receiver<Result<StateRead<T>, String>>,
) -> Result<Option<T>, String> {
    match deadline.wait_for(&result).transpose()? {
        Some(StateRead::Read { value, .. }) => Ok(Some(value)),
        Some(StateRead::Unsettled { .. }) | None => {
            facts.not_read_in_time.push(part);
            Ok(None)
        }
    }
}
