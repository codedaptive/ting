use std::collections::HashSet;
use std::path::Path;

use super::{git_changed_paths, indexed_dirty_paths, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{root_prefix, Revision, Vcs};
use ::store::{Store, StoreError};

pub fn begin_git_index_state(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    full: bool,
    resumes: bool,
    updated_at: i64,
) -> Result<GitIndexSnapshot, StoreError> {
    let head = vcs.revision(root).map(|revision| revision.0).unwrap_or_default();
    let stamp = store.metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let prior = if resumes { None } else { indexed_dirty_paths(store, &stamp)? };
    let partial = !full && prior.is_some();
    let dirty = git_changed_paths(vcs, root).and_then(|mut status| {
        let mut paths = if partial { prior.unwrap_or_default() } else { Vec::new() };
        paths.append(&mut status);
        if partial {
            paths.extend(committed_since_stamp(vcs, root, &stamp, &head)?);
        }
        let mut seen = HashSet::new();
        paths.retain(|path| seen.insert(path.clone()));
        Some(paths)
    });
    let held = store.metadata(INDEXED_DIRTY_PATHS_KEY)?.unwrap_or_default();
    let clear = match &dirty {
        Some(paths) if partial => {
            let state = serde_json::json!({ "commit": stamp, "paths": paths }).to_string();
            if state != held {
                store.set_metadata(INDEXED_DIRTY_PATHS_KEY, &state, updated_at)?;
            }
            false
        }
        _ => !stamp.is_empty() || !held.is_empty(),
    };
    Ok(GitIndexSnapshot { head, stamp, dirty, clear })
}

fn committed_since_stamp(vcs: &dyn Vcs, root: &Path, stamp: &str, head: &str) -> Option<Vec<String>> {
    if stamp.is_empty() || head.is_empty() || stamp == head {
        return Some(Vec::new());
    }
    let (_, prefix) = root_prefix(vcs, root)?;
    let diff = vcs.changed_between(root, &Revision(stamp.into()), &Revision(head.into())).ok()?;
    Some(diff.into_iter().filter_map(|change| change.path.strip_prefix(prefix.as_str()).map(str::to_owned)).collect())
}
