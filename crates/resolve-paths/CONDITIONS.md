# Conditions

- Language and extension choose the reader: tests/module_path.rs::language_and_extension_choose_the_reader
- A files cargo crate or javascript package: tests/workspace_unit.rs::a_files_cargo_crate_or_javascript_package
- Indexed Python files follow the same package boundaries → tests/workspace_unit.rs::python_obeys_workspace_boundaries

# units and read
- units records membership even for a stale file → tests/units.rs::revision_and_names
- units reports changed text and names the file → tests/units.rs::revision_and_names
- units accepts text matching the indexed hash → tests/units.rs::revision_and_names
- Rust public functions must be reachable through a public module or root re-export → tests/units.rs::exported_through_root
- A pub(crate) re-export through a private module stays private → tests/units.rs::exported_through_root
- A module-level function in library code is public → tests/python_units.rs::library_and_fixtures
- conftest.py is excluded even at the package root → tests/python_units.rs::library_and_fixtures
- Python test names and test directories are excluded → tests/python_units.rs::library_and_fixtures
- Test bodies still participate in duplicates → tests/python_units.rs::library_and_fixtures
- read returns the indexed definitions without containment edges → tests/python_units.rs::library_and_fixtures
- A revision change discards all rows and reports a cut → tests/units.rs::changed_revision
- A Python class must be public to expose its method as a wrapper → tests/python_units.rs::methods_require_a_visible_owner
- Old and unversioned bodies are omitted and require a rebuild → tests/python_units.rs::old_facts_need_a_rebuild
- Loose modules use their folder and root modules use the project root → tests/python_units.rs::python_imports_and_folders
- A local from import binds its indexed module → tests/python_units.rs::python_imports_and_folders
- Absolute standard library imports give no missing sites → tests/python_units.rs::python_imports_and_folders
- An unresolved project import keeps its site → tests/python_units.rs::python_imports_and_folders
- units uses the root crate for a nested Python file → tests/workspace_unit.rs::projection_matches_workspace_owners
- units honors a deeper workspace package and its declared name → tests/workspace_unit.rs::projection_matches_workspace_owners
- Unsupported packages can be selected by folder or name → tests/workspace_unit.rs::projection_matches_workspace_owners
