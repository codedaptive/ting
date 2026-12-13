# Conditions

- A member pointer resolves on its scope: tests/callback_imports.rs::a_member_pointer_resolves_on_its_scope
- An out of repo import leaves the same file function value answer: tests/callback_imports.rs::an_out_of_repo_import_leaves_the_same_file_function_value_answer
- The same file wins with point ninety five: tests/callback_ranking.rs::the_same_file_wins_with_point_ninety_five
- Same file overloads pick the first by position: tests/callback_ranking.rs::same_file_overloads_pick_the_first_by_position
- Across files only an unambiguous name resolves: tests/callback_ranking.rs::across_files_only_an_unambiguous_name_resolves
- Lexical reach python nested outside is not resolved: tests/callbacks.rs::lexical_reach_python_nested_outside_is_not_resolved
- Lexical reach python nested inside is resolved: tests/callbacks.rs::lexical_reach_python_nested_inside_is_resolved
- Lexical reach cross file unreachable namesake blocks guess: tests/callbacks.rs::lexical_reach_cross_file_unreachable_namesake_blocks_guess
- Python self function ref resolves enclosing method: tests/qualified_callbacks.rs::python_self_function_ref_resolves_enclosing_method
- Non self python dotted reference stays unresolved: tests/qualified_callbacks.rs::non_self_python_dotted_reference_stays_unresolved
- Go package member function ref resolves through the import: tests/qualified_callbacks.rs::go_package_member_function_ref_resolves_through_the_import
- Swift scope contract enclosing method resolves: tests/swift_callbacks.rs::swift_scope_contract_enclosing_method_resolves
- Swift scope contract other type method is refused: tests/swift_callbacks.rs::swift_scope_contract_other_type_method_is_refused
- Swift scope contract extension method shorter prefix resolves: tests/swift_callbacks.rs::swift_scope_contract_extension_method_shorter_prefix_resolves
- Swift scope contract enclosing method overloads are refused: tests/swift_callbacks.rs::swift_scope_contract_enclosing_method_overloads_are_refused
