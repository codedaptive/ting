# Conditions

- out-of-order results → deliver in input order: tests/ordered.rs::the_sink_gets_every_result_in_item_order_whatever_finishes_first
- blocked sink → stay within the window: tests/ordered.rs::no_more_than_the_window_is_ever_held_ahead_of_the_sink
- sink returns false → stop taking results: tests/ordered.rs::a_sink_that_says_stop_ends_the_pool_early
- worker panic → propagate to caller: tests/ordered.rs::a_panic_in_the_work_is_raised_again_instead_of_hanging
- one budget → report late: tests/budget.rs::positive_budget_fires_late_and_abandonment_at_one_and_three_times_budget
- three budgets → substitute the abandonment value: tests/budget.rs::positive_budget_fires_late_and_abandonment_at_one_and_three_times_budget
- following work → complete in order: tests/budget.rs::positive_budget_fires_late_and_abandonment_at_one_and_three_times_budget
- blocked head → report each later arrival once: tests/timeout.rs::arrivals_pulse_while_head_is_blocked_but_never_for_the_head
- head result → no arrival pulse: tests/timeout.rs::arrivals_pulse_while_head_is_blocked_but_never_for_the_head
- zero budget → one budget lookup then late and abandoned in order: tests/timeout.rs::zero_budget_abandons_blocked_work_and_drops_its_late_result
- abandoned work → discard late result: tests/timeout.rs::zero_budget_abandons_blocked_work_and_drops_its_late_result
- watched worker panic → propagate original payload: tests/timeout.rs::a_worker_panic_is_raised_again
