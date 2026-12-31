use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::FrameworkMemo;

pub(crate) fn with_root_memo<T>(
    memos: &Mutex<HashMap<PathBuf, FrameworkMemo>>,
    root: &Path,
    max_markers: usize,
    run: impl FnOnce(&mut Option<FrameworkMemo>) -> T,
) -> T {
    let mut entry = memos.lock().unwrap_or_else(PoisonError::into_inner).remove(root);
    let result = run(&mut entry);
    if let Some(entry) = entry {
        let mut map = memos.lock().unwrap_or_else(PoisonError::into_inner);
        let held: usize = map.values().map(|memo| memo.markers.len()).sum();
        if held + entry.markers.len() > max_markers {
            map.clear();
        }
        map.insert(root.to_owned(), entry);
    }
    result
}
