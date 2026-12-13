# Conditions

- go_package_dir normalizes Windows paths and distinguishes filesystem and project roots: tests/boundaries.rs::package_types
- is_go_type_kind admits structs, interfaces and aliases only: tests/boundaries.rs::package_types
- go_package_types filters by package, language and kind: tests/boundaries.rs::package_types
- lines preserves a final blank line, strips CR and returns no lines for missing files: tests/boundaries.rs::imported_packages
- modules returns the project module once and caches it: tests/boundaries.rs::imported_packages
- nearest_module climbs parents and returns no module for an empty project: tests/boundaries.rs::imported_packages
- imports caches parsed aliases and treats missing files as empty: tests/boundaries.rs::imported_packages
- package_dir maps project paths and refuses other modules: tests/boundaries.rs::imported_packages
- go_import_package_dir distinguishes unbound, outside and project qualifiers: tests/boundaries.rs::imported_packages
- dot_imports separates local and outside imports and stops at the first declaration: tests/boundaries.rs::bare_types
- bare_type_dir prefers a local type, then a dot import, and leaves unknown exported names outside: tests/boundaries.rs::bare_types
- bare_type_dir keeps private and in-file declarations in the caller's package: tests/boundaries.rs::bare_types
