# server-host-housekeeping

- After pass runs once after all releases → tests/contracts/pass.rs::after_pass_runs_once_after_all_releases
- A panicking after pass does not unwind out of the pass → tests/contracts/pass.rs::a_panicking_after_pass_does_not_unwind_out_of_the_pass
- Open without a hold is retried on the next pass → tests/contracts/pins.rs::open_without_a_hold_is_retried_on_the_next_pass
- Stop while ensure blocks releases a late hold → tests/contracts/pins.rs::stop_while_ensure_blocks_releases_a_late_hold
- Idle close keeps registry pin and closes unpinned peer → tests/contracts/pins.rs::idle_close_keeps_registry_pin_and_closes_unpinned_peer
- An interval runs the pass again and again until stop → tests/contracts/timer.rs::an_interval_runs_the_pass_again_and_again_until_stop
