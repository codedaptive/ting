# Conditions

- Gap3 imported project module call is kept: tests/is_python_built_in_dropped_call.rs::gap3_imported_project_module_call_is_kept
- Gap3 parameter shadows import and call is dropped: tests/is_python_built_in_dropped_call.rs::gap3_parameter_shadows_import_and_call_is_dropped
- Gap3 stdlib import call is dropped: tests/is_python_built_in_dropped_call.rs::gap3_stdlib_import_call_is_dropped
- Gap3 unresolved function local alias overrides project file mapping: tests/is_python_built_in_dropped_call.rs::gap3_unresolved_function_local_alias_overrides_project_file_mapping
- Builtin call collection beats capitalized class: tests/is_python_built_in_dropped_call.rs::builtin_call_collection_beats_capitalized_class
- Builtin call capitalized project class is kept: tests/is_python_built_in_dropped_call.rs::builtin_call_capitalized_project_class_is_kept
- Cls classmethod resolves: tests/match_python_member_function_ref.rs::cls_classmethod_resolves
- Caller and property are not function refs: tests/match_python_member_function_ref.rs::caller_and_property_are_not_function_refs
- Assignment shadowed method is not a function ref: tests/match_python_member_function_ref.rs::assignment_shadowed_method_is_not_a_function_ref
- Innermost class owns reference: tests/match_python_member_function_ref.rs::innermost_class_owns_reference
- Two base members are ambiguous: tests/match_python_member_function_ref.rs::two_base_members_are_ambiguous
- Fo6c pyguard diamond common member resolves once: tests/match_python_member_function_ref.rs::fo6c_pyguard_diamond_common_member_resolves_once
