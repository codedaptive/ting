# Source discovery

- would_index accepts listed relative and absolute paths → tests/would_index.rs::walk_root_reports_each_path_and_matches_its_scan
- would_index distinguishes missing files, directories and escapes → tests/would_index.rs::walk_root_reports_each_path_and_matches_its_scan
- would_index distinguishes ignored, excluded and unsupported paths → tests/would_index.rs::walk_root_reports_each_path_and_matches_its_scan
- would_index_all preserves order and agrees with single lookups → tests/would_index.rs::walk_root_reports_each_path_and_matches_its_scan
- would_index honors tracked and untracked Git visibility → tests/would_index.rs::git_root_reports_tracked_untracked_and_excluded_paths
- would_index_all applies explicit exclusions to tracked files → tests/would_index.rs::git_root_reports_tracked_untracked_and_excluded_paths
- would_index keeps tracked deletions and checks skip-worktree entries → tests/support/git_paths.rs::git_root_lists_tracked_paths_missing_from_disk
- would_index respects embedded repository rules and opt-in → tests/support/git_paths.rs::embedded_repos_follow_their_own_ignore_and_opt_in
- scan_directory skips configured and built-in folders → tests/index_folder_skip.rs::walks_and_git_both_skip_index_folders_including_tracked_files_and_clones
- scan_directory_with_options also skips tracked index files and clones → tests/index_folder_skip.rs::walks_and_git_both_skip_index_folders_including_tracked_files_and_clones
- scan_directory_with_options counts ignored paths consistently on both backends → tests/ignored_tally.rs::ignored_tally_git_and_walk_count_the_same_tree_and_keep_included_files
- scan_directory_with_options omits paths restored by include from ignored counts → tests/ignored_tally.rs::ignored_tally_git_and_walk_count_the_same_tree_and_keep_included_files
- scan_directory_with_options counts only unheld siblings of opted-in repositories → tests/ignored_tally.rs::ignored_tally_git_include_ignored_counts_only_the_unheld_sibling
- scan_directory_with_options omits broken symlinks and index folders from tallies → tests/ignored_tally.rs::ignored_tally_walk_excludes_index_directories_and_broken_symlinks
- would_index_all accepts an empty list → tests/would_index.rs::empty_batch_and_missing_root
- would_index_all rejects an entire batch outside the root → tests/would_index.rs::empty_batch_and_missing_root
- scan_directory returns no paths for a missing root → tests/would_index.rs::empty_batch_and_missing_root
- build_scope_ignore uses default exclusions without project files or nested repositories → tests/would_index.rs::empty_batch_and_missing_root
