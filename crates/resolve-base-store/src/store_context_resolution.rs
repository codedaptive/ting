//! `ResolutionContext` for `StoreContext`: each method through its memo (`StoreContext::memoized`). The node reads by
//! name, by lowered name and by file remember shared slices (`shared_nodes_by_name`, `shared_nodes_by_lower_name`,
//! `shared_nodes_in_file`); the owned forms of the by-name and by-file reads copy
//! the shared answer, so both forms share one memo and one method count. A name no node has is answered from the
//! context's known-names set, with no read by name, when `MemoBounds::nodes_by_name` is above 0 (the default).
//! `has_cobol_module` and `indexed_files_by_stem` delegate to `cobol_module` and `files_by_stem`.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::StoreContext;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

impl ResolutionContext for StoreContext<'_> {
    /// A copy of `shared_nodes_in_file`'s answer, counted and remembered under the same method.
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.shared_nodes_in_file(file_path).to_vec()
    }

    /// A copy of `shared_nodes_by_name`'s answer, counted and remembered under the same method.
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.shared_nodes_by_name(name).to_vec()
    }

    /// The file's nodes, counted as `get_nodes_in_file`: a memo hit hands out the remembered `Arc`.
    fn shared_nodes_in_file(&self, file_path: &str) -> Arc<[Node]> {
        self.memoized("get_nodes_in_file", file_path, |m| &mut m.nodes_in_file, || {
            self.read("nodes_by_file", || self.store.nodes_by_file(file_path)).map(Arc::from)
        })
    }

    /// The name's nodes, counted as `get_nodes_by_name`: a memo hit hands out the remembered `Arc`. A name missing
    /// from the known-names set (`known_name`) answers empty without the store read, and that answer is remembered
    /// as a read's would be.
    fn shared_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.memoized("get_nodes_by_name", name, |m| &mut m.nodes_by_name, || {
            if self.known_name(name) == Some(false) {
                return Ok(Arc::from([]));
            }
            self.read("nodes_by_name", || self.store.nodes_by_name(name)).map(Arc::from)
        })
    }

    /// The nodes whose names match `name` ignoring ASCII case (`Store::nodes_by_lower_name`), counted as
    /// `get_nodes_by_lower_name` and remembered under the lowered name, as the fork's `lowerNameCache` is keyed
    /// (resolution/index.ts:1088-1094). No known-names check: that set holds exact names.
    fn shared_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        let lower = name.to_ascii_lowercase();
        self.memoized("get_nodes_by_lower_name", &lower, |m| &mut m.nodes_by_lower_name, || {
            self.read("nodes_by_lower_name", || self.store.nodes_by_lower_name(&lower)).map(Arc::from)
        })
    }

    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        let read = || self.store.nodes_by_qualified_name(qualified_name);
        self.memoized("get_nodes_by_qualified_name", qualified_name, |m| &mut m.nodes_by_qualified_name, || {
            self.read("nodes_by_qualified_name", read)
        })
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.memoized("get_node_by_id", id, |m| &mut m.node_by_id, || {
            self.read("node_by_id", || self.store.node_by_id(id))
        })
    }

    fn get_all_files(&self) -> Vec<String> {
        self.method("get_all_files", || {
            self.remembered_files("get_all_files", |files| files.0.clone()).unwrap_or_else(|| {
                let files = self.errors.keep(self.read("all_files", || self.store.all_files()));
                files.into_iter().map(|f| f.path).collect()
            })
        })
    }

    /// Whether a COBOL module is indexed: file records first, module nodes only on a COBOL project (`cobol_module`).
    fn has_cobol_module(&self) -> bool {
        self.cobol_module()
    }

    /// The indexed files with `member`'s stem, from a stem index kept for the run when the context remembers the
    /// indexed files (`files_by_stem`).
    fn indexed_files_by_stem(&self, member: &str) -> Vec<String> {
        self.files_by_stem(member)
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.method("is_indexed_file", || {
            self.remembered_files("is_indexed_file", |files| files.1.contains(path)).unwrap_or_else(|| {
                let file = self.read("file_by_path", || self.store.file_by_path(path));
                self.errors.keep(file).is_some()
            })
        })
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.disk_read_file(path)
    }

    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.disk_read_lines(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.disk_file_exists(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.disk_is_directory(path)
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.disk_list_directories(path)
    }
    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.read_supertype_nodes(node_id)
    }

    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.read_unresolved_supertype_names(node_id)
    }

    /// The root this context reads files under, as `StoreContext::new` was given it.
    fn project_root(&self) -> Option<PathBuf> {
        Some(self.root.clone())
    }

    /// This context's own count: 0 when built, one more after each `forget_supertypes` call.
    fn supertype_generation(&self) -> u64 {
        self.supertype_generation.load(Ordering::Relaxed)
    }
}
