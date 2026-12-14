# tool-orphans-reachable

- Outside callers depend on the folder and which files it holds → tests/cases/from_outside.rs::outside_callers_depend_on_the_folder_and_which_files_it_holds
- Callers outside the unit include nested crates and files without a unit → tests/cases/query.rs::callers_outside_the_unit_include_nested_crates_and_files_without_a_unit
- Reachable definition exposes the registered argument schema → tests/cases/reachable_definition.rs::zut_reachable_definition
- Test callers take precedence over edge kind → tests/cases/use_kind.rs::test_callers_take_precedence_over_edge_kind
- handle_reachable names the missing symbol argument without claiming an index read → tests/project_handle.rs::missing_symbol_has_no_index_footer
