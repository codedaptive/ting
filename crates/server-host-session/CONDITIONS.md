# Server sessions

## Engine

- new starts without a builder → tests/contracts/holds.rs::pinned_lifecycle
- new keeps the registry after the last session drops → tests/contracts/state.rs::separate_sessions_on_one_engine_keep_their_state_isolated_across_threads
- with_builder installs the builder used for holds → tests/contracts/holds.rs::pinned_lifecycle
- open_pinned rejects an engine without a builder → tests/contracts/holds.rs::pinned_lifecycle
- open_pinned asks for a hold with the root as its own anchor → tests/contracts/holds.rs::pinned_lifecycle
- A build in progress names the root and leaves the table empty → tests/contracts/holds.rs::pinned_lifecycle
- A ready builder permits the table to open the root → tests/contracts/holds.rs::pinned_lifecycle
- Failed opens release the acquired hold → tests/contracts/holds.rs::pinned_lifecycle
- is_pinned_open is false without a builder or a current hold → tests/contracts/holds.rs::pinned_lifecycle
- An open and held root matches an equivalent path → tests/contracts/holds.rs::pinned_lifecycle
- Freshness without an open row does not count as pinned → tests/contracts/holds.rs::pinned_lifecycle
- stop closes the table, tolerates repetition and leaves the builder running → tests/contracts/holds.rs::pinned_lifecycle
- stop waits for running measurements to settle → tests/shutdown.rs::shutdown_settles_measurement

## Savings

- with_savings opens one account per connection with its handshake key and switch → tests/contracts/state.rs::client_accounts
- for_client lends the same account to repeated calls → tests/contracts/state.rs::client_accounts
- shared supplies no key and starts independent credit → tests/contracts/state.rs::client_accounts
- Without a factory calls have no savings session → tests/contracts/state.rs::client_accounts

## Session::shared and policy

- shared keeps the anchor and normalizes and deduplicates focus in order → tests/contracts/calls.rs::session_scope
- Empty focus and a whole-root entry both select the whole repository → tests/contracts/calls.rs::session_scope
- Each session keeps its own state across calls and drops it independently → tests/contracts/state.rs::separate_sessions_on_one_engine_keep_their_state_isolated_across_threads
- A session without an anchor gives restart guidance → tests/contracts/dispatch.rs::tool_validation
- Default sessions reject CLI-only methods before reading parameters → tests/contracts/dispatch.rs::malformed_requests_and_control_access
- with_control_client(false) refuses registration → tests/contracts/register.rs::project_register_checks_its_params_and_answers_with_the_builders_registration
- with_control_client(true) permits routing to the builder → tests/contracts/writes.rs::init_index_and_uninit_route_to_their_builder_method_with_folder_and_quiet_and_reply_with_its_answer
- with_allowlist filters listed tools → tests/contracts/dispatch.rs::tools_list_applies_the_session_selection_to_registered_tools
- A missing path gives guidance before allowlist enforcement → tests/contracts/calls.rs::a_tool_the_allowlist_leaves_out_is_refused_as_an_error_without_running
- Client and inherited policies reject excluded calls with distinct diagnostics → tests/contracts/calls.rs::a_tool_the_allowlist_leaves_out_is_refused_as_an_error_without_running
- Allowed tools run and an empty policy permits unlisted tools → tests/contracts/calls.rs::an_allowed_tool_runs_and_with_no_allowlist_an_unlisted_tool_runs_too

## frame_awaits_reply and Session::handle_line

- Blank or whitespace frames get no reply → tests/contracts/frame.rs::a_frame_awaits_a_reply_exactly_when_the_machine_server_writes_one
- Invalid JSON gets a parse error with a null ID → tests/contracts/dispatch.rs::malformed_requests_and_control_access
- Invalid envelopes and non-string methods get an invalid-request error → tests/contracts/dispatch.rs::malformed_requests_and_control_access
- Clients sending a result or error receive no reply → tests/contracts/frame.rs::a_frame_awaits_a_reply_exactly_when_the_machine_server_writes_one
- Notifications and initialized with an ID receive no reply → tests/contracts/frame.rs::a_frame_awaits_a_reply_exactly_when_the_machine_server_writes_one
- A request ID, including null, requires an answer → tests/contracts/frame.rs::a_frame_awaits_a_reply_exactly_when_the_machine_server_writes_one
- String IDs survive refusal → tests/contracts/dispatch.rs::malformed_requests_and_control_access
- Initialize returns the protocol version, identity, instructions and capabilities → tests/contracts/dispatch.rs::a_new_session_answers_initialize_and_connection_probes
- Ping succeeds and resource, template and prompt probes return empty lists → tests/contracts/dispatch.rs::a_new_session_answers_initialize_and_connection_probes
- An unknown method returns its name and the method-not-found code → tests/contracts/dispatch.rs::an_unknown_method_is_method_not_found_naming_it
- Missing, blank or unknown tool names fail parameter validation → tests/contracts/dispatch.rs::tool_validation
- Session keys in tool arguments are stripped before dispatch → tests/contracts/calls.rs::session_scope
- Tool faults become internal errors → tests/contracts/calls.rs::an_allowed_tool_runs_and_with_no_allowlist_an_unlisted_tool_runs_too

## Builder and CLI requests through handle_line

- Sessions reuse the same open, held index → tests/contracts/holds.rs::sessions_share_the_hold_until_it_is_lost_or_the_project_is_released
- Lost holds require another ensure → tests/contracts/holds.rs::sessions_share_the_hold_until_it_is_lost_or_the_project_is_released
- Release drops the row and hold before the next call → tests/contracts/holds.rs::sessions_share_the_hold_until_it_is_lost_or_the_project_is_released
- Rebuild markers force another ensure but leave the cached index usable → tests/contracts/holds.rs::a_rebuild_pid_beside_a_cached_index_requires_ensure_even_with_a_pushed_hold
- A first build returns guidance without calling the tool → tests/contracts/guidance.rs::a_first_build_names_the_building_root_without_running_the_tool
- Missing indexes identify the nearest main or linked worktree → tests/contracts/guidance.rs::fieldless_none_finds_the_nearest_git_root_for_main_and_linked_worktree_interiors
- A refusal reason takes precedence over worktree guidance → tests/contracts/guidance.rs::a_refusal_or_failed_build_takes_priority_over_worktree_guidance
- Missing or empty refusal reasons describe a failed build → tests/contracts/guidance.rs::a_refusal_or_failed_build_takes_priority_over_worktree_guidance
- CLI commands use the requested or default folder for the hold and fresh sync → tests/contracts/commands.rs::cli_command_picks_the_root_in_the_requests_folder
- CLI tool calls admit nested repositories and refuse outside paths → tests/contracts/cli_tools.rs::cli_tool_call_admits_a_nested_repository_under_the_index_root_and_refuses_outside_it
- Named folders select the matching index → tests/contracts/cli_tools.rs::cli_tool_call_picks_the_root_in_the_calls_folder
- Missing and uncovered indexes return named errors without dispatch → tests/contracts/cli_tools.rs::cli_tool_call_picks_the_root_in_the_calls_folder
- Registration rejects missing paths, relative roots and unknown kinds → tests/contracts/register.rs::project_register_checks_its_params_and_answers_with_the_builders_registration
- Registration reports absent, stopped or refusing builders → tests/contracts/register.rs::project_register_checks_its_params_and_answers_with_the_builders_registration
- Successful registration preserves the builder record → tests/contracts/register.rs::project_register_checks_its_params_and_answers_with_the_builders_registration
- Init, index and uninit carry the folder and quiet flag and return the builder answer → tests/contracts/writes.rs::init_index_and_uninit_route_to_their_builder_method_with_folder_and_quiet_and_reply_with_its_answer
- Invalid folders prevent writes and lock contention returns a named error → tests/contracts/writes.rs::init_index_and_uninit_route_to_their_builder_method_with_folder_and_quiet_and_reply_with_its_answer
- Index and uninit fence opens until the builder replies → tests/contracts/writes.rs::index_and_uninit_open_none_of_the_root_until_the_builder_answers
- Sync and seed report no route without a builder → tests/contracts/writes.rs::sync_and_seed_ask_the_builder_in_the_requests_folder
- Sync and seed use the requested or default folder → tests/contracts/writes.rs::sync_and_seed_ask_the_builder_in_the_requests_folder
- A missing hold triggers one ensure and retry → tests/contracts/retry.rs::sync_of_a_root_not_held_asks_the_builder_to_hold_it_then_syncs_again
- A second missing hold returns an unrouted result → tests/contracts/retry.rs::sync_of_a_root_not_held_asks_the_builder_to_hold_it_then_syncs_again

## Session::handle_line_with_events and serve_lines

- Progress events precede the final reply in builder order → tests/contracts/progress.rs::each_event_line_is_written_before_the_reply_in_order
- Invalid UTF-8 produces a parse error and the next request still runs → tests/contracts/progress.rs::a_line_that_is_not_utf8_gets_a_parse_error_and_the_session_goes_on
- Blank lines and a final notification before EOF produce no output → tests/contracts/progress.rs::stream_boundaries
- Input errors are returned → tests/contracts/progress.rs::stream_boundaries
- Reply writes and flushes propagate failures → tests/contracts/progress.rs::stream_boundaries
- Progress writes and flushes propagate failures → tests/contracts/progress.rs::stream_boundaries

## BuilderFreshSync

- New in asks every builder call in its folder → tests/fresh/folders.rs::new_in_asks_every_builder_call_in_its_folder
- Sync paths translates the builders answer → tests/fresh/paths.rs::sync_paths_translates_the_builders_answer
- Sync within reports timeout when builder does not answer → tests/fresh/race.rs::sync_within_reports_timeout_when_builder_does_not_answer
- Sync racing maps builder panic to failed → tests/fresh/race.rs::sync_racing_maps_builder_panic_to_failed
- Sync racing hands back the still running sync → tests/fresh/race.rs::sync_racing_hands_back_the_still_running_sync
- Sync now counts the files the sync added modified or removed → tests/fresh/sync.rs::sync_now_counts_the_files_the_sync_added_modified_or_removed
- Sync racing answers done with the translated answer → tests/fresh/sync.rs::sync_racing_answers_done_with_the_translated_answer
