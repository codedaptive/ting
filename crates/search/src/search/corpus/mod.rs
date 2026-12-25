mod build_base;
mod doc_row;
mod doc_tier;
mod insert_rows_chunked;
mod match_parameters;
mod merge_window;
mod oldest_readable_search_schema_version;
mod postings_rows;
mod read_search_meta;
mod reader;
mod remove_base_files;
mod row_int;
mod row_text;
mod search_kit_id;
mod search_meta;
mod search_schema;
mod search_schema_version;
pub mod search_sidecar_path;
mod sidecar_not_utf8_text;
mod sidecar_opening_text;
mod sidecar_storage;
mod unsynced_shard;
mod write_search_meta;
mod writer;
pub use reader::PhraseMatches;
pub use reader::SearchReader;
pub use search_sidecar_path::search_sidecar_path;
pub use writer::SearchWriter;
#[cfg(test)]
mod build_base_tests;
#[cfg(test)]
mod corpus_test_support;
#[cfg(test)]
mod doc_row_tests;
#[cfg(test)]
mod insert_rows_chunked_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod merge_window_tests;
#[cfg(test)]
mod postings_rows_tests;
#[cfg(test)]
mod remove_base_files_tests;
#[cfg(test)]
mod row_int_tests;
#[cfg(test)]
mod row_text_tests;
#[cfg(test)]
mod search_schema_tests;
#[cfg(test)]
mod search_sidecar_path_tests;
#[cfg(test)]
mod sidecar_not_utf8_text_tests;
#[cfg(test)]
mod sidecar_opening_text_tests;
#[cfg(test)]
mod sidecar_storage_tests;
#[cfg(test)]
mod unsynced_shard_tests;
