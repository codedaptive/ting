//! `HookIndex`: an index the hook opened, for the reads it makes (symbols, explore, vocab check, segment matches).

use std::path::Path;

use ::tool_support::project::SegmentMatch;

use super::hook_answer::HookAnswer;

/// One open index, only read: the hook writes nothing to it.
pub trait HookIndex {
    /// Whether the index holds a node with exactly this name (the fork's `getNodesByName(name).length > 0`).
    fn has_symbol(&self, name: &str) -> bool;
    /// `explore` with `{"query": query}`, for an agent working in `cwd`.
    fn explore(&self, query: &str, cwd: &Path) -> HookAnswer;
    /// Whether the segment vocabulary is usable, a read that never fills it: true when it has rows, or when the
    /// read of whether it is empty fails (which the fork reads as not empty); false on an empty vocab, the fork's
    /// `noop-vocab-empty`.
    fn segment_vocab_usable(&self) -> bool;
    /// The index's verified segment matches for the prose `words` (the fork's `getSegmentMatches`): at most 6, the
    /// fork's default limit; empty when the lookup fails.
    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch>;
    /// Let go of the hook's share of the index; the machine server's table keeps it open for its other calls.
    fn close(self: Box<Self>);
}
