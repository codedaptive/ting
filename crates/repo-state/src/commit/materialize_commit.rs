use std::path::Path;

use crate::{Revision, RevisionEntryKind, Vcs, VcsError};

const READ_CHUNK: usize = 256;

pub fn materialize_commit(
    vcs: &dyn Vcs,
    dir: &Path,
    commit: &Revision,
    into: &Path,
    max_file_bytes: u64,
) -> Result<Vec<String>, VcsError> {
    let files: Vec<(String, String)> = vcs
        .files_at_revision(dir, commit)?
        .into_iter()
        .filter(|entry| matches!(entry.kind(), RevisionEntryKind::File | RevisionEntryKind::ExecutableFile))
        .filter(|entry| entry.size().is_none_or(|size| size <= max_file_bytes))
        .filter_map(|entry| Some((String::from_utf8(entry.path_bytes().to_vec()).ok()?, entry.id)))
        .collect();
    std::fs::create_dir_all(into)
        .map_err(|error| VcsError::Failed(format!("could not make {}: {error}", into.display()).into()))?;
    let mut written = Vec::with_capacity(files.len());
    for chunk in files.chunks(READ_CHUNK) {
        let ids: Vec<String> = chunk.iter().map(|(_, id)| id.clone()).collect();
        let contents = vcs.stored_contents_up_to(dir, &ids, max_file_bytes.saturating_add(1))?;
        for ((path, _), bytes) in chunk.iter().zip(contents) {
            if bytes.len() as u64 > max_file_bytes {
                continue;
            }
            write_file(&into.join(path), &bytes)?;
            written.push(path.clone());
        }
    }
    Ok(written)
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), VcsError> {
    let failed = |error: std::io::Error| VcsError::Failed(format!("could not write {}: {error}", path.display()).into());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    std::fs::write(path, bytes).map_err(failed)
}
