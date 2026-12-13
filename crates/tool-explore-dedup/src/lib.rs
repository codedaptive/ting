//! Prove-it range dedup: absent or mismatched fingerprints always re-serve.

mod dedupe_range;
mod explore_dedup_enabled;
mod explore_dedup_requested;
pub mod file_fingerprint;
mod format_back_reference;
mod format_spans;
mod intersect_range;
mod merge_ranges;
mod range_dedup;
mod served_ranges_for_file;
mod subtract_range;
mod symbols_in_spans;
mod with_explore_dedup;

pub use dedupe_range::dedupe_range;
pub use explore_dedup_enabled::explore_dedup_enabled;
pub use explore_dedup_requested::explore_dedup_requested;
pub use file_fingerprint::file_fingerprint;
pub use format_back_reference::format_back_reference;
pub use format_spans::format_spans;
pub use intersect_range::intersect_range;
pub use merge_ranges::merge_ranges;
pub use range_dedup::RangeDedup;
pub use served_ranges_for_file::served_ranges_for_file;
pub use subtract_range::subtract_range;
pub use symbols_in_spans::symbols_in_spans;
pub use with_explore_dedup::with_explore_dedup;
