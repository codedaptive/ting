# Index settings and progress

- with_cancel_mirror sets a preset flag before work → tests/options.rs::cancellation_reaches_the_token_before_work_and_again_before_return
- with_cancel_mirror checks a flag raised during work before returning → tests/options.rs::cancellation_reaches_the_token_before_work_and_again_before_return
- pool_shape uses four jobs per thread plus the batch when the window is zero → tests/options.rs::automatic_window_allows_a_write_batch_and_four_items_per_worker
- pool_shape respects an explicit window → tests/options.rs::automatic_window_allows_a_write_batch_and_four_items_per_worker
- IndexOptions::default leaves scan settings absent → tests/options.rs::explicit_scan_survives_option_cloning
- IndexOptions::clone retains explicit language mappings in the shared scan → tests/options.rs::explicit_scan_survives_option_cloning
- pool_shape chooses at least one automatic worker → tests/options.rs::explicit_scan_survives_option_cloning
- pool_shape reserves one slot for a zero batch → tests/options.rs::explicit_scan_survives_option_cloning
- with_cancel_mirror returns the result without setting a token when no flag is supplied → tests/options.rs::explicit_scan_survives_option_cloning
- IndexPhase::label gives human-readable labels except for storing → tests/options.rs::progress_and_initial_result
- IndexPhase::progress_name identifies all five phases → tests/options.rs::progress_and_initial_result
- elapsed_ms preserves zero and fractional milliseconds → tests/options.rs::progress_and_initial_result
- now_ms gives a positive millisecond timestamp on a post-epoch clock → tests/options.rs::progress_and_initial_result
- new_index_result preserves zero and maximum file counts and scan duration → tests/options.rs::progress_and_initial_result
- new_index_result starts with no outcomes, errors or resolution → tests/options.rs::progress_and_initial_result
