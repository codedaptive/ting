# Conditions

- busy source → preserve its lock and unrelated files: tests/copy.rs::a_busy_source_keeps_its_lock_and_the_failed_seed_leaves_other_files_alone
- nonempty WAL before or after snapshot → refuse copy: tests/copy.rs::a_snapshot_requires_an_empty_or_absent_wal_on_both_sides_of_the_copy
- interrupted build → discard only before schema creation and after rebuild ends: tests/copy.rs::an_interrupted_build_is_discarded_only_before_the_schema_and_after_the_rebuild_ends
- staged files → discard only for a dead seeder: tests/copy.rs::only_a_dead_seeder_owns_discardable_staging_files
- live target lock → report locked and install nothing: tests/copy.rs::rit_a_target_lock_a_live_other_process_holds_is_target_locked_and_installs_nothing
- staged copy → replace nonce and request catch-up: tests/copy.rs::stamping_a_staged_copy_replaces_the_nonce_and_records_the_need_for_catch_up
