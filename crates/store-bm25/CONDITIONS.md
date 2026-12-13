# Search statistics

- prefix_upper_bound returns None for empty input → tests/prefix.rs::exclusive_unicode_bound
- prefix_upper_bound returns None for all maximum scalars → tests/prefix.rs::exclusive_unicode_bound
- prefix_upper_bound increments the final scalar → tests/prefix.rs::exclusive_unicode_bound
- prefix_upper_bound drops trailing maximum scalars → tests/prefix.rs::exclusive_unicode_bound
- prefix_upper_bound skips surrogate code points → tests/prefix.rs::exclusive_unicode_bound
- search_counts_pending and require_search_counts refuse unbuilt statistics → ../store-handle/tests/index/statistics.rs::pending_counts_refuse_reads_until_filled
- fill_search_counts builds totals and clears the flag → ../store-handle/tests/index/statistics.rs::pending_counts_refuse_reads_until_filled
- write_node_search_counts updates live terms after a replacement → ../store-handle/tests/index/statistics.rs::pending_counts_refuse_reads_until_filled
- delete_node_search_counts removes obsolete terms → ../store-handle/tests/index/statistics.rs::pending_counts_refuse_reads_until_filled
- clear_search_counts_pending removes the flag after migration and fill → ../store-handle/tests/index/migrations.rs::zit_bm25_populated_v2_open_keeps_flag_and_fill_builds_counts
- search_totals excludes shadowed documents → ../store/tests/contract.rs::stats_reads
- term_document_counts counts documents containing a term only once → ../store/tests/contract.rs::stats_reads
- prefix_document_counts handles empty prefixes and misses → ../store/tests/contract.rs::stats_reads
