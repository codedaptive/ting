//! Jsx tags for reference resolution.

mod file_tags;
mod file_tags_destructured_at_top;
mod file_tags_new;
mod file_tags_parent_edges;
mod file_tags_scoped_child;
mod file_tags_span_of;
mod jsx_child;
mod jsx_child_edges;
mod line_owners;
mod line_owners_new;
mod line_owners_owns;
mod named_child;
mod push_rendered;
mod scope_binds;
mod wrapped_child;
mod wrapper_edges;
mod wraps_component;

pub use jsx_child_edges::jsx_child_edges;
pub use wraps_component::wraps_component;
