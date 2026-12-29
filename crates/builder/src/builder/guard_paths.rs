use std::path::Path;

use super::{PathAdmission, RefusalReason, RefusedPath};

pub(super) fn guard_paths(root: &Path, paths: &[String], folder: Option<&str>) -> (Vec<String>, Vec<RefusedPath>) {
    guarded_paths(paths, super::admit_paths(root, paths, folder))
}

fn guarded_paths(paths: &[String], admissions: Vec<PathAdmission>) -> (Vec<String>, Vec<RefusedPath>) {
    let mut accepted = Vec::new();
    let mut refused = Vec::new();
    for (path, admission) in paths.iter().zip(admissions) {
        let reason = match admission {
            PathAdmission::Admitted(normal) => {
                accepted.push(normal);
                continue;
            }
            PathAdmission::Refused(reason) => reason,
            PathAdmission::Undecided(_) => RefusalReason::Ignored,
        };
        refused.push(RefusedPath { path: path.clone(), reason });
    }
    accepted.sort();
    accepted.dedup();
    (accepted, refused)
}

#[cfg(test)]
#[path = "guard_paths_unit_tests.rs"]
mod guard_paths_unit_tests;
