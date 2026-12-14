# tool_registry
- The registered refactor tool requires projectPath and is listed once → tests/cases/tool_registry_tests.rs::zut_every_registered_tool_is_listed_in_fork_order_with_project_path_required
- The prompt hook keeps its own index selection → tests/cases/tool_registry_tests.rs::zit_prompt_hook_is_a_cli_command_that_picks_its_own_index

## index_roots
- own index beats a subproject index in every form → tests/cases/index_roots.rs::zit_tools_index_root_own_index_beats_a_subproject_index_in_every_form
- trusted builder refuses an ancestor index above a nested repository → tests/cases/index_roots.rs::zit_tools_index_root_trusted_builder_refuses_an_ancestor_index_above_a_nested_repository
- bare and untrusted calls keep the ancestor index above a nested repository → tests/cases/index_roots.rs::zit_tools_index_root_bare_and_untrusted_calls_keep_the_ancestor_index_above_a_nested_repository
- a subproject index is not answered without the worktree’s own index → tests/cases/index_roots.rs::zit_tools_index_root_a_subproject_index_is_not_answered_without_the_worktrees_own_index
- wire keys named like the trusted flag choose nothing → tests/cases/index_roots.rs::zit_tools_index_root_wire_keys_named_like_the_trusted_flag_choose_nothing
- a directory outside git answers from its index in every form → tests/cases/index_roots.rs::zit_tools_index_root_a_directory_outside_git_answers_from_its_index_in_every_form

## project_failures
- An index that will not open is the database open failure → tests/cases/project_failures.rs::zit_an_index_that_will_not_open_is_the_database_open_failure
- A table given another opener is a fault → tests/cases/project_failures.rs::zit_a_table_given_another_opener_is_a_fault

## project_lookup
- Answers from the nearest index through the server’s table → tests/cases/project_lookup.rs::zit_answers_from_the_nearest_index_through_the_servers_table
- No index is the not indexed text and opens nothing → tests/cases/project_lookup.rs::zit_no_index_is_the_not_indexed_text_and_opens_nothing
- An index outside the anchor is refused before anything else → tests/cases/project_lookup.rs::zit_an_index_outside_the_anchor_is_refused_before_anything_else
- A bad path argument is refused before the index is looked for → tests/cases/project_lookup.rs::zit_a_bad_path_argument_is_refused_before_the_index_is_looked_for
