//! `read_status_facts`: read what `status` reports from one project.

use repo_state_freshness::changes_since_index;
use ::tool_support::project::IndexedProject;

use super::read_status_facts_with_measure::read_status_facts_with_measure;
use super::status_facts::StatusFacts;

/// The facts of `project` now: the store's counts (four `COUNT(*)`s and two grouped counts), the database file's
/// size, the latest indexing time, changes since the index, and whether a search sidecar answers. Kinds and
/// languages are listed by name, as the fork's `GROUP BY` lists them.
///
/// Errors from counts, grouped counts and the latest-time read propagate in the store's words. An unavailable or
/// failed changes measurement becomes unknown; sidecar errors mean unavailable, and stat failures use `stat_index`'s
/// fallback size.
pub fn read_status_facts(project: &IndexedProject) -> Result<StatusFacts, String> {
    read_status_facts_with_measure(project, changes_since_index)
}
