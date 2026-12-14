# Conditions

- timeout → retain the waiting catch-up: tests/requests.rs::a_timed_out_catch_up_runs_later_and_a_new_call_joins_the_waiting_job
- later request → join that job: tests/requests.rs::a_timed_out_catch_up_runs_later_and_a_new_call_joins_the_waiting_job
- unrecognized database → refuse initialization and preserve bytes: tests/requests.rs::init_refuses_a_non_index_without_changing_the_file_or_keeping_the_writer_lock
- refusal → release writer lock: tests/requests.rs::init_refuses_a_non_index_without_changing_the_file_or_keeping_the_writer_lock
- rejected paths → do not schedule a rescan: tests/requests.rs::rejected_paths_never_queue_a_full_rescan
- remove named index → preserve default and registration: tests/requests.rs::removing_a_named_index_leaves_the_default_and_the_registration_intact
