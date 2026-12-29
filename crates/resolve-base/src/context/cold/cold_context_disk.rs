use super::ColdContext;
use crate::context::split_lines::split_lines;
use crate::disk_paths::{is_known_path, source_entry_exists, source_subdirectories};
use ::shared::{read_text, DirState};
use std::path::PathBuf;
use std::sync::Arc;

const MAX_CACHED_FILE_BYTES: usize = 256 * 1024;
impl ColdContext {
    pub(super) fn disk_path(&self, path: &str) -> PathBuf {
        if path.is_empty() {
            self.root.clone()
        } else {
            self.root.join(path)
        }
    }

    pub(super) fn read_file_arc(&self, path: &str) -> Option<Arc<str>> {
        if let Some(hit) = self.file_text.get(path) {
            return hit;
        }
        match read_text(self.source.as_ref(), &self.disk_path(path), u64::MAX) {
            Some(text) => {
                let arc: Arc<str> = Arc::from(text);
                if arc.len() <= MAX_CACHED_FILE_BYTES {
                    self.file_text.insert(path, Some(Arc::clone(&arc)));
                }
                Some(arc)
            }
            None => {
                self.file_text.insert(path, None);
                None
            }
        }
    }
    pub(super) fn indexed_or_on_disk(&self, path: &str) -> bool {
        is_known_path(&self.files.indexed_files, path)
            || self.file_exists_cache.cached(path, || {
                source_entry_exists(self.source.as_ref(), &self.root, path) == Ok(true)
            })
    }

    pub(super) fn disk_dir_state(&self, path: &str) -> DirState {
        self.is_directory_cache
            .cached(path, || self.source.dir_state(&self.disk_path(path)))
    }

    pub(super) fn disk_is_directory(&self, path: &str) -> bool {
        self.disk_dir_state(path) == DirState::Dir
    }

    pub(super) fn disk_list_directories(&self, path: &str) -> Vec<String> {
        self.list_directories_cache.cached(path, || {
            source_subdirectories(self.source.as_ref(), &self.disk_path(path))
        })
    }

    pub(super) fn cached_lines(&self, path: &str) -> Option<Arc<[String]>> {
        if let Some(hit) = self.file_lines.get(path) {
            return hit;
        }
        match self.read_file_arc(path) {
            Some(text) => {
                let lines = split_lines(&text);
                if text.len() <= MAX_CACHED_FILE_BYTES {
                    self.file_lines.insert(path, Some(Arc::clone(&lines)));
                }
                Some(lines)
            }
            None => {
                self.file_lines.insert(path, None);
                None
            }
        }
    }
}
