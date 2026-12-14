//! Disk and indexed file reads for the store context.
use super::list_subdirectories::{disk_entry_exists, lexical_path_within_root};
use super::list_subdirectories::list_subdirectories;
use super::StoreContext;
use resolve_base_model::context::{file_lines::split_lines, ResolutionContext};
use std::sync::Arc;

impl StoreContext<'_> {
    /// The file's text, or `None` when it cannot be read as UTF-8. Not held to the root, as the fork's `readFile`
    /// (resolution/index.ts:1051) is not: a `tsconfig` `extends` outside the root is read through it.
    pub(super) fn disk_read_file(&self, path: &str) -> Option<String> {
        self.memoized("read_file", path, |m| &mut m.file_text, || {
            Ok(self.read("disk:read_file", || {
                let full = self.disk_path(path);
                match self.sources {
                    Some(sources) => String::from_utf8(sources.read_unbounded_source(&full).ok()?).ok(),
                    None => std::fs::read_to_string(full).ok(),
                }
            }))
        })
    }

    /// The file's lines, split from its text (`read_file`) and remembered beside it: a second call for the same path
    /// returns the same `Arc` while the memo holds the entry (an LRU bounded by `MemoBounds::file_text`, off under
    /// `MemoBounds::none`).
    pub(super) fn disk_read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.memoized("read_lines", path, |m| &mut m.file_lines, || {
            Ok(self.read_file(path).as_deref().map(split_lines))
        })
    }

    /// The fork's resolver `fileExists` (resolution/index.ts:1015-1048): true at once for an indexed file, when the
    /// context remembers the indexed files (`knownFiles`, :1017-1019); otherwise whether a file or a directory is
    /// on disk under the root, held there lexically (`disk_entry_exists`, :1037-1041, #1631, symlinks not
    /// resolved, #935).
    pub(super) fn disk_file_exists(&self, path: &str) -> bool {
        self.memoized("file_exists", path, |m| &mut m.file_exists, || {
            Ok(self.known_file(path) == Some(true)
                || self.read("disk:is_file", || match self.sources {
                    Some(sources) => lexical_path_within_root(&self.root, path).is_some_and(|full| {
                        sources.stat(&full).is_ok() || sources.path_within_root(&self.root, path).is_some()
                    }),
                    None => disk_entry_exists(&self.root, path),
                }))
        })
    }

    pub(super) fn disk_is_directory(&self, path: &str) -> bool {
        self.memoized("is_directory", path, |m| &mut m.is_directory, || {
            Ok(self.read("disk:is_dir", || self.disk_path(path).is_dir()))
        })
    }

    /// The names of the directories in `path`. Not held to the root, as the fork's `listDirectories`
    /// (resolution/index.ts:1070) is not.
    pub(super) fn disk_list_directories(&self, path: &str) -> Vec<String> {
        self.memoized("list_directories", path, |m| &mut m.list_directories, || {
            Ok(self.read("disk:read_dir", || list_subdirectories(&self.disk_path(path))))
        })
    }

}
