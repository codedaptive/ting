//! Bring an overlay or its base up to date with a working tree.

mod base_claim;
mod build_overlay;
mod catch_up_overlay;
mod finish_overlay;
mod fold_in;
mod fold_is_idle;
mod fold_plan;
mod fold_stamp;
mod fold_start;
mod folder_is_sparse;
mod layer_count_changes;
mod overlay_build_key;
mod overlay_changes;
mod overlay_currency_of;
mod overlay_error;
mod scope_changes;
mod sync_base;
mod sync_overlay;
mod write_fold_mark;

pub use base_claim::{base_claim, ClaimedBase};
pub use build_overlay::build_overlay;
pub use catch_up_overlay::catch_up_overlay;
pub use finish_overlay::finish_overlay;
pub use fold_in::fold_in;
pub use overlay_build_key::{FOLD_IN_KEY, LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
pub use overlay_changes::overlay_changes;
pub use overlay_currency_of::{overlay_currency_of, OverlayCurrency};
pub use overlay_error::OverlayError;
pub use sync_base::sync_base;
