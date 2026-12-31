//! `HookIndex`: an index the hook opened, for the reads it makes (symbols, explore, vocab check, segment matches).

use std::path::Path;

use ::tool_support::project::SegmentMatch;

use super::hook_answer::HookAnswer;

pub(super) trait HookIndex {
    fn has_symbol(&self, name: &str) -> bool;
    fn explore(&self, query: &str, cwd: &Path) -> HookAnswer;
    fn segment_vocab_usable(&self) -> bool;
    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch>;
    fn head_moved(&self) -> bool {
        false
    }
    fn close(self: Box<Self>);
}
