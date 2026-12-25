use std::collections::BTreeMap;
use std::path::Path;

use super::commit_files::commit_files;
use crate::{Revision, Vcs, VcsError};

const READ_CHUNK: usize = 256;

pub fn materialize_commit(
    vcs: &dyn Vcs,
    dir: &Path,
    commit: &Revision,
    into: &Path,
    max_file_bytes: u64,
) -> Result<BTreeMap<String, String>, VcsError> {
    let files: Vec<(String, String)> = commit_files(vcs, dir, commit, max_file_bytes)?.into_iter().collect();
    std::fs::create_dir_all(into)
        .map_err(|error| VcsError::Failed(format!("could not make {}: {error}", into.display()).into()))?;
    let mut written = BTreeMap::new();
    for chunk in files.chunks(READ_CHUNK) {
        let ids: Vec<String> = chunk.iter().map(|(_, id)| id.clone()).collect();
        let contents = vcs.stored_contents_up_to(dir, &ids, max_file_bytes.saturating_add(1))?;
        for ((path, id), bytes) in chunk.iter().zip(contents) {
            if bytes.len() as u64 > max_file_bytes {
                continue;
            }
            write_file(&into.join(path), &bytes)?;
            written.insert(path.clone(), id.clone());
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
