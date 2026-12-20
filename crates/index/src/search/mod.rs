//! Search: where the builder calls the search sidecar (design note `search-core-design.md`, "Writer = the
//! builder"). The search crate writes the sidecar (`SearchWriter`); this module owns the call sites: the `SearchSink`
//! seam it is called through, a no-op and a recording sink, the call points (a full index's rebuild, a sync batch,
//! an index's discard, the startup check of a sidecar's stamp), and the warning a failed call leaves in a result
//! (`sink_warning`, `is_sink_warning`).

mod check_search;
mod discard_index;
mod is_sink_warning;
mod no_search_sink;
mod notify_search;
mod rebuild_search;
mod rebuild_search_nodes;
mod recording_search_sink;
mod sink_call;
mod sink_warning;
mod stamp_batch;
mod stamp_search;
mod store_nodes;
mod store_nodes_with;
pub(crate) use check_search::check_search;
pub use discard_index::discard_index;
pub use is_sink_warning::is_sink_warning;
pub use no_search_sink::NoSearchSink;
pub(crate) use notify_search::notify_search;
pub(crate) use rebuild_search::rebuild_search;
pub use recording_search_sink::RecordingSearchSink;
pub use sink_call::SinkCall;
pub(crate) use sink_warning::sink_warning;
pub(crate) use stamp_batch::stamp_batch;
pub use store_nodes::store_nodes;
pub(crate) use store_nodes_with::store_nodes_with;
#[cfg(test)]
mod is_sink_warning_tests;
#[cfg(test)]
mod no_search_sink_tests;
#[cfg(test)]
mod recording_search_sink_tests;
#[cfg(test)]
mod sink_warning_tests;
