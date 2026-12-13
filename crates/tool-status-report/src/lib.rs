//! Render index health and answer status requests.

pub mod handle_status;
mod handle_status_result;
#[cfg(feature = "test-support")]
pub mod handle_status_with_measure;
mod index_build_label;
mod language_line;
mod render_status;
mod running_version_label;
pub mod status_definition;
pub use handle_status::handle_status;
#[cfg(feature = "test-support")]
pub use handle_status_with_measure::handle_status_with_measure;
pub use render_status::render_status;
pub use status_definition::status_definition;
pub use tool_status_facts::{read_status_facts, ChangeCounts, StatusFacts};
