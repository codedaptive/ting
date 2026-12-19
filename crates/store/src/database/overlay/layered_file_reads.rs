//! `FileReads for LayeredStore`: the file reads over a stack.

use std::collections::BTreeMap;

use ::shared::{FileRecord, Node};

use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::counts::merge_extension_counts::merge_extension_counts;
use crate::database::explore::DominantFileResult;
use crate::database::layered::FileReads;

/// Each read runs the pin check (`shadowed_reads`). A shadowed path answers from the overlay alone: the overlay's
/// file replaces the base's, a tombstoned one is gone. Lists are ordered as the single `Store` orders them, ties base
/// rows first; `dominant_file` is computed over the merged rows (`merged_dominant_file`). `failed_parse_count` is the
/// base's count, less the base's own count at the shadowed paths (tombstones and stat paths included) by the same
/// per-file rule (`FailedParseCountAt`), plus the overlay's count; `no_extractor_count`, `fallback_only_count` and
/// their by-extension maps are built the same way, a map key by key (`subtract_extension_counts`). The subtraction is
/// exact because whether a row counts, and under which key, depends on that row alone. `size_exceeded_paths` is the
/// base's paths that the shadow does not hide, plus the overlay's, the same path rule `merged_files` uses.
impl FileReads for LayeredStore {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        let shadow = self.shadowed_reads()?;
        merged_files(self, &shadow)
    }

    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        if self.shadowed_reads()?.hides_path(path) {
            self.overlay.file_by_path(path)
        } else {
            self.base.file_by_path(path)
        }
    }

    fn declared_test_paths(&self) -> Result<std::collections::HashSet<String>, StoreError> {
        self.require_current_pin()?;
        let hidden = shadowed_paths(&self.overlay)?;
        let mut paths = self.base.declared_test_paths()?;
        paths.retain(|path| !hidden.contains(path));
        paths.extend(self.overlay.declared_test_paths()?);
        Ok(paths)
    }

    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut hashes: Vec<_> =
            self.base.file_hashes()?.into_iter().filter(|(path, _)| !shadow.hides_path(path)).collect();
        hashes.extend(self.overlay.file_hashes()?);
        hashes.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(hashes)
    }

    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut nodes: Vec<_> =
            self.base.cobol_files_by_stem(member)?.into_iter().filter(|node| !shadow.hides_node_row(&node.id)).collect();
        nodes.extend(self.overlay.cobol_files_by_stem(member)?);
        nodes.sort_by(|a, b| a.file_path.cmp(&b.file_path));
        Ok(nodes)
    }

    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let files = merged_files(self, &shadow)?;
        self.merged_dominant_file(&shadow, &files)
    }

    fn failed_parse_count(&self) -> Result<usize, StoreError> {
        let shadow = self.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let base = self.base.failed_parse_count()?.saturating_sub(self.base.failed_parse_count_at(&shadowed)?);
        Ok(base + self.overlay.failed_parse_count()?)
    }

    fn no_extractor_count(&self) -> Result<usize, StoreError> {
        let shadow = self.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let base = self.base.no_extractor_count()?.saturating_sub(self.base.no_extractor_count_at(&shadowed)?);
        Ok(base + self.overlay.no_extractor_count()?)
    }

    fn fallback_only_count(&self) -> Result<usize, StoreError> {
        let shadow = self.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let base = self.base.fallback_only_count()?.saturating_sub(self.base.fallback_only_count_at(&shadowed)?);
        Ok(base + self.overlay.fallback_only_count()?)
    }

    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let mut counts = self.base.no_extractor_counts_by_extension()?;
        subtract_extension_counts(&mut counts, self.base.no_extractor_counts_by_extension_at(&shadowed)?);
        merge_extension_counts(&mut counts, self.overlay.no_extractor_counts_by_extension()?);
        Ok(counts)
    }

    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let mut counts = self.base.fallback_only_counts_by_extension()?;
        subtract_extension_counts(&mut counts, self.base.fallback_only_counts_by_extension_at(&shadowed)?);
        merge_extension_counts(&mut counts, self.overlay.fallback_only_counts_by_extension()?);
        Ok(counts)
    }

    fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut paths: Vec<_> =
            self.base.size_exceeded_paths()?.into_iter().filter(|path| !shadow.hides_path(path)).collect();
        paths.extend(self.overlay.size_exceeded_paths()?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

/// Takes each of `shadowed`'s counts from `counts`' count under the same key, saturating at 0, and removes a key that
/// reaches 0, so no entry is ever 0.
fn subtract_extension_counts(counts: &mut BTreeMap<String, usize>, shadowed: BTreeMap<String, usize>) {
    for (key, taken) in shadowed {
        if let Some(count) = counts.get_mut(&key) {
            *count = count.saturating_sub(taken);
            if *count == 0 {
                counts.remove(&key);
            }
        }
    }
}

/// The base's files at paths `shadow` does not hide, then the overlay's, by path.
fn merged_files(layer: &LayeredStore, shadow: &ShadowedReads) -> Result<Vec<FileRecord>, StoreError> {
    let mut files: Vec<_> =
        layer.base.all_files()?.into_iter().filter(|file| !shadow.hides_path(&file.path)).collect();
    files.extend(layer.overlay.all_files()?);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}
