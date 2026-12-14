# tool-nav-files

- Lists every file by locale order with its metadata → tests/contracts/format_files_flat.rs::lists_every_file_by_locale_order_with_its_metadata
- Groups by language most files first ties in first seen order → tests/contracts/format_files_grouped.rs::groups_by_language_most_files_first_ties_in_first_seen_order
- Draws directories first then files each by name → tests/contracts/format_files_tree.rs::draws_directories_first_then_files_each_by_name
- Max depth leaves out deeper entries and metadata can be off → tests/contracts/format_files_tree.rs::max_depth_leaves_out_deeper_entries_and_metadata_can_be_off
- Matches as the forks unanchored regex does → tests/contracts/glob_matches.rs::matches_as_the_forks_unanchored_regex_does
- A double star stops at a line break and a single star does not → tests/contracts/glob_matches.rs::a_double_star_stops_at_a_line_break_and_a_single_star_does_not
- A long path against many stars stays fast → tests/contracts/glob_matches.rs::a_long_path_against_many_stars_stays_fast
- Spells a directory as the index does → tests/contracts/normalize_path_filter.rs::spells_a_directory_as_the_index_does
- No arguments is the whole tree with metadata → tests/contracts/read_files_args.rs::no_arguments_is_the_whole_tree_with_metadata
- Reads each argument with the forks coercions → tests/contracts/read_files_args.rs::reads_each_argument_with_the_forks_coercions
- Max depth is read as a number and clamped → tests/contracts/read_files_args.rs::max_depth_is_read_as_a_number_and_clamped
- An empty request reports the index returned by the opener → tests/project_handle.rs::empty_request_reports_the_open_index
