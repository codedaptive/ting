//! `find_orphaned_by`: one orphaned-by step, the symbols a deleted set would leave unreached (server spec rule 61).

use tool_orphans_graph::load_ancestors;
use tool_orphans_graph::prepare_run;
use tool_orphans_graph::RunState;
use tool_orphans_graph::with_details;
use tool_orphans_model::{OrphansIo, OrphansStore};
use super::kept_candidates::kept_candidates;
use super::unmentioned::unmentioned;
use super::unnamed_by_failed_refs::unnamed_by_failed_refs;
use super::OrphanedByStep;
use store::StoreError;

/// The `candidate_ids` the set `set_ids` would orphan, read through `store` and searched through `io`. The set, and
/// every symbol inside a member's lines, counts as deleted. A candidate is orphaned when it is not in the set nor
/// inside it; `orphans` counts at least one use of it and every one lies inside the set; `exclusion` keeps it (a
/// constructor only when its type has no counted use outside the set); no failed reference outside the set and its
/// own lines names it; and no text line outside them mentions it. One step only: the caller repeats it. A text
/// search that cannot run gives no orphaned symbol and says why. Only a failed store read is an `Err`.
pub fn find_orphaned_by(
    store: &dyn OrphansStore,
    io: &dyn OrphansIo,
    set_ids: &[String],
    candidate_ids: &[String],
) -> Result<OrphanedByStep, StoreError> {
    let mut st = RunState::new(store, io);
    let set = with_details(&mut st, &store.nodes_by_ids(set_ids)?)?;
    // The whole ancestry first: `prepare_run` reads one level, and a node already read is not walked again.
    load_ancestors(&mut st, candidate_ids)?;
    let candidates = prepare_run(&mut st, &store.nodes_by_ids(candidate_ids)?)?;
    let kept = kept_candidates(&mut st, &set, &candidates)?;
    let left = unnamed_by_failed_refs(&mut st, &set, kept)?;
    Ok(match unmentioned(&mut st, &set, left) {
        Ok(orphaned) => OrphanedByStep { orphaned, not_run: None },
        Err(why) => OrphanedByStep { orphaned: Vec::new(), not_run: Some(why) },
    })
}
