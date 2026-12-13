//! Read and render index statistics.

mod backend_label;
mod log_message;
mod read_status_facts;
mod render_not_initialized;
mod render_status_json;
mod render_status_text;
mod status_facts;
mod with_index_facts;

pub use read_status_facts::read_status_facts;
pub use render_not_initialized::render_not_initialized;
pub use render_status_json::render_status_json;
pub use render_status_text::render_status_text;
pub use status_facts::StatusFacts;
pub use with_index_facts::with_index_facts;
