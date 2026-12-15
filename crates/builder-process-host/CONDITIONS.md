# Conditions

- live owner → preserve pid and withhold ready: tests/pipes.rs::a_live_foreign_builder_keeps_its_pid_file_and_the_new_process_never_sends_ready
- signal at close → override normal pipe grace: tests/pipes.rs::a_signal_observed_at_close_overrides_the_normal_pipe_grace
- stale pid → replace: tests/pipes.rs::a_stale_pid_is_replaced_and_a_busy_queue_refuses_startup_without_leaking_the_lock
- busy queue → fail startup and release lock: tests/pipes.rs::a_stale_pid_is_replaced_and_a_busy_queue_refuses_startup_without_leaking_the_lock
- stop during queue wait → exit without ready: tests/pipes.rs::a_stop_interrupts_the_queue_wait_without_sending_ready
- invalid UTF-8 → replace invalid bytes and continue: tests/pipes.rs::bytes_that_are_not_utf8_are_replaced_and_reading_goes_on
- startup → ready before replies: tests/pipes.rs::ready_precedes_replies_and_eof_drains_even_the_unterminated_last_request
- EOF → process unterminated final request: tests/pipes.rs::ready_precedes_replies_and_eof_drains_even_the_unterminated_last_request
- replacement lock → leave it in place on drop: tests/pipes.rs::rit_a_lock_replaced_by_another_builder_is_not_removed_on_drop
