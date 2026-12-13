# Repository contracts

The interface is ccvcslib v1.0.2, which is read-only. These checks cover the capabilities Ting uses.
Each line naming both runners calls the same assertions on GitVcs and on vcs_fake::Repository.
The other tests exercise Git discovery without an executable and controlled cancellation.


## Checkout paths

- working_copy_root on an existing file → main checkout: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- working_copy_root below a missing linked path → linked checkout: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- working_copy_root outside → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- common_dir in the main checkout → canonical store: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- common_dir in a linked tree → same store: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- common_dir outside → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- root_by_stat on a file → nearest marker: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- root_by_stat on a missing linked path → linked root: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- root_by_stat outside → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- worktree_link without a marker → absent: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- worktree_link on a directory → folder: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- worktree_link on a pointer → admin directory and common store: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- worktree_link on malformed text → unknown: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- head_watch_paths in a checkout → HEAD or reference table: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- head_watch_paths without a checkout → read error: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory

## Distances and worktrees

- revision_distance to a child → one: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- revision_distance in reverse → same count: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- revision_distance to self → zero: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- revision_distance with symbolic id → failure: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- list_git_worktrees under a missing descendant → ordered roots with their own heads: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- list_git_worktrees outside → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- list_worktrees_of_common_dir on a verified store → both roots: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- list_worktrees_of_common_dir in a subdirectory → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory

## Index boundaries

- nested inside an embedded clone → nested with relative prefix: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested at the same root → not nested: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested outside any checkout → unknown: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- mismatch for linked checkout → both roots: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- mismatch for embedded repository → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- mismatch at own index → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- locate through a link → verified store overrides record: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- locate plain checkout with valid record → recorded store: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- locate without record or link → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- locate with unverified record → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- membership with matching identity → listed: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- membership in empty list → not listed: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- membership with relative entry → unchecked: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory

## History

- revision after commit → new id: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- resolve_revision on HEAD → new id: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- resolve_revision on unknown name → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- resolve_revision on option → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- revision outside → not a working copy: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- resolve_revision outside → not a working copy: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- common_ancestor of parent and HEAD → parent: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- common_ancestor of option → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- common_ancestor of missing name → failure: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changed_between with invalid starting id → failure: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changed_between with invalid ending id → failure: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- file_at_revision with invalid id → failure: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- file_at_revision with option-like path → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changed_between adjacent commits → added path: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changed_between identical commits → empty: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changes for first commit without a parent → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changes since parent → tracked paths and patch: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changes in last revision → committed paths and patch: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changes since clean HEAD → empty paths and empty patch: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- changes with invalid id → failure: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- file_at_revision before addition → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- file_at_revision after addition → exact text: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- files_at_revision on commit → all root-relative files: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- files_at_revision on symbolic name → failure: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory

## Working tree

- own_repository at main root → embedded: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- hooks_folder with default configuration → shared hooks: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- dirty_paths in clean tree → empty: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- tracked_changes in clean tree → false: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- uncommitted_paths in clean tree → empty: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- files in clean tree → tracked paths only: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- tracks_path for indexed file → true: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- tracks_path for missing file → false: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- is_sparse in full checkout → false: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- tracked_entries filtered by LeftOut in full checkout → empty: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- is_ignored for tracked README → false: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- ignored_folders without matches → empty: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- untracked_folders without additions → empty: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested_repositories without gitlinks → empty: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- ignore_rule_files → repository then configured excludes: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- ignore_rule_files_by_role → paths with ordered roles: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- dirty_paths → deleted and new paths only: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- tracked_changes after deletion → true: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- files → untracked file without ignored output: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- uncommitted_paths for deleted file → missing: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- uncommitted_paths for new file → raw name and content id: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- untracked_folders with a new file → its name: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- is_ignored below excluded folder → true: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- ignored_folders → collapsed directory: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- is_sparse with omitted file → true: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- tracked_entries filtered by LeftOut → omitted path: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- tracks_path for omitted entry → true: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- own_repository without marker → none: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- is_ignored outside → not a working copy: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- uncommitted_paths outside → not a working copy: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory

## Working tree in other checkouts

- own_repository in a linked checkout → other working copy: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- hooks_folder in a linked checkout → shared hook directory: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- ignore_rule_files_by_role in a linked checkout → local before repository excludes: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- files with an embedded gitlink → nested path: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested_repositories with gitlink → indexed root: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- uncommitted_paths after nested HEAD moves → directory content: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory

## Mutations and boundaries

- stage_all makes a new file visible as a tracked change: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- an untracked addition alone does not count as a tracked change: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- commit_index advances only the linked head: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- record_nested_repository pins the child revision: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- sibling_working_copies keeps the full linked branch name: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- a plain parent index does not own a checkout below it: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- index-side failure preserves the inferred checkout: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested_repository_below retains a confirmed checkout: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested_repository_below retains an assumed checkout: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested_repository_below rejects the checkout itself: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- nested_repository_below rejects unknown paths without a candidate: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- unavailable client → Unavailable on revision: tests/contract/errors.rs::unavailable
- unavailable client → unknown boundary with no assumption: tests/contract/errors.rs::unavailable
- expired deadline → Stopped with DeadlinePassed: tests/contract/errors.rs::stopped
- cancelled handle → Stopped with Cancelled: tests/contract/errors.rs::stopped
- stopped read reports no locks: tests/contract/errors.rs::stopped
- stopped checkout lookup produces no candidate: tests/contract/errors.rs::stopped
- linked checkout inside its parent shares its store → not nested: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
- commit_index returns a full hexadecimal object id: tests/contract/main.rs::real_git, tests/contract/main.rs::in_memory
