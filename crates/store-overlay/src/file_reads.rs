//! `FileReads for LayeredStore`: the file reads over a stack.

use crate::LayeredStore;
use graph_api::FileReads;
use graph_data::DominantFileResult;
use graph_data::GraphError;
use shared_model::FileRecord;
use shared_model::Node;
use std::collections::BTreeMap;
use store_counts::merge_extension_counts;
use store_kit::StoreError;
use store_shadow::ShadowedReads;

/// Each read runs the pin check (`shadowed_reads`). A shadowed path answers from the overlay alone: the overlay's
/// file replaces the base's, a tombstoned one is gone. Lists are ordered as the single `Store` orders them, ties base
/// rows first; `dominant_file` is computed over the merged rows (`merged_dominant_file`). `failed_parse_count` is the
/// base's count, less the base's own count at the shadowed paths (tombstones and stat paths included) by the same
/// per-file rule (`FailedParseCountAt`), plus the overlay's count; `no_extractor_count`, `fallback_only_count` and
/// their by-extension maps are built the same way, a map key by key (`subtract_extension_counts`). The subtraction is
/// exact because whether a row counts, and under which key, depends on that row alone. `size_exceeded_paths` is the
/// base's paths that the shadow does not hide, plus the overlay's, the same path rule `merged_files` uses.
impl FileReads for LayeredStore {
    fn all_files(&self) -> Result<Vec<FileRecord>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(merged_files(self, &shadow)?)
    }

    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, GraphError> {
        if self.stack.shadowed_reads()?.hides_path(path) {
            Ok(self.stack.overlay.file_by_path(path)?)
        } else {
            self.stack.base.file_by_path(path)
        }
    }

    fn file_hashes(&self) -> Result<Vec<(String, String)>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut hashes: Vec<_> =
            self.stack.base.file_hashes()?.into_iter().filter(|(path, _)| !shadow.hides_path(path)).collect();
        hashes.extend(self.stack.overlay.file_hashes()?);
        hashes.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(hashes)
    }

    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut nodes: Vec<_> = self
            .stack
            .base
            .cobol_files_by_stem(member)?
            .into_iter()
            .filter(|node| !shadow.hides_node_row(&node.id))
            .collect();
        nodes.extend(self.stack.overlay.cobol_files_by_stem(member)?);
        nodes.sort_by(|a, b| a.file_path.cmp(&b.file_path));
        Ok(nodes)
    }

    fn dominant_file(&self) -> Result<Option<DominantFileResult>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let files = merged_files(self, &shadow)?;
        Ok(store_merge::merged_dominant_file(&self.stack, &shadow, &files)?)
    }

    fn failed_parse_count(&self) -> Result<usize, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let base =
            self.stack.base.failed_parse_count()?.saturating_sub(self.stack.base.failed_parse_count_at(&shadowed)?);
        Ok(base + self.stack.overlay.failed_parse_count()?)
    }

    fn no_extractor_count(&self) -> Result<usize, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let base =
            self.stack.base.no_extractor_count()?.saturating_sub(self.stack.base.no_extractor_count_at(&shadowed)?);
        Ok(base + self.stack.overlay.no_extractor_count()?)
    }

    fn fallback_only_count(&self) -> Result<usize, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let base =
            self.stack.base.fallback_only_count()?.saturating_sub(self.stack.base.fallback_only_count_at(&shadowed)?);
        Ok(base + self.stack.overlay.fallback_only_count()?)
    }

    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let mut counts = self.stack.base.no_extractor_counts_by_extension()?;
        subtract_extension_counts(&mut counts, self.stack.base.no_extractor_counts_by_extension_at(&shadowed)?);
        merge_extension_counts(&mut counts, self.stack.overlay.no_extractor_counts_by_extension()?);
        Ok(counts)
    }

    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let shadowed: Vec<&str> = shadow.paths.iter().map(String::as_str).collect();
        let mut counts = self.stack.base.fallback_only_counts_by_extension()?;
        subtract_extension_counts(&mut counts, self.stack.base.fallback_only_counts_by_extension_at(&shadowed)?);
        merge_extension_counts(&mut counts, self.stack.overlay.fallback_only_counts_by_extension()?);
        Ok(counts)
    }

    fn size_exceeded_paths(&self) -> Result<Vec<String>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut paths: Vec<_> =
            self.stack.base.size_exceeded_paths()?.into_iter().filter(|path| !shadow.hides_path(path)).collect();
        paths.extend(self.stack.overlay.size_exceeded_paths()?);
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
        layer.stack.base.all_files()?.into_iter().filter(|file| !shadow.hides_path(&file.path)).collect();
    files.extend(layer.stack.overlay.all_files()?);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}
