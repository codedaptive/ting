//! `ResolutionContext` for `StoreContext`: each method through its memo (`StoreContext::memoized`). The node reads by
//! name, by lowered name and by file remember shared slices (`shared_nodes_by_name`, `shared_nodes_by_lower_name`,
//! `shared_nodes_in_file`); the owned forms of the by-name and by-file reads copy
//! the shared answer, so both forms share one memo and one method count. A name no node has is answered from the
//! context's known-names set, with no read by name, when `MemoBounds::nodes_by_name` is above 0 (the default).
//! `has_cobol_module` and `indexed_files_by_stem` delegate to `cobol_module` and `files_by_stem`.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::disk_entry_exists::disk_entry_exists;
use super::list_subdirectories::list_subdirectories;
use super::StoreContext;
use crate::context::split_lines::split_lines;
use crate::context::ResolutionContext;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// The edges a supertype walk follows (the fork's `RESOLUTION_READ_EDGE_KINDS`).
const SUPERTYPE_KINDS: [EdgeKind; 2] = [EdgeKind::Extends, EdgeKind::Implements];

/// The references that name a supertype.
const SUPERTYPE_REFERENCES: [ReferenceKind; 2] = [
    ReferenceKind::Edge(EdgeKind::Extends),
    ReferenceKind::Edge(EdgeKind::Implements),
];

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
                let files = self.keep(self.read("all_files", || self.store.all_files()));
                files.into_iter().map(|f| f.path).collect()
            })
        })
    }

    fn get_nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Vec<Node> {
        self.method("get_nodes_by_language_and_kind", || {
            self.keep(self.read("nodes_by_language_and_kind", || {
                self.store.nodes_by_language_and_kind(language, kind)
            }))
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
                self.keep(file).is_some()
            })
        })
    }

    fn file_reads(&self) -> Option<&dyn crate::context::FileReads> {
        Some(self)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.memoized("read_file", path, |m| &mut m.file_text, || {
            Ok(self.read("disk:read_file", || std::fs::read_to_string(self.disk_path(path)).ok()))
        })
    }

    /// The file's lines, split from its text (`read_file`) and remembered beside it: a second call for the same path
    /// returns the same `Arc` while the memo holds the entry (an LRU bounded by `MemoBounds::file_text`, off under
    /// `MemoBounds::none`).
    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.memoized("read_lines", path, |m| &mut m.file_lines, || {
            Ok(self.read_file(path).as_deref().map(split_lines))
        })
    }

    /// The fork's resolver `fileExists` (resolution/index.ts:1015-1048): true at once for an indexed file, when the
    /// context remembers the indexed files (`knownFiles`, :1017-1019); otherwise whether a file or a directory is
    /// on disk under the root, held there lexically (`disk_entry_exists`, :1037-1041, #1631, symlinks not
    /// resolved, #935).
    fn file_exists(&self, path: &str) -> bool {
        self.memoized("file_exists", path, |m| &mut m.file_exists, || {
            Ok(self.known_file(path) == Some(true)
                || self.read("disk:is_file", || disk_entry_exists(&self.root, path)))
        })
    }

    fn is_directory(&self, path: &str) -> bool {
        self.memoized("is_directory", path, |m| &mut m.is_directory, || {
            Ok(self.read("disk:is_dir", || self.disk_path(path).is_dir()))
        })
    }

    /// The names of the directories in `path`. Not held to the root, as the fork's `listDirectories`
    /// (resolution/index.ts:1070) is not.
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.memoized("list_directories", path, |m| &mut m.list_directories, || {
            Ok(self.read("disk:read_dir", || list_subdirectories(&self.disk_path(path))))
        })
    }

    /// The targets of the stored `extends`/`implements` edges, in the store's edge order (kind, target, line,
    /// column, as the fork's `getOutgoingEdges`); a target the store does not hold is left out. A failed read
    /// answers empty.
    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.memoized("get_supertype_nodes", node_id, |m| &mut m.supertype_nodes, || {
            let edges = self.read("edges_out", || self.store.edges_out(node_id, &SUPERTYPE_KINDS))?;
            let mut nodes = Vec::with_capacity(edges.len());
            for e in &edges {
                nodes.extend(self.read("node_by_id", || self.store.node_by_id(&e.target))?);
            }
            Ok(nodes)
        })
    }

    /// The names of the node's stored `extends`/`implements` references, sorted, each once (the fork's
    /// `getUnresolvedReferenceSourcesNamed`, a `SELECT DISTINCT` with no status filter). They are the unresolved
    /// ones because the store driver deletes a reference's row once it resolves; a prerequisite a running pass has
    /// not tried yet is listed too, as in the fork.
    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.memoized("get_unresolved_supertype_names", node_id, |m| &mut m.supertype_names, || {
            let rows = self.read("references_from", || {
                self.store.references_from(node_id, &SUPERTYPE_REFERENCES)
            })?;
            let mut names: Vec<String> = rows.into_iter().map(|r| r.reference_name).collect();
            names.sort();
            names.dedup();
            Ok(names)
        })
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
