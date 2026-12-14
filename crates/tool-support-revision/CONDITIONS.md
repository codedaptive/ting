# tool-support-revision

- Bytes hash matches the symbol contract → tests/cases/bytes_hash.rs::bytes_hash_matches_the_symbol_contract
- Catch up syncs the root once and swallows a sync error → tests/cases/catch_up.rs::catch_up_syncs_the_root_once_and_swallows_a_sync_error
- Moved files lists the used files changed since the recorded revision → tests/cases/moved_files.rs::moved_files_lists_the_used_files_changed_since_the_recorded_revision
- Revision moved reports a head that differs from the top layers record → tests/cases/revision_moved.rs::revision_moved_reports_a_head_that_differs_from_the_top_layers_record
- No record or a missing recorded path is stale → tests/stale.rs::checks_current_bytes_even_at_the_same_size_and_time
- Matching content is current even when metadata differs → tests/stale.rs::checks_current_bytes_even_at_the_same_size_and_time
- Same-size edits with the same timestamp are stale → tests/stale.rs::checks_current_bytes_even_at_the_same_size_and_time
- A file one byte above the limit hashes the oversize stamp → tests/stale.rs::oversize_hash_uses_the_stamp
- Dangling symlinks are unreadable, while missing path components are stale → tests/stale.rs::dangling_link_is_unreadable_but_a_removed_parent_is_stale
- is_stale reports an absent record or missing entry → tests/stale.rs::content_and_presence
- is_stale compares lossily decoded text even when timestamps and sizes agree → tests/stale.rs::content_and_presence
- is_stale skips a dangling link and an unreadable directory → tests/stale.rs::content_and_presence
- is_stale compares the oversize stamp above the indexing limit → ../tessera-tools/tests/tools/features.rs::xiu
