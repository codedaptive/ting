# Worktree paths and Git integration checks


## Worktrees

- working_copy_root inside subfolder → checkout: tests/git/worktrees.rs::working_copy_root_from_a_subfolder
- outside → not a working copy: tests/git/worktrees.rs::working_copy_root_from_a_subfolder
- shared_store from subfolder → main store: tests/git/worktrees.rs::a_checkout_and_its_linked_worktree_share_one_store
- embedded checkout has a distinct store: tests/git/worktrees.rs::a_checkout_and_its_linked_worktree_share_one_store
- linked checkout shares store: tests/git/worktrees.rs::a_checkout_and_its_linked_worktree_share_one_store
- outside → not a working copy: tests/git/worktrees.rs::a_checkout_and_its_linked_worktree_share_one_store
- sibling_working_copies pairs roots with their own heads: tests/git/worktrees.rs::sibling_working_copies_list_each_with_its_revision
- hooks_dir follows common store: tests/git/worktrees.rs::hooks_dir_is_the_shared_hooks_folder_or_core_hooks_path
- subfolder resolves to same hooks: tests/git/worktrees.rs::hooks_dir_is_the_shared_hooks_folder_or_core_hooks_path
- configured hooks override defaults: tests/git/worktrees.rs::hooks_dir_is_the_shared_hooks_folder_or_core_hooks_path

## Listing

- dirty_paths names both ends of a rename: tests/git/listing.rs::dirty_paths_from_a_subfolder_name_both_ends_of_a_rename_and_an_untracked_file
- untracked file is included: tests/git/listing.rs::dirty_paths_from_a_subfolder_name_both_ends_of_a_rename_and_an_untracked_file
- outside file is omitted: tests/git/listing.rs::dirty_paths_from_a_subfolder_name_both_ends_of_a_rename_and_an_untracked_file
- files separates tracked and untracked paths: tests/git/listing.rs::files_lists_tracked_nested_and_untracked_but_not_ignored
- ignored output is excluded: tests/git/listing.rs::files_lists_tracked_nested_and_untracked_but_not_ignored
- nested_repositories lists gitlinks: tests/git/listing.rs::files_lists_tracked_nested_and_untracked_but_not_ignored
- is_ignored accepts relative paths: tests/git/listing.rs::is_ignored_reads_the_working_copys_rules
- absolute path uses same rules: tests/git/listing.rs::is_ignored_reads_the_working_copys_rules
- tracked file → false: tests/git/listing.rs::is_ignored_reads_the_working_copys_rules
- outside → not a working copy: tests/git/listing.rs::is_ignored_reads_the_working_copys_rules
- ignored_folders collapses ignored subtrees: tests/git/listing.rs::ignored_folders_collapse_a_wholly_ignored_folder
- untracked_folders keeps nested clone as one entry: tests/git/listing.rs::untracked_folders_list_an_untracked_clone_as_one_entry

## Excludes

- ignore_rule_files puts repository excludes first: tests/git/excludes.rs::ignore_rule_files_are_info_exclude_then_core_excludes_file_with_a_tilde_expanded
- tilde resolves under home: tests/git/excludes.rs::ignore_rule_files_are_info_exclude_then_core_excludes_file_with_a_tilde_expanded
- absolute override is preserved: tests/git/excludes.rs::ignore_rule_files_are_info_exclude_then_core_excludes_file_with_a_tilde_expanded
- no configured file → repository excludes alone: tests/git/excludes.rs::ignore_rule_files_with_core_excludes_file_unset
- no repository → empty: tests/git/excludes.rs::ignore_rule_files_with_core_excludes_file_unset

## Skip worktree

- sparse checkout omits absent paths: tests/git/skip_worktree.rs::a_sparse_checkout_leaves_out_the_files_outside_its_cone
- present skip-worktree paths stay visible from subfolders: tests/git/skip_worktree.rs::asked_from_a_subfolder_the_on_disk_check_is_relative_to_that_folder
- absent gitlink stays nested: tests/git/skip_worktree.rs::a_skip_worktree_gitlink_with_no_checkout_is_still_nested
- cross-folder rename from destination → new name only: tests/git/skip_worktree.rs::a_staged_rename_across_folders_asked_from_the_new_folder_gives_the_new_path_only

## Uncommitted

- uncommitted_paths handles trailing space in repository name: tests/git/uncommitted.rs::uncommitted_paths_in_a_repository_whose_folder_name_ends_in_a_space_hashes_the_files
- subfolder limits results while retaining root-relative names: tests/git/uncommitted.rs::uncommitted_paths_from_a_subfolder_lists_only_its_paths_relative_to_the_top
- clean tree → empty: tests/git/uncommitted.rs::uncommitted_paths_answers_a_deleted_file_as_missing
- deleted file → missing: tests/git/uncommitted.rs::uncommitted_paths_answers_a_deleted_file_as_missing
- changed nested repository → folder: tests/git/uncommitted.rs::uncommitted_paths_answers_a_changed_nested_repository_as_a_folder
- paths follow checkpoint ordering: tests/git/uncommitted.rs::uncommitted_paths_come_back_in_the_fork_order

## Path bytes

- quoted names and content ids survive: tests/git/path_bytes.rs::uncommitted_paths_preserve_quoted_names_and_ids
- unreadable file → failure: tests/git/path_bytes.rs::uncommitted_paths_preserve_unreadable_file_failure
- outside → not a working copy: tests/git/path_bytes.rs::uncommitted_paths_preserve_not_a_working_copy_error
- indexed non-UTF-8 path stays byte-exact: tests/git/path_bytes.rs::uncommitted_paths_keep_the_bytes_of_a_non_utf8_name_only_in_the_index
- untracked non-UTF-8 path has content id: tests/git/path_bytes.rs::uncommitted_paths_hash_an_untracked_file_whose_name_is_not_utf8



## Resolving paths through Vcs

- root_by_stat outside → none: tests/roots.rs::finds_the_nearest_git_directory_or_file_and_keeps_a_missing_tail
- root_by_stat below a folder marker → its checkout: tests/roots.rs::finds_the_nearest_git_directory_or_file_and_keeps_a_missing_tail
- root_by_stat below pointer files → nearest checkout: tests/roots.rs::finds_the_nearest_git_directory_or_file_and_keeps_a_missing_tail
- canonical_with_missing_tail follows an existing linked prefix before appending missing components: tests/roots.rs::resolves_a_symlink_before_walking_a_missing_tail
- root_by_stat skips non-file markers: tests/roots.rs::a_git_fifo_is_not_a_root
- nearest_existing_directory skips missing components: ../shared-git/tests/roots.rs::a_linked_worktree_has_its_own_root_and_shares_the_repository_store
- working_copy_root returns linked root: ../shared-git/tests/roots.rs::a_linked_worktree_has_its_own_root_and_shares_the_repository_store
- working_copy_root outside → none: ../shared-git/tests/roots.rs::a_linked_worktree_has_its_own_root_and_shares_the_repository_store
- common_dir returns shared store: ../shared-git/tests/roots.rs::a_linked_worktree_has_its_own_root_and_shares_the_repository_store
- is_same_or_below accepts equality: tests/roots.rs::containment_compares_whole_components
- is_same_or_below accepts descendants: tests/roots.rs::containment_compares_whole_components
- is_same_or_below rejects sibling prefixes: tests/roots.rs::containment_compares_whole_components
- nearest_existing_directory on a file → parent directory: tests/roots.rs::files_resolve_to_their_parent_and_unavailable_reads_have_no_root
- working_copy_root on unavailable client → none: tests/roots.rs::files_resolve_to_their_parent_and_unavailable_reads_have_no_root
- common_dir on unavailable client → none: tests/roots.rs::files_resolve_to_their_parent_and_unavailable_reads_have_no_root
- is_common_store accepts a verified store: ../repo-state-git/tests/listing.rs::the_common_directory_must_be_its_own_store
- is_common_store rejects a descendant: ../repo-state-git/tests/listing.rs::the_common_directory_must_be_its_own_store
- is_common_store rejects a failed read: ../repo-state-git/tests/listing.rs::missing_and_empty_listings_are_distinct
