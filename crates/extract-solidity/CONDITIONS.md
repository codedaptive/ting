# extract-solidity

## SolidityExtractor
- Imports name files and ignore empty paths → tests/cases/calls.rs::imports_name_files_and_ignore_empty_paths
- Invocations emit revert and modifiers are calls → tests/cases/calls.rs::invocations_emit_revert_and_modifiers_are_calls
- Interfaces libraries and value types have distinct kinds → tests/cases/calls.rs::interfaces_libraries_and_value_types_have_distinct_kinds
- Callable signatures preserve visibility mutability and returns → tests/cases/calls.rs::callable_signatures_preserve_visibility_mutability_and_returns
- A contract extends each ancestor from its own node at its start → tests/cases/declarations.rs::a_contract_extends_each_ancestor_from_its_own_node_at_its_start
- Body members are scoped under the container → tests/cases/declarations.rs::body_members_are_scoped_under_the_container
- An event is a field signed by its declaration → tests/cases/declarations.rs::an_event_is_a_field_signed_by_its_declaration
- An error is a field signed by its declaration → tests/cases/declarations.rs::an_error_is_a_field_signed_by_its_declaration
- The signature keeps the first 200 UTF-16 units → tests/cases/declarations.rs::the_signature_keeps_the_first_200_utf16_units
- Struct members are fields under the struct → tests/cases/declarations.rs::struct_members_are_fields_under_the_struct
- Enum values are members under the enum → tests/cases/declarations.rs::enum_values_are_members_under_the_enum
- Nameless callables become methods → tests/cases/declarations.rs::nameless_callables_become_methods
- A file level constant is a constant → tests/cases/declarations.rs::a_file_level_constant_is_a_constant
- Contracts and constants match ordered fork results → tests/contracts/solidity_golden.rs::contracts_and_constants_match_ordered_fork_results
- Solidity overload methods and call → tests/contracts/solidity_resolution_preconditions.rs::solidity_overload_methods_and_call
- Solidity inherited scope preconditions → tests/contracts/solidity_resolution_preconditions.rs::solidity_inherited_scope_preconditions
- Solidity native parse matches fork wasm without errors → tests/parse_comparison.rs::solidity_native_parse_matches_fork_wasm_without_errors

- The Solidity adapter passes the shared language contract → tests/language.rs::solidity_grammar
