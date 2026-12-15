# search-reader

- A missing sidecar is no sidecar and is not created → tests/cases/admission.rs::a_missing_sidecar_is_no_sidecar_and_is_not_created
- A sidecar with no corpus yet is no sidecar → tests/cases/admission.rs::a_sidecar_with_no_corpus_yet_is_no_sidecar
- A sidecar of another version is no sidecar → tests/cases/admission.rs::a_sidecar_of_another_version_is_no_sidecar
- A zero length sidecar beside a wal is an error and its wal is kept → tests/cases/admission.rs::a_zero_length_sidecar_beside_a_wal_is_an_error_and_its_wal_is_kept
- Legacy stamps and postings survive migration without becoming content stamps → tests/cases/migration.rs::legacy_stamps_and_postings_survive_migration_without_becoming_content_stamps
- Every token must match and only the last is a prefix → tests/cases/phrases.rs::every_token_must_match_and_only_the_last_is_a_prefix
- Synced files answer from the delta and their old nodes drop out → tests/cases/phrases.rs::synced_files_answer_from_the_delta_and_their_old_nodes_drop_out
- A batch replays in order and a moved id has only one live posting → tests/cases/phrases.rs::a_batch_replays_in_order_and_a_moved_id_has_only_one_live_posting
- The totals follow rebuilds and syncs → tests/cases/revisions.rs::the_totals_follow_rebuilds_and_syncs
- The reader sees each stamp with or without a new generation → tests/cases/revisions.rs::the_reader_sees_each_stamp_with_or_without_a_new_generation
- A discarded sidecar vouches for no revision → tests/cases/revisions.rs::a_discarded_sidecar_vouches_for_no_revision
- A prefix expands to every term it starts and no other → tests/cases/vocabulary.rs::a_prefix_expands_to_every_term_it_starts_and_no_other
- Base and delta terms join once each in order → tests/cases/vocabulary.rs::base_and_delta_terms_join_once_each_in_order
- A term only a replaced delta node held no longer expands → tests/cases/vocabulary.rs::a_term_only_a_replaced_delta_node_held_no_longer_expands
- The persisted reader satisfies the shared corpus contract → tests/contracts.rs::postings
