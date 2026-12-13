# resolve-store-results

- plan_chunks splits long runs between distinct call sites → tests/plan_chunks.rs::long_runs_split_only_between_sites
- Adjacent or separated references to a site remain together even with different names → tests/plan_chunks.rs::long_runs_split_only_between_sites
- A short preceding run may share the first chunk → tests/plan_chunks.rs::long_runs_split_only_between_sites
- No references give no chunks → tests/plan_chunks.rs::zero_size_and_missing_paths_preserve_sites
- A zero limit behaves as one and missing paths group together → tests/plan_chunks.rs::zero_size_and_missing_paths_preserve_sites
- A batch at its limit fits one chunk → tests/plan_chunks.rs::zero_size_and_missing_paths_preserve_sites
- add_stats adds totals and merges repeated and distinct method names → tests/plan_chunks.rs::stats_add_totals_and_merge_each_method
- Adding an empty batch changes nothing → tests/plan_chunks.rs::stats_add_totals_and_merge_each_method
