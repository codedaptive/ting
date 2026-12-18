//! Overlays and their base: the changes an overlay must re-read or drop relative to its base revision
//! (`overlay_changes`) and the paths whose scope differs from the merged view (`scope_changes`), the overlay build
//! over those changes (`build_overlay`), which marks itself under way (`OVERLAY_BUILD_KEY`) until its sync
//! succeeds and then records the scope digest it saw (`LAYER_SCOPE_DIGEST_KEY`) with its commit and, only when
//! `folder_is_sparse` says its folder holds the whole tree, its not-indexed counts, the finish of a
//! build that stopped partway (`finish_overlay`), whether a layer is current, marked or stale (`OverlayCurrency`,
//! `overlay_currency_of`), the settled revision a layer's base claims (`base_claim`, `ClaimedBase`), the writer's
//! catch-up of a layer that builds, finishes or rebuilds it (`catch_up_overlay`), the fold-in that brings the base up
//! to a landed revision (`fold_in`), and the base's sync that folds when it can and syncs the whole tree when it
//! cannot (`sync_base`).

mod base_claim;
mod build_overlay;
mod catch_up_overlay;
mod claimed_base;
mod finish_overlay;
mod folder_is_sparse;
#[cfg(test)]
mod folder_is_sparse_tests;
mod folder_sparseness;
mod fold_in;
mod fold_in_key;
mod fold_is_idle;
mod fold_plan;
mod fold_stamp;
mod fold_start;
mod layer_count_changes;
#[cfg(test)]
mod layer_count_changes_tests;
mod layer_scope_digest_key;
mod overlay_build_key;
mod overlay_changes;
#[cfg(test)]
mod overlay_changes_tests;
mod links_into;
#[cfg(test)]
mod links_into_tests;
mod overlay_currency;
mod overlay_currency_of;
mod overlay_error;
mod scope_changes;
mod sync_base;
mod sync_current_overlay;
mod sync_overlay;
mod write_fold_mark;
pub use base_claim::base_claim;
pub use build_overlay::build_overlay;
pub use catch_up_overlay::catch_up_overlay;
pub use claimed_base::ClaimedBase;
pub use finish_overlay::finish_overlay;
pub use fold_in::fold_in;
pub use fold_in_key::FOLD_IN_KEY;
pub use layer_scope_digest_key::LAYER_SCOPE_DIGEST_KEY;
pub use overlay_build_key::OVERLAY_BUILD_KEY;
pub use overlay_changes::overlay_changes;
pub use overlay_currency::OverlayCurrency;
pub use overlay_currency_of::overlay_currency_of;
pub use overlay_error::OverlayError;
pub use sync_base::sync_base;
pub use sync_current_overlay::sync_current_overlay;
