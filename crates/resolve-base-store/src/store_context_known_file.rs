//! `StoreContext::known_file`: the fork's `knownFiles` answer in the resolver's `fileExists`
//! (src/resolution/index.ts:1017-1019).

use super::is_known_path::is_known_path;
use super::StoreContext;
use std::collections::HashSet;

impl StoreContext<'_> {
    /// Whether `path` is an indexed file, from the files the context remembers (`MemoBounds::all_files`); `None`
    /// when it does not remember them. A list not yet held is read by `remembered_files` (its error kept); a list
    /// already held is not counted as a memo hit, because `file_exists` counts its hits through its own memo.
    pub(super) fn known_file(&self, path: &str) -> Option<bool> {
        let held = self.memo.lock().ok()?.files.as_ref().map(|files| is_known_path(&files.1, path));
        held.or_else(|| self.remembered_files("file_exists", |files| is_known_path(&files.1, path)))
    }
}

impl StoreContext<'_> {
    /// Whether some node has exactly the name `name`, from the set of every distinct node name. The set is read from
    /// the store the first time it is needed and kept for the context's life (when `MemoBounds::nodes_by_name` is
    /// above 0). `None` when the context keeps no set, or when that read fails: its error is kept for `errors.take()`
    /// and the failure is not remembered, so the next call reads again.
    pub(super) fn known_name(&self, name: &str) -> Option<bool> {
        let mut memo = self.memo.lock().ok()?;
        if !memo.keep_names {
            return None;
        }
        if let Some(names) = &memo.names {
            return Some(names.contains(name));
        }
        let names = match self.read("distinct_node_names", || self.sync.distinct_node_names()) {
            Ok(names) => names,
            Err(err) => {
                self.errors.keep(Err::<(), _>(err));
                return None;
            }
        };
        Some(memo.names.insert(names.into_iter().collect()).contains(name))
    }
}

impl StoreContext<'_> {
    /// `answer` over the indexed files (sorted, and as a set) when the context remembers them
    /// (`MemoBounds::all_files`): read from the store on the first call, a memo hit for `method` after. `None` when
    /// it does not remember them, so the caller reads the store itself. A failed read answers over no files, its
    /// error kept for `errors.take()`, and is not remembered.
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
        let records = match self.read("all_files", || self.store.all_files()) {
            Ok(records) => records,
            Err(err) => return Some(answer(&self.errors.keep(Err(err)))),
        };
        let list: Vec<String> = records.into_iter().map(|f| f.path).collect();
        let set = list.iter().cloned().collect();
        Some(answer(memo.files.insert((list, set))))
    }
}
