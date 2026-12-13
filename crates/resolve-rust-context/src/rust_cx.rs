//! `RustCx`: what every Rust scope rule reads, the context and the resolver's Rust memo.

use resolve_scope_data::RustMemo;
use resolve_base_model::context::ResolutionContext;

/// The context a Rust rule reads the graph and the files through, and the memo it keeps what it read in.
#[derive(Clone, Copy)]
pub struct RustCx<'a> {
    pub ctx: &'a dyn ResolutionContext,
    pub memo: &'a RustMemo,
}
