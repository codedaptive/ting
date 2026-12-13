//! `RustScopes`: a Rust file read for its blocks, functions and bindings.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::rust_binding::RustBinding;
use crate::rust_fn::RustFn;
use crate::rust_impl_block::RustImplBlock;

/// A Rust file as `read_rust_scopes` reads it (the fork's `RustScopes`). The bindings are read on the first lookup
/// (`rust_binding_at`): most files read here are only looked into.
#[derive(Debug)]
pub struct RustScopes {
    /// The source with its comments and the contents of its strings and characters blanked.
    pub code: String,
    /// The byte offset each line starts at.
    pub line_starts: Vec<usize>,
    pub fns: Vec<RustFn>,
    /// The file's `impl` blocks. Read here with the functions; the receiver rules (`rust_impl_at`) look into them.
    #[allow(dead_code)]
    pub impls: Vec<RustImplBlock>,
    /// Each `(`, `[` and `{` → the bracket closing it.
    pub close: HashMap<usize, usize>,
    /// Offsets of every `{` and `}` …
    pub events: Vec<usize>,
    /// … with the innermost block open after each (`rust_inner_block_at`).
    pub open_after: Vec<Option<usize>>,
    /// The names bound in the file, each with its bindings in source order.
    pub bindings: OnceLock<HashMap<String, Vec<RustBinding>>>,
}
