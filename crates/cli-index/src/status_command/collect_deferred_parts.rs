use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use super::with_index_facts::with_index_facts;
use ::index::IndexStatusFacts;
use ::repo_state::PendingChangeCounts;
use ::server_core::deadline::Deadline;
use ::store::StateRead;
use std::sync::mpsc::Receiver;

pub(super) fn collect_deferred_parts(
    deadline: &Deadline,
    facts: &mut StatusFacts,
    counts: Receiver<Result<StateRead<StatusFacts>, String>>,
    files: Receiver<Result<StateRead<IndexStatusFacts>, String>>,
    changes: Receiver<Result<StateRead<PendingChangeCounts>, String>>,
    builder_late: &[&str],
) -> Result<(), String> {
    if let Some(value) = collect(deadline, facts, StatusPart::Counts, counts)? {
        *facts = value;
    }
    if let Some(index) = collect(deadline, facts, StatusPart::Files, files)? {
        *facts = with_index_facts(std::mem::take(facts), index);
    }
    if let Some(value) = collect(deadline, facts, StatusPart::Changes, changes)? {
        facts.changes = value;
    }
    for part in [StatusPart::LayerBuild, StatusPart::IndexSync] {
        if builder_late.contains(&part.json_keys()[0]) {
            facts.not_read_in_time.push(part);
        }
    }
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
