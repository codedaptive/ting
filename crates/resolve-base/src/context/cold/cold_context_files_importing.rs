use super::ColdContext;
use std::collections::BTreeSet;

impl ColdContext {
    pub(super) fn cold_files_importing(&self, file: &str) -> Vec<String> {
        let mut paths = BTreeSet::new();
        let Some(nodes) = self.nodes.nodes_in_file.get(file) else {
            return Vec::new();
        };
        for node in nodes.iter() {
            for id in self.import_sources.get(&node.id).into_iter().flatten() {
                if let Some(source) = self.nodes.nodes_by_id.get(id) {
                    paths.insert(source.file_path.as_str());
                }
            }
        }
        paths.remove(file);
        paths.into_iter().map(str::to_owned).collect()
    }
}
