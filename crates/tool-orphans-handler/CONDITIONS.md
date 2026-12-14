# tool-orphans-handler

- A missing base answers the required guidance → tests/cases/handle_orphans.rs::a_missing_base_answers_the_required_guidance
- A non string format answers the format guidance → tests/cases/handle_orphans.rs::a_non_string_format_answers_the_format_guidance
- An unknown base answers guidance not an error → tests/cases/handle_orphans.rs::an_unknown_base_answers_guidance_not_an_error
- A known base answers the report → tests/cases/handle_orphans.rs::a_known_base_answers_the_report
- Orphans definition includes answer checkpoint properties → tests/cases/orphans_tool_call.rs::orphans_definition_includes_answer_checkpoint_properties
- Tool fresh route session syncs index root → tests/cases/orphans_tool_call.rs::rit_tool_fresh_route_session_syncs_index_root
- A trusted root without a sync handle reports a read-only checkpoint → tests/cases/orphans_tool_call.rs::fresh_route_without_sync_reports_read_only
- Absent null and empty base return required guidance before format → tests/cases/read_orphans_args.rs::absent_null_and_empty_base_return_required_guidance_before_format
- Non string base returns guidance before format → tests/cases/read_orphans_args.rs::non_string_base_returns_guidance_before_format
- Null format is absent and project path is not checked here → tests/cases/read_orphans_args.rs::null_format_is_absent_and_project_path_is_not_checked_here
- Any string format is preserved for run orphans to validate → tests/cases/read_orphans_args.rs::any_string_format_is_preserved_for_run_orphans_to_validate
- handle_orphans names the missing base argument without claiming an index read → tests/project_handle.rs::missing_base_has_no_index_footer
- Bare call requires an index before opening the project → tests/cases/orphans_tool_call.rs::bare_call_requires_an_index_before_opening_the_project
