# Conditions

- walk_to_go_module returns the nearest declaration and each directory read in order: tests/walk.rs::zut_walk_to_go_module_stops_at_nearest_module
- walk_to_go_module skips a file without a directive and includes the root: tests/walk.rs::zut_walk_to_go_module_skips_go_mod_without_directive
- walk_to_go_module ends after an unreadable root without visiting its parent: tests/walk.rs::zut_walk_to_go_module_ends_at_root_without_module
- walk_to_go_module stops before reading a known parent: tests/walk.rs::zut_walk_to_go_module_stops_unread_at_known_folder
- walk_to_go_module reads nothing at a known start: tests/walk.rs::zut_walk_to_go_module_known_start_reads_nothing
- go_mod_module_path ignores comments and accepts bare or quoted names: tests/walk.rs::module_directive_needs_a_nonempty_path
- go_mod_module_path rejects empty, missing or multiple path tokens: tests/walk.rs::module_directive_needs_a_nonempty_path
