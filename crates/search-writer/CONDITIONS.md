# search-writer

- Only writes create the sidecar and only commit creates the delta → tests/batches.rs::only_writes_create_the_sidecar_and_only_commit_creates_the_delta
- A future format is refused even if it appeared after open → tests/batches.rs::a_future_format_is_refused_even_if_it_appeared_after_open
- A content stamp is committed with the batch and plain stamps clear its basis → tests/batches.rs::a_content_stamp_is_committed_with_the_batch_and_plain_stamps_clear_its_basis
- Invalid stamps never create or overwrite a revision → tests/batches.rs::invalid_stamps_never_create_or_overwrite_a_revision
- Begin abandons pending stamps but compact preserves an open batch → tests/batches.rs::begin_abandons_pending_stamps_but_compact_preserves_an_open_batch
- A concurrent commit rejects and ends the stale batch → tests/batches.rs::a_concurrent_commit_rejects_and_ends_the_stale_batch
- Discard removes the tiers and allows a fresh start → tests/batches.rs::discard_removes_the_tiers_and_allows_a_fresh_start
- A delta past two percent but under the floor needs none → tests/compaction.rs::a_delta_past_two_percent_but_under_the_floor_needs_none
- A delta past the floor and two percent needs one until compacted → tests/compaction.rs::a_delta_past_the_floor_and_two_percent_needs_one_until_compacted
- Retired rows count toward the bound → tests/compaction.rs::retired_rows_count_toward_the_bound
- A large rebuild reports progress before publishing the base → tests/compaction.rs::a_large_rebuild_reports_progress_before_publishing_the_base
- Rebuild with progress defaults to one rebuild and never calls progress → tests/sink.rs::rebuild_with_progress_defaults_to_one_rebuild_and_never_calls_progress
- A sink on the defaults keeps no stamp → tests/sink.rs::a_sink_on_the_defaults_keeps_no_stamp
