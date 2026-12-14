# Conditions

- build panic → fail waiting requests: tests/runner.rs::a_panicking_build_fails_its_waiters_and_the_runner_finishes_the_next_job
- next job after panic → finish normally: tests/runner.rs::a_panicking_build_fails_its_waiters_and_the_runner_finishes_the_next_job
- another process building → report contention: tests/runner.rs::rit_a_build_another_process_is_running_is_contention_not_a_failed_build
