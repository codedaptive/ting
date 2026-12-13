# Source walk

- scan_directory_walk scopes nested rules to their own subtrees → tests/nested.rs::applies_each_folders_gitignore_to_its_own_subtree
- scan_directory_walk excludes metadata, default output and unsupported names → tests/nested.rs::applies_each_folders_gitignore_to_its_own_subtree
- collect_included_files returns no paths without includes → tests/nested.rs::forced_paths_and_pruned_siblings
- collect_included_files respects explicit excludes, defaults and source classification → tests/nested.rs::forced_paths_and_pruned_siblings
- count_unheld_ignored leaves counters unchanged with no pruned paths → tests/nested.rs::forced_paths_and_pruned_siblings
- count_unheld_ignored counts unheld siblings of retained paths → tests/nested.rs::forced_paths_and_pruned_siblings
- scan_directory_walk restores forced files without emitting progress → tests/nested.rs::forced_paths_and_pruned_siblings
- scan_directory_walk adds ignored counts to the supplied statistics → tests/nested.rs::forced_paths_and_pruned_siblings
