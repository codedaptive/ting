use std::path::Path;
use std::sync::Arc;

use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::repo_state::{detect_worktree_index_mismatch, worktree_mismatch_notice};
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_support::{folder::{is_partial_index, PARTIAL_INDEX_SIGN}, text::trim_js_whitespace};
use ::tool_support::project::{IndexedProject, SegmentMatch};
use serde_json::{Map, Value};

use super::hook_answer::HookAnswer;
use super::hook_index::HookIndex;

/// The most segment matches the hook lists: the fork's `getSegmentMatches` default (`index.ts` :2693 at
/// `4fdda779`), which its hook relies on, so a prose prompt injects a short list rather than every related name.
const SEGMENT_MATCH_LIMIT: usize = 6;

pub(super) struct IndexedHookIndex {
    pub(super) project: Arc<IndexedProject>,
}

fn clear_graph_error(project: &IndexedProject) {
    let _ = project.graph().take_error();
}

impl HookIndex for IndexedHookIndex {
    fn has_symbol(&self, name: &str) -> bool {
        let found = !self.project.nodes_by_name(name).is_empty();
        clear_graph_error(&self.project);
        found
    }

    fn explore(&self, query: &str, cwd: &Path) -> HookAnswer {
        let mismatch = detect_worktree_index_mismatch(&default_vcs(), cwd, self.project.root());
        let args = Map::from_iter([("query".to_string(), Value::String(query.to_string()))]);
        clear_graph_error(&self.project);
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
        clear_graph_error(&self.project);
        let text = if signed { format!("{PARTIAL_INDEX_SIGN}\n\n{text}") } else { text };
        HookAnswer { is_error, text }
    }

    fn segment_vocab_usable(&self) -> bool {
        // The fork reads a failed emptiness check as "not empty".
        !self.project.graph().store().is_name_segment_vocab_empty().unwrap_or(false)
    }

    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch> {
        // The hook stays silent rather than report a lookup failure.
        self.project
            .segment_matches(words, SEGMENT_MATCH_LIMIT)
            .unwrap_or_default()
    }

    fn close(self: Box<Self>) {
        // Dropping the box lets go of this share; the server's table holds the project open for later calls.
    }
}
