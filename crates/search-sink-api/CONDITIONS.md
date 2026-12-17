# SearchSink

The tests in search-writer, search-sink-fake, index-search and tessera-sync call the same suite with fresh sinks.

- keeps_stamp identifies whether a sink persists revision markers → src/contracts.rs::check
- stamped and stamped_content_revision start empty → src/contracts.rs::check
- rebuild accepts an empty index → src/contracts.rs::check
- rebuild_with_progress accepts an empty index with a supplied callback → src/contracts.rs::check
- begin opens each batch after a rebuild or commit → src/contracts.rs::check
- replace_file accepts a file with no nodes → src/contracts.rs::check
- remove_file accepts a previously replaced path in the same batch → src/contracts.rs::check
- stamp_content_revision remains invisible before commit → src/contracts.rs::check
- commit publishes the content revision to both reads on durable sinks → src/contracts.rs::check
- stamp and commit replace the plain revision and clear the content marker → src/contracts.rs::check
- Sinks without persistent stamps report no content marker → src/contracts.rs::check
- discard succeeds after commit and clears durable stamps → src/contracts.rs::check
- Default progress handling rebuilds once without calling the callback → ../search-sink-fake/tests/contract.rs::rebuild_with_progress_defaults_to_one_rebuild_and_never_calls_progress
- Failure during a write or read reaches the caller → ../search-sink-fake/tests/contract.rs::refused_writes
- The writer refuses out-of-range stamps without publishing them → ../search-writer/tests/batches.rs::invalid_stamps_never_create_or_overwrite_a_revision
