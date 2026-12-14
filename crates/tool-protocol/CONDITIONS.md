# Tool protocol

The `contracts` feature exposes the checks below to development dependencies.
The tests for the real services and their stand-ins supply the fixture and expected answers.

## ToolResult and ToolContent

- ToolResult::text wraps even empty text in one successful text item → tests/contracts/result.rs::one_text_item
- ToolResult::text preserves owned text, including newlines and Unicode → tests/contracts/result.rs::one_text_item
- Success writes content with type and text and omits isError → tests/contracts/result.rs::success
- Missing or false isError reads as success, even with no content → tests/contracts/result.rs::success
- An error writes and reads isError as true and preserves item order → tests/contracts/result.rs::error
- Missing content, missing item fields and invalid error flags fail to decode → tests/contracts/result.rs::malformed

## CLI messages

- A full request uses camelCase and preserves all supplied values → tests/contracts/cli.rs::full_request
- An omitted startIsRoot, glyphs, env or stdin takes its default → tests/contracts/cli.rs::minimal_request
- Missing or null folder reads as unset and an unset folder is omitted → tests/contracts/cli.rs::minimal_request
- Missing command, args, launchDir or start fails to decode → tests/contracts/cli.rs::required_fields
- An answer preserves both streams and uses exitCode on the wire → tests/contracts/cli.rs::answer
- A default answer has empty streams and a zero exit code → tests/contracts/cli.rs::answer

## FreshSync

- Default hold starts no sync → tests/contracts/fresh.rs::hold
- sync_now receives the supplied root and may return zero or a change count → tests/contracts/fresh.rs::counts
- Default sync_within waits even at a zero bound and returns the count → tests/contracts/fresh.rs::counts
- Default sync_racing returns Done with the result of sync_within → tests/contracts/fresh.rs::race
- Default sync_within and sync_racing preserve lock, builder and missing-builder errors → tests/contracts/fresh.rs::errors
- Default sync_paths reports NoBuilder for empty and nonempty lists → tests/contracts/fresh.rs::paths
- An immediate sync forwards the root once for each of the three waiting modes → tests/contracts/fresh.rs::counts
- StillRunning has no immediate result and delivers the eventual count or failure → tests/contracts/pending.rs::delayed_answer
- StillRunning disconnects if the worker ends without an answer → tests/contracts/pending.rs::disconnected

- hold and both sync requests use the same root and selected folder → ../server-host-builder/tests/contracts/folders.rs::new_in_asks_every_builder_call_in_its_folder
- sync_now counts additions, modifications and removals and returns zero for another writer → ../server-host-builder/tests/contracts/sync.rs::sync_now_counts_the_files_the_sync_added_modified_or_removed
- sync_within reports a timeout if the builder misses the bound → ../server-host-builder/tests/contracts/race.rs::sync_within_reports_timeout_when_builder_does_not_answer
- sync_racing yields the unfinished sync at the deadline → ../server-host-builder/tests/contracts/race.rs::sync_racing_hands_back_the_still_running_sync
- A builder panic produces a failed race → ../server-host-builder/tests/contracts/race.rs::sync_racing_maps_builder_panic_to_failed
- sync_paths preserves accepted and refused paths and translates missing builders, contention and failures → ../server-host-builder/tests/contracts/paths.rs::sync_paths_translates_the_builders_answer

## PathsSync

- Accepted paths, refusal order, original spellings and changed count survive a round trip → tests/contracts/paths.rs::wire
- OutsideRoot, NotIndexable and Ignored use camelCase tags → tests/contracts/paths.rs::wire
- Unknown refusal reasons fail to decode → tests/contracts/paths.rs::unknown_reason

## SessionCall

- new borrows the exact slot and listing and preserves either builder flag → tests/contracts/session.rs::initial
- new starts without sync, CLI root, folder or savings → tests/contracts/session.rs::initial
- with_cli_index_root sets or replaces the root without changing other fields → tests/contracts/session.rs::context
- with_cli_folder preserves raw text, including an empty string, and None clears it → tests/contracts/session.rs::context
- with_fresh_sync lends the given handle without changing the builder flag → tests/contracts/session.rs::context
- with_savings lends the given account without losing the slot, listing or CLI context → tests/contracts/session.rs::context

## Tool and session interfaces

- Tool::name gives the registration key and definition supplies an object schema → tests/contracts/tools.rs::calls
- Tool::call distinguishes a normal answer, an error answer and a fault → tests/contracts/tools.rs::calls
- Default call_in_session passes the same arguments and returns each answer or fault unmodified → tests/contracts/tools.rs::calls
- ToolListing::is_listed checks exact names and rejects absent names → tests/contracts/session.rs::initial
- Projects::open returns a handle for the process folder → ../project-fake/tests/projects.rs::opens and ../server-core-projects/tests/services.rs::opens
- Projects::open fails for a closed root regardless of the diagnostic → ../project-fake/tests/projects.rs::opens and ../server-core-projects/tests/services.rs::opens
- Projects::open_in accepts unset and available named folders → ../project-fake/tests/projects.rs::opens and ../server-core-projects/tests/services.rs::opens
- Projects::open_in fails for an unavailable folder regardless of the diagnostic → ../project-fake/tests/projects.rs::opens and ../server-core-projects/tests/services.rs::opens
- Each registered tool supplies a definition under its invocation name, with projectPath required on listing → ../cli-registry/tests/cases/tool_registry_tests.rs::zut_every_registered_tool_is_listed_in_fork_order_with_project_path_required

- A registry may replace a stale definition name while the tool key stays stable → ../server-core-tools/tests/contracts/schemas.rs::replacement_keeps_the_registered_name_and_position

## CLI interfaces

- CliCommand::answer returns output on success and a diagnostic with an exit code on failure → tests/contracts/commands.rs::answers
- Default picks_its_own_index is false and own_index_root returns None → tests/contracts/commands.rs::selection
- A command may pick its own index or decline to pick a root → tests/contracts/commands.rs::selection
- CliIndexGate::uncovered can reject a start for one tool, root and folder while allowing other calls → tests/contracts/commands.rs::gate
- CliIndexGate checks coverage only for tools that require it → ../cli-host-forms/tests/cases/tool_form_index_gate_tests.rs::rit_uncovered_only_for_a_nested_repository_the_index_holds_nothing_under
- Each registered command declines its own root for an empty request, only prompt-hook selects independently → ../cli-registry/tests/cases/tool_registry_tests.rs::zit_prompt_hook_is_a_cli_command_that_picks_its_own_index
- A self-selecting command uses the indexed directory or declines a gated request → ../cli-host-hook/tests/cases/hook_planning.rs::rit_own_index_root_is_the_indexed_dir_for_a_structural_prompt_and_none_when_gated_out

## SavingsSession

- counts reports whether the session counts savings → ../savings-fake/tests/savings.rs::accounts
- line_on reports the display switch independently → ../savings-fake/tests/savings.rs::accounts
- credit returns no paths for an empty list, then new paths in rank order → ../savings-fake/tests/savings.rs::accounts
- credit skips repeated path and hash pairs and credits changed content → ../savings-fake/tests/savings.rs::accounts
- credit handles eight ranked files in one request → ../savings-fake/tests/savings.rs::accounts
- credit counts a repeated pair only once within a request → ../savings-fake/tests/savings.rs::accounts
- record accepts each answer with folder, verb and counts, including zero → ../savings-fake/tests/savings.rs::accounts

## Open project

The same checks run against the indexed project and the in-memory project.
The table cases use the smaller root and empty-query checks.

- root identifies the canonical project selected by the opener → src/contracts/mod.rs::project_handle
- graph and reader agree on the number of visible nodes → src/contracts/mod.rs::project_handle
- sources reports no ranking rules when the project has no configuration → src/contracts/mod.rs::project_handle
- search returns no hit for a missing name → src/contracts/mod.rs::project_handle
- layer_ids is empty on a plain index → src/contracts/mod.rs::project_handle
- graph reads the seeded definition by its id → src/contracts/mod.rs::populated_project
- reader finds the same definition by name in traversal order → src/contracts/mod.rs::populated_project
- sources reads the bytes of the indexed definition's file → src/contracts/mod.rs::populated_project
- search returns the seeded definition for its name → src/contracts/mod.rs::populated_project
- has_base is false for a standalone project → src/contracts/mod.rs::populated_project
- read_state preserves the settled callback value → src/contracts/mod.rs::populated_project
- record_error keeps the first of two failures → src/contracts/mod.rs::populated_project
- read_state gives the first graph failure priority over a successful callback → src/contracts/mod.rs::populated_project
- take_error empties the slot after a failed read → src/contracts/mod.rs::populated_project
- answer clears the error slot before the next call → src/contracts/mod.rs::populated_project
- has_base identifies an overlay whose base has no widget.rs → src/contracts/mod.rs::overlay_project
- layer_ids yields the added definition id on successive reads → src/contracts/mod.rs::overlay_project
- Search and graph agree on the definition added above the base → src/contracts/mod.rs::overlay_project

- read_state returns the recorded write count of the settled graph → src/contracts/mod.rs::populated_project
- has_base remains true without changed files → src/contracts/mod.rs::unchanged_overlay
- layer_ids is empty when the overlay is unchanged → src/contracts/mod.rs::unchanged_overlay
- The merged graph reports both current layers → src/contracts/mod.rs::unchanged_overlay

- Select the serving folder without an open → src/contracts/mod.rs::selection
- Both builder modes select an indexed ancestor → src/contracts/mod.rs::selection
- An unindexed sibling selects nothing → src/contracts/mod.rs::selection
- Admit an anchor descendant → src/contracts/mod.rs::selection
- Give guidance for a root outside the anchor → src/contracts/mod.rs::selection
- An index in the same plain tree has no worktree mismatch → src/contracts/mod.rs::selection

- The checkout without a repository has no repository entry → src/contracts/mod.rs::populated_project
- A changed or newly discovered definition counts once → src/contracts/mod.rs::populated_project
