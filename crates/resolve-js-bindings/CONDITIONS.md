# Conditions

- is_esm_family admits ArkTS and excludes Go: tests/bindings.rs::module_boundaries_distinguish_imports_from_exports
- is_sealed_module rejects unreadable files and files with exports: tests/bindings.rs::module_boundaries_distinguish_imports_from_exports
- is_sealed_module recognizes an import without exports: tests/bindings.rs::module_boundaries_distinguish_imports_from_exports
- is_js_locally_bound recognizes a named function and rejects the empty name: tests/bindings.rs::module_boundaries_distinguish_imports_from_exports
- is_unexported_module_binding distinguishes private and exported declarations: tests/bindings.rs::module_boundaries_distinguish_imports_from_exports
- is_cross_file_reachable refuses calls to JSON data even in the caller's file: tests/bindings.rs::json_values_and_module_boundaries
- is_cross_file_reachable accepts ordinary local and non-module declarations: tests/bindings.rs::json_values_and_module_boundaries
- is_cross_file_reachable rejects a sealed module from another file: tests/bindings.rs::json_values_and_module_boundaries
- is_import_shadowed_by_js_binding leaves missing targets and other languages alone: tests/bindings.rs::local_binding_must_enclose_the_use
- is_import_shadowed_by_js_binding requires a local declaration before the call: tests/bindings.rs::local_binding_must_enclose_the_use
