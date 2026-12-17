# Retaining graph read failures

- ReadErrors::take starts empty → tests/reads.rs::reads_keep_the_first_failure_until_taken
- ReadErrors::keep returns a successful value → tests/reads.rs::reads_keep_the_first_failure_until_taken
- A failed read yields its type default → tests/reads.rs::reads_keep_the_first_failure_until_taken
- Later errors and successes leave the first failure intact → tests/reads.rs::reads_keep_the_first_failure_until_taken
- take clears the failure and permits another → tests/reads.rs::reads_keep_the_first_failure_until_taken
