# tool-orphans-reachable

- Outside callers depend on the folder and which files it holds → tests/cases/from_outside.rs::outside_callers_depend_on_the_folder_and_which_files_it_holds
- Callers outside the unit include nested crates and files without a unit → tests/cases/query.rs::callers_outside_the_unit_include_nested_crates_and_files_without_a_unit
- Reachable definition exposes the registered argument schema → tests/cases/reachable_definition.rs::zut_reachable_definition
- Test callers take precedence over edge kind → tests/cases/use_kind.rs::test_callers_take_precedence_over_edge_kind
- answer_reachable names the missing symbol argument without claiming an index read → tests/project_handle.rs::missing_symbol_has_no_index_footer
- Missing symbol has no reach or workspace lookups → tests/cases/query.rs::missing_symbol_has_no_reach_or_workspace_lookups
- Default and explicit JSON lookups of a missing name include the index state and no reach entries → tests/project_handle.rs::reachable_reports_a_lookup_miss_with_its_index_state
- A sparse folder without a base always admits outside callers → tests/cases/from_outside.rs::outside_callers_depend_on_the_folder_and_which_files_it_holds
- A missing caller file matters for an overlay, while runtime and cross-unit callers always count → tests/cases/from_outside.rs::outside_callers_depend_on_the_folder_and_which_files_it_holds
- Calls and instantiations count as calls, other non-test uses as references → tests/cases/use_kind.rs::test_callers_take_precedence_over_edge_kind
