//! The bound on a session's focus list.

/// The most `--focus` entries one session may carry. Every focused call resolves each entry against an index
/// root again, so the list is bounded; 64 is far above any real use of "a few directories" (the fork's bound).
pub const MAX_FOCUS_ENTRIES: usize = 64;
