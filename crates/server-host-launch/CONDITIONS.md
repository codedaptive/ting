# server-host-launch

- A live holder that answers or is still starting is the server → tests/contracts/judge_lock_holder.rs::a_live_holder_that_answers_or_is_still_starting_is_the_server
- A dead or unreadable holder is stale → tests/contracts/judge_lock_holder.rs::a_dead_or_unreadable_holder_is_stale
- A live pid that does not answer or a copied record is disproved → tests/contracts/judge_lock_holder.rs::a_live_pid_that_does_not_answer_or_a_copied_record_is_disproved
- No lock a copied lock or a dead holder is not running → tests/contracts/stop_server.rs::no_lock_a_copied_lock_or_a_dead_holder_is_not_running
- A live holder that does not answer as the server is left alone → tests/contracts/stop_server.rs::a_live_holder_that_does_not_answer_as_the_server_is_left_alone
