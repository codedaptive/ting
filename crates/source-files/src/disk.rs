//! Adapt the existing discovery, settings and bounded readers to the source interfaces.

use shared_model::Language;
use source_api::{SourceDiscovery, SourceLanguage, SourceRead, SourceSettings};
use source_data::{BoundedSource, ScanSkipStats, SourceStat};
use shared_model::ScanConfig;
use std::collections::HashMap;
use std::io;
use std::path::Path;

/// Access the local project tree with the same rules as the command line.
#[derive(Clone, Copy, Default)]
pub struct DiskSource;

impl SourceRead for DiskSource {
    fn stat(&self, path: &Path) -> io::Result<SourceStat> {
        source_files_limits::stat(path)
    }

    fn exists(&self, path: &Path) -> bool { path.exists() }

    fn entry_missing(&self, path: &Path) -> bool {
        use std::io::ErrorKind;
        std::fs::symlink_metadata(path)
            .is_err_and(|e| matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory))
    }

    fn path_within_root(&self, root: &Path, file: &str) -> Option<std::path::PathBuf> {
        graph_disk::path_within_root(root, file)
    }

    fn read_unbounded_source(&self, path: &Path) -> io::Result<Vec<u8>> {
        match self.read_bounded_source(path)?.bytes {
            Some(bytes) => Ok(bytes),
            None => std::fs::read(path),
        }
    }

    fn read_bounded_source(&self, path: &Path) -> io::Result<BoundedSource> {
        source_files_limits::read_bounded_source(path)
    }
}

impl SourceSettings for DiskSource {
    fn load_scan_config(&self, root: &Path) -> ScanConfig {
        crate::load_scan_config(root)
    }

    fn load_deprioritize_patterns(&self, root: &Path) -> Vec<String> {
        crate::load_deprioritize_patterns(root)
    }
}

impl SourceLanguage for DiskSource {
    fn is_source_file(&self, root: &Path, relative: &str, overrides: Option<&HashMap<String, Language>>) -> bool {
        crate::is_source_file(relative, overrides, Some(root))
    }

    fn detect_language(
        &self,
        root: &Path,
        relative: &str,
        source: Option<&str>,
        overrides: Option<&HashMap<String, Language>>,
    ) -> Language {
        crate::detect_language(relative, source, overrides, Some(root))
    }
}

impl SourceDiscovery for DiskSource {
    fn scan_directory_with_options(
        &self,
        root: &Path,
        config: &ScanConfig,
        progress: Option<&mut dyn FnMut(usize, &str)>,
        stats: Option<&mut ScanSkipStats>,
    ) -> Vec<String> {
        crate::scan_directory_with_options(root, config, progress, stats)
    }
}

impl source_api::SourceScope for DiskSource {
    fn would_index(&self, root: &Path, path: &Path, config: &ScanConfig) -> source_data::IndexAnswer {
        crate::would_index(root, path, config)
    }
}
