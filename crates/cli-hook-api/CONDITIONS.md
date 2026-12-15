# Prompt hook contracts

The real probes and engine in cli-host-engine, the index in cli-host-hook-index and their counterparts in cli-hook-fake run these suites.

- looks_like_project_root recognizes the workspace manifest: src/contracts.rs::probes
- looks_like_project_root rejects a missing directory: src/contracts.rs::probes
- is_initialized rejects the workspace with no index of its own: src/contracts.rs::probes
- is_initialized accepts the indexed child: src/contracts.rs::probes
- find_indexed_subproject_roots returns the one indexed child: src/contracts.rs::probes
- find_indexed_subproject_roots excludes the starting directory: src/contracts.rs::probes
- rebuild_in_progress returns false for an idle root: src/contracts.rs::engine
- open refuses an unknown root: src/contracts.rs::engine
- open gives a readable index for the registered root: src/contracts.rs::engine
- has_symbol matches the exact name: src/contracts.rs::index
- has_symbol rejects a proper prefix: src/contracts.rs::index
- segment_vocab_usable accepts populated vocabulary: src/contracts.rs::index
- segment_matches limits seven matches to six and retains the matching path: src/contracts.rs::index
- segment_matches returns no rows for unrelated words: src/contracts.rs::index
- explore names the requested symbol in a successful answer: src/contracts.rs::index
- close releases the caller’s share of the index: src/contracts.rs::index
