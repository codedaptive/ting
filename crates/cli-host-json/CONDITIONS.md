# cli-host-json

- Only a ccting key under MCP servers counts: tests/cases/has_json_ccting_entry_tests.rs::zut_only_a_ccting_key_under_mcp_servers_counts
- Remove only our command or url: tests/cases/remove_json_mcp_entry_tests.rs::zut_remove_only_our_command_or_url
- add_json_mcp_entry appends a missing server map with the serve arguments: tests/entries.rs::replacing_a_connection_preserves_neighbors_and_header_order
- add_json_http_entry replaces a stdio entry and preserves header order: tests/entries.rs::replacing_a_connection_preserves_neighbors_and_header_order
- add_json_mcp_entry replaces HTTP wiring while preserving neighboring entries and other keys: tests/entries.rs::replacing_a_connection_preserves_neighbors_and_header_order
- add_json_mcp_entry leaves non-object configurations and malformed server maps alone: tests/entries.rs::invalid_containers_are_left_intact
- add_json_http_entry leaves non-object configurations and malformed server maps alone: tests/entries.rs::invalid_containers_are_left_intact
- add_json_http_entry creates an empty header object for an empty list: tests/entries.rs::invalid_containers_are_left_intact
