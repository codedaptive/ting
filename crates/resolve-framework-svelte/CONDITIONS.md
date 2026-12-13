# Conditions

- Invalid package json falls back to indexed files: tests/detection.rs::invalid_package_json_falls_back_to_indexed_files
- A non route file extracts nothing: tests/svelte_framework.rs::a_non_route_file_extracts_nothing
- Page extracts one route without references or failures: tests/svelte_framework.rs::page_extracts_one_route_without_references_or_failures
- App stores import resolves to the source file: tests/svelte_framework.rs::app_stores_import_resolves_to_the_source_file
- Resolve delegates to lib alias resolution: tests/svelte_framework.rs::resolve_delegates_to_lib_alias_resolution
