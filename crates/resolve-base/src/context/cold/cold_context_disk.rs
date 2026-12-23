use super::ColdContext;
use crate::context::split_lines::split_lines;
use crate::disk_paths::{
    disk_entry_exists, is_known_path, list_subdirectories, source_entry_exists, source_subdirectories,
};
use ::shared::read_text;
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
        let text = match &self.source {
            Some(source) => read_text(source.as_ref(), &self.disk_path(path), u64::MAX),
            None => std::fs::read_to_string(self.disk_path(path)).ok(),
        };
        match text {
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
            || self.file_exists_cache.cached(path, || match &self.source {
                Some(source) => source_entry_exists(source.as_ref(), &self.root, path),
                None => disk_entry_exists(&self.root, path),
            })
    }

    pub(super) fn disk_is_directory(&self, path: &str) -> bool {
        self.is_directory_cache.cached(path, || match &self.source {
            Some(source) => source.is_dir(&self.disk_path(path)),
            None => self.disk_path(path).is_dir(),
        })
    }

    pub(super) fn disk_list_directories(&self, path: &str) -> Vec<String> {
        self.list_directories_cache.cached(path, || match &self.source {
            Some(source) => source_subdirectories(source.as_ref(), &self.disk_path(path)),
            None => list_subdirectories(&self.disk_path(path)),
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
