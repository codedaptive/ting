# tool-suspects-handler

- Empty project answers no suspects → tests/contracts/handle_suspects.rs::rit_empty_project_answers_no_suspects
- Limit zero is success guidance → tests/contracts/handle_suspects.rs::limit_zero_is_success_guidance
- Empty project JSON lists no suspects → tests/contracts/handle_suspects.rs::rit_empty_project_json_lists_no_suspects
- One fuzzy low confidence edge is one suspect → tests/contracts/handle_suspects.rs::rit_one_fuzzy_low_confidence_edge_is_one_suspect
- Limits and edge caps require safe integers and use javascript whitespace → tests/contracts/limits.rs::limits_and_edge_caps_require_safe_integers_and_use_javascript_whitespace
- Only edge caps accept zero and only target limits accept all → tests/contracts/limits.rs::only_edge_caps_accept_zero_and_only_target_limits_accept_all
- Absent and null arguments use the handler defaults → tests/contracts/parse_suspects_args.rs::absent_and_null_arguments_use_the_handler_defaults
- Explicit valid arguments are preserved → tests/contracts/parse_suspects_args.rs::explicit_valid_arguments_are_preserved
- Non string project path has exact refusal → tests/contracts/parse_suspects_args.rs::non_string_project_path_has_exact_refusal
- Invalid format has exact refusal → tests/contracts/parse_suspects_args.rs::invalid_format_has_exact_refusal
- Invalid arguments are refused in fork order → tests/contracts/parse_suspects_args.rs::invalid_arguments_are_refused_in_fork_order
- Unit b tool name and definition include checkpoint properties → tests/contracts/suspects_tool_call.rs::unit_b_tool_name_and_definition_include_checkpoint_properties
- Tool fresh route session syncs index root → tests/contracts/suspects_tool_call.rs::rit_tool_fresh_route_session_syncs_index_root
- Tool fresh route bare call reports read only → tests/contracts/suspects_tool_call.rs::rit_tool_fresh_route_bare_call_reports_read_only
- Suspects merge base and overlay and hide deleted calls → tests/overlay_suspects.rs::zit_suspects_merge_base_and_overlay_and_hide_deleted_calls
- An empty request reports the index returned by the opener → tests/project_handle.rs::empty_request_reports_the_open_index
