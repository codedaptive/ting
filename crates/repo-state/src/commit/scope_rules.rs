use std::path::{Path, PathBuf};

use super::commit_scope_digest_with_facts::frame;
use super::read_scope_file;
use crate::{IgnoreRole, IgnoreRuleFile, Vcs, VcsError};

pub(crate) fn scope_rules(vcs: &dyn Vcs, root: &Path, repository_exclude: Option<PathBuf>) -> Result<String, VcsError> {
    let paths = vcs.ignore_rule_files(root)?;
    let rules = paths.iter().map(|path| read_scope_file(path)).collect::<Result<Vec<_>, _>>()?;
    let roles = vcs.ignore_rule_files_by_role(root)?;
    let own = role_path(&roles, IgnoreRole::WorkingCopyExclude)
        .or_else(|| role_path(&roles, IgnoreRole::RepositoryExclude));
    let common = common_exclude(vcs, root, &roles, repository_exclude)?;
    let Some(common) = common.filter(|path| {
        own.as_ref() != Some(path) && !paths.iter().any(|rule| same_file(rule, path))
    }) else {
        return Ok(frame_rules(&rules, None, None));
    };
    let listed = paths.iter().position(|path| Some(path) == own.as_ref());
    let separate = own.filter(|_| listed.is_none()).map(|path| read_scope_file(&path)).transpose()?.flatten();
    let own_bytes = listed.map_or(separate.as_deref(), |i| rules[i].as_deref());
    Ok(frame_rules(&rules, own_bytes, Some(read_scope_file(&common)?)))
}

pub(super) fn frame_rules(rules: &[Option<Vec<u8>>], own: Option<&[u8]>, common: Option<Option<Vec<u8>>>) -> String {
    let mut framed = String::new();
    for rule in rules {
        frame(&mut framed, "rule", rule.as_deref());
    }
    if let Some(common) = common.filter(|bytes| bytes.as_deref() != own) {
        frame(&mut framed, "common-exclude", common.as_deref());
    }
    framed
}

fn role_path(roles: &[IgnoreRuleFile], role: IgnoreRole) -> Option<PathBuf> {
    roles.iter().find(|entry| entry.role == role).map(|entry| entry.path.clone())
}

fn common_exclude(
    vcs: &dyn Vcs,
    root: &Path,
    roles: &[IgnoreRuleFile],
    repository_exclude: Option<PathBuf>,
) -> Result<Option<PathBuf>, VcsError> {
    if roles.iter().any(|entry| entry.role != IgnoreRole::ExcludesFile) {
        return Ok(role_path(roles, IgnoreRole::RepositoryExclude).or(repository_exclude));
    }
    if repository_exclude.is_some() {
        return Ok(repository_exclude);
    }
    let top = vcs.working_copy_root(root)?;
    if top == root {
        return Ok(None);
    }
    Ok(role_path(&vcs.ignore_rule_files_by_role(&top)?, IgnoreRole::RepositoryExclude))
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
