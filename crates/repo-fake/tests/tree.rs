use repo_api::*;
use repo_fake::FakeWorkingTree;
use std::path::Path;

#[test]
fn working_tree() {
    let root = Path::new("checkout");
    let exclude = root.join(".git/info/exclude");
    let rules = root.join(".git/test-repo-excludes");
    let mut tree = FakeWorkingTree {
        own_repository: Some(Ok(OwnRepository::Embedded)),
        hooks_dir: Some(Ok(root.join(".git/hooks"))),
        dirty_paths: Some(Ok(vec![])),
        tracked_changes: Some(Ok(false)),
        uncommitted_paths: Some(Ok(vec![])),
        files: Some(Ok(WorkingCopyFiles {
            tracked: vec!["README.md".into(), "src/deep/sub/leaf.ts".into()],
            ..Default::default()
        })),
        is_sparse: Some(Ok(false)),
        left_out_paths: Some(Ok(vec![])),
        ignored_folders: Some(Ok(vec![])),
        untracked_folders: Some(Ok(vec![])),
        nested_repositories: Some(Ok(vec![])),
        ignore_rule_files: Some(Ok(vec![exclude.clone(), rules.clone()])),
        ignore_rule_files_by_role: Some(Ok(vec![
            IgnoreRuleFile {
                path: exclude,
                role: IgnoreRole::RepositoryExclude,
            },
            IgnoreRuleFile {
                path: rules,
                role: IgnoreRole::ExcludesFile,
            },
        ])),
        ..Default::default()
    };
    tree.tracked.insert("README.md".into(), Ok(true));
    tree.tracked.insert("missing".into(), Ok(false));
    tree.ignored.insert("README.md".into(), Ok(false));
    repo_contract::clean_tree(&tree, root);
    tree.dirty_paths = Some(Ok(vec!["README.md".into(), "new.ts".into()]));
    tree.tracked_changes = Some(Ok(true));
    tree.untracked_folders = Some(Ok(vec!["new.ts".into()]));
    tree.files = Some(Ok(WorkingCopyFiles {
        untracked: vec!["new.ts".into()],
        ..Default::default()
    }));
    tree.ignored.insert("build/a".into(), Ok(true));
    tree.ignored_folders = Some(Ok(vec!["build/".into()]));
    tree.uncommitted_paths = Some(Ok(vec![
        UncommittedPath {
            path: b"README.md".to_vec(),
            content: PathContent::Missing,
        },
        UncommittedPath {
            path: b"new.ts".to_vec(),
            content: PathContent::Id("hash".into()),
        },
    ]));
    repo_contract::dirty_tree(&tree);
    tree.is_sparse = Some(Ok(true));
    tree.left_out_paths = Some(Ok(vec!["src/deep/sub/leaf.ts".into()]));
    tree.tracked.insert("src/deep/sub/leaf.ts".into(), Ok(true));
    repo_contract::sparse_tree(&tree);
    let mut outside = FakeWorkingTree {
        own_repository: Some(Ok(OwnRepository::None)),
        uncommitted_paths: Some(Err(RepoError::NotAWorkingCopy)),
        ..Default::default()
    };
    outside.ignored.insert("file".into(), Err(RepoError::NotAWorkingCopy));
    repo_contract::outside_tree(&outside);
}

#[test]
fn other_checkouts() {
    let main = Path::new("main");
    let linked = FakeWorkingTree {
        own_repository: Some(Ok(OwnRepository::OtherWorkingCopy)),
        hooks_dir: Some(Ok(main.join(".git/hooks"))),
        ignore_rule_files_by_role: Some(Ok(vec![
            IgnoreRuleFile {
                path: main.join(".git/worktrees/linked/info/exclude"),
                role: IgnoreRole::WorkingCopyExclude,
            },
            IgnoreRuleFile {
                path: main.join(".git/info/exclude"),
                role: IgnoreRole::RepositoryExclude,
            },
        ])),
        ..Default::default()
    };
    repo_contract::linked_tree(&linked, main);
    let tree = FakeWorkingTree {
        files: Some(Ok(WorkingCopyFiles {
            nested: vec!["nested".into()],
            ..Default::default()
        })),
        nested_repositories: Some(Ok(vec!["nested".into()])),
        uncommitted_paths: Some(Ok(vec![UncommittedPath {
            path: b"nested".to_vec(),
            content: PathContent::Folder,
        }])),
        ..Default::default()
    };
    repo_contract::nested_tree(&tree);
}
