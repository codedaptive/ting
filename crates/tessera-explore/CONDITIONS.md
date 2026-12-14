# Explore through the program registry

- Tool fresh route session syncs index root → tests/routing.rs::tool_fresh_route_session_syncs_index_root
- Tool fresh route bare call reports read only → tests/routing.rs::tool_fresh_route_bare_call_reports_read_only
- Index root explore answers from the worktrees own index in every form → tests/cases/explore_tool_call_roots.rs::tools_index_root_explore_answers_from_the_worktrees_own_index_in_every_form
- Index root explore refuses an ancestor above a nested repository only for a trusted builder → tests/cases/explore_tool_call_roots.rs::tools_index_root_explore_refuses_an_ancestor_above_a_nested_repository_only_for_a_trusted_builder
- Index root explore wire keys named like the trusted flag choose nothing → tests/cases/explore_tool_call_roots.rs::tools_index_root_explore_wire_keys_named_like_the_trusted_flag_choose_nothing
- Symlink loops are not reported as missing files → tests/failures.rs::symlink_loops_are_not_reported_as_missing_files
- Malformed live rows are errors even when the query would miss → tests/failures.rs::malformed_live_rows_are_errors_even_when_the_query_would_miss
- An unreadable sidecar is an error not a successful context fallback → tests/failures.rs::an_unreadable_sidecar_is_an_error_not_a_successful_context_fallback
- A discarded reader is an error not a successful context fallback → tests/failures.rs::a_discarded_reader_is_an_error_not_a_successful_context_fallback
- A sidecar read failure is an error even if like can find the symbol → tests/failures.rs::a_sidecar_read_failure_is_an_error_even_if_like_can_find_the_symbol
- A failed dominant file read does not return unranked matches → tests/failures.rs::a_failed_dominant_file_read_does_not_return_unranked_matches
- Dominant file read errors reach the caller → tests/failures.rs::dominant_file_read_errors_reach_the_caller
