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
- apply Ignore excludes the matching folder: ../vcs-contract/tests/contract/main.rs::in_memory
- apply LeaveOut hides a tracked path without deleting the index entry: ../vcs-contract/tests/contract/main.rs::in_memory
- apply BrokenMarker marks an unreadable checkout even without a tree: ../vcs-contract/tests/contract/main.rs::in_memory
