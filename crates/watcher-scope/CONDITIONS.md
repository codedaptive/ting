# Conditions

- nested ignore file → count only inside scope: tests/event_filter_classify.rs::a_nested_gitignore_counts_only_inside_the_scope
- root scope files → take precedence over excludes: tests/event_filter_classify.rs::scope_files_win_over_an_exclude_that_covers_them
- source classification → apply extension overrides: tests/event_filter_classify.rs::source_detection_honours_project_overrides_and_skips_ignored_and_index_paths
- ignored and index paths → skip: tests/event_filter_classify.rs::source_detection_honours_project_overrides_and_skips_ignored_and_index_paths
- folder rule → match trailing slash: tests/event_filter_ignores_dir.rs::folder_rules_match_the_folder_form_and_the_root_is_never_ignored
- project root → always include: tests/event_filter_ignores_dir.rs::folder_rules_match_the_folder_form_and_the_root_is_never_ignored
- index folder → recognize at any depth: tests/is_in_data_folder.rs::data_folder_component_at_any_depth
- scope file → recognize by name: tests/is_scope_file.rs::scope_files_by_name
- missing explicit settings → reload root on each operation: tests/project_scan_config.rs::absent_settings_load_the_given_root_again_for_each_operation
- named folder → override only the index folder: tests/project_scan_config_in.rs::names_the_folder_and_keeps_the_roots_settings
- path under root → slash-separated relative path: tests/relative_path.rs::slash_separated_below_the_root_and_empty_otherwise
- outside root → empty path: tests/relative_path.rs::slash_separated_below_the_root_and_empty_otherwise
- walk → visit every included folder and skip ignored ones: tests/walk_watch_tree.rs::every_folder_in_scope_and_never_an_ignored_one
- folder links → visit each real folder once: tests/walk_watch_tree.rs::follows_folder_links_once_per_real_folder
- explicit settings → replace project values and return an owned snapshot: tests/project_scan_config.rs::an_explicit_snapshot_replaces_every_project_setting_even_when_empty
- explicit empty settings → suppress project values: tests/project_scan_config.rs::an_explicit_snapshot_replaces_every_project_setting_even_when_empty
- settings changed between events → retain current scope until rebuild: tests/event_filter_classify.rs::rebuild_reads_the_latest_settings
- rebuild → apply changed exclusions: tests/event_filter_classify.rs::rebuild_reads_the_latest_settings
