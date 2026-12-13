# Project registry

## Paths and records

- registry_dir places projects below the state directory → tests/boundaries.rs::paths_and_records
- record_path uses the first sixteen SHA-256 digits of the root, including an empty root → tests/boundaries.rs::paths_and_records
- layer_path uses the same key under project-layers → tests/boundaries.rs::paths_and_records
- parse_record returns a complete matching record → tests/boundaries.rs::paths_and_records
- A different root or a non-object returns None → tests/boundaries.rs::paths_and_records
- Missing commonDir, null or mistyped nonce and malformed JSON are skipped → tests/listing.rs::listing_accepts_absent_nonce_and_skips_invalid_records
- list_registered_projects accepts null commonDir and absent nonce → tests/listing.rs::listing_accepts_absent_nonce_and_skips_invalid_records
- A missing or inaccessible directory gives an empty list → tests/listing.rs::listing_missing_or_unreadable_directory_is_empty
- Only JSON records appear, sorted by root → tests/listing.rs::listing_ignores_non_json_and_sorts_by_root
- registered_project_of reads the current record by canonical root → tests/boundaries.rs::missing_broken_and_pinned_records
- Missing and malformed records give None → tests/boundaries.rs::missing_broken_and_pinned_records
- merge_record starts with zero flags and the supplied time → tests/boundaries.rs::paths_and_records
- A new root, directory or nonce replaces its field while the first time and seed bit survive → tests/registration.rs::metadata_updates
- Omitted metadata and an empty nonce preserve the previous values → tests/lifecycle.rs::repinning_and_reregistration_preserve_the_seed_and_original_registration

## Locks

- is_stale_record_lock treats a dead or own PID as stale immediately → tests/boundaries.rs::lock_boundaries
- Another live PID stays current at any age → tests/boundaries.rs::lock_boundaries
- Empty, zero, negative, nonnumeric and overflowing PIDs expire strictly after ten seconds → tests/boundaries.rs::lock_boundaries
- next_pause doubles from zero through 50 ms and caps at 100 ms → tests/boundaries.rs::lock_boundaries
- with_record_lock recovers a stale lock and leaves a replacement untouched → tests/lifecycle.rs::recovery_replaces_a_stale_lock_but_leaves_a_new_owners_lock_alone
- A held lock with zero wait refuses the callback → tests/lifecycle.rs::recovery_replaces_a_stale_lock_but_leaves_a_new_owners_lock_alone
- A live owner causes a timeout naming the unchanged lock → tests/lifecycle.rs::rit_a_lock_a_live_other_process_holds_is_an_error_and_is_left_byte_for_byte
- Registry creation failure propagates through locking, registration, pin, unpin and removal → tests/registration.rs::registry_io_errors

## Registration and layers

- register_project without a base preserves existing flags → tests/lifecycle.rs::repinning_and_reregistration_preserve_the_seed_and_original_registration
- An overlay without a base or a base without a kind fails with InvalidInput → tests/boundaries.rs::invalid_registration_does_not_replace_a_layer
- A broken layer excludes copy-in and blocks explicit registration → tests/boundaries.rs::invalid_registration_does_not_replace_a_layer
- Registration without layer options leaves a broken layer untouched → tests/boundaries.rs::invalid_registration_does_not_replace_a_layer
- project_layer_of returns the original layer even after a refused base change → tests/lifecycle.rs::replacing_an_index_rolls_back_a_failed_drop_and_fixes_the_base_after_success
- A layer naming another root is unreadable → tests/registration.rs::rejects_unrelated_and_unreadable_bases
- A missing layer returns None → tests/lifecycle.rs::settlement_refuses_a_changed_record_and_removes_an_unchanged_layer_with_its_record
- copy_in_applies requires a missing layer file → tests/registration.rs::seeded_index_is_discarded_once
- register_project_with writes the first layer before discarding a seed → tests/registration.rs::seeded_index_is_discarded_once
- A failed overlay discard rolls back the layer and leaves registration unwritten → tests/lifecycle.rs::replacing_an_index_rolls_back_a_failed_drop_and_fixes_the_base_after_success
- A repeat skips discard and cannot change kind → tests/registration.rs::seeded_index_is_discarded_once
- register_project_over rejects self, a missing folder and a cycle through the root → tests/boundaries.rs::checked_bases
- A non-working copy, nested folder or different store is invalid → tests/registration.rs::rejects_unrelated_and_unreadable_bases
- An unavailable VCS returns Other without registration → tests/registration.rs::rejects_unrelated_and_unreadable_bases
- A corrupt base chain fails without a layer or record → tests/registration.rs::rejects_unrelated_and_unreadable_bases
- register_project_over_with accepts a sibling and retains an unseeded index → tests/boundaries.rs::checked_bases
- An existing layer needs no new base check → tests/registration.rs::seeded_index_is_discarded_once

## Pins and settlement

- pin_project creates or repairs a record and repeated pins are idempotent → tests/boundaries.rs::missing_broken_and_pinned_records
- unpin_project clears just the pin bit → tests/lifecycle.rs::repinning_and_reregistration_preserve_the_seed_and_original_registration
- Unpinning an absent or malformed record gives None → tests/boundaries.rs::missing_broken_and_pinned_records
- unregister_project removes the layer with the record → tests/registration.rs::seeded_index_is_discarded_once
- An absent record returns false → tests/boundaries.rs::missing_broken_and_pinned_records
- settle_project_if_unchanged skips a malformed record as Changed → tests/boundaries.rs::missing_broken_and_pinned_records
- A changed or missing record skips the decision and reports Changed or Gone → tests/lifecycle.rs::settlement_refuses_a_changed_record_and_removes_an_unchanged_layer_with_its_record
- Keep and errors preserve the record → tests/boundaries.rs::missing_broken_and_pinned_records
- UpdateCommonDir preserves the layer → tests/lifecycle.rs::settlement_refuses_a_changed_record_and_removes_an_unchanged_layer_with_its_record
- Remove drops both record and layer → tests/lifecycle.rs::settlement_refuses_a_changed_record_and_removes_an_unchanged_layer_with_its_record

## Liveness and teardown

- judge_root skips VCS when the root is absent → tests/boundaries.rs::sweep_retries_a_failed_release
- A listed root can recover its common directory → ../tessera-sync/tests/sync/builder_teardown/liveness.rs::zit_live_worktree_settles_missing_common_dir
- An unlisted directory is gone → ../tessera-sync/tests/sync/builder_teardown/removal.rs::zit_unlisted_directory_is_unregistered
- An indeterminate root survives without release → ../tessera-sync/tests/sync/builder_teardown/liveness.rs::zit_indeterminate_root_is_kept_without_release
- sweep_worktrees reports a release failure and retries the pinned root → tests/boundaries.rs::sweep_retries_a_failed_release
- tear_down_root returns false after removal → tests/boundaries.rs::sweep_retries_a_failed_release
- Registration changes during release preserve the record → ../tessera-sync/tests/sync/builder_teardown/release.rs::zit_registration_changed_during_release_is_kept
- A restored worktree survives the second check → ../tessera-sync/tests/sync/builder_teardown/release.rs::zit_worktree_restored_during_release_is_kept
- A matching seed is deleted → ../tessera-sync/tests/sync/builder_teardown/removal.rs::zit_matching_seed_is_released_deleted_and_unregistered
- Another seed survives removal → ../tessera-sync/tests/sync/builder_teardown/removal.rs::zit_different_seed_nonce_leaves_index
- An unseeded index survives removal → ../tessera-sync/tests/sync/builder_teardown/removal.rs::zit_unseeded_index_is_left_when_unregistered
