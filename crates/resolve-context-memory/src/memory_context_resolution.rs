//! `ResolutionContext` for `MemoryContext`.

use std::collections::BTreeSet;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use crate::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

impl MemoryContext {
    fn pick(&self, indexes: Option<&Vec<usize>>) -> Vec<Node> {
        indexes.map_or_else(Vec::new, |list| {
            list.iter().map(|&i| self.nodes[i].clone()).collect()
        })
    }
}

impl ResolutionContext for MemoryContext {
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.pick(self.by_file.get(file_path))
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.pick(self.by_name.get(name))
    }

    /// The nodes whose names match `name` ignoring ASCII case, in the order they were added: a scan of every node.
    fn shared_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        self.nodes
            .iter()
            .filter(|n| n.name.eq_ignore_ascii_case(name))
            .cloned()
            .collect()
    }

    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        self.pick(self.by_qualified_name.get(qualified_name))
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.by_id.get(id).map(|&i| self.nodes[i].clone())
    }

    fn get_all_files(&self) -> Vec<String> {
        self.indexed.iter().cloned().collect()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.indexed.contains(path)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        *self.reads.lock().unwrap().entry(path.to_owned()).or_default() += 1;
        self.disk.get(path).cloned()
    }

    fn file_exists(&self, path: &str) -> bool {
        (!self.confined || !resolve_base_paths::escapes_root(path))
            && (self.disk.contains_key(path) || self.dirs.contains(path))
    }

    fn project_root(&self) -> Option<std::path::PathBuf> {
        self.root.clone()
    }

    fn is_directory(&self, path: &str) -> bool {
        path.is_empty() || self.dirs.contains(path)
            || self.disk.keys().any(|f| {
                f.strip_prefix(path)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        let prefix = if path.is_empty() {
            String::new()
        } else {
            format!("{path}/")
        };
        let names: BTreeSet<String> = self
            .disk
            .keys()
            .filter_map(|f| f.strip_prefix(prefix.as_str()))
            .filter_map(|rest| rest.split_once('/').map(|(dir, _)| dir.to_string()))
            .collect();
        names.into_iter().collect()
    }

    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        let ids = self
            .supertype_ids
            .lock()
            .map(|m| m.get(node_id).cloned())
            .unwrap_or_default();
        ids.unwrap_or_default()
            .iter()
            .filter_map(|id| self.get_node_by_id(id))
            .collect()
    }

    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        let names = self
            .unresolved_supertypes
            .lock()
            .map(|m| m.get(node_id).cloned())
            .unwrap_or_default();
        let mut names = names.unwrap_or_default();
        names.sort();
        names
    }

    /// This context's own count: 0 when built, one more after each `record_supertype` or
    /// `record_unresolved_supertype`.
    fn supertype_generation(&self) -> u64 {
        self.supertype_generation.load(Ordering::Relaxed)
    }
}
