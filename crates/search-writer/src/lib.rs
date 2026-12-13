//! The writer half of the sidecar: `SearchWriter`, and the helpers only it uses (opening its
//! connections and looking at its sidecar read-only, running one transaction, holding and replaying a batch's calls,
//! checking the meta a batch began from, retiring a file's document rows, writing a rebuild's document rows and live
//! corpus totals). Postings
//! go through the Kit's public store and shard APIs; Tessera's rows go through PersistenceKit's `RowStore`, and its
//! transactions through `Storage::transaction`.

mod admit_writer_sidecar;
mod batch_op;
mod build_base;
mod replay_batch;
mod retire_docs;
mod run_in_transaction;
pub mod search_sink;
mod search_writer;
mod search_writer_commit;
mod search_writer_compact;
mod search_writer_rebuild_with_progress;
mod search_writer_sink;
mod search_writer_stamp;
mod search_writer_stamped;
mod wal;
mod write_base_tables;
mod writer_handles;
pub use search_sink::SearchSink;
pub use search_writer::SearchWriter;
