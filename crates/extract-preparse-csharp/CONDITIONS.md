# extract-preparse-csharp

## CsharpExtractor
- File namespace qualifies class → tests/contracts/csharp_extractor.rs::zut_file_namespace_qualifies_class
- Record struct is a struct → tests/contracts/csharp_extractor.rs::zut_record_struct_is_a_struct
- Imports use qualified or simple child and statement signature → tests/contracts/csharp_extractor.rs::zut_imports_use_qualified_or_simple_child_and_statement_signature
- Constant and readonly field kinds → tests/contracts/csharp_extractor.rs::zut_constant_and_readonly_field_kinds
- Preparse blanks directives without moving offsets → tests/contracts/csharp_hooks.rs::zut_preparse_blanks_directives_without_moving_offsets
- Record classification distinguishes struct keyword → tests/contracts/csharp_hooks.rs::zut_record_classification_distinguishes_struct_keyword
- File scoped namespace extracts name → tests/contracts/csharp_hooks.rs::zut_file_scoped_namespace_extracts_name
- Visibility uses modifiers then container → tests/contracts/csharp_metadata.rs::zut_visibility_uses_modifiers_then_container
- Static const and async use modifier children → tests/contracts/csharp_metadata.rs::zut_static_const_and_async_use_modifier_children
- Return type normalizes returns field → tests/contracts/csharp_metadata.rs::zut_return_type_normalizes_returns_field

- The Csharp adapter passes the shared language contract → tests/language.rs::csharp_grammar
