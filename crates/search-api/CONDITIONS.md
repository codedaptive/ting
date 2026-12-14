# Project search

Both implementations run the checks in `contracts::reads` with the same function
definition, a live segment vocabulary and no full-text sidecar.

- search_nodes returns the requested live definition with a finite score → src/contracts.rs::reads
- search_nodes respects a zero result limit → src/contracts.rs::reads
- search_nodes excludes a definition of another kind → src/contracts.rs::reads
- search_nodes_js_limit accepts an integral JavaScript limit → src/contracts.rs::reads
- search_nodes_js_limit_raw_kind accepts a matching lowercase kind → src/contracts.rs::reads
- search_nodes_js_limit_raw_kind does not silently admit an unknown case variant → src/contracts.rs::reads
- context_search_nodes restricts definitions by kind → src/contracts.rs::reads
- context_exact_matches finds the named definition → src/contracts.rs::reads
- context_exact_matches returns no rows for no names → src/contracts.rs::reads
- segment_matches respects a zero limit → src/contracts.rs::reads
- segment_matches returns a verified definition for two matching words → src/contracts.rs::reads
- context_segment_seeds returns the verified name for the prose query → src/contracts.rs::reads
- has_sidecar is false without a full-text index → src/contracts.rs::reads
- unseen_explore_names cannot prove absence without full text → src/contracts.rs::reads
- deprioritized_paths is absent without configured ranking rules → src/contracts.rs::reads
- project_name_tokens excludes unrelated words → src/contracts.rs::reads
- is_name_segment_vocab_empty is false after indexing a two-part name → src/contracts.rs::reads
- explore_miss_diagnostics distinguishes known and missing query words → src/contracts.rs::reads
- explore_miss_diagnostics reports unavailable full text → src/contracts.rs::reads
- search_nodes_js_limit rejects NaN for a matching text query without a sidecar → src/contracts.rs::reads
- search_nodes_js_limit_raw_kind still checks a fractional limit when the kind is unknown → src/contracts.rs::reads
- segment_matches cannot seed from one word occurring in just one name → src/contracts.rs::reads

- has_sidecar reports a populated text index → src/contracts.rs::indexed
- project_name_tokens contains the package name → src/contracts.rs::indexed
- Unrelated words are absent from name tokens → src/contracts.rs::indexed
- An exact name is never unseen → src/contracts.rs::indexed
- A word in documentation is visible to unseen_explore_names → src/contracts.rs::indexed
- A repeated absent name is reported once → src/contracts.rs::indexed
- An empty name is skipped → src/contracts.rs::indexed
- Diagnostics distinguish full-text evidence from missing words → src/contracts.rs::indexed
- Text search finds the documented definition → src/contracts.rs::indexed
