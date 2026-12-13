//! `catch_up`: one bounded sync of the project's root before an answer reads a stale file or a moved revision.

use server_core::projects::ProjectHandle;
use server_core::protocol::FreshSync;
use std::time::Duration;
use tool_support_checkpoint::resolve_fresh_timeout_ms;
use tool_support_project::IndexedProject;

/// Syncs the whole root through `fresh_sync`, bounded by the `fresh` wait's bound (`CCTING_FRESH_TIMEOUT_MS`), so a
/// stale file is caught up before it is answered: symbol, explore and node each catch a stale file up this way
/// before they answer, and each also catches up a folder whose revision moved when it answers for source (explore,
/// symbol, node with `includeCode` or on a file without `symbolsOnly`), its misses, unsettled reads and a layer's
/// catch-up guidance included; symbol does not for an id naming a file Tessera does not index (`not_indexed`; server spec rules 36
/// and 55). The sync's result is not read: an error, a held writer lock or `Ok(0)` under another writer all leave the
/// file as it was, so the caller re-checks staleness after this and answers stale when the file is still behind.
pub fn catch_up(project: &IndexedProject, fresh_sync: &dyn FreshSync) {
    let bound = resolve_fresh_timeout_ms(std::env::var("CCTING_FRESH_TIMEOUT_MS").ok().as_deref());
    let _ = fresh_sync.sync_within(project.root(), Duration::from_millis(bound));
}
