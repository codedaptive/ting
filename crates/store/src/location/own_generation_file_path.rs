use std::path::{Path, PathBuf};

pub fn own_generation_file_path(index_dir: &Path, generation: u64) -> PathBuf {
    index_dir.join(format!("ccting-own-{generation}.db"))
}
