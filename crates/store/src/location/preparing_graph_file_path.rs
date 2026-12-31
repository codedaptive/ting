use std::path::{Path, PathBuf};

pub fn preparing_graph_file_path(state_dir: &Path, graph_id: i64) -> PathBuf {
    state_dir.join("graphs").join("preparing").join(format!("{graph_id}.db"))
}
