use ::search::search::corpus::{search_sidecar_path, SearchWriter};

use super::seed_files::SeedFiles;
use super::side_file::side_file;

pub(super) fn restamp_seed_sidecar(files: &mut SeedFiles) {
    let Some((before, after)) = files.counts_filled else {
        return;
    };
    if files.installed_search.is_empty() {
        return;
    }
    if let Ok(mut writer) = SearchWriter::open(&files.db) {
        if writer.stamped_content_revision() == Ok(Some(before)) {
            let _ = writer.stamp_content_revision(after);
        }
    }
    let sidecar = search_sidecar_path(&files.db);
    for suffix in ["-wal", "-shm"] {
        let path = side_file(&sidecar, suffix);
        if path.exists() {
            files.installed_search.push(path);
        }
    }
}
