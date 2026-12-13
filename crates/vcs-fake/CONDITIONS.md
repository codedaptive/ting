# In-memory checkout

The [repository contract](../vcs-contract/CONDITIONS.md) covers the Vcs methods.
The steps below supply filesystem changes between calls.

- apply Write creates a file in the working tree: tests/model.rs::commit_reads_the_index_and_branches_keep_separate_heads
- apply Write after staging leaves the previous text in the commit: tests/model.rs::commit_reads_the_index_and_branches_keep_separate_heads
- apply Link starts from committed files: tests/model.rs::commit_reads_the_index_and_branches_keep_separate_heads
- linked edits cannot advance the original head: tests/model.rs::commit_reads_the_index_and_branches_keep_separate_heads
- apply Remove followed by staging deletes a file: tests/model.rs::commit_reads_the_index_and_branches_keep_separate_heads
- divergent commits have a common parent: tests/model.rs::commit_reads_the_index_and_branches_keep_separate_heads
- distance between two children counts both sides: tests/model.rs::commit_reads_the_index_and_branches_keep_separate_heads
- apply outside a checkout → NotAWorkingCopy: tests/model.rs::invalid_steps_do_not_create_files
- apply LeaveOut on an untracked path → failure without a new file: tests/model.rs::invalid_steps_do_not_create_files
- apply Ignore excludes the matching folder: tests/contract.rs::in_memory
- apply LeaveOut hides a tracked path without deleting the index entry: tests/contract.rs::in_memory
- apply BrokenMarker marks an unreadable checkout even without a tree: tests/contract.rs::in_memory
- apply Tag pins the commit as HEAD moves: tests/contract.rs::in_memory
- apply Orphan starts a separate history: tests/contract.rs::in_memory
- apply Fail can make an existing checkout unavailable: tests/contract.rs::unavailable_and_stopped
- apply Fail preserves the stop reason and lock list: tests/contract.rs::unavailable_and_stopped
- an empty model reports NotAWorkingCopy: tests/model.rs::invalid_steps_do_not_create_files
- tag before first commit → error: tests/model.rs::invalid_steps_do_not_create_files
- failed writes do not change the index: tests/model.rs::failures_are_local_to_the_operation_and_directory
- another checkout remains available: tests/model.rs::failures_are_local_to_the_operation_and_directory
- a failed patch still supplies changed paths: tests/model.rs::failures_are_local_to_the_operation_and_directory
- a failed last-revision read leaves other diffs available: tests/model.rs::failures_are_local_to_the_operation_and_directory
- missing commondir leaves an incomplete link: tests/model.rs::checkout_metadata_changes_independently_of_the_store
- redirecting commondir changes the marker: tests/model.rs::checkout_metadata_changes_independently_of_the_store
- removed checkout remains listed without its revision: tests/model.rs::checkout_metadata_changes_independently_of_the_store
- bare store has no working trees: tests/model.rs::checkout_metadata_changes_independently_of_the_store
- WriteRaw preserves undecodable path bytes: tests/model.rs::raw_names_and_unicode_order_are_preserved
- uncommitted names sort by UTF-16 code units: tests/model.rs::raw_names_and_unicode_order_are_preserved
- file contents have Git blob ids: tests/model.rs::raw_names_and_unicode_order_are_preserved
