//! The `ArgSideEffectsAnswer` enum: what `arg_side_effects` says about one call.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// What `arg_side_effects` says about one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgSideEffectsAnswer {
    /// One flag per argument, in order: `true` when the argument has side effects by SPEC rule 64(5). A call whose
    /// argument list cannot be read (absent, or a parse error after the called name) has one flag, `true`.
    Args(Vec<bool>),
    /// The position names no call.
    NoCall,
    /// The language is neither Rust nor Python.
    Unsupported,
}
