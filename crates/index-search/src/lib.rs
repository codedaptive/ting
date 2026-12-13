//! Publish index writes to the search sidecar and report failures.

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

pub use check_search::check_search;
pub use discard_index::discard_index;
pub use is_sink_warning::is_sink_warning;
pub use no_search_sink::NoSearchSink;
pub use notify_search::notify_search;
pub use rebuild_search::rebuild_search;
pub use recording_search_sink::RecordingSearchSink;
pub use sink_call::SinkCall;
pub use sink_warning::sink_warning;
pub use stamp_batch::stamp_batch;
pub use store_nodes::store_nodes;
pub use store_nodes_with::store_nodes_with;
