# reference-data

- A file reference keeps its extension → tests/parking.rs::reference_kind_distinguishes_file_names_arities_and_route_modules
- Imports use the path stem → tests/parking.rs::reference_kind_distinguishes_file_names_arities_and_route_modules
- Calls strip Erlang arity → tests/parking.rs::reference_kind_distinguishes_file_names_arities_and_route_modules
- Qualified names use the final segment → tests/parking.rs::reference_kind_distinguishes_file_names_arities_and_route_modules
- Lazy routes use the module key → tests/parking.rs::reference_kind_distinguishes_file_names_arities_and_route_modules

- member_tail keeps Unicode after the last dot → tests/parking.rs::member_retry_uses_the_last_dot_even_when_the_tail_is_empty
- A trailing dot gives an empty tail → tests/parking.rs::member_retry_uses_the_last_dot_even_when_the_tail_is_empty
- A simple name stays whole → tests/parking.rs::member_retry_uses_the_last_dot_even_when_the_tail_is_empty

- import_path_keys preserves empty segments → tests/parking.rs::import_retry_preserves_raw_segments_and_deduplicates_in_insertion_order
- Repeated keys keep their first position → tests/parking.rs::import_retry_preserves_raw_segments_and_deduplicates_in_insertion_order
- Backslashes remain literal → tests/parking.rs::import_retry_preserves_raw_segments_and_deduplicates_in_insertion_order

- module_tail of a directory with no stem is empty → tests/parking.rs::module_retry_includes_the_grandparent_only_for_python_initializers
- Module paths retain the stem with its prefix → tests/parking.rs::module_retry_includes_the_grandparent_only_for_python_initializers
- module_reference_keys includes the grandparent for Python initializers only → tests/parking.rs::module_retry_includes_the_grandparent_only_for_python_initializers
