# Conditions

- read-only store → failure: tests/sync.rs::a_store_error_comes_back_classified
- named changes → apply given scope: tests/sync.rs::syncs_the_named_paths_with_the_given_scope_and_a_rescan_whole
- rescan → discover whole tree: tests/sync.rs::syncs_the_named_paths_with_the_given_scope_and_a_rescan_whole
- unreported addition → ignore until rescan: tests/sync.rs::syncs_the_named_paths_with_the_given_scope_and_a_rescan_whole
- addition in a mixed batch → store the new file: tests/sync.rs::mixed_changes_replace_only_the_named_rows
- edit in a mixed batch → replace the old definition: tests/sync.rs::mixed_changes_replace_only_the_named_rows
- deletion in a mixed batch → remove the file and its nodes: tests/sync.rs::mixed_changes_replace_only_the_named_rows
- unnamed deletion → keep the stored file: tests/sync.rs::mixed_changes_replace_only_the_named_rows
