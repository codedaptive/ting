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
- The status handler reads the supplied empty project even when disk contains a file → tests/cases/project_failures.rs::status_reads_the_table_handle_even_when_the_disk_index_differs

## project_lookup
- Answers from the nearest index through the server’s table → tests/cases/project_lookup.rs::zit_answers_from_the_nearest_index_through_the_servers_table
- No index is the not indexed text and opens nothing → tests/cases/project_lookup.rs::zit_no_index_is_the_not_indexed_text_and_opens_nothing
- An index outside the anchor is refused before anything else → tests/cases/project_lookup.rs::zit_an_index_outside_the_anchor_is_refused_before_anything_else
- A bad path argument is refused before the index is looked for → tests/cases/project_lookup.rs::zit_a_bad_path_argument_is_refused_before_the_index_is_looked_for

- Rule 73 accepts the table’s in-memory project and produces an empty candidate list → tests/cases/project_failures.rs::refactor_reads_the_supplied_graph_and_resolver

## Orphan tool registration
- The four current-tree queries expose the tool contract and keep registration order → tests/cases/tool_registry_tests.rs::zut_every_registered_tool_is_listed_in_fork_order_with_project_path_required
- rebuilding returns false without a lock: tests/cases/index_roots.rs::rebuild_probe_requires_a_finished_index_and_the_requested_folder
- rebuilding returns false during an initial build: tests/cases/index_roots.rs::rebuild_probe_requires_a_finished_index_and_the_requested_folder
- rebuilding recognizes a live lock over a completed default index: tests/cases/index_roots.rs::rebuild_probe_requires_a_finished_index_and_the_requested_folder
- rebuilding recognizes a live lock over a completed named index: tests/cases/index_roots.rs::rebuild_probe_requires_a_finished_index_and_the_requested_folder
- rebuilding ignores a lock in another folder: tests/cases/index_roots.rs::rebuild_probe_requires_a_finished_index_and_the_requested_folder
- answer preserves the current project, the arguments and an absent sync handle: tests/orphans.rs::current_tree_queries_read_the_admitted_snapshot_and_live_source
- answer supplies the indexed hash even for an edited file: tests/orphans.rs::current_tree_queries_read_the_admitted_snapshot_and_live_source
- answer supplies current source without a merge-base image: tests/orphans.rs::current_tree_queries_read_the_admitted_snapshot_and_live_source
- answer exposes no hash or source for an unknown file: tests/orphans.rs::current_tree_queries_read_the_admitted_snapshot_and_live_source
- answer returns the query result unchanged: tests/orphans.rs::current_tree_queries_read_the_admitted_snapshot_and_live_source
- handle_orphans explains a missing base without setting the tool error flag: tests/orphans.rs::invalid_bases_return_guidance_without_opening_a_diff
- handle_orphans rejects a non-string base with git ref guidance: tests/orphans.rs::invalid_bases_return_guidance_without_opening_a_diff
- Refactor checks the indexed hash against the supplied project sources → tests/cases/project_failures.rs::refactor_checks_the_projects_sources_and_job_state
- An incomplete job names the finishing sync and omits a zero pending count → tests/cases/project_failures.rs::refactor_checks_the_projects_sources_and_job_state
