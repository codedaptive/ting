# tool-support-lookup

- A constant in yaml or properties is a config leaf → tests/cases/config.rs::a_constant_in_yaml_or_properties_is_a_config_leaf
- Only a hint that matched nothing has a note → tests/cases/file_filter_note.rs::only_a_hint_that_matched_nothing_has_a_note
- File miss note text names the symbol and file for both branches → tests/cases/file_miss_note_text.rs::file_miss_note_text_names_the_symbol_and_file_for_both_branches
- File symbol nodes keeps symbols of the file in line order → tests/cases/file_symbol_nodes.rs::file_symbol_nodes_keeps_symbols_of_the_file_in_line_order
- The first five sites keep their order and the rest are counted → tests/cases/unlinked_callers_note.rs::the_first_five_sites_keep_their_order_and_the_rest_are_counted
- Failed references use the callers path and sort each site once → tests/cases/unlinked_names_note.rs::failed_references_use_the_callers_path_and_sort_each_site_once
- Unlinked names note returns store read error → tests/cases/unlinked_names_note.rs::unlinked_names_note_returns_store_read_error
- Unlinked empty names succeed when store reads fail → tests/cases/unlinked_reference_sites.rs::unlinked_empty_names_succeed_when_store_reads_fail
- Exact name finds the seeded definition → tests/project_handle.rs::exact_name_finds_the_seeded_definition
- Tail and full-name hits for the same parked reference count once → tests/cases/unlinked_names_note.rs::failed_references_use_the_callers_path_and_sort_each_site_once
- An empty graph has no unlinked note → tests/cases/unlinked_names_note.rs::failed_references_use_the_callers_path_and_sort_each_site_once
