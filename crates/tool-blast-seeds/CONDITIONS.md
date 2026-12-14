# tool-blast-seeds

- A hunk whose bounds differ from its range is not read → tests/contracts/ownership.rs::a_hunk_whose_bounds_differ_from_its_range_is_not_read
- An ownerless deletion with an unmatched hunk seeds the file → tests/contracts/ownership.rs::an_ownerless_deletion_with_an_unmatched_hunk_seeds_the_file
- Ranges split at symbol boundaries and repeated owners keep their first place → tests/contracts/ownership.rs::ranges_split_at_symbol_boundaries_and_repeated_owners_keep_their_first_place
- A file without ranges seeds only its file node and skips overlap reads → tests/contracts/ownership.rs::a_rename_needs_no_symbol_read_but_a_changed_range_propagates_failure
- A failed overlap query returns its graph error → tests/contracts/ownership.rs::a_rename_needs_no_symbol_read_but_a_changed_range_propagates_failure
