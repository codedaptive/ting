//! `RustUseBinding`: one path a Rust `use` binds a name to, and where that binding is seen.

/// A path a `use` binds a name to, the item's own name last, and the block the `use` is written in as
/// `rust_inner_block_at` gives it (`None` at file level); the fork's `RustUseBinding`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustUseBinding {
    pub path: Vec<String>,
    pub block: Option<(usize, usize)>,
}
