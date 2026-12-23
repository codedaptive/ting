use std::collections::HashSet;

use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn remembered_files<T>(
        &self,
        method: &'static str,
        answer: impl FnOnce(&(Vec<String>, HashSet<String>)) -> T,
    ) -> Option<T> {
        let mut memo = self.memo.lock().ok()?;
        if !memo.keep_files {
            return None;
        }
        if let Some(files) = &memo.files {
            self.memo_hit(method);
            return Some(answer(files));
        }
        let list = match self.read("file_paths", || self.store.file_paths()) {
            Ok(paths) => paths,
            Err(err) => return Some(answer(&self.keep(Err(err)))),
        };
        let set = list.iter().cloned().collect();
        Some(answer(memo.files.insert((list, set))))
    }
}
