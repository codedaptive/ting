# tool-support-segments

- Only live definitions count against the segment limit → ../search-api/src/contracts.rs::reads

- Only the first live definition of each name spends a slot → tests/cases/indexed_project_segment_matches.rs::only_the_first_live_definition_of_each_name_spends_a_slot
- Lookup error is returned and stops the walk → tests/cases/indexed_project_segment_matches.rs::lookup_error_is_returned_and_stops_the_walk
