//! The segment vocabulary (`name_segment_vocab`): the gate on which node kinds give their name to it, the
//! rows one name writes, which writing a node of a segmentable kind fills; the `Store` methods that clear it and
//! prune it (called by sync), ask whether it is empty (by the prompt hook) and heal an empty one (by sync); and its
//! paged read in `(segment, name)` order, which the search crate calls through `SegmentVocabReads`.

pub(in crate::database) mod any_name_has_segment;
mod clear_name_segment_vocab;
pub(in crate::database) mod delete_uncarried_vocab_names;
mod heal_segment_vocab_if_empty_before;
pub(in crate::database) mod insert_name_segments;
mod is_name_segment_vocab_empty;
mod name_segment_vocab_after;
pub(in crate::database) mod is_segmentable_kind;
mod prune_name_segment_vocab;
mod segmentable_kind_filter;
mod segmentable_names_after;
#[cfg(test)]
mod any_name_has_segment_tests;
#[cfg(test)]
mod insert_name_segments_tests;
#[cfg(test)]
mod is_segmentable_kind_tests;
#[cfg(test)]
mod segmentable_kind_filter_tests;
#[cfg(test)]
mod segmentable_names_after_tests;
#[cfg(test)]
mod test_memory;
