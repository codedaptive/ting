//! Maintain the segment vocabulary and read it in key order.

mod any_name_has_segment;
pub use any_name_has_segment::{
    any_name_has_segment, clear_name_segment_vocab, delete_uncarried_vocab_names, heal_segment_vocab_if_empty_before,
    insert_name_segments, is_name_segment_vocab_empty,
};
mod is_segmentable_kind;
pub use is_segmentable_kind::{
    is_segmentable_kind, name_segment_vocab_after, prune_name_segment_vocab, segmentable_names_after,
};
