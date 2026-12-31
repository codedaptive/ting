//! `IndexedHookIndex`: the real `HookIndex`, an `IndexedProject` read by its symbol lookup, its segment matches and the explore tool.

use std::path::Path;
use std::sync::Arc;

use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::repo_state::{detect_worktree_index_mismatch, worktree_mismatch_notice};
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::store::StateRead;
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_support::{folder::{is_partial_index, PARTIAL_INDEX_SIGN}, text::trim_js_whitespace};
use ::tool_support::handlers::xiu::folder_revision_moved;
use ::tool_support::project::{IndexedProject, SegmentMatch};
use serde_json::{Map, Value};

use super::hook_answer::HookAnswer;
use super::hook_index::HookIndex;

/// The most segment matches the hook lists: the fork's `getSegmentMatches` default (`index.ts` :2693 at
/// `4fdda779`), which its hook relies on, so a prose prompt injects a short list rather than every related name.
const SEGMENT_MATCH_LIMIT: usize = 6;

/// A project open in the machine server's table, shared with it: the store closes once the table and every call
/// holding the project have let go of it. Its explore answer carries the worktree notice the server's tool call adds (the fork's
/// `withWorktreeNotice`), which `handle_explore` itself does not write, and, when the answer is neither an error nor
/// blank and the project root is a partial folder, `PARTIAL_INDEX_SIGN` and a blank line in front of it all: the hook
/// caps its injection by cutting the end (`cap_prompt_hook_injection`), so a sign at the end of a long answer would
/// be lost. The hook reads the shared project outside `with_indexed_project`, so it empties the project's graph error
/// slot itself: after the symbol lookup, and before and after explore's reads, so explore reports only its own store
/// errors and no read leaves one for a later call. The segment reads go to the store directly and record none.
pub(super) struct IndexedHookIndex {
    pub(super) project: Arc<IndexedProject>,
}

impl HookIndex for IndexedHookIndex {
    fn has_symbol(&self, name: &str) -> bool {
        let found = !self.project.nodes_by_name(name).is_empty();
        let _ = self.project.graph().take_error();
        found
    }

    fn explore(&self, query: &str, cwd: &Path) -> HookAnswer {
        let mismatch = detect_worktree_index_mismatch(&default_vcs(), cwd, self.project.root());
        let args = Map::from_iter([("query".to_string(), Value::String(query.to_string()))]);
        let _ = self.project.graph().take_error();
        let result = handle_explore(&self.project, &args, mismatch.as_ref());
        let is_error = result.is_error;
        let text = match (result.content.into_iter().next(), &mismatch) {
            (Some(first), Some(m)) if !is_error => {
                format!("{}\n\n{}", worktree_mismatch_notice(m), first.text)
            }
            (Some(first), _) => first.text,
            (None, _) => String::new(),
        };
        let signed = !is_error
            && !trim_js_whitespace(&text).is_empty()
            && is_partial_index(&self.project);
        let _ = self.project.graph().take_error();
        let text = if signed { format!("{PARTIAL_INDEX_SIGN}\n\n{text}") } else { text };
        HookAnswer { is_error, text }
    }

    fn segment_vocab_usable(&self) -> bool {
        !self.project.graph().store().is_name_segment_vocab_empty().unwrap_or(false)
    }

    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch> {
        self.project
            .segment_matches(words, SEGMENT_MATCH_LIMIT)
            .unwrap_or_default()
    }

    fn head_moved(&self) -> bool {
        self.project.graph().store().read_one_state(|_| Ok(())).is_ok_and(|read| {
            let (StateRead::Read { states, .. } | StateRead::Unsettled { states }) = read;
            folder_revision_moved(self.project.root(), &states).is_some()
        })
    }

    fn close(self: Box<Self>) {}
}
