# tool-orphans-orphaned-by

- Invalid symbol lists are errors and other formats get guidance before lookup → tests/cases/arguments.rs::invalid_symbol_lists_are_errors_and_other_formats_get_guidance_before_lookup
- Only candidates whose remaining uses disappear with the deleted set are orphaned → tests/cases/find_orphaned_by.rs::zut_find_orphaned_by
- Orphaned by definition exposes the registered argument schema → tests/cases/orphaned_by_definition.rs::zut_orphaned_by_definition
- answer_orphaned_by names the missing symbols argument without claiming an index read → tests/project_handle.rs::missing_symbols_has_no_index_footer
- The first lookup miss includes index state and stops the set calculation → tests/cases/arguments.rs::first_unknown_symbol_stops_the_set_lookup
- A candidate in the set or without any counted use is excluded → tests/cases/find_orphaned_by.rs::zut_find_orphaned_by
- Constructors follow the remaining uses of their type → tests/cases/find_orphaned_by.rs::zut_find_orphaned_by
- Only a same-language failed reference outside the set can keep a candidate → tests/cases/find_orphaned_by.rs::zut_find_orphaned_by
- Mentions inside the set and the declaration do not keep a candidate → tests/cases/find_orphaned_by.rs::zut_find_orphaned_by
- A failed search returns its reason and no orphaned symbols → tests/cases/find_orphaned_by.rs::zut_find_orphaned_by
