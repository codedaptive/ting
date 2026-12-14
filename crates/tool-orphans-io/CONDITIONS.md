# tool-orphans-io

- Pre image reads rename from old path at merge base → tests/cases/orphans_io_over_orphans_io.rs::pre_image_reads_rename_from_old_path_at_merge_base
- Pre image reads non rename from current path at merge base → tests/cases/orphans_io_over_orphans_io.rs::pre_image_reads_non_rename_from_current_path_at_merge_base
- Pre image missing or error is none → tests/cases/orphans_io_over_orphans_io.rs::pre_image_missing_or_error_is_none
- Search forwards pattern and limit and returns success → tests/cases/orphans_io_over_orphans_io.rs::search_forwards_pattern_and_limit_and_returns_success
- Search forwards pattern and limit and returns error → tests/cases/orphans_io_over_orphans_io.rs::search_forwards_pattern_and_limit_and_returns_error
- Source reads a file inside the root → tests/cases/orphans_io_over_orphans_io.rs::source_reads_a_file_inside_the_root
- Source refuses a symlink leading outside the root → tests/cases/orphans_io_over_orphans_io.rs::source_refuses_a_symlink_leading_outside_the_root
- Source of a missing file is none → tests/cases/orphans_io_over_orphans_io.rs::source_of_a_missing_file_is_none
- Source reads invalid UTF8 lossily → tests/cases/orphans_io_over_orphans_io.rs::source_reads_invalid_utf8_lossily
- Project io reads no pre image no missing file and forwards search → tests/cases/project_io.rs::project_io_reads_no_pre_image_no_missing_file_and_forwards_search
- Hits over the indexed files with the unread count → tests/cases/search_project.rs::zit_hits_over_the_indexed_files_with_the_unread_count
- Hits past the cap mark the search truncated → tests/cases/search_project.rs::zit_hits_past_the_cap_mark_the_search_truncated
- A pattern that cannot compile is greps message → tests/cases/search_project.rs::a_pattern_that_cannot_compile_is_greps_message
- Empty index has no mentions → tests/project_handle.rs::empty_index_has_no_mentions
- An exact hit cap is complete and an exceeded cap marks truncation → tests/contracts.rs::both_project_adapters_meet_the_file_contract
- Working text comes from the supplied sources after containment succeeds → tests/cases/orphans_io_over_orphans_io.rs::source_reads_a_file_inside_the_root
- A file one byte above the indexing limit comes entirely from project sources → tests/cases/orphans_io_over_orphans_io.rs::oversized_source_comes_from_the_supplied_tree
