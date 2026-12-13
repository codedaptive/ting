//! Run a kernel parse under its budget and decode its tables.

pub mod extract_file;
pub mod extract_file_within;
pub use extract_file::extract_file;
pub use extract_file_within::extract_file_within;
