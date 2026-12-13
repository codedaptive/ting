# Conditions

- cpp_parent_scope strips a final segment and handles a bare name: tests/scopes.rs::qualified_names_end_at_global_scope
- cpp_scopes_within ends at global scope even for empty input: tests/scopes.rs::qualified_names_end_at_global_scope
- cpp_type_segments drops qualifiers and template arguments: tests/scopes.rs::qualified_names_end_at_global_scope
- cpp_type_segments preserves a leading global qualifier: tests/scopes.rs::qualified_names_end_at_global_scope
- cpp_type_segments rejects malformed names: tests/scopes.rs::qualified_names_end_at_global_scope
- cpp_usings_in returns an empty list for a missing file: tests/scopes.rs::qualified_names_end_at_global_scope
- split_cpp_top_level preserves empty input and untrimmed pieces: tests/scopes.rs::templates_keep_internal_commas
- split_cpp_top_level tolerates unmatched closers and skips nested commas: tests/scopes.rs::templates_keep_internal_commas
- strip_cpp_template_arguments drops nested arguments and stray closers: tests/scopes.rs::templates_keep_internal_commas
