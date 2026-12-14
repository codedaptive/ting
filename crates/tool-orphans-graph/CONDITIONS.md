# tool-orphans-graph

- Loads transitive parents and terminates cycles → tests/cases/load_ancestors.rs::loads_transitive_parents_and_terminates_cycles
- A new run defers parsing until a declaration selects its language → tests/queries.rs::files_cache_lines_missing_text_and_only_selected_parses
- Missing text and lines stay absent, and cached CRLF and LF lines retain empty entries → tests/queries.rs::files_cache_lines_missing_text_and_only_selected_parses
- The cache respects repeated ids and skips missing nodes → tests/queries.rs::cached_ids_preserve_input_order_and_skip_missing_nodes
- Preparation loads parents and groups failed conformances by containing type → tests/queries.rs::prepared_members_count_only_outside_uses_and_inherit_conformances
- Own spans include exact boundaries and descendants but exclude adjacent columns → tests/queries.rs::prepared_members_count_only_outside_uses_and_inherit_conformances
