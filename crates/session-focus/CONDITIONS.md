# session-focus

- normalise_focus_args preserves order and repetitions → tests/contracts/arguments.rs::normalises_each_value_in_order_keeping_duplicates_and_dot
- Empty arguments remain empty → tests/contracts/arguments.rs::normalises_each_value_in_order_keeping_duplicates_and_dot
- A whole-repo argument is preserved → tests/contracts/arguments.rs::normalises_each_value_in_order_keeping_duplicates_and_dot

- An absolute argument reports the first error → tests/contracts/arguments.rs::the_first_bad_value_is_the_error

- Exactly 64 entries are accepted → tests/contracts/arguments.rs::more_than_the_cap_is_refused_naming_the_count
- 65 entries are rejected with the count → tests/contracts/arguments.rs::more_than_the_cap_is_refused_naming_the_count

- session_focus_entries keeps distinct normalized paths in order → tests/contracts/session.rs::keeps_normalised_entries_in_order_without_duplicates

- No entries remove the filter → tests/contracts/session.rs::no_entries_or_any_whole_repository_entry_is_no_focus
- A whole-repo entry removes the filter → tests/contracts/session.rs::no_entries_or_any_whole_repository_entry_is_no_focus

- Drop invalid entries and retain valid siblings → tests/contracts/session.rs::invalid_entries_are_dropped_and_the_valid_ones_still_apply

- Ignore entries after the cap → tests/contracts/session.rs::only_the_first_entries_up_to_the_cap_are_read
