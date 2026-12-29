use std::fs::read;
use std::io;
use std::path::{Path, PathBuf};

use super::commit_scope_digest_with_facts::frame;
use super::is_common_dir::is_common_dir;
use crate::{IgnoreRole, IgnoreRuleFile, Vcs};

pub fn commit_scope_rules(vcs: &dyn Vcs, dir: &Path) -> String {
    let exclude = is_common_dir(dir).then(|| dir.join("info").join("exclude"));
    scope_rules(vcs, dir, exclude)
}

pub(crate) fn scope_rules(vcs: &dyn Vcs, root: &Path, repository_exclude: Option<PathBuf>) -> String {
    let Ok(paths) = vcs.ignore_rule_files(root) else {
        return frame_rules(None, None, repository_exclude.map(read));
    };
    let rules: Vec<_> = paths.iter().map(read).collect();
    let roles = vcs.ignore_rule_files_by_role(root).unwrap_or_default();
    let own = role_path(&roles, IgnoreRole::WorkingCopyExclude)
        .or_else(|| role_path(&roles, IgnoreRole::RepositoryExclude));
    let common = common_exclude(vcs, root, &roles).or(repository_exclude);
    let Some(common) = common.filter(|path| {
        own.as_ref() != Some(path) && !paths.iter().any(|rule| same_file(rule, path))
    }) else {
        return frame_rules(Some(&rules), None, None);
    };
    let listed = paths.iter().position(|path| Some(path) == own.as_ref());
    let separate = own.filter(|_| listed.is_none()).map(read);
    let own_bytes = listed.map(|i| &rules[i]).or(separate.as_ref()).and_then(|file| file.as_deref().ok());
    frame_rules(Some(&rules), own_bytes, Some(read(common)))
}

pub(super) fn frame_rules(
    rules: Option<&[io::Result<Vec<u8>>]>,
    own: Option<&[u8]>,
    common: Option<io::Result<Vec<u8>>>,
) -> String {
    let mut framed = String::new();
    if let Some(rules) = rules {
        for rule in rules {
            frame(&mut framed, "rule", rule.as_deref().ok());
        }
    } else {
        framed.push_str("rules\0unknown\0");
    }
    if let Some(common) = common {
        let bytes = common.as_deref().ok();
        if rules.is_none() || bytes != own {
            frame(&mut framed, "common-exclude", bytes);
        }
    }
    framed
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
