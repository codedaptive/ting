# DiskSource

The shared trait conditions live in ../source-api/CONDITIONS.md.

- DiskSource uses real file metadata and bounded reads → tests/contract.rs::reads
- DiskSource uses the project's settings files → tests/contract.rs::settings
- DiskSource checks theme markers on disk → tests/contract.rs::languages
- DiskSource walks a real project tree → tests/contract.rs::discovery
- DiskSource reports membership in the project on disk → tests/contract.rs::scope
- DiskSource reads project and repository ignore rules → tests/contract.rs::ignores
- DiskSource discovers real nested repositories → tests/contract.rs::repositories
- DiskSource updates the settings file and invalidates cached reads → tests/contract.rs::edit_settings
- disk suggestions stop at 100 repositories → tests/contract.rs::suggestion_limit

## Language

- detect_language prioritizes full names over case-insensitive suffixes → tests/detection.rs::full_names_take_precedence_over_case_insensitive_extensions
- detect_language distinguishes headers, Flow and include files by content → tests/detection.rs::file_contents_disambiguate_headers_flow_and_include_files
- detect_language honors overrides including explicit include mappings → tests/detection.rs::lets_an_override_win_and_never_second_guesses_an_inc_mapping
- detect_language selects Liquid only for a marked template with a root → tests/detection.rs::reads_a_theme_json_template_as_liquid_only_inside_a_theme
- is_source_file accepts ordinary names without a root → tests/detection.rs::discovery_checks_markers_and_overrides
- is_source_file requires markers for theme templates → tests/detection.rs::discovery_checks_markers_and_overrides
- is_source_file accepts extra suffixes only with an override → tests/detection.rs::discovery_checks_markers_and_overrides

## Paths

- root_relative_path resolves relative and absolute paths under the root → tests/paths.rs::reads_each_path_form_from_the_root
- root_relative_path returns an empty name for the root → tests/paths.rs::reads_each_path_form_from_the_root
- root_relative_path rejects attempts to leave the root → tests/paths.rs::reads_each_path_form_from_the_root
- env_index_folder passes the current environment value to the folder policy → tests/paths.rs::environment_folder

## Validation

- parse_config defaults for unreadable and missing files → tests/settings.rs::missing_malformed_and_non_object_settings_use_defaults
- parse_config defaults for malformed or non-object JSON → tests/settings.rs::missing_malformed_and_non_object_settings_use_defaults
- parse_config normalizes keys and keeps the last valid language → tests/settings.rs::overrides_use_normalized_keys_and_keep_the_last_valid_language
- parse_config trims valid patterns in order and drops invalid entries → tests/settings.rs::pattern_lists_trim_strings_and_drop_invalid_entries_in_order

## Config

- add_include_ignored_patterns keeps other fields and existing duplicate strings → tests/project.rs::opt_in_preserves_other_fields_and_only_appends_new_patterns
- add_include_ignored_patterns drops nonstrings and appends new strings exactly once → tests/project.rs::opt_in_preserves_other_fields_and_only_appends_new_patterns
- add_include_ignored_patterns returns InvalidData without writing malformed settings → tests/project.rs::invalid_json_is_left_intact
- load_scan_config returns all scan fields from one snapshot → tests/project.rs::an_opt_in_refreshes_a_cached_scan_even_at_the_same_mtime
- add_include_ignored_patterns invalidates cached settings even at the same file time → tests/project.rs::an_opt_in_refreshes_a_cached_scan_even_at_the_same_mtime
- add_include_ignored_patterns serializes concurrent updates → tests/project.rs::concurrent_writers_merge_without_losing_each_others_patterns
- clear_project_config_cache refreshes a file with an unchanged time → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_scan_config defaults on missing, malformed or deleted files → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_extension_overrides normalizes valid keys → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_extension_overrides defaults for missing or invalid mappings → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_include_patterns trims valid entries → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_include_patterns drops invalid and missing entries → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_exclude_patterns returns configured paths → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_exclude_patterns defaults for missing or invalid settings → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_include_ignored_patterns returns configured repositories → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_include_ignored_patterns defaults for missing or invalid settings → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_deprioritize_patterns returns ranking patterns → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- load_deprioritize_patterns defaults for missing or invalid settings → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request
- add_include_ignored_patterns propagates a missing parent error → tests/project.rs::loaders_share_a_snapshot_and_clear_on_request

## Discovery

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

## Walk

- scan_directory_with_options scopes nested rules to their own subtrees → tests/nested.rs::applies_each_folders_gitignore_to_its_own_subtree
- scan_directory_with_options excludes metadata, default output and unsupported names → tests/nested.rs::applies_each_folders_gitignore_to_its_own_subtree
- scan_directory_with_options returns no paths for an empty tree → tests/nested.rs::forced_paths_and_pruned_siblings
- scan_directory_with_options respects explicit excludes, defaults and source classification → tests/nested.rs::forced_paths_and_pruned_siblings
- scan_directory_with_options leaves counters unchanged with no pruned paths → tests/nested.rs::forced_paths_and_pruned_siblings
- scan_directory_with_options counts unheld siblings of retained paths → tests/nested.rs::forced_paths_and_pruned_siblings
- scan_directory_with_options restores forced files without emitting progress → tests/nested.rs::forced_paths_and_pruned_siblings
- scan_directory_with_options adds ignored counts to the supplied statistics → tests/nested.rs::forced_paths_and_pruned_siblings

## Additional project trees

- DiskSource walks subtrees with nested and invalid rule files → tests/contract.rs::rules
- DiskSource reads tracked paths, repository excludes and opted-in child contents → tests/contract.rs::git_tree
- DiskSource follows regular file links and omits broken links on Unix → tests/contract.rs::links
