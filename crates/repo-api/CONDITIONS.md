# Repository contracts

Each check runs in the real adapter and in repo-fake. The runner names are in
[repo-contract](../repo-contract/CONDITIONS.md). Paths and revisions are inputs, never read here.

## RepositoryPaths

- working_copy_root on an existing file → main checkout: repo_contract::paths
- working_copy_root below a missing linked path → linked checkout: repo_contract::paths
- working_copy_root outside → none: repo_contract::paths
- common_dir in the main checkout → canonical store: repo_contract::paths
- common_dir in a linked tree → same store: repo_contract::paths
- common_dir outside → none: repo_contract::paths
- root_by_stat on a file → nearest marker: repo_contract::paths
- root_by_stat on a missing linked path → linked root: repo_contract::paths
- root_by_stat outside → none: repo_contract::paths
- worktree_link without a marker → absent: repo_contract::paths
- worktree_link on a directory → folder: repo_contract::paths
- worktree_link on a pointer → admin directory and common store: repo_contract::paths
- worktree_link on malformed text → unknown: repo_contract::paths
- head_watch_paths in a checkout → HEAD or reference table: repo_contract::paths
- head_watch_paths without a checkout → read error: repo_contract::paths

## CommitDistance and Worktrees

- distance to a child → one: repo_contract::distance
- distance in reverse → same count: repo_contract::distance
- distance to self → zero: repo_contract::distance
- distance with invalid id → none: repo_contract::distance
- worktrees under a missing descendant → ordered roots with their own heads: repo_contract::worktrees
- worktrees outside → none: repo_contract::worktrees
- roots_of_store on a verified store → both roots: repo_contract::worktrees
- roots_of_store in a subdirectory → none: repo_contract::worktrees

## RepositoryLayout

- nested inside an embedded clone → nested with relative prefix: repo_contract::layout
- nested at the same root → not nested: repo_contract::layout
- nested outside any checkout → unknown: repo_contract::layout
- mismatch for linked checkout → both roots: repo_contract::layout
- mismatch for embedded repository → none: repo_contract::layout
- mismatch at own index → none: repo_contract::layout
- locate through a link → verified store overrides record: repo_contract::layout
- locate plain checkout with valid record → recorded store: repo_contract::layout
- locate without record or link → none: repo_contract::layout
- locate with unverified record → none: repo_contract::layout
- membership with matching identity → listed: repo_contract::layout
- membership in empty list → not listed: repo_contract::layout
- membership with relative entry → unchecked: repo_contract::layout

## History

- revision after commit → new id: repo_contract::history
- resolve_revision on HEAD → new id: repo_contract::history
- resolve_revision on unknown name → none: repo_contract::history
- resolve_revision on option → none: repo_contract::history
- revision outside → not a working copy: repo_contract::outside_history
- resolve_revision outside → not a working copy: repo_contract::outside_history
- common_ancestor of parent and HEAD → parent: repo_contract::history
- common_ancestor of option → none: repo_contract::history
- common_ancestor of missing name → failure: repo_contract::history
- changed_between with invalid starting id → failure: repo_contract::history
- changed_between with invalid ending id → failure: repo_contract::history
- file_at_revision with invalid id → failure: repo_contract::history
- file_at_revision with option-like path → none: repo_contract::history
- changed_between adjacent commits → added path: repo_contract::history
- changed_between identical commits → empty: repo_contract::history
- changes for first commit without a parent → none: repo_contract::initial_history
- changes since parent → tracked paths and patch: repo_contract::history
- changes in last revision → committed paths and patch: repo_contract::history
- changes since clean HEAD → empty paths and empty patch: repo_contract::history
- changes with invalid id → failure: repo_contract::history
- file_at_revision before addition → none: repo_contract::history
- file_at_revision after addition → exact text: repo_contract::history
- files_at_revision on commit → all root-relative files: repo_contract::history
- files_at_revision on symbolic name → failure: repo_contract::history

## WorkingTree

- own_repository at main root → embedded: repo_contract::clean_tree
- hooks_dir with default configuration → shared hooks: repo_contract::clean_tree
- dirty_paths in clean tree → empty: repo_contract::clean_tree
- tracked_changes in clean tree → false: repo_contract::clean_tree
- uncommitted_paths in clean tree → empty: repo_contract::clean_tree
- files in clean tree → tracked paths only: repo_contract::clean_tree
- tracks_path for indexed file → true: repo_contract::clean_tree
- tracks_path for missing file → false: repo_contract::clean_tree
- is_sparse in full checkout → false: repo_contract::clean_tree
- left_out_paths in full checkout → empty: repo_contract::clean_tree
- is_ignored for tracked README → false: repo_contract::clean_tree
- ignored_folders without matches → empty: repo_contract::clean_tree
- untracked_folders without additions → empty: repo_contract::clean_tree
- nested_repositories without gitlinks → empty: repo_contract::clean_tree
- ignore_rule_files → repository then configured excludes: repo_contract::clean_tree
- ignore_rule_files_by_role → paths with ordered roles: repo_contract::clean_tree
- dirty_paths → deleted and new paths only: repo_contract::dirty_tree
- tracked_changes after deletion → true: repo_contract::dirty_tree
- files → untracked file without ignored output: repo_contract::dirty_tree
- uncommitted_paths for deleted file → missing: repo_contract::dirty_tree
- uncommitted_paths for new file → raw name and content id: repo_contract::dirty_tree
- untracked_folders with a new file → its name: repo_contract::dirty_tree
- is_ignored below excluded folder → true: repo_contract::dirty_tree
- ignored_folders → collapsed directory: repo_contract::dirty_tree
- is_sparse with omitted file → true: repo_contract::sparse_tree
- left_out_paths → omitted path: repo_contract::sparse_tree
- tracks_path for omitted entry → true: repo_contract::sparse_tree
- own_repository without marker → none: repo_contract::outside_tree
- is_ignored outside → not a working copy: repo_contract::outside_tree
- uncommitted_paths outside → not a working copy: repo_contract::outside_tree

## IndexChanges

- count after add, edit and deletion → one of each: repo_contract::index_changes
- count with zero budget → still complete: repo_contract::index_changes
- measure within deadline → same counts: repo_contract::index_changes
- measure with zero budget → unknown: repo_contract::index_changes

## WorkingTree in other checkouts

- own_repository in a linked checkout → other working copy: repo_contract::linked_tree
- hooks_dir in a linked checkout → shared hook directory: repo_contract::linked_tree
- ignore_rule_files_by_role in a linked checkout → local before repository excludes: repo_contract::linked_tree
- files with an embedded gitlink → nested path: repo_contract::nested_tree
- nested_repositories with gitlink → indexed root: repo_contract::nested_tree
- uncommitted_paths after nested HEAD moves → directory content: repo_contract::nested_tree
