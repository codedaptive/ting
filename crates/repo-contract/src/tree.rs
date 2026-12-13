//! Working tree checks require only repository answers and known path names.

use repo_api::*;
use std::path::Path;

/// An ordinary clean checkout has two tracked files and a repository-specific excludes file.
pub fn clean_tree<T: WorkingTree>(tree: &T, root: &Path) {
    assert_eq!(tree.own_repository(), Ok(OwnRepository::Embedded));
    assert_eq!(tree.hooks_dir(), Ok(root.join(".git/hooks")));
    assert_eq!(tree.dirty_paths(), Ok(vec![]));
    assert_eq!(tree.tracked_changes(), Ok(false));
    assert_eq!(tree.uncommitted_paths(), Ok(vec![]));
    assert_eq!(
        tree.files(),
        Ok(WorkingCopyFiles {
            tracked: vec!["README.md".into(), "src/deep/sub/leaf.ts".into()],
            ..Default::default()
        })
    );
    assert_eq!(tree.tracks_path("README.md"), Ok(true));
    assert_eq!(tree.tracks_path("missing"), Ok(false));
    assert_eq!(tree.is_sparse(), Ok(false));
    assert_eq!(tree.left_out_paths(), Ok(vec![]));
    assert_eq!(tree.is_ignored(Path::new("README.md")), Ok(false));
    assert_eq!(tree.ignored_folders(), Ok(vec![]));
    assert_eq!(tree.untracked_folders(), Ok(vec![]));
    assert_eq!(tree.nested_repositories(), Ok(vec![]));
    let exclude = root.join(".git/info/exclude");
    let rules = root.join(".git/test-repo-excludes");
    assert_eq!(tree.ignore_rule_files(), Ok(vec![exclude.clone(), rules.clone()]));
    assert_eq!(
        tree.ignore_rule_files_by_role(),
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
pub fn dirty_tree<T: WorkingTree>(tree: &T) {
    assert_eq!(tree.dirty_paths(), Ok(vec!["README.md".into(), "new.ts".into()]));
    assert_eq!(tree.tracked_changes(), Ok(true));
    assert_eq!(tree.untracked_folders(), Ok(vec!["new.ts".into()]));
    assert_eq!(tree.files().unwrap().untracked, ["new.ts"]);
    assert_eq!(tree.is_ignored(Path::new("build/a")), Ok(true));
    assert_eq!(tree.ignored_folders(), Ok(vec!["build/".into()]));
    let paths = tree.uncommitted_paths().unwrap();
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
pub fn sparse_tree<T: WorkingTree>(tree: &T) {
    assert_eq!(tree.is_sparse(), Ok(true));
    assert_eq!(tree.left_out_paths(), Ok(vec!["src/deep/sub/leaf.ts".into()]));
    assert_eq!(tree.tracks_path("src/deep/sub/leaf.ts"), Ok(true));
}

/// Repository absence is distinct from a clean tree.
pub fn outside_tree<T: WorkingTree>(tree: &T) {
    assert_eq!(tree.own_repository(), Ok(OwnRepository::None));
    assert_eq!(tree.is_ignored(Path::new("file")), Err(RepoError::NotAWorkingCopy));
    assert_eq!(tree.uncommitted_paths(), Err(RepoError::NotAWorkingCopy));
}

/// A linked checkout uses its own marker and the main repository's hooks and excludes.
pub fn linked_tree<T: WorkingTree>(tree: &T, main: &Path) {
    assert_eq!(tree.own_repository(), Ok(OwnRepository::OtherWorkingCopy));
    assert_eq!(tree.hooks_dir(), Ok(main.join(".git/hooks")));
    let rules = tree.ignore_rule_files_by_role().unwrap();
    assert_eq!(rules[0].role, IgnoreRole::WorkingCopyExclude);
    assert_eq!(rules[1].role, IgnoreRole::RepositoryExclude);
    assert_eq!(rules[1].path, main.join(".git/info/exclude"));
}

/// Moving the nested HEAD leaves the gitlink in the index and reports a dirty directory.
pub fn nested_tree<T: WorkingTree>(tree: &T) {
    assert_eq!(tree.files().unwrap().nested, ["nested"]);
    assert_eq!(tree.nested_repositories(), Ok(vec!["nested".into()]));
    assert_eq!(
        tree.uncommitted_paths(),
        Ok(vec![UncommittedPath {
            path: b"nested".to_vec(),
            content: PathContent::Folder,
        }])
    );
}
