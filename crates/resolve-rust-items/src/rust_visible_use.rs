//! `RustVisibleUse`: the `use`s that bind a name where a reference is.

use resolve_scope_data::RustUsePath;

/// The `use`s that bind a name at an offset (the fork's `RustVisibleUse`), as `rust_visible_use_at` finds them.
#[derive(Debug, Clone, PartialEq)]
pub struct RustVisibleUse {
    /// The project's paths among them (`crate::util::take`, a dependency's).
    pub paths: Vec<RustUsePath>,
    /// The standard library's (`use std::fs;`).
    pub std: Vec<RustUsePath>,
    /// The `{` of the block they are written in, or `None` for a `use` of the module itself.
    pub block: Option<usize>,
}
