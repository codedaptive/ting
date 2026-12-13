# Default Git client

- default_vcs runs the [repository contract](../vcs-contract/CONDITIONS.md): tests/git/contract.rs::real_git
- missing Git executable → unavailable: tests/git/errors.rs::unavailable
- deadline expires before Git starts → stopped with no locks: tests/git/errors.rs::stopped
- cancelled call → stopped with no locks: tests/git/errors.rs::stopped

## History

- revision at checkout root → HEAD: tests/git/history.rs::revision_is_the_checked_out_commit_and_none_outside_a_working_copy
- revision in subfolder → HEAD: tests/git/history.rs::revision_is_the_checked_out_commit_and_none_outside_a_working_copy
- revision outside → not a working copy: tests/git/history.rs::revision_is_the_checked_out_commit_and_none_outside_a_working_copy
- changed_between keeps root-relative additions: tests/git/history.rs::changed_between_names_an_add_a_change_and_a_delete
- edits keep changed status: tests/git/history.rs::changed_between_names_an_add_a_change_and_a_delete
- removals keep deleted status: tests/git/history.rs::changed_between_names_an_add_a_change_and_a_delete
- revision_distance counts both sides of a fork: tests/git/history.rs::revision_distance_counts_both_sides_of_a_fork
- linear history counts intervening commits: tests/git/history.rs::revision_distance_counts_both_sides_of_a_fork
- identical commits → zero: tests/git/history.rs::revision_distance_counts_both_sides_of_a_fork

## Changes

- changes rejects a symbolic revision id: tests/git/changes.rs::changes_since_refuses_anything_but_a_revision_id
- option-like revision id → error: tests/git/changes.rs::changes_since_refuses_anything_but_a_revision_id
- clean basis → empty patch: tests/git/changes.rs::changes_since_a_revision_reach_the_working_tree_but_not_untracked_files
- tracked edits include staged and unstaged changes: tests/git/changes.rs::changes_since_a_revision_reach_the_working_tree_but_not_untracked_files
- untracked files are excluded: tests/git/changes.rs::changes_since_a_revision_reach_the_working_tree_but_not_untracked_files
- rename includes original path: tests/git/changes.rs::changes_report_a_move_as_renamed_from_the_old_path
- patch contains no context lines: tests/git/changes.rs::changes_patch_has_no_context_lines
- subfolder diff excludes outside paths: tests/git/changes.rs::changes_asked_from_a_subfolder_are_relative_to_it_and_stay_inside_it
- subfolder paths are relative: tests/git/changes.rs::changes_asked_from_a_subfolder_are_relative_to_it_and_stay_inside_it
- unreadable blob → paths without patch: tests/git/changes.rs::changes_keep_the_paths_with_no_patch_when_only_the_patch_pass_fails
- first revision → no previous diff: tests/git/changes.rs::changes_in_the_last_revision_are_its_own_and_none_without_a_parent
- last revision excludes later edits: tests/git/changes.rs::changes_in_the_last_revision_are_its_own_and_none_without_a_parent

## Revisions

- resolve_revision accepts branches: tests/git/revisions.rs::resolve_revision_names_the_commit_of_a_branch_tag_head_or_id
- annotated tag → commit: tests/git/revisions.rs::resolve_revision_names_the_commit_of_a_branch_tag_head_or_id
- HEAD → commit: tests/git/revisions.rs::resolve_revision_names_the_commit_of_a_branch_tag_head_or_id
- object id → commit: tests/git/revisions.rs::resolve_revision_names_the_commit_of_a_branch_tag_head_or_id
- unknown name → none: tests/git/revisions.rs::resolve_revision_is_none_for_an_unknown_or_option_like_name
- option-like name → none without side effects: tests/git/revisions.rs::resolve_revision_is_none_for_an_unknown_or_option_like_name
- outside → not a working copy: tests/git/revisions.rs::resolve_revision_is_none_for_an_unknown_or_option_like_name
- common_ancestor returns branch point: tests/git/revisions.rs::common_ancestor_is_where_a_branch_was_cut
- option-like name → none: tests/git/revisions.rs::common_ancestor_is_where_a_branch_was_cut
- unknown branch → error: tests/git/revisions.rs::common_ancestor_is_where_a_branch_was_cut
- unrelated histories → none: tests/git/revisions.rs::common_ancestor_is_none_without_shared_history
- tracked_changes ignores untracked files: tests/git/revisions.rs::tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only
- staged edit → true: tests/git/revisions.rs::tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only
- unstaged edit → true: tests/git/revisions.rs::tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only
- outside edit → false: tests/git/revisions.rs::tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only
- clean after commit → false: tests/git/revisions.rs::tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only

## File at revision

- missing path → no text: tests/git/file_at_revision.rs::missing_and_untracked_paths_have_no_revision_text
- untracked path → no text: tests/git/file_at_revision.rs::missing_and_untracked_paths_have_no_revision_text
- subfolder path is relative to caller: tests/git/file_at_revision.rs::from_a_subfolder_the_path_is_relative_to_it
- repeated prefix → none: tests/git/file_at_revision.rs::a_path_under_the_asking_folders_prefix_twice_is_none
- invalid UTF-8 → replacement character: tests/git/file_at_revision.rs::non_utf8_bytes_come_back_as_the_replacement_character
- file_at_revision returns earlier text: tests/git/file_at_revision.rs::an_old_revision_keeps_its_old_text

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
- own_repository skips a FIFO named .git: tests/git/worktrees.rs::a_git_fifo_is_not_a_marker
