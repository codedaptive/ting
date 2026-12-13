//! Replace synthesized edges and track which files synthesis read.

mod has_synthesized_edges_touching_file;
pub use has_synthesized_edges_touching_file::{
    has_synthesized_edges_touching_file, is_synthesized, replace_synthesized_edges,
};
mod synthesized_edges;
pub(crate) use synthesized_edges::synthesized_edges;
pub use synthesized_edges::was_synthesis_input;
