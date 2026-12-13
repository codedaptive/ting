//! Route markup and non-kernel languages to their extractors.

pub mod extract_markup_file;
mod extract_markup_file_with;
pub use extract_markup_file::extract_markup_file;
pub use extract_markup_file_with::extract_markup_file_with;
