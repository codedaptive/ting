//! The pieces every hand-written markup extractor shares (the SFC and Razor extractors, MyBatis and Liquid): the
//! nodes, edges and references they build the way the fork's object literals do, and the `Date.now()` stamp.
//! These helpers are public for the extractor crates.

pub mod bare_ref;
pub mod contains_edge;
pub mod markup_file_node;
pub mod markup_node;
pub mod now_ms;
pub use bare_ref::bare_ref;
pub use contains_edge::contains_edge;
pub use markup_file_node::markup_file_node;
pub use markup_node::markup_node;
pub use now_ms::now_ms;
