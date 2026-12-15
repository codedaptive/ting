# Open projects

The [Projects and ProjectHandle contracts](../tool-protocol/CONDITIONS.md#tool-and-session-interfaces)
run in tests/services.rs::opens and cover the service a tool receives. The table also manages these lifecycle rules.

- new starts empty and idle_timeout returns None when disabled → tests/services.rs::open_and_release
- idle_timeout returns the configured interval → tests/contracts/idle.rs::closes_the_projects_idle_past_the_timeout_and_keeps_the_rest
- with_open_hook runs once per new process-folder row and again after release → tests/services.rs::open_and_release
- A cached row and a named-folder open skip the open hook → tests/services.rs::open_and_release
- A failed process-folder opener leaves no row → tests/services.rs::shutdown
- with_opener_in preserves a named-folder failure → tests/services.rs::open_and_release
- folder_key merges the default folder, its explicit name and equivalent paths → tests/contracts/folders.rs::one_root_holds_a_row_per_data_folder_each_from_its_own_opener
- with_opener_in opens separate rows for distinct folders and roots reports each row → tests/contracts/folders.rs::one_root_holds_a_row_per_data_folder_each_from_its_own_opener
- An unconfigured folder is refused without inserting a row → tests/contracts/folders.rs::another_folder_without_an_opener_for_it_is_refused_and_holds_nothing
- release waits for an active caller to finish → tests/contracts/release.rs::release_waits_for_a_call_still_using_the_project
- release returns true for a held row and false after removal → tests/services.rs::open_and_release
- with_release_hook_in sees the canonical root and folder at idle close and shutdown → tests/contracts/hooks.rs::the_hook_is_told_the_root_and_folder_of_each_row_let_go
- release_in notifies the hook even when the row was absent → tests/contracts/hooks.rs::the_hook_is_told_the_root_and_folder_of_each_row_let_go
- release_fenced_in closes the row and delays matching opens until the work ends → tests/contracts/fence.rs::release_fenced_in_opens_its_root_and_folder_only_after_the_work
- Other roots and folders remain usable and the work result is returned → tests/contracts/fence.rs::release_fenced_in_opens_its_root_and_folder_only_after_the_work
- A panic lifts the fence → tests/contracts/fence.rs::release_fenced_in_lifts_the_fence_when_the_work_panics
- close_idle keeps recent rows and closes rows at the deadline → tests/contracts/idle.rs::closes_the_projects_idle_past_the_timeout_and_keeps_the_rest
- A borrowed handle stays open at zero timeout → tests/contracts/idle.rs::a_project_in_use_or_a_table_with_no_timeout_closes_nothing
- A disabled timeout closes nothing → tests/contracts/idle.rs::a_project_in_use_or_a_table_with_no_timeout_closes_nothing
- set_pin_check accepts the first check and refuses a replacement → tests/services.rs::open_and_release
- A pin prevents idle close until unpinned but permits release → tests/contracts/idle.rs::project_pin_unpinned_later_closes_on_the_next_idle_pass
- close_all drains all rows and refuses later opens → tests/contracts/shutdown.rs::closes_every_project_and_refuses_later_opens
- spawn_idle_closer exits on close_all even with no pending deadlines → tests/services.rs::shutdown
- project_idle_timeout defaults to ten minutes for unset, empty, invalid or negative input → tests/contracts/timeout.rs::ten_minutes_unless_the_variable_says_otherwise_and_zero_is_never
- A fractional timeout is truncated to milliseconds → tests/contracts/timeout.rs::ten_minutes_unless_the_variable_says_otherwise_and_zero_is_never
- Zero disables idle close → tests/contracts/timeout.rs::ten_minutes_unless_the_variable_says_otherwise_and_zero_is_never
- open returns the opener’s graph through the shared handle → tests/services.rs::open_and_release

## Disk observations

- The real project table selects an initialized index without opening a project → tests/services.rs::selects_an_index_without_opening_it

- session_call_guard refuses a missing, non-string or blank projectPath with the missing-argument guidance → tests/boundary/guard.rs::a_missing_or_non_string_or_blank_project_path_gets_exactly_the_missing_argument_text
- An absent anchor with a valid path gives restart guidance → tests/boundary/guard.rs::a_session_with_no_anchor_is_told_to_restart
- resolve_repo_anchor and is_inside_anchor admit the repository, its children and missing descendants → tests/boundary/guard.rs::the_root_a_subdirectory_a_missing_path_and_a_sibling_worktree_are_inside
- Linked worktrees share the same boundary in both directions → tests/boundary/guard.rs::the_root_a_subdirectory_a_missing_path_and_a_sibling_worktree_are_inside
- Unrelated directories, filesystem root and nested repositories return guidance naming the anchor → tests/boundary/guard.rs::a_plain_directory_the_filesystem_root_and_a_nested_repository_are_outside
- Relative paths resolve from the launch directory and cannot escape the repository → tests/boundary/guard.rs::a_relative_project_path_resolves_against_the_launch_directory
- Links into other repositories are outside → tests/boundary/guard.rs::a_link_inside_the_repository_to_another_repository_is_outside
- Outside git the launch directory is its own anchor and includes missing descendants → tests/boundary/plain.rs::outside_git_the_launch_directory_and_below_are_inside_and_a_lookalike_sibling_is_not
- A lookalike sibling or link escaping a plain directory is outside → tests/boundary/plain.rs::outside_git_the_launch_directory_and_below_are_inside_and_a_lookalike_sibling_is_not
- DiskRoots satisfies the [root contract](../root-api/CONDITIONS.md) without opening a table row → tests/selection/folder.rs::checkout_observations
- An initialized named folder is distinct from the default → tests/selection/folder.rs::a_root_indexed_only_in_a_named_folder_is_selected_only_for_that_folder
- A database without a schema is ignored without modifying it → tests/selection/selection.rs::a_schema_less_ancestor_is_not_an_initialized_index
- A subproject cannot stand in for its worktree → tests/selection/selection.rs::only_the_worktrees_own_index_can_answer_instead_of_a_subproject_index
- Both builder modes resolve symlinks with missing tails → tests/selection/selection.rs::both_contexts_canonicalize_aliases_and_preserve_missing_tails_beneath_symlinks
- with_root_probe uses the supplied checkout aliases for open, release and fenced release → tests/services.rs::root_view
