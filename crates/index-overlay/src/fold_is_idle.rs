//! `fold_is_idle`: whether a fold with no mark of its own has nothing to do, so `fold_start` returns no plan.

use ::repo_state::ChangedPath;

/// True when no fold is under way (`unmarked`) and either the scope digest changed (`scope_changed`), or no path
/// changed between the base's commit and the revision checked out (`committed`, empty for a commit whose tree changes
/// no file) and no path is held as uncommitted by the base (`held`) or dirty now (`dirty`). A fold under way is never
/// idle: it is resumed over its mark's paths. With the digest changed the caller's whole-tree sync (`sync_base`)
/// reads the scope afresh and records its digest.
pub(super) fn fold_is_idle(
    unmarked: bool,
    scope_changed: bool,
    committed: &[ChangedPath],
    held: &[String],
    dirty: &[String],
) -> bool {
    unmarked && (scope_changed || (committed.is_empty() && held.is_empty() && dirty.is_empty()))
}
