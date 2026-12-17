//! Fixtures: a project of small files held in a `MemoryContext`, resolved through the public surface
//! (`ReferenceResolver` with a `JsImportResolver`).

pub mod e2e;
pub mod indexed_repo;
pub mod pending_index;
pub mod rust_e2e;
pub mod rust_receiver_reads;
mod scan;
pub mod store_index;
pub mod synth_index;

use serde_json::Value;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::driver::ImportStrategy;
use ::resolve_driver::ReferenceResolver;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// A project under construction. Source files are indexed and on disk, with the nodes `scan` finds and a file node;
/// `disk` files (configs, manifests, build output) are on disk only.
pub struct Project {
    ctx: MemoryContext,
}

pub fn node(
    kind: NodeKind,
    name: &str,
    qualified: &str,
    path: &str,
    line: u32,
    exported: bool,
) -> Node {
    Node {
        id: format!("{}:{path}:{name}:{line}", kind.as_str()),
        kind,
        name: name.into(),
        qualified_name: qualified.into(),
        file_path: path.into(),
        language: scan::language_of(path),
        start_line: line,
        end_line: line + 3,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: exported.then_some(true),
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

impl Project {
    pub fn new() -> Self {
        Project {
            ctx: MemoryContext::default(),
        }
    }

    /// An indexed source file.
    pub fn src(mut self, path: &str, content: &str) -> Self {
        self.ctx.add_file(path, content);
        let base = path.rsplit('/').next().unwrap();
        self.ctx
            .add_node(node(NodeKind::File, base, path, path, 1, false));
        for f in scan::scan(path, content) {
            // A top-level declaration's qualified name is its name, as the extractor gives it (never the file path).
            self.ctx
                .add_node(node(f.kind, &f.name, &f.name, path, f.line, f.exported));
        }
        self
    }

    /// A file on disk the index does not hold.
    pub fn disk(mut self, path: &str, content: &str) -> Self {
        self.ctx.add_disk_file(path, content);
        self
    }

    /// A JSON file on disk the index does not hold (`package.json`, `tsconfig.json`).
    pub fn json(self, path: &str, content: Value) -> Self {
        self.disk(path, &content.to_string())
    }

    /// An `import` node named `name` in `file`, as the extractor makes one for each import statement.
    pub fn import_node(mut self, file: &str, name: &str) -> Self {
        let qualified = format!("{file}::import:{name}");
        self.ctx
            .add_node(node(NodeKind::Import, name, &qualified, file, 1, false));
        self
    }

    /// A method of the class `class` declared in `file`, qualified `<class qualified name>::name`.
    pub fn method(mut self, file: &str, class: &str, name: &str, line: u32) -> Self {
        let owner = self.find(file, class);
        let qualified = format!("{}::{name}", owner.qualified_name);
        self.ctx
            .add_node(node(NodeKind::Method, name, &qualified, file, line, false));
        self
    }

    fn find(&self, file: &str, name: &str) -> Node {
        let nodes =
            ::resolve_base_model::context::ResolutionContext::get_nodes_in_file(&self.ctx, file);
        nodes
            .into_iter()
            .find(|n| n.name == name)
            .unwrap_or_else(|| panic!("no node {name} in {file}"))
    }

    fn reference(&self, file: &str, from: &Node, name: &str, kind: EdgeKind) -> UnresolvedRef {
        UnresolvedRef {
            from_node_id: from.id.clone(),
            reference_name: name.into(),
            reference_kind: ReferenceKind::Edge(kind),
            line: from.start_line,
            column: 4,
            file_path: file.into(),
            language: scan::language_of(file),
            candidates: None,
            row_id: None,
            name_tail: None,
        }
    }

    /// The reference `name` of `kind` made from the declaration `from` of `file` (`from` is the file's own name for a
    /// file-level reference, such as an `imports` one), through the whole driver: import strategy first, then name matching.
    pub fn resolve(
        &self,
        file: &str,
        from: &str,
        name: &str,
        kind: EdgeKind,
    ) -> Option<ResolvedRef> {
        let r = self.reference(file, &self.find(file, from), name, kind);
        let imports = JsImportResolver::new();
        ReferenceResolver::new(&self.ctx)
            .with_imports(&imports)
            .resolve_one(&r)
    }

    /// The same reference through the import strategy alone: what the imports say, with no name matching behind it.
    pub fn via_import(
        &self,
        file: &str,
        from: &str,
        name: &str,
        kind: EdgeKind,
    ) -> Option<ResolvedRef> {
        let r = self.reference(file, &self.find(file, from), name, kind);
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &self.ctx)
    }

    /// `name@file` of what the node `id` is (a file node reads `file <path>`).
    pub fn describe(&self, resolved: &Option<ResolvedRef>) -> Option<String> {
        let resolved = resolved.as_ref()?;
        let n = ::resolve_base_model::context::ResolutionContext::get_node_by_id(
            &self.ctx,
            &resolved.target_node_id,
        )?;
        Some(if n.kind == NodeKind::File {
            format!("file {}", n.file_path)
        } else {
            format!("{}@{}", n.name, n.file_path)
        })
    }

    /// A call to `name` from `caller` in `file`, resolved by the whole driver.
    pub fn call(&self, file: &str, caller: &str, name: &str) -> Option<String> {
        self.describe(&self.resolve(file, caller, name, EdgeKind::Calls))
    }

    /// An `imports` reference of `name` from the file itself (the extractor hangs these on the file node).
    pub fn import(&self, file: &str, name: &str) -> Option<String> {
        let base = file.rsplit('/').next().unwrap();
        self.describe(&self.resolve(file, base, name, EdgeKind::Imports))
    }

    /// An `imports` reference through the import strategy alone.
    pub fn import_only(&self, file: &str, name: &str) -> Option<String> {
        let base = file.rsplit('/').next().unwrap();
        self.describe(&self.via_import(file, base, name, EdgeKind::Imports))
    }

    /// The edges the driver creates for a call: `(edge kind, target)` pairs.
    pub fn call_edges(&self, file: &str, caller: &str, name: &str) -> Vec<(EdgeKind, String)> {
        let resolver = ReferenceResolver::new(&self.ctx);
        let Some(resolved) = self.resolve(file, caller, name, EdgeKind::Calls) else {
            return Vec::new();
        };
        resolver
            .create_edges(&[resolved])
            .into_iter()
            .map(|e| (e.kind, self.describe_id(&e.target)))
            .collect()
    }

    fn describe_id(&self, id: &str) -> String {
        let n = ::resolve_base_model::context::ResolutionContext::get_node_by_id(&self.ctx, id)
            .expect("edge target");
        format!("{}@{}", n.name, n.file_path)
    }
}

/// A disk-backed index for the store acceptance cases.
pub type TempStore = resolve_test_project::TempProject<store_handle::Store>;

pub fn temp_store(label: &str) -> TempStore {
    TempStore::new(label, |index| {
        store_handle::Store::open_writer(&index.join(store_location::DATABASE_FILENAME)).expect("open the store")
    })
}
