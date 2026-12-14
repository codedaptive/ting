# Index job metadata

- mark_copied_in sets the copy mark → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- begin_index_job marks an incomplete job → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- own_completion reads the incomplete mark → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- finish_index_job_removing rejects a reserved key → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- Setting and removing one key fails atomically → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- Failure preserves the previous write count → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- A successful finish removes only the requested metadata → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- record_finished_job increments the write count → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- A finished job clears the copy mark → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- A successful job records completion → tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks
- completion starts unrecorded → tests/finish.rs::catch_up_preserves_the_job_count
- write_count starts at zero → tests/finish.rs::catch_up_preserves_the_job_count
- record_caught_up writes the new revision metadata → tests/finish.rs::catch_up_preserves_the_job_count
- Catch-up clears the copy mark → tests/finish.rs::catch_up_preserves_the_job_count
- Catch-up leaves the job count unchanged → tests/finish.rs::catch_up_preserves_the_job_count
- completion detects a started job → tests/finish.rs::catch_up_preserves_the_job_count
- completion detects a finished job → tests/finish.rs::catch_up_preserves_the_job_count
