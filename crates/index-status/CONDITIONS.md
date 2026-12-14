# Conditions

- no indexed rows → fresh: tests/facts.rs::only_an_existing_index_with_a_missing_or_older_extraction_version_is_stale
- indexed rows without a stamp → stale: tests/facts.rs::only_an_existing_index_with_a_missing_or_older_extraction_version_is_stale
- older numeric prefix → parsed and stale: tests/facts.rs::only_an_existing_index_with_a_missing_or_older_extraction_version_is_stale
- current extraction version → fresh: tests/facts.rs::only_an_existing_index_with_a_missing_or_older_extraction_version_is_stale
- every run state → stable text and parsed state: tests/facts.rs::a_stored_run_state_round_trips_and_unknown_states_are_omitted
- unknown text → no state: tests/facts.rs::a_stored_run_state_round_trips_and_unknown_states_are_omitted
- absent metadata → no recommendation: tests/facts.rs::status_combines_recorded_changes
- invalid framework data → ignored: tests/facts.rs::status_combines_recorded_changes
- changed frameworks → sorted unique string entries and reindex recommendation: tests/facts.rs::status_combines_recorded_changes
- version metadata → preserved in the result: tests/facts.rs::status_combines_recorded_changes
- interrupted build → propose a complete state without writing it: tests/recovery.rs::interrupted
- absent, unknown or finished state → no repair: tests/recovery.rs::interrupted
- absent or malformed framework baseline → no change: tests/recovery.rs::framework_delta
- new names sorted and missing names in baseline order → record both lists: tests/recovery.rs::framework_delta
- no detection → keep existing changes: tests/recovery.rs::framework_delta
- restored baseline → clear changes: tests/recovery.rs::framework_delta
