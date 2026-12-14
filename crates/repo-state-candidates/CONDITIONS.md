# repo-state-candidates

- Ordered candidates retain history → tests/reconcile.rs::merging_keeps_one_sorted_entry_per_path_with_its_index_history
- Discovery duplicates collapse → tests/reconcile.rs::merging_keeps_one_sorted_entry_per_path_with_its_index_history
- Removed entries retain their previous hash → tests/reconcile.rs::merging_keeps_one_sorted_entry_per_path_with_its_index_history

- Count only discovered files → tests/reconcile.rs::a_full_scan_counts_only_discovered_files_and_carries_no_stat_shortcuts
- Carry tracked paths missed by discovery → tests/reconcile.rs::a_full_scan_counts_only_discovered_files_and_carries_no_stat_shortcuts
- Full scans omit stat shortcuts → tests/reconcile.rs::a_full_scan_counts_only_discovered_files_and_carries_no_stat_shortcuts
