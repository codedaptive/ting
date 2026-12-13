//! `uncommitted_hash`: the content hash of the uncommitted changes (fork 4fdda779 checkpoint.ts,
//! computeUncommittedHash).

use ::ccvcslib::{PathContent, UncommittedPath};
use ::sha2::{Digest, Sha256};

/// The blob of a path whose working-tree file is gone: git's null object id, which no real blob hashes to, so a
/// deletion never collides with content (fork :55-59, DELETED_BLOB).
const DELETED_BLOB: &str = "0000000000000000000000000000000000000000";

/// Lowercase sha256 hex over each entry in the order given: the raw path bytes, then `\0<blob>\n`, as the fork's
/// ``hash.update(e.bytes); hash.update(`\0${e.blob}\n`)``. The path is hashed as bytes, so a name that is not UTF-8
/// hashes as git printed it. The blob is the content id, forty zeros for a missing path, and `submodule` for a folder
/// (a changed nested repository).
pub(crate) fn uncommitted_hash(entries: &[UncommittedPath]) -> String {
    let mut hasher = Sha256::new();
    for entry in entries {
        hasher.update(&entry.path);
        hasher.update(format!("\0{}\n", blob(&entry.content)));
    }
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

fn blob(content: &PathContent) -> &str {
    match content {
        PathContent::Id(id) => id,
        PathContent::Missing => DELETED_BLOB,
        PathContent::Folder => "submodule",
    }
}
