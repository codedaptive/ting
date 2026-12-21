use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use super::content_memo::ContentMemo;

#[derive(Default)]
struct Folders {
    entries: HashMap<PathBuf, Arc<ContentMemo>>,
    recent: VecDeque<PathBuf>,
}

impl Folders {
    fn touch(&mut self, root: PathBuf) {
        self.recent.retain(|key| key != &root);
        self.recent.push_back(root);
    }
}

#[derive(Default)]
pub(super) struct FolderMemo(Mutex<Folders>);

impl FolderMemo {
    pub fn global() -> &'static Self {
        static MEMOS: LazyLock<FolderMemo> = LazyLock::new(FolderMemo::default);
        &MEMOS
    }

    pub fn get(&self, root: &Path) -> Arc<ContentMemo> {
        let Ok(key) = root.canonicalize() else { return Arc::default() };
        let mut folders = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let Some(memo) = folders.entries.get(&key).cloned() else { return Arc::default() };
        folders.touch(key);
        memo
    }

    pub fn replace(&self, root: &Path, memo: ContentMemo) {
        let Ok(key) = root.canonicalize() else { return };
        let mut folders = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let old = folders.entries.insert(key.clone(), Arc::new(memo));
        folders.touch(key);
        if folders.recent.len() > 32 {
            if let Some(first) = folders.recent.pop_front() {
                folders.entries.remove(&first);
            }
        }
        drop(folders);
        drop(old);
    }
}
