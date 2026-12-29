use std::path::{Component, Path, PathBuf};

use super::{PathAdmission, RefusalReason};
use ::index::{path_scope_in, ScopeVerdict};
use ::shared::git::canonical_path;

pub fn admit_paths(root: &Path, paths: &[String], folder: Option<&str>) -> Vec<PathAdmission> {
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
    admissions(inside, path_scope_in(root, &candidates, folder))
}

fn admissions(inside: Vec<Option<String>>, verdicts: Vec<ScopeVerdict>) -> Vec<PathAdmission> {
    let mut verdicts = verdicts.into_iter();
    inside
        .into_iter()
        .map(|normal| {
            let Some(normal) = normal else {
                return PathAdmission::Refused(RefusalReason::OutsideRoot);
            };
            match verdicts.next().expect("path_scope_in answers one verdict per path") {
                ScopeVerdict::InScope => PathAdmission::Admitted(normal),
                ScopeVerdict::NotIndexable => PathAdmission::Refused(RefusalReason::NotIndexable),
                ScopeVerdict::Ignored | ScopeVerdict::LeftOut => PathAdmission::Refused(RefusalReason::Ignored),
                ScopeVerdict::SparseUnread => PathAdmission::Undecided(ScopeVerdict::SparseUnread),
            }
        })
        .collect()
}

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

#[cfg(test)]
#[path = "admit_paths_tests.rs"]
mod admit_paths_tests;
