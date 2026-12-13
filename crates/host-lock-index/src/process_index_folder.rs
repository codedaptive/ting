//! The index folder this process names for itself.

/// The process's own `CCTING_DIR`, read raw on every call exactly as the store's `database_path` and
/// `index_dir` read it: unset or not valid UTF-8 gives None; nothing is trimmed or checked here, since the
/// store's `database_path_in` and `index_dir_in` apply the naming policy (including the WSL default for None).
pub fn process_index_folder() -> Option<String> {
    std::env::var("CCTING_DIR").ok()
}
