use std::collections::BTreeMap;
use std::path::Path;

use super::commit_file::CommitFile;
use super::list_commit::list_commit;
use super::write_large_file::write_large_file;
use super::write_tree_file::write_tree_file;
use crate::{Revision, Vcs, VcsError};

const READ_CHUNK: usize = 256;

pub fn materialize_commit(
    vcs: &dyn Vcs,
    dir: &Path,
    commit: &Revision,
    into: &Path,
    max_file_bytes: u64,
) -> Result<BTreeMap<String, String>, VcsError> {
    let listing = list_commit(vcs, dir, commit)?;
    std::fs::create_dir_all(into)
        .map_err(|error| VcsError::Failed(format!("could not make {}: {error}", into.display()).into()))?;
    let (large, small): (Vec<_>, Vec<_>) =
        listing.files.iter().partition(|(_, file)| file.size.is_some_and(|size| size > max_file_bytes));
    for chunk in small.chunks(READ_CHUNK) {
        write_chunk(vcs, dir, chunk, into, max_file_bytes)?;
    }
    for (path, file) in large {
        write_large_file(vcs, dir, file, &into.join(path), max_file_bytes)?;
    }
    for (link, file) in &listing.links {
        copy_linked_file(&into.join(file), &into.join(link))?;
    }
    Ok(listing.content_ids())
}

fn write_chunk(
    vcs: &dyn Vcs,
    dir: &Path,
    chunk: &[(&String, &CommitFile)],
    into: &Path,
    max_file_bytes: u64,
) -> Result<(), VcsError> {
    let ids: Vec<String> = chunk.iter().map(|(_, file)| file.id.clone()).collect();
    let contents = vcs.stored_contents_up_to(dir, &ids, max_file_bytes.saturating_add(1))?;
    for ((path, file), bytes) in chunk.iter().zip(contents) {
        let path = into.join(path);
        if bytes.len() as u64 > max_file_bytes {
            write_large_file(vcs, dir, file, &path, max_file_bytes)?;
        } else {
            write_tree_file(&path, &bytes)?;
        }
    }
    Ok(())
}

fn copy_linked_file(file: &Path, link: &Path) -> Result<(), VcsError> {
    if link.symlink_metadata().is_ok() {
        return Ok(());
    }
    let failed = |error: std::io::Error| VcsError::Failed(format!("could not write {}: {error}", link.display()).into());
    if let Some(folder) = link.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    std::fs::copy(file, link).map(|_| ()).map_err(failed)
}
