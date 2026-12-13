//! Open a PersistenceKit connection and translate its errors for the index.

mod display;
mod layer_id;
pub mod wsl;
pub use layer_id::LayerId;
mod store_error;
pub use store_error::StoreError;
mod kit_storage;
pub use kit_storage::kit_storage;
mod kit_error;
pub use kit_error::kit_error;
mod kit_open_error;

mod kit_refused_foreign_file;
pub use kit_refused_foreign_file::kit_refused_foreign_file;
mod is_busy;
mod is_not_a_database;
mod reader_busy_timeout_secs;
pub use reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
mod default_index_dir;
pub use default_index_dir::DEFAULT_INDEX_DIR;
mod data_dir_names;
pub use data_dir_names::WSL_INDEX_DIR;
