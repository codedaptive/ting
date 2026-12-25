use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::commit_file::CommitFile;
use super::list_commit::list_commit;
use super::write_large_file::write_large_file;
use super::write_tree_file::write_tree_file;
use crate::{is_scope_file, Revision, Vcs, VcsError};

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
    let scope_link_targets: BTreeSet<&String> =
        listing.links.iter().filter(|(link, _)| is_scope_file(link)).map(|(_, file)| file).collect();
    let mut to_read = Vec::new();
    for (path, file) in &listing.files {
        match file.size {
            Some(size) if size > max_file_bytes && !is_scope_file(path) && !scope_link_targets.contains(path) => {
                write_large_file(&into.join(path), size)?
            }
            _ => to_read.push((path, file)),
        }
    }
    for chunk in to_read.chunks(READ_CHUNK) {
        write_chunk(vcs, dir, chunk, into, max_file_bytes)?;
    }
    for (link, file) in &listing.links {
        write_linked_file(into, file, link, max_file_bytes)?;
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
            write_tree_file(&path, &vcs.stored_contents(dir, std::slice::from_ref(&file.id))?.concat())?;
        } else {
            write_tree_file(&path, &bytes)?;
        }
    }
    Ok(())
}

fn write_linked_file(into: &Path, file: &str, link_path: &str, max_file_bytes: u64) -> Result<(), VcsError> {
    let (file, link) = (into.join(file), into.join(link_path));
    if link.symlink_metadata().is_ok() {
        return Ok(());
    }
    let failed = |error: std::io::Error| VcsError::Failed(format!("could not write {}: {error}", link.display()).into());
    let size = file.metadata().map_err(failed)?.len();
    if size > max_file_bytes && !is_scope_file(link_path) {
        return write_large_file(&link, size);
    }
    if let Some(folder) = link.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    std::fs::copy(&file, &link).map(|_| ()).map_err(failed)
}
