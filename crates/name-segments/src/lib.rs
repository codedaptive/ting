//! name-segments, a leaf crate below `store` and `search`: the fork's `splitIdentifierSegments`. Store fills
//! the `name_segment_vocab` table with it on each write of a segmentable node (step c); search splits a query's
//! camel-humped words with it and looks the segments up in that table (step b, `extract_segment_search_words`).

mod split_identifier_segments;
pub use split_identifier_segments::split_identifier_segments;
