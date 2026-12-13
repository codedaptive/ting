//! Working tree checks require only repository answers and known path names.

use ccvcslib::{Vcs, VcsError, OwnRepository, IgnoreRuleFile, IgnoreRole, WorkingCopyFiles, PathContent, UncommittedPath, WorkTreeState};
use std::path::Path;

/// An ordinary clean checkout has two tracked files and a repository-specific excludes file.
pub(super) fn clean_tree(tree: &impl Vcs, root: &Path) {
    assert_eq!(tree.own_repository(root), Ok(OwnRepository::Embedded));
    assert_eq!(tree.hooks_folder(root).map(|h| h.folder), Ok(root.join(".git/hooks")));
    assert_eq!(tree.dirty_paths(root), Ok(vec![]));
    assert_eq!(tree.tracked_changes(root), Ok(false));
    assert_eq!(tree.uncommitted_paths(root), Ok(vec![]));
    assert_eq!(
        tree.files(root),
        Ok(WorkingCopyFiles {
            tracked: vec!["README.md".into(), "src/deep/sub/leaf.ts".into()],
            ..Default::default()
        })
    );
    assert_eq!(tree.tracks_path(root, "README.md"), Ok(true));
    assert_eq!(tree.tracks_path(root, "missing"), Ok(false));
    assert_eq!(tree.is_sparse(root), Ok(false));
    assert!(left_out(tree, root).is_empty());
    assert_eq!(tree.is_ignored(root, Path::new("README.md")), Ok(false));
    assert_eq!(tree.ignored_folders(root), Ok(vec![]));
    assert_eq!(tree.untracked_folders(root), Ok(vec![]));
    assert_eq!(tree.nested_repositories(root), Ok(vec![]));
    let exclude = root.join(".git/info/exclude");
    let rules = root.join(".git/test-repo-excludes");
    assert_eq!(tree.ignore_rule_files(root), Ok(vec![exclude.clone(), rules.clone()]));
    assert_eq!(
        tree.ignore_rule_files_by_role(root),
        Ok(vec![
            IgnoreRuleFile {
                path: exclude,
                role: IgnoreRole::RepositoryExclude
            },
            IgnoreRuleFile {
                path: rules,
                role: IgnoreRole::ExcludesFile
            },
        ])
    );
}

/// Deleted, untracked and ignored paths have different effects on checkpoint reads.
pub(super) fn dirty_tree(tree: &impl Vcs, root: &Path) {
    assert_eq!(tree.dirty_paths(root), Ok(vec!["README.md".into(), "new.ts".into()]));
    assert_eq!(tree.tracked_changes(root), Ok(true));
    assert_eq!(tree.untracked_folders(root), Ok(vec!["new.ts".into()]));
    assert_eq!(tree.files(root).unwrap().untracked, ["new.ts"]);
    assert_eq!(tree.is_ignored(root, Path::new("build/a")), Ok(true));
    assert_eq!(tree.ignored_folders(root), Ok(vec!["build/".into()]));
    let paths = tree.uncommitted_paths(root).unwrap();
    assert_eq!(paths.len(), 2);
    assert!(paths.contains(&UncommittedPath {
        path: b"README.md".to_vec(),
        content: PathContent::Missing
    }));
    assert!(paths
        .iter()
        .any(|p| p.path == b"new.ts" && matches!(&p.content, PathContent::Id(id) if !id.is_empty())));
}

/// A deliberately omitted file is still tracked.
pub(super) fn sparse_tree(tree: &impl Vcs, root: &Path) {
    assert_eq!(tree.is_sparse(root), Ok(true));
    assert_eq!(left_out(tree, root), [Path::new("src/deep/sub/leaf.ts")]);
    assert_eq!(tree.tracks_path(root, "src/deep/sub/leaf.ts"), Ok(true));
}

/// Repository absence is distinct from a clean tree.
pub(super) fn outside_tree(tree: &impl Vcs, root: &Path) {
    assert_eq!(tree.own_repository(root), Ok(OwnRepository::None));
    assert_eq!(tree.is_ignored(root, Path::new("file")), Err(VcsError::NotAWorkingCopy));
    assert_eq!(tree.uncommitted_paths(root), Err(VcsError::NotAWorkingCopy));
}

/// A linked checkout uses its own marker and the main repository's hooks and excludes.
pub(super) fn linked_tree(tree: &impl Vcs, root: &Path, main: &Path) {
    assert_eq!(tree.own_repository(root), Ok(OwnRepository::OtherWorkingCopy));
    assert_eq!(tree.hooks_folder(root).map(|h| h.folder), Ok(main.join(".git/hooks")));
    let rules = tree.ignore_rule_files_by_role(root).unwrap();
    assert_eq!(rules[0].role, IgnoreRole::WorkingCopyExclude);
    assert_eq!(rules[1].role, IgnoreRole::RepositoryExclude);
    assert_eq!(rules[1].path, main.join(".git/info/exclude"));
}

/// Moving the nested HEAD leaves the gitlink in the index and reports a dirty directory.
pub(super) fn nested_tree(tree: &impl Vcs, root: &Path) {
    assert_eq!(tree.files(root).unwrap().nested, ["nested"]);
    assert_eq!(tree.nested_repositories(root), Ok(vec!["nested".into()]));
    assert_eq!(
        tree.uncommitted_paths(root),
        Ok(vec![UncommittedPath {
            path: b"nested".to_vec(),
            content: PathContent::Folder,
        }])
    );
}

fn left_out(tree: &impl Vcs, root: &Path) -> Vec<std::path::PathBuf> {
    tree.tracked_entries(root).unwrap().into_iter()
        .filter(|e| e.state == WorkTreeState::LeftOut).map(|e| e.path).collect()
}
