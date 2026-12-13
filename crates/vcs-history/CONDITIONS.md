# vcs-history adapter and client reads

- The real history adapter meets the [interface conditions](../repo-api/CONDITIONS.md): tests/contract.rs::history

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
