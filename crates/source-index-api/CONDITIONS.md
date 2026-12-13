# Changes since indexing

- count on an empty index and tree → zero: ../repo-state-freshness/tests/contract.rs::index_changes
- measure on an empty index and tree → zero: ../repo-state-freshness/tests/contract.rs::index_changes
- count after add, edit and deletion → one of each: ../repo-state-freshness/tests/contract.rs::index_changes
- count with zero budget → still complete: ../repo-state-freshness/tests/contract.rs::index_changes
- measure within deadline → same counts: ../repo-state-freshness/tests/contract.rs::index_changes
- measure with zero budget → unknown: ../repo-state-freshness/tests/contract.rs::index_changes
- count after unlinking the open index uses its live connection: ../repo-state-freshness/tests/counts.rs::inline_reads_the_open_connection_while_the_worker_reports_a_missing_index
- measure on a removed index returns the original missing-index error: ../repo-state-freshness/tests/counts.rs::inline_reads_the_open_connection_while_the_worker_reports_a_missing_index
