//! The index folder set by this process.

use crate::index_folder_from::index_folder_from;

/// `index_folder_from` on this process's `CCTING_DIR`.
pub fn env_index_folder() -> String {
    index_folder_from(std::env::var_os("CCTING_DIR").as_deref())
}
