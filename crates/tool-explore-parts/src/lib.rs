//! Build and deduplicate the source parts of a file section.

mod bare_section_text;
mod body_focus_lines;
mod built_source;
mod cluster_render;
mod dedupe_source_parts;
mod wanted_from_nodes;

pub use bare_section_text::bare_section_text;
pub use body_focus_lines::body_focus_lines;
pub use built_source::BuiltSource;
pub use cluster_render::ClusterRender;
pub use dedupe_source_parts::dedupe_source_parts;
pub use wanted_from_nodes::wanted_from_nodes;
