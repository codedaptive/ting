# tool-support-folder

- Append partial index sign adds the sign last only to a partial folders success → tests/cases/append_partial_index_sign.rs::append_partial_index_sign_adds_the_sign_last_only_to_a_partial_folders_success
- Counts oversize source files only → tests/cases/size_exceeded_not_indexed_count.rs::counts_oversize_source_files_only
- Sparse checkout rejects bad tree states → tests/cases/sparse.rs::sparse_checkout_rejects_bad_tree_states
- Source files count as code and data files and ignored paths as data → tests/cases/stored_not_indexed_counts_source.rs::source_files_count_as_code_and_data_files_and_ignored_paths_as_data
- Partial check preserves pending error → tests/project_handle.rs::partial_check_preserves_pending_error
- Oversize Play routes and custom source extensions count as code → tests/cases/size_exceeded_not_indexed_count.rs::counts_oversize_source_files_only
- Oversize text and data files add nothing → tests/cases/size_exceeded_not_indexed_count.rs::counts_oversize_source_files_only
- Sparse git and jj listings count omitted sources and data separately → tests/unheld.rs::sparse_git_and_jj_count_only_unheld_paths
- Metadata read errors reach the caller → tests/cases/stored_not_indexed_counts_source.rs::source_files_count_as_code_and_data_files_and_ignored_paths_as_data
- Invalid or negative metadata counts add zero → tests/cases/stored_not_indexed_counts_source.rs::source_files_count_as_code_and_data_files_and_ignored_paths_as_data

- A plain folder has no unheld paths → tests/unheld.rs::sparse_git_and_jj_count_only_unheld_paths
- A full checkout has no omitted paths → tests/unheld.rs::sparse_git_and_jj_count_only_unheld_paths
- A tracked absent path lies outside the sparse checkout → tests/unheld.rs::sparse_git_and_jj_count_only_unheld_paths
- A present or untracked path is never outside → tests/unheld.rs::sparse_git_and_jj_count_only_unheld_paths
- Malformed jj state counts nothing → tests/unheld.rs::sparse_git_and_jj_count_only_unheld_paths
- A failed listing counts nothing → tests/unheld.rs::sparse_git_and_jj_count_only_unheld_paths
