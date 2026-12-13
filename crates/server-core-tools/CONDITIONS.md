# Tool registry

Call and session contracts are listed in [tool-protocol](../tool-protocol/CONDITIONS.md).

- new and default start with no tools, commands or gate → tests/contracts/registry.rs::empty
- get and cli_command return None for absent names → tests/contracts/registry.rs::empty
- register adds tools in order and replaces duplicates in place → tests/contracts/schemas.rs::replacement_keeps_the_registered_name_and_position
- get returns the exact registered tool and preserves its schema → tests/contracts/schemas.rs::listing_requires_project_path_once_without_altering_the_tool
- definitions replaces the declared name with the registration key → tests/contracts/schemas.rs::replacement_keeps_the_registered_name_and_position
- definitions adds a missing required list when projectPath exists → tests/contracts/schemas.rs::listing_requires_project_path_once_without_altering_the_tool
- definitions appends projectPath after existing keys → tests/contracts/schemas.rs::listing_requires_project_path_once_without_altering_the_tool
- definitions never repeats an existing projectPath requirement → tests/contracts/schemas.rs::listing_requires_project_path_once_without_altering_the_tool
- definitions leaves a schema without projectPath alone → tests/contracts/schemas.rs::listing_requires_project_path_once_without_altering_the_tool
- definitions preserves non-array required values → tests/contracts/schemas.rs::listing_filters_in_registration_order
- listed_definitions shows only the tool admitted by a single-name policy → tests/contracts/schemas.rs::listing_filters_in_registration_order
- listed_definitions filters in registration order, with exact names → tests/contracts/schemas.rs::listing_filters_in_registration_order
- register_cli_command appends distinct commands → tests/contracts/commands.rs::a_cli_command_is_registered_by_name_replaced_in_place_and_never_listed
- cli_command returns the replacement under the original name → tests/contracts/commands.rs::a_cli_command_is_registered_by_name_replaced_in_place_and_never_listed
- cli_command_names lists each name once in first-registration order → tests/contracts/commands.rs::a_cli_command_is_registered_by_name_replaced_in_place_and_never_listed
- definitions excludes CLI-only commands → tests/contracts/commands.rs::a_cli_command_is_registered_by_name_replaced_in_place_and_never_listed
- set_cli_index_gate installs a gate that cli_index_gate returns → tests/contracts/registry.rs::gate_replacement
- set_cli_index_gate replaces an earlier gate → tests/contracts/registry.rs::gate_replacement
- insert_bounded retains entries up to 256 → tests/contracts/guidance.rs::full_guidance_maps_clear_before_a_new_or_replacement_note
- insert_bounded clears a full map before a new key → tests/contracts/guidance.rs::full_guidance_maps_clear_before_a_new_or_replacement_note
- insert_bounded clears a full map before a replacement key → tests/contracts/guidance.rs::full_guidance_maps_clear_before_a_new_or_replacement_note
- echo creates a tool callable by its supplied name that returns text → ../server-host-session/tests/contracts/calls.rs::an_allowed_tool_runs_and_with_no_allowlist_an_unlisted_tool_runs_too
