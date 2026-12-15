//! Run a kernel parse under its budget and decode its tables.

mod extract_file;
mod extract_file_within;
pub use extract_file::extract_file;
pub use extract_file_within::extract_file_within;
