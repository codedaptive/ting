# Conditions

- silent child → bound ensure and cleanup waits: tests/child.rs::a_silent_builder_cannot_hold_ensure_or_cleanup_open_forever
- malformed success → reject seed, cleanup and removal confirmation: tests/child.rs::invalid_success_payloads_cannot_confirm_seed_cleanup_or_removal
- progress → preserve order and request ownership: tests/child.rs::progress_is_delivered_in_order_only_to_the_request_that_owns_it
- quick failures → double the delay up to its cap: tests/child.rs::quick_failures_double_the_wait_up_to_the_maximum
- release → forget only that folder: tests/child.rs::release_forgets_only_the_selected_folders_freshness_including_a_late_push
- late notification → keep released folder forgotten: tests/child.rs::release_forgets_only_the_selected_folders_freshness_including_a_late_push
- restart → replay holds and builds with original folder and anchor: tests/child.rs::restart_replays_held_roots_and_builds_with_their_original_folder_and_anchor
- sync failure → distinguish contention, missing hold and other errors: tests/child.rs::sync_distinguishes_contention_a_missing_hold_and_a_generic_failure
