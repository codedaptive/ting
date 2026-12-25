mod patch_shadow_through;
mod patched_shadow;
mod write_copying_references;
mod patching_shadow;
mod write_patching_shadow;
mod shadow_delta;
mod shadow_delta_rebuild_in_place;
mod shadow_delta_reload_edges;
mod shadow_delta_reload_references;
#[cfg(test)]
mod shadow_delta_tests;
mod write_patching_shadow_exact;

use std::collections::{BTreeSet, HashSet};

use super::content_paths::content_paths;
use super::drop_merged_file::drop_merged_file;
use super::layered_store::LayeredStore;
use super::pair_replaced_paths::pair_replaced_paths;
use super::shadow_with_paths::shadow_with_paths;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileWrites;
use crate::database::writes::{BatchReport, ReplaceReport, StoreBatch};

pub(super) fn batch_changes(batch: &StoreBatch) -> (BTreeSet<String>, HashSet<String>) {
    let mut paths: BTreeSet<_> = batch.files.iter().map(|file| file.path.clone()).collect();
    paths.extend(batch.nodes.iter().map(|node| node.file_path.clone()));
    (paths, batch.nodes.iter().map(|node| node.id.clone()).collect())
}

impl FileWrites for LayeredStore {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        let (touched, ids) = batch_changes(batch);
        self.write_patching_shadow(touched, ids, |rows, shadow| {
            let report = write_merged_rows(rows, &*self.base, shadow, batch)?;
            pair_replaced_paths(rows, &*self.base, shadow, &[], batch)?;
            Ok(report)
        })
    }

    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError> {
        let (mut touched, ids) = batch_changes(batch);
        touched.extend(paths.iter().map(|path| (*path).to_owned()));
        self.write_patching_shadow(touched, ids, |rows, shadow| {
            let (content, _) = content_paths(&*self.base, batch)?;
            let mut deleted_nodes = 0;
            for path in paths {
                let held = content.contains(path);
                deleted_nodes += drop_merged_file(rows, &*self.base, shadow, path, held)?;
                shadow_with_paths(&*self.base, shadow, &[path], &[])?;
            }
            let written = write_merged_rows(rows, &*self.base, shadow, batch)?;
            pair_replaced_paths(rows, &*self.base, shadow, paths, batch)?;
            Ok(ReplaceReport { deleted_nodes, written })
        })
    }

    fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError> {
        self.write_patching_shadow(BTreeSet::from([path.to_owned()]), HashSet::new(), |rows, shadow| {
            let deleted = drop_merged_file(rows, &*self.base, shadow, path, false)?;
            shadow_with_paths(&*self.base, shadow, &[path], &[])?;
            pair_replaced_paths(rows, &*self.base, shadow, &[path], &StoreBatch::default())?;
            Ok(deleted)
        })
    }
}

#[cfg(test)]
mod incremental_shadow_tests;
