//! `StoreContext::files_by_stem`: `indexed_files_by_stem`'s answer, the stem index kept for the run.
//! It reads a real store, so the integration tests in
//! crates/tessera/tests/resolve/promoted_rits/cobol_context_reads.rs test it.

use std::collections::HashMap;

use super::StoreContext;
use resolve_base_model::context::file_lines::stem_index;
use resolve_base_model::context::ResolutionContext;

impl StoreContext<'_> {
    /// The indexed files whose lowered stem is `member`'s, from `stem_index` over `get_all_files`, counted as
    /// `indexed_files_by_stem`. When the context remembers the indexed files (`MemoBounds::all_files`) the grouping
    /// is built once and kept for the run, a memo hit after; it is not kept when the files could not be read.
    /// Otherwise it is built on every call.
    pub(super) fn files_by_stem(&self, member: &str) -> Vec<String> {
        self.method("indexed_files_by_stem", || {
            let key = member.to_lowercase();
            let answer = |stems: &HashMap<String, Vec<String>>| stems.get(&key).cloned().unwrap_or_default();
            if !self.memo.lock().is_ok_and(|memo| memo.keep_files) {
                return answer(&stem_index(&self.get_all_files()));
            }
            let remembered = self.memo.lock().ok().and_then(|memo| memo.file_stems.as_ref().map(answer));
            if let Some(found) = remembered {
                self.memo_hit("indexed_files_by_stem");
                return found;
            }
            // get_all_files locks the memo itself, so it runs with no lock held.
            let stems = stem_index(&self.get_all_files());
            let found = answer(&stems);
            if let Ok(mut memo) = self.memo.lock() {
                if memo.files.is_some() {
                    memo.file_stems = Some(stems);
                }
            }
            found
        })
    }
}
