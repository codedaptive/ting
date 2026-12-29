use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

use super::rust_declaring_parent::rust_declaring_parent;
use super::rust_file_module::rust_file_module;
use super::rust_join::rust_join;
use super::rust_path_claim::rust_path_claim;
use super::rust_placed_by_name::rust_placed_by_name;
use crate::rust::cargo::{rust_crate_dir_of, rust_crate_graph_of};
use crate::rust::{RustCx, RustMemo};
use crate::{ModulePath, NotRead};
use ::resolve_base::context::ResolutionContext;
use ::shared::{FileSourceError, Node};

const MAX_STEPS: usize = 64;

struct Walk<'a> {
    inner: &'a dyn ResolutionContext,
    membership: RefCell<HashMap<String, bool>>,
    refused: OnceCell<NotRead>,
}

impl ResolutionContext for Walk<'_> {
    fn try_file_exists(&self, path: &str) -> Result<bool, FileSourceError> {
        if let Some(error) = self.refused.get() {
            return Err(error.source.clone());
        }
        if let Some(&exists) = self.membership.borrow().get(path) {
            return Ok(exists);
        }
        let exists = self.inner.try_file_exists(path)?;
        self.membership.borrow_mut().insert(path.to_string(), exists);
        Ok(exists)
    }

    fn file_exists(&self, path: &str) -> bool {
        if self.refused.get().is_some() {
            return false;
        }
        self.try_file_exists(path).unwrap_or_else(|source| {
            self.refused.get_or_init(|| NotRead { path: path.to_string(), source });
            false
        })
    }

    fn read_file(&self, path: &str) -> Option<String> {
        if self.refused.get().is_some() {
            return None;
        }
        self.inner.read_file(path)
    }

    fn get_all_files(&self) -> Vec<String> {
        if self.refused.get().is_some() {
            return Vec::new();
        }
        self.inner.get_all_files()
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        if self.refused.get().is_some() {
            return Vec::new();
        }
        self.inner.list_directories(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.refused.get().is_none() && self.inner.is_directory(path)
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.inner.is_indexed_file(path)
    }

    fn files_importing(&self, file: &str) -> Vec<String> {
        self.inner.files_importing(file)
    }

    fn files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        self.inner.files_with_failed_imports(tails)
    }

    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.inner.get_nodes_in_file(path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_name(name)
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_qualified_name(name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.get_node_by_id(id)
    }

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.inner.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.inner.get_unresolved_supertype_names(id)
    }
}

fn crate_name(root: &str, cx: RustCx) -> Option<String> {
    let graph = rust_crate_graph_of(cx);
    let dir = rust_crate_dir_of(root, &graph)?;
    let krate = graph.crates.get(&dir)?;
    let is_lib = krate.lib.as_deref().map_or_else(|| root == rust_join(&dir, "src/lib.rs"), |lib| root == lib);
    (is_lib && cx.ctx.file_exists(root)).then(|| krate.name.clone())
}

pub(crate) fn rust_module_path(file: &str, ctx: &dyn ResolutionContext) -> Result<Option<ModulePath>, NotRead> {
    let walk = Walk { inner: ctx, membership: RefCell::default(), refused: OnceCell::new() };
    let exists = walk.try_file_exists(file).map_err(|source| NotRead { path: file.to_string(), source })?;
    let path = walk_to_root(file, exists, &walk);
    walk.refused.into_inner().map_or(Ok(path), Err)
}

fn walk_to_root(file: &str, exists: bool, walk: &Walk<'_>) -> Option<ModulePath> {
    let memo = RustMemo::default();
    let cx = RustCx { ctx: walk, memo: &memo };
    if exists && rust_path_claim(file, cx).is_none() && !rust_placed_by_name(file, cx) {
        return None;
    }
    let mut m = rust_file_module(file, cx);
    let mut segments = Vec::new();
    let mut parent = None;
    for _ in 0..MAX_STEPS {
        if walk.refused.get().is_some() {
            break;
        }
        if m.root {
            let module_path = std::iter::once("crate".to_string()).chain(segments.into_iter().rev()).collect::<Vec<_>>();
            return Some(ModulePath { module_path: module_path.join("::"), crate_name: crate_name(&m.file, cx), parent });
        }
        let (name, up) = rust_declaring_parent(&m, cx)?;
        parent.get_or_insert_with(|| up.file.clone());
        segments.push(name);
        m = up;
    }
    None
}
