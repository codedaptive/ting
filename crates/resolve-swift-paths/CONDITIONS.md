# Conditions

- blank_string_literals strips complete literals including escapes and keeps incomplete literals: tests/boundaries.rs::path_spellings
- strip_generic_args removes nested arguments and leaves an unfinished list alone: tests/boundaries.rs::path_spellings
- written_path includes the last exact segment or returns no path: tests/boundaries.rs::path_spellings
- is_swift_type_path_call accepts a qualified type and excludes Self, short and instance paths: tests/boundaries.rs::path_spellings
- is_type_kind accepts nominal types and aliases but rejects methods: tests/boundaries.rs::path_spellings
- declared_in requires a contained span in the same file, including equal bounds: tests/boundaries.rs::declaration_site
- declares_extension ignores quoted keywords and uses the first declaration kind: tests/boundaries.rs::declaration_site
- head_text respects the start column, line limit and missing source: tests/boundaries.rs::declaration_site
- parent_path excludes file and directory qualifiers: tests/boundaries.rs::declaration_site
- module_identity_of retains the package prefix and rejects unplaced files: tests/boundaries.rs::declaration_site
- is_exported_import requires the attribute before import: tests/boundaries.rs::declaration_site
- pick_declaration refuses empty and equally near pools: tests/boundaries.rs::declaration_choice
- pick_declaration ranks path depth before same file, then distance and widest span per file: tests/boundaries.rs::declaration_choice
