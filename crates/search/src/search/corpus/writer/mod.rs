//! The writer half of the sidecar: `SearchWriter`, one file per method, and the helpers only it uses (opening its
//! connections and looking at its sidecar read-only, running one transaction, holding and replaying a batch's calls,
//! checking the meta a batch began from, retiring a file's document rows, writing a rebuild's document rows and live
//! corpus totals). Postings
//! go through the Kit's public store and shard APIs; Tessera's rows go through PersistenceKit's `RowStore`, and its
//! transactions through `Storage::transaction`.

mod admit_writer_sidecar;
mod base_doc_rows;
mod batch_op;
mod check_begin_meta;
mod check_sidecar_version;
mod committed_meta;
mod delta_handles;
mod open_delta_handles;
mod open_writer_handles;
mod replay_batch;
mod retire_docs;
mod run_in_transaction;
mod search_writer;
mod search_writer_abort;
mod search_writer_begin;
mod search_writer_commit;
mod search_writer_compact;
mod search_writer_discard;
mod search_writer_handles;
mod search_writer_needs_compact;
mod search_writer_open;
mod search_writer_rebuild;
mod search_writer_rebuild_with_progress;
mod search_writer_remove_file;
mod search_writer_replace_file;
mod search_writer_sink;
mod search_writer_stamp;
mod search_writer_stamp_content_revision;
mod search_writer_stamped;
mod search_writer_stamped_content_revision;
mod transaction_failure;
mod unique_nodes;
mod write_base_tables;
mod write_stamp;
mod writer_busy_timeout;
mod writer_handles;
mod writer_handles_open_delta;
pub use search_writer::SearchWriter;
#[cfg(test)]
mod base_doc_rows_tests;
#[cfg(test)]
mod check_begin_meta_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod open_writer_handles_tests;
#[cfg(test)]
mod run_in_transaction_tests;
#[cfg(test)]
mod search_writer_abort_tests;
#[cfg(test)]
mod search_writer_begin_tests;
#[cfg(test)]
mod search_writer_commit_tests;
#[cfg(test)]
mod search_writer_compact_tests;
#[cfg(test)]
mod search_writer_discard_tests;
#[cfg(test)]
mod search_writer_handles_tests;
#[cfg(test)]
mod search_writer_needs_compact_tests;
#[cfg(test)]
mod search_writer_open_tests;
#[cfg(test)]
mod search_writer_rebuild_tests;
#[cfg(test)]
mod search_writer_remove_file_tests;
#[cfg(test)]
mod search_writer_replace_file_tests;
#[cfg(test)]
mod search_writer_sink_tests;
#[cfg(test)]
mod search_writer_stamp_tests;
#[cfg(test)]
mod search_writer_stamped_tests;
#[cfg(test)]
mod unique_nodes_tests;
