//! `RustUseScope`: the block a `use` is written in.

/// A block a `use` is written in (a function's body, a block in one), by the offsets of its braces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RustUseScope {
    pub open: usize,
    pub close: usize,
}
