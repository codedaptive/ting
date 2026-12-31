pub(super) mod admitted_version;
pub(super) mod backend_error;
pub(super) mod bracket_error;
pub(super) mod change_counting_rows;
mod change_counting_rows_hold;
mod change_counting_rows_restore;
pub(super) mod change_counting_rows_row_store;
mod check_layer_name;
pub(super) mod check_recorded_name;
mod drop_unreadable_restored_key;
mod own_text;
mod recorded_text;
pub(super) mod read_identity;
pub(super) mod file_error;
pub(super) mod sync_folder;
pub(super) mod sync_file;
pub(super) mod read_store_file;
pub(super) mod store_file_record;
mod name_graph_branch;
mod open_graph_reader;
mod open_graph_reader_with;
mod open_status_graph_reader;
pub(super) mod write_identity_record;
pub(super) mod write_layers_below;
mod recorded_identity;
pub(super) mod close;
pub(super) mod connection;
pub(super) mod connection_open;
pub(super) mod connection_share;
pub(super) mod in_transaction;
pub(super) mod is_busy;
pub(super) mod is_content_table;
pub(super) mod is_file_stat_column;
pub(super) mod is_not_a_database;
pub(super) mod kit_admission;
pub(super) mod kit_configuration;
pub(super) mod kit_error;
pub(super) mod kit_key_refusal;
pub(super) mod kit_open_error;
mod kit_reader_storage;
pub(super) mod kit_refused_foreign_file;
pub(super) mod kit_storage;
pub(super) mod lock_connection;
pub(super) mod open_connection;
pub(super) mod open_connection_drop;
#[cfg(any(test, feature = "test-support"))]
pub(super) mod open_connections;
pub(super) mod open_layer_reader;
pub(super) mod open_layer_writer;
pub(super) mod open_reader;
pub(super) mod open_status_layer;
pub(super) mod open_status_reader;
pub(super) mod open_writer;
pub(super) mod open_writer_with_busy_timeout;
pub(super) mod path;
pub(super) mod reader_busy_timeout_secs;
pub(super) mod reader_open_error;
pub(super) mod reader_store;
pub(super) mod reconnect;
pub(super) mod require_layer_kind;
pub(super) mod require_store_schema_version;
pub(super) mod require_writer;
pub(super) mod rows;
pub(super) mod same_folder;
pub(super) mod schema_version;
pub(super) mod storage;
pub(super) mod store;
pub(super) mod store_error;
pub(super) mod update_changes_content;
pub(super) mod upsert_changes_content;
pub(super) mod window_busy_pause;
pub(super) mod with_bulk_index_window;
pub(super) mod with_bulk_index_window_retrying;
pub(super) mod with_cold_build;
pub(super) mod write_transaction;
mod write_transaction_settled;
#[cfg(test)]
mod write_transaction_settled_tests;
#[cfg(test)]
mod read_identity_tests;
pub use store::Store;
pub use store_error::StoreError;
#[cfg(test)]
mod backend_error_tests;
#[cfg(test)]
mod bracket_error_tests;
#[cfg(test)]
mod change_counting_rows_hold_tests;
#[cfg(test)]
mod change_counting_rows_restore_tests;
#[cfg(test)]
mod change_counting_rows_tests;
#[cfg(test)]
mod check_recorded_name_tests;
#[cfg(test)]
mod close_tests;
#[cfg(test)]
mod in_transaction_tests;
#[cfg(test)]
mod is_content_table_tests;
#[cfg(test)]
mod is_content_table_zit_tests;
#[cfg(test)]
mod is_file_stat_column_tests;
#[cfg(test)]
mod is_busy_tests;
#[cfg(test)]
mod is_not_a_database_tests;
#[cfg(test)]
mod kit_admission_tests;
#[cfg(test)]
mod kit_error_tests;
#[cfg(test)]
mod kit_key_refusal_tests;
#[cfg(test)]
mod kit_open_error_tests;
#[cfg(test)]
mod kit_refusal_fixtures;
#[cfg(test)]
mod kit_refused_foreign_file_tests;
#[cfg(test)]
mod kit_storage_tests;
#[cfg(test)]
mod open_connection_tests;
#[cfg(test)]
mod open_layer_writer_tests;
#[cfg(test)]
mod open_reader_tests;
#[cfg(test)]
mod open_status_layer_tests;
#[cfg(test)]
mod open_writer_tests;
#[cfg(test)]
mod open_writer_with_busy_timeout_tests;
#[cfg(test)]
mod reader_busy_timeout_secs_tests;
#[cfg(test)]
mod reconnect_tests;
#[cfg(test)]
mod require_layer_kind_tests;
#[cfg(test)]
mod same_folder_tests;
#[cfg(test)]
mod require_store_schema_version_tests;
#[cfg(test)]
mod schema_version_tests;
#[cfg(test)]
mod storage_tests;
#[cfg(test)]
mod store_error_tests;
#[cfg(test)]
mod update_changes_content_tests;
#[cfg(test)]
mod upsert_changes_content_tests;
#[cfg(test)]
mod window_busy_pause_tests;
#[cfg(test)]
mod with_bulk_index_window_retrying_tests;
#[cfg(test)]
mod with_bulk_index_window_tests;
#[cfg(test)]
mod with_cold_build_tests;
#[cfg(test)]
mod write_transaction_tests;
