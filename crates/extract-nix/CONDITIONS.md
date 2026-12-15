# extract-nix

## NixExtractor
- Lambda values are functions and other values variables → tests/cases/bindings.rs::lambda_values_are_functions_and_other_values_variables
- A function body is walked in the function scope → tests/cases/bindings.rs::a_function_body_is_walked_in_the_function_scope
- A value of a hundred units or more is cut with an ellipsis → tests/cases/bindings.rs::a_value_of_a_hundred_units_or_more_is_cut_with_an_ellipsis
- A value of exactly a hundred units gets the ellipsis → tests/cases/bindings.rs::a_value_of_exactly_a_hundred_units_gets_the_ellipsis
- Each inherited name is a variable → tests/cases/bindings.rs::each_inherited_name_is_a_variable
- Inherited into the returned set is exported and the source is walked → tests/cases/bindings.rs::inherited_into_the_returned_set_is_exported_and_the_source_is_walked
- A bare lambda declares nothing and walks only its body → tests/cases/bindings.rs::a_bare_lambda_declares_nothing_and_walks_only_its_body
- Only the outer returned set exports its members → tests/cases/bindings.rs::only_the_outer_returned_set_exports_its_members
- Only static project path imports are emitted → tests/cases/calls.rs::only_static_project_path_imports_are_emitted
- A curried import is one import and no call → tests/cases/calls.rs::a_curried_import_is_one_import_and_no_call
- A curried call reports once at the outermost apply and arguments are walked → tests/cases/calls.rs::a_curried_call_reports_once_at_the_outermost_apply_and_arguments_are_walked
- Call package with a static path is a call and an import → tests/cases/calls.rs::call_package_with_a_static_path_is_a_call_and_an_import
- Call package with a variable path is only a call → tests/cases/calls.rs::call_package_with_a_variable_path_is_only_a_call
- A lambda head makes no call → tests/cases/calls.rs::a_lambda_head_makes_no_call
- An import node and a file scoped reference at the anchor → tests/cases/calls.rs::an_import_node_and_a_file_scoped_reference_at_the_anchor
- The signature is the first hundred units of the anchor → tests/cases/calls.rs::the_signature_is_the_first_hundred_units_of_the_anchor
- Only literal static paths in imports or modules lists count → tests/cases/calls.rs::only_literal_static_paths_in_imports_or_modules_lists_count
- Each entry is anchored at itself → tests/cases/calls.rs::each_entry_is_anchored_at_itself
- A non list value emits nothing → tests/cases/calls.rs::a_non_list_value_emits_nothing
- Nix distinguishes variable and function bindings → tests/contracts/nix_extraction.rs::nix_distinguishes_variable_and_function_bindings
- Nix extracts inherited attributes as variables → tests/contracts/nix_extraction.rs::nix_extracts_inherited_attributes_as_variables
- Nix emits only static project path imports → tests/contracts/nix_extraction.rs::nix_emits_only_static_project_path_imports
- Nix module lists emit literal file imports → tests/contracts/nix_extraction.rs::nix_module_lists_emit_literal_file_imports
- Nix call package emits static imports and calls → tests/contracts/nix_extraction.rs::nix_call_package_emits_static_imports_and_calls
- Nix exports returned top level members only → tests/contracts/nix_extraction.rs::nix_exports_returned_top_level_members_only
- Nix relative import precondition → tests/contracts/nix_resolution_preconditions.rs::nix_relative_import_precondition
- Nix directory and curried import preconditions → tests/contracts/nix_resolution_preconditions.rs::nix_directory_and_curried_import_preconditions
- Nix module list and call package preconditions → tests/contracts/nix_resolution_preconditions.rs::nix_module_list_and_call_package_preconditions
- Nix dynamic imports have no project import preconditions → tests/contracts/nix_resolution_preconditions.rs::nix_dynamic_imports_have_no_project_import_preconditions
- Nix retry import preconditions → tests/contracts/nix_resolution_preconditions.rs::nix_retry_import_preconditions
- Nix lexical call resolution preconditions → tests/contracts/nix_resolution_preconditions.rs::nix_lexical_call_resolution_preconditions
- Every fixture parses to the fork wasm tree → tests/parse_comparison.rs::every_fixture_parses_to_the_fork_wasm_tree
- Parentheses and quoted relative paths are static → tests/paths.rs::parentheses_and_quoted_relative_paths_are_static
- Absolute search and computed paths are dynamic → tests/paths.rs::absolute_search_and_computed_paths_are_dynamic

- The Nix adapter passes the shared language contract → tests/language.rs::nix_grammar
