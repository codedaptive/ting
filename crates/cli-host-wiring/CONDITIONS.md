# cli-host-wiring

- Only a harness with headers picks a port and registers the service: tests/cases/wire_harnesses_tests.rs::zit_only_a_harness_with_headers_picks_a_port_and_registers_the_service
- wire_harnesses reports missing grok on PATH and skips its MCP entry: tests/cases/wire_harnesses_tests.rs::zit_only_a_harness_with_headers_picks_a_port_and_registers_the_service
- wire_harnesses checks the list before adding the user stdio server: tests/grok.rs::list_before_add_protects_foreign_entries_and_records_only_success
- A similarly named server does not block installation: tests/grok.rs::list_before_add_protects_foreign_entries_and_records_only_success
- A foreign server is skipped without recording ownership: tests/grok.rs::list_before_add_protects_foreign_entries_and_records_only_success
- Reinstall updates a recorded server once: tests/grok.rs::list_before_add_protects_foreign_entries_and_records_only_success
- A list failure stops the add and returns its diagnostic: tests/grok.rs::list_before_add_protects_foreign_entries_and_records_only_success
- An add failure returns its diagnostic without an ownership record: tests/grok.rs::list_before_add_protects_foreign_entries_and_records_only_success
