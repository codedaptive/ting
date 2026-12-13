# resolve-store-parallel

- store_writer binds the row-id transaction to its own read handle and passes the graph commit contract → tests/commit.rs::commit_resolution
- resolve_store_references_parallel with independent readers matches sequential edge and reference rows → tests/parallel.rs::parallel_batches_persist_the_same_edges_and_failures_as_sequential_resolution
- Pooled progress is strictly increasing in steps of at most 100 and finishes at the total → tests/parallel.rs::parallel_batches_persist_the_same_edges_and_failures_as_sequential_resolution
