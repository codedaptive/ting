use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::{IgnoreRole, IgnoreRuleFile, Vcs};
use ::source_files::{hash_content, PROJECT_CONFIG_FILENAME};

pub fn scope_digest(vcs: &dyn Vcs, root: &Path) -> String {
    scope_digest_reading(vcs, root, &|name| std::fs::read(root.join(name)).ok(), None)
}

pub(crate) fn scope_digest_reading(
    vcs: &dyn Vcs,
    root: &Path,
    scope_file: &dyn Fn(&str) -> Option<Vec<u8>>,
    repository_exclude: Option<&Path>,
) -> String {
    let mut framed = String::new();
    frame(&mut framed, PROJECT_CONFIG_FILENAME, scope_file(PROJECT_CONFIG_FILENAME));
    frame(&mut framed, ".gitignore", scope_file(".gitignore"));
    match vcs.ignore_rule_files(root) {
        Ok(rules) => {
            rules.iter().for_each(|rule| frame(&mut framed, "rule", std::fs::read(rule).ok()));
            let roles = vcs.ignore_rule_files_by_role(root).unwrap_or_default();
            let own = role_path(&roles, IgnoreRole::WorkingCopyExclude)
                .or_else(|| role_path(&roles, IgnoreRole::RepositoryExclude))
                .and_then(|own| std::fs::read(own).ok());
            let common = common_exclude(vcs, root, &roles).or_else(|| repository_exclude.map(Path::to_path_buf));
            if let Some(common) = common.filter(|common| {
                !rules.iter().any(|rule| same_file(rule, common)) && std::fs::read(common).ok() != own
            }) {
                frame(&mut framed, "common-exclude", std::fs::read(&common).ok());
            }
        }
        Err(_) => {
            framed.push_str("rules\0unknown\0");
            if let Some(exclude) = repository_exclude {
                frame(&mut framed, "common-exclude", std::fs::read(exclude).ok());
            }
        }
    }
    hash_content(&framed)
}

fn role_path(roles: &[IgnoreRuleFile], role: IgnoreRole) -> Option<PathBuf> {
    roles.iter().find(|entry| entry.role == role).map(|entry| entry.path.clone())
}

fn common_exclude(vcs: &dyn Vcs, root: &Path, roles: &[IgnoreRuleFile]) -> Option<PathBuf> {
    if roles.iter().any(|entry| entry.role != IgnoreRole::ExcludesFile) {
        return role_path(roles, IgnoreRole::RepositoryExclude);
    }
    role_path(
        &vcs.ignore_rule_files_by_role(&vcs.working_copy_root(root).ok().filter(|top| top != root)?)
            .unwrap_or_default(),
        IgnoreRole::RepositoryExclude,
    )
}

fn frame(framed: &mut String, label: &str, bytes: Option<Vec<u8>>) {
    let _ = match bytes {
        Some(bytes) => match std::str::from_utf8(&bytes) {
            Ok(text) => write!(framed, "{label}\0{}\0{text}", text.len()),
            Err(_) => {
                let _ = write!(framed, "{label}\0hex\0");
                bytes.iter().try_for_each(|byte| write!(framed, "{byte:02x}"))
            }
        },
        None => write!(framed, "{label}\0absent\0"),
    };
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (resolved(a), resolved(b)) {
        (Some(a), Some(b)) => a == b,
        _ => a == b,
    }
}

fn resolved(path: &Path) -> Option<PathBuf> {
    let mut missing = Vec::new();
    let mut existing = path;
    loop {
        if let Ok(canonical) = existing.canonicalize() {
            return Some(missing.iter().rev().fold(canonical, |dir, name| dir.join(name)));
        }
        missing.push(existing.file_name()?);
        existing = existing.parent()?;
    }
}
