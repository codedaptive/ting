//! `Project`: a set of files run through an explicit composition of the parts resolve exposes. Each source file goes
//! through the parsing kernel's extractor (`extract_file`); the framework registry detects over the indexed files and
//! `extract_frameworks` runs over each source file; the references the kernel and the framework extraction made are
//! resolved by a `ReferenceResolver` with the framework registry. This is test composition, not product wiring: the
//! product extraction/sync integration is outside this fixture's scope.
//!
//! Indexed-only files (an Objective-C implementation the kernel does not parse) are indexed with the nodes a test writes
//! for them; on-disk files are read but not indexed (manifests).
//!
//! Prerequisite references (`imports`, `extends`, `implements`) resolve as one batch. Its resolved supertype edges are
//! then recorded before the remaining references, so inherited-member calls can read them; unresolved supertypes are
//! recorded by name. This supplies batch-level prerequisite ordering, not dependency ordering within that first batch.

use ::source_model::detect_language;
use ::extract_base::kernel_parse::extract_file;
use ::resolve_context_memory::MemoryContext;
use ::resolve_driver::ReferenceResolver;
use ::resolve_frameworks::extract_frameworks;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;

use super::built::Built;
use super::reference;

#[derive(Default)]
pub struct Project {
    src: Vec<(String, String)>,
    indexed: Vec<(String, String)>,
    disk: Vec<(String, String)>,
    nodes: Vec<Node>,
    objc_calls: Vec<UnresolvedRef>,
    imports: bool,
}

impl Project {
    pub fn new() -> Self {
        Self::default()
    }

    /// An indexed source file: the kernel extracts it, then the framework extraction runs over it.
    pub fn src(mut self, path: &str, content: &str) -> Self {
        self.src.push((path.into(), content.into()));
        self
    }

    /// An indexed file the kernel does not extract (its nodes come from `node`).
    pub fn indexed(mut self, path: &str, content: &str) -> Self {
        self.indexed.push((path.into(), content.into()));
        self
    }

    /// A file on disk the index does not hold (a manifest).
    pub fn disk(mut self, path: &str, content: &str) -> Self {
        self.disk.push((path.into(), content.into()));
        self
    }

    /// A hand-made node (see `hand_node`).
    pub fn node(mut self, node: Node) -> Self {
        self.nodes.push(node);
        self
    }

    /// Enable the JavaScript import strategy; frameworks still precede imports in the driver.
    pub fn with_imports(mut self) -> Self {
        self.imports = true;
        self
    }

    /// A call an Objective-C caller makes, by selector, from the node `from` at `file:line`: the reference the grammar
    /// would have given (`Language::Objc`, `calls`).
    pub fn objc_call(mut self, from: &str, selector: &str, file: &str, line: u32) -> Self {
        self.objc_calls.push(reference(
            from,
            selector,
            ReferenceKind::Edge(EdgeKind::Calls),
            Language::Objc,
            file,
            line,
        ));
        self
    }

    /// Built with the default registry, as `ReferenceResolver::new` detects it.
    pub fn build(self) -> Built {
        self.build_with(FrameworkRegistry::default())
    }

    pub fn build_with(self, registry: FrameworkRegistry) -> Built {
        let mut ctx = MemoryContext::default();
        let mut nodes = self.nodes;
        let mut edges: Vec<Edge> = Vec::new();
        let mut kernel_refs: Vec<UnresolvedReference> = Vec::new();
        for (path, content) in &self.src {
            let language = detect_language(path, Some(content), None);
            let found = extract_file(path, content, language)
                .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
            ctx.add_file(path, content);
            nodes.extend(found.nodes);
            edges.extend(found.edges);
            kernel_refs.extend(found.unresolved_references);
        }
        for (path, content) in &self.indexed {
            ctx.add_file(path, content);
        }
        for (path, content) in &self.disk {
            ctx.add_disk_file(path, content);
        }
        for n in &nodes {
            ctx.add_node(n.clone());
        }
        let detected = registry.detect(&ctx);
        let mut refs: Vec<UnresolvedRef> = kernel_refs
            .iter()
            .map(|r| UnresolvedRef::from_reference(r, &ctx))
            .collect();
        for (path, content) in &self.src {
            let language = detect_language(path, Some(content), None);
            let found = extract_frameworks(path, content, language, &detected);
            for n in found.nodes {
                ctx.add_node(n.clone());
                nodes.push(n);
            }
            refs.extend(found.references);
        }
        refs.extend(self.objc_calls);
        let imports = JsImportResolver::new();
        let base = ReferenceResolver::new(&ctx);
        let base = if self.imports { base.with_imports(&imports) } else { base };
        let resolver = base.with_frameworks(registry);
        record_supertypes(&ctx, &edges);
        let (first, rest): (Vec<UnresolvedRef>, Vec<UnresolvedRef>) =
            refs.into_iter().partition(is_prerequisite);
        let mut resolved: Vec<ResolvedRef> = Vec::new();
        for r in &first {
            match resolver.resolve_one(r) {
                Some(m) => resolved.push(m),
                None if is_supertype_ref(r) => {
                    ctx.record_unresolved_supertype(&r.from_node_id, &r.reference_name);
                }
                None => {}
            }
        }
        let first_edges = resolver.create_edges(&resolved);
        record_supertypes(&ctx, &first_edges);
        edges.extend(first_edges);
        let mut rest_resolved: Vec<ResolvedRef> = Vec::new();
        for r in &rest {
            rest_resolved.extend(resolver.resolve_one(r));
        }
        edges.extend(resolver.create_edges(&rest_resolved));
        resolved.extend(rest_resolved);
        Built::new(nodes, edges, resolved)
    }
}

/// `imports`, `extends` and `implements` resolve first, as the build's batches do.
fn is_prerequisite(r: &UnresolvedRef) -> bool {
    matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
    )
}

/// A reference that names a supertype (`extends` or `implements`).
fn is_supertype_ref(r: &UnresolvedRef) -> bool {
    matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements)
    )
}

/// Records each supertype edge in the memory context, so a later reference can read the supertype it names.
fn record_supertypes(ctx: &MemoryContext, edges: &[Edge]) {
    for e in edges {
        if matches!(e.kind, EdgeKind::Extends | EdgeKind::Implements) {
            ctx.record_supertype(&e.source, &e.target);
        }
    }
}
