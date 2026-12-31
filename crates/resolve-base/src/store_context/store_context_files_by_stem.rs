use std::collections::HashMap;

use super::{ContextReads, StoreContext};
use crate::context::stem_index::stem_index;
use crate::context::ResolutionContext;

impl<S: ContextReads> StoreContext<'_, S> {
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
