//! `GraphQueryManager::get_module_structure`: the tracked files grouped by directory.

use super::graph_query_manager::GraphQueryManager;

impl GraphQueryManager<'_> {
    /// Each directory with its files, directories in the order first met over the files sorted by path, `.` for
    /// files at the root.
    pub fn get_module_structure(&self) -> Vec<(String, Vec<String>)> {
        let mut structure: Vec<(String, Vec<String>)> = Vec::new();
        for file in self.reader.all_files() {
            let dir = match file.path.rsplit_once('/') {
                Some((dir, _)) if !dir.is_empty() => dir.to_string(),
                _ => ".".to_string(),
            };
            match structure.iter_mut().find(|(d, _)| *d == dir) {
                Some((_, files)) => files.push(file.path),
                None => structure.push((dir, vec![file.path])),
            }
        }
        structure
    }
}
