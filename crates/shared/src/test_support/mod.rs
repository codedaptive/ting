//! Helpers for tests, in the library so integration tests in separate crates can use them too.
//! Hidden from the docs; nothing in production code calls them.

mod temp_dir;
pub use temp_dir::TempDir;
