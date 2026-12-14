# tool-support-registry

- Admit call root picks and refuses in fork order → tests/cases/admit_call_root.rs::admit_call_root_picks_and_refuses_in_fork_order
- Call data folder is the clis folder only on a CLI call → tests/cases/call_data_folder.rs::call_data_folder_is_the_clis_folder_only_on_a_cli_call
- ProjectTool advertises the checkpoint arguments alongside the tool schema → tests/cases/project_tool_call.rs::project_tool_definition_includes_answer_checkpoint_properties
- Tool fresh session syncs and ends with fresh checkpoint → tests/cases/project_tool_call.rs::tool_fresh_session_syncs_and_ends_with_fresh_checkpoint
- Tool fresh bare call reports read only → tests/cases/project_tool_call.rs::tool_fresh_bare_call_reports_read_only
- Tool fresh absent in session does not sync or append checkpoint → tests/cases/project_tool_call.rs::tool_fresh_absent_in_session_does_not_sync_or_append_checkpoint
- Absent null and strings within the limit pass → tests/cases/refuse_path_argument.rs::absent_null_and_strings_within_the_limit_pass
- A non string or an overlong one is refused in the forks words → tests/cases/refuse_path_argument.rs::a_non_string_or_an_overlong_one_is_refused_in_the_forks_words
- Existing link to sensitive home names link and target → tests/cases/refuse_sensitive_path.rs::existing_link_to_sensitive_home_names_link_and_target
- Missing path refuses the selected sensitive index root → tests/cases/refuse_sensitive_path.rs::missing_path_refuses_the_selected_sensitive_index_root
- Existing file gets exactly its sensitive folders answer → tests/cases/refuse_sensitive_path.rs::existing_file_gets_exactly_its_sensitive_folders_answer
- Ordinary indexed root is allowed → tests/cases/refuse_sensitive_path.rs::ordinary_indexed_root_is_allowed
- Missing path without index is allowed → tests/cases/refuse_sensitive_path.rs::missing_path_without_index_is_allowed
- Case variant sensitive home is refused → tests/cases/refuse_sensitive_path.rs::case_variant_sensitive_home_is_refused
