//! Where an index keeps its locks and how its directory and database are identified.

mod index_identity;
pub mod process_index_folder;
mod read_index_identity;
pub mod read_index_identity_at_database;
pub mod writer_pid_path;
pub mod writer_pid_path_in;
pub use index_identity::IndexIdentity;
pub use process_index_folder::process_index_folder;
pub use read_index_identity::read_index_identity;
pub use read_index_identity_at_database::read_index_identity_at_database;
pub use writer_pid_path::writer_pid_path;
pub use writer_pid_path_in::writer_pid_path_in;
