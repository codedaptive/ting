use std::path::Path;

use super::open_connection::counts;

pub fn open_connections(path: &Path) -> usize {
    counts().get(path).copied().unwrap_or_default()
}
