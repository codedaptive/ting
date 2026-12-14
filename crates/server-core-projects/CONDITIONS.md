# Open projects

The [Projects and ProjectHandle contracts](../tool-protocol/CONDITIONS.md#tool-and-session-interfaces)
run in tests/services.rs::opens and cover the service a tool receives. The table also manages these lifecycle rules.

- new starts empty and idle_timeout returns None when disabled → tests/services.rs::open_and_release
- idle_timeout returns the configured interval → ../cli-host-engine/tests/cases/serve_engine_tests.rs::rit_opens_projects_from_their_index_and_without_a_builder_has_none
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

- Selection and admission follow the project table contract without opening the index → tests/services.rs::selects_an_index_without_opening_it
