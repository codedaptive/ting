use tool_protocol::{RefusalReason, RefusedPath};
use index_project::path_scope_in;
use index_changes::ScopeVerdict;
use shared_paths::canonical_path;
use std::path::{Component, Path, PathBuf};

/// Splits `paths` into the ones to sync under `root` and the refused ones. A path is outside the root when it is
/// absolute, has a `..` component, passes through a symlink that does not resolve (where it leads cannot be
/// checked), or its longest existing prefix resolves (symlinks followed) outside the root's real path; a named file
/// that no longer exists is judged by its existing ancestors. The rest are read once by `path_scope_in` with the
/// index folder `folder` (None: the default folder), one verdict each: ignored and not-indexable paths are refused. Accepted paths come back normalized (`.` dropped,
/// `/` separators), sorted and without repeats; refused ones echo the request's spelling in request order. Touches
/// the filesystem only for paths that pass the lexical checks.
pub(crate) fn guard_paths(root: &Path, paths: &[String], folder: Option<&str>) -> (Vec<String>, Vec<RefusedPath>) {
    let mut real_root: Option<PathBuf> = None;
    let inside: Vec<Option<String>> = paths
        .iter()
        .map(|path| {
            let normal = lexically_inside(path)?;
            let real_root = real_root.get_or_insert_with(|| canonical_path(root));
            resolves_inside(root, &normal, real_root).then_some(normal)
        })
        .collect();
    let candidates: Vec<String> = inside.iter().flatten().cloned().collect();
    let mut verdicts = path_scope_in(root, &candidates, folder).into_iter();
    let mut accepted = Vec::new();
    let mut refused = Vec::new();
    for (path, normal) in paths.iter().zip(inside) {
        let reason = match normal {
            None => Some(RefusalReason::OutsideRoot),
            Some(normal) => match verdicts.next().expect("path_scope_in answers one verdict per path") {
                ScopeVerdict::Ignored => Some(RefusalReason::Ignored),
                ScopeVerdict::NotIndexable => Some(RefusalReason::NotIndexable),
                ScopeVerdict::InScope => {
                    accepted.push(normal);
                    None
                }
            },
        };
        if let Some(reason) = reason {
            refused.push(RefusedPath { path: path.clone(), reason });
        }
    }
    accepted.sort();
    accepted.dedup();
    (accepted, refused)
}

/// `path` with `.` dropped and its names joined by `/`; `None` when it is absolute or has a `..` component.
fn lexically_inside(path: &str) -> Option<String> {
    let mut names = Vec::new();
    for component in Path::new(path).components() {
        match component {
            Component::Normal(name) => names.push(name.to_string_lossy()),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(names.join("/"))
}

fn resolves_inside(root: &Path, normal: &str, real_root: &Path) -> bool {
    let mut path = root.to_path_buf();
    let mut existing = root.to_path_buf();
    for name in Path::new(normal).components() {
        path.push(name);
        let Ok(meta) = path.symlink_metadata() else { break };
        if meta.is_symlink() && path.canonicalize().is_err() {
            return false;
        }
        existing.clone_from(&path);
    }
    existing.canonicalize().is_ok() && canonical_path(&existing).starts_with(real_root)
}
