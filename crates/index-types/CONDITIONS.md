# Index options and run helpers

The [shared values](../index-data/CONDITIONS.md) define phases, progress and the results.

- IndexOptions::default leaves scan settings absent → tests/options.rs::explicit_scan_survives_option_cloning
- IndexOptions::clone retains explicit language mappings in the shared scan → tests/options.rs::explicit_scan_survives_option_cloning
- new_index_result preserves zero, ordinary and maximum discovery counts and their scan times → tests/options.rs::times_and_initial_counts
- A new result has zero row and outcome counts, no errors, warnings or skip summary and no resolution → tests/options.rs::times_and_initial_counts
- elapsed_ms returns zero for no elapsed time → tests/options.rs::times_and_initial_counts
- elapsed_ms preserves fractional milliseconds → tests/options.rs::times_and_initial_counts
- now_ms returns the system clock in milliseconds since the epoch → tests/options.rs::times_and_initial_counts
- pool_shape uses available parallelism minus one, with at least one worker → tests/options.rs::automatic_pool_and_minimum_batch
- Zero batch size contributes one slot → tests/options.rs::automatic_pool_and_minimum_batch
- Explicit workers use a four-per-worker window plus the batch → tests/options.rs::automatic_window_allows_a_write_batch_and_four_items_per_worker
- An explicit nonzero window wins → tests/options.rs::automatic_window_allows_a_write_batch_and_four_items_per_worker
- with_cancel_mirror without a flag runs once and returns the answer → tests/options.rs::no_flag_runs_once_and_preserves_the_token
- No flag leaves either initial token state unchanged → tests/options.rs::no_flag_runs_once_and_preserves_the_token
- A preset flag sets the token before work → tests/options.rs::cancellation_reaches_the_token_before_work_and_again_before_return
- A flag set during work reaches the token by return → tests/options.rs::cancellation_reaches_the_token_before_work_and_again_before_return
