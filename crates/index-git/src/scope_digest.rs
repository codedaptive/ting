//! `scope_digest`: the digest of the files that set a folder's scope (server spec rule 11, Scope files).

use std::fmt::Write;
use std::path::{Path, PathBuf};

use ::repo_state::{IgnoreRole, IgnoreRuleFile, Vcs};
use ::source_model::hash_content;
use ::source_data::PROJECT_CONFIG_FILENAME;

/// The lowercase hex SHA-256 (`hash_content`) of the scope files under `root`, in this order: `root`'s
/// `ccting.json`, `root`'s `.gitignore`, each file `vcs.ignore_rule_files(root)` names, in its order, as `rule`;
/// then the repository's shared exclude file as `common-exclude`, when no rule names that file and its bytes differ
/// from the working copy's own exclude file (absent differs from present). So a linked worktree whose own exclude file
/// matches its main checkout's has the main checkout's digest, and a plain repository, whose rules already name its
/// one exclude file, frames it once.
///
/// Both exclude files come from `vcs.ignore_rule_files_by_role` (an Err counts as no entries). The own file is `root`'s
/// `WorkingCopyExclude` entry, else its `RepositoryExclude` entry: the exclude file of the folder's own git directory,
/// then the common git directory's (server spec rule 11, Scope files); a root that is a subfolder of a working copy has
/// none. The shared file is `root`'s `RepositoryExclude` entry; when `root` has no exclude entry at all, it is the
/// `RepositoryExclude` entry of the working copy root `vcs.working_copy_root(root)` names, when that differs from
/// `root`.
///
/// Each piece is framed as its label (the fixed strings `ccting.json`, `.gitignore`, `rule` and `common-exclude`
/// above), then the byte length of its content and the content when the bytes are valid UTF-8, else `hex` and the
/// lowercase hex of the bytes (`hex` is never a length, so no two lists of contents give the same text). A file's path
/// is never hashed: a linked worktree's exclude file sits at another path from its main checkout's and sets the same
/// scope. A missing or unreadable file is the marker `absent` under its label; when version control cannot name its
/// rule files the whole list is the marker `unknown`. Nested `.gitignore` files are left out: version control reports
/// their changes as paths (rule 11).
pub fn scope_digest(vcs: &dyn Vcs, root: &Path) -> String {
    let mut framed = String::new();
    frame(&mut framed, PROJECT_CONFIG_FILENAME, &root.join(PROJECT_CONFIG_FILENAME));
    frame(&mut framed, ".gitignore", &root.join(".gitignore"));
    match vcs.ignore_rule_files(root) {
        Ok(rules) => {
            rules.iter().for_each(|rule| frame(&mut framed, "rule", rule));
            let roles = vcs.ignore_rule_files_by_role(root).unwrap_or_default();
            let own = role_path(&roles, IgnoreRole::WorkingCopyExclude)
                .or_else(|| role_path(&roles, IgnoreRole::RepositoryExclude))
                .and_then(|own| std::fs::read(own).ok());
            if let Some(common) = common_exclude(vcs, root, &roles).filter(|common| {
                !rules.iter().any(|rule| same_file(rule, common)) && std::fs::read(common).ok() != own
            }) {
                frame(&mut framed, "common-exclude", &common);
            }
        }
        Err(_) => framed.push_str("rules\0unknown\0"),
    }
    hash_content(&framed)
}

/// The path of the first entry of `roles` with `role`.
fn role_path(roles: &[IgnoreRuleFile], role: IgnoreRole) -> Option<PathBuf> {
    roles.iter().find(|entry| entry.role == role).map(|entry| entry.path.clone())
}

/// The repository's shared exclude file: `roles`' `RepositoryExclude` entry; when `roles` has no exclude entry (a
/// subfolder root, whose own `.git` is absent), the `RepositoryExclude` entry of its working copy root.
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

/// Appends `label`, then the byte length and the text of `path`'s content when it is valid UTF-8, else `hex` and its
/// lowercase hex; or the `absent` marker.
fn frame(framed: &mut String, label: &str, path: &Path) {
    let _ = match std::fs::read(path) {
        Ok(bytes) => match std::str::from_utf8(&bytes) {
            Ok(text) => write!(framed, "{label}\0{}\0{text}", text.len()),
            Err(_) => {
                let _ = write!(framed, "{label}\0hex\0");
                bytes.iter().try_for_each(|byte| write!(framed, "{byte:02x}"))
            }
        },
        Err(_) => write!(framed, "{label}\0absent\0"),
    };
}

/// Whether `a` and `b` name one file: their nearest existing ancestors canonicalized, with the rest of each path
/// rejoined, so a missing file or folder still compares by where it would be; the plain paths when neither resolves.
fn same_file(a: &Path, b: &Path) -> bool {
    match (resolved(a), resolved(b)) {
        (Some(a), Some(b)) => a == b,
        _ => a == b,
    }
}

/// `path` with its nearest existing ancestor canonicalized and the missing components after it appended.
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
