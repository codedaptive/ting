# Session policy

The [ToolListing contract](../tool-protocol/CONDITIONS.md#tool-and-session-interfaces) owns exact name matching.

- told and parse_tool_allowlist discard blank entries and use the default surface for a blank list → tests/contracts/policy.rs::a_blank_client_list_shows_explore_but_allows_other_calls
- is_callable allows unlisted tools when no names were supplied → tests/contracts/policy.rs::a_blank_client_list_shows_explore_but_allows_other_calls
- parse_tool_allowlist trims names and ignores empty entries between them → tests/contracts/policy.rs::a_session_list_replaces_the_default_and_refuses_cached_tools
- A named list replaces the default and is_callable refuses cached or differently cased names → tests/contracts/policy.rs::a_session_list_replaces_the_default_and_refuses_cached_tools
- refusal identifies a list supplied by the session → tests/contracts/policy.rs::a_session_list_replaces_the_default_and_refuses_cached_tools
- untold inherits the process list and refusal identifies the setting → tests/contracts/policy.rs::a_client_without_a_setting_inherits_the_process_list
- untold without a setting uses the default surface and permits all calls → ../server-core/tests/services.rs::session_policy
