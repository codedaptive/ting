//! End-to-end fixtures: files go through the parsing kernel's extractor, the nodes and references it makes are
//! resolved by a `ReferenceResolver`, and the edges are read back as text (the shape the fork's tests assert).
//! Kernel languages only (`KERNEL_LANGUAGES`: Swift and Rust among them); Objective-C here uses hand-made nodes.
//! Cargo and Dart manifests are on disk only. The Rust read-backs are in `rust_e2e`.

use ::source_model::detect_language;
use ::extract_base::kernel_parse::extract_file;
use ::resolve_context_memory::MemoryContext;
use ::resolve_driver::ReferenceResolver;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;

/// A `calls` edge as the fork's static-call tests read it.
#[derive(Debug, Clone)]
pub struct Call {
    /// `file:qualified_name` of the target.
    pub target: String,
    /// The target's node kind.
    pub kind: String,
    /// The edge's `confidence`.
    pub confidence: Option<f64>,
    /// The edge's `resolvedBy`.
    pub resolved_by: Option<String>,
}

impl Call {
    /// Asserts the call resolved through the qualified-name path at 0.9 or more (the fork's `expectQualified`).
    pub fn expect_qualified(&self) {
        assert_eq!(
            self.resolved_by.as_deref(),
            Some("qualified-name"),
            "{self:?}"
        );
        assert!(self.confidence.is_some_and(|c| c >= 0.9), "{self:?}");
    }
}

/// An indexed project: its nodes, and every edge the extractor and the resolver made.
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    /// The references nothing resolved (the fork parks them as `failed`).
    failed: Vec<UnresolvedRef>,
}

type EdgeView<'a> = (&'a str, NodeKind, EdgeKind, &'a str, &'a str, NodeKind, Option<f64>, Option<&'a str>);

/// Edges of the requested kinds at a file and line, with their source, target and resolution metadata.
pub fn at<'a>(graph: &'a Graph, file: &str, line: u32, kinds: &[EdgeKind]) -> Vec<EdgeView<'a>> {
    graph.all_edges().iter().filter(|edge| edge.line == Some(line) && kinds.contains(&edge.kind)).filter_map(|edge| {
        let source = graph.nodes().iter().find(|node| node.id == edge.source && node.file_path == file)?;
        let target = graph.nodes().iter().find(|node| node.id == edge.target)?;
        let metadata = edge.metadata.as_ref();
        Some((source.qualified_name.as_str(), source.kind, edge.kind, target.file_path.as_str(), target.qualified_name.as_str(), target.kind,
            metadata.and_then(|m| m.get("confidence")).and_then(|v| v.as_f64()),
            metadata.and_then(|m| m.get("resolvedBy")).and_then(|v| v.as_str())))
    }).collect()
}

/// The edge kinds the fork's `getCallees` follows.
const CALLEE_KINDS: [EdgeKind; 5] = [
    EdgeKind::Calls,
    EdgeKind::References,
    EdgeKind::Imports,
    EdgeKind::Instantiates,
    EdgeKind::Navigates,
];

impl Graph {
    /// Extracts every file, then resolves every reference the extractor left, in one pass, by name matching.
    pub fn index(files: &[(&str, &str)]) -> Graph {
        Graph::index_in(files, false)
    }

    /// As `index`, with a `JsImportResolver` asked first.
    pub fn index_with_imports(files: &[(&str, &str)]) -> Graph {
        Graph::index_in(files, true)
    }

    fn index_in(files: &[(&str, &str)], with_imports: bool) -> Graph {
        let mut ctx = MemoryContext::default();
        let mut refs: Vec<UnresolvedReference> = Vec::new();
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        for (path, content) in files {
            if path.ends_with(".toml")
                || std::path::Path::new(path)
                    .file_name()
                    .is_some_and(|name| name == "pubspec.yaml")
            {
                ctx.add_disk_file(path, content);
                continue;
            }
            let language = detect_language(path, Some(content), None);
            let found = extract_file(path, content, language)
                .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
            ctx.add_file(path, content);
            for n in found.nodes {
                nodes.push(n.clone());
                ctx.add_node(n);
            }
            edges.extend(found.edges);
            refs.extend(found.unresolved_references);
        }
        let is_first = |r: &UnresolvedReference| {
            matches!(
                r.reference_kind,
                ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
            )
        };
        let (first, rest): (Vec<_>, Vec<_>) = refs.into_iter().partition(is_first);
        let imports = JsImportResolver::new();
        let resolver = if with_imports {
            ReferenceResolver::new(&ctx).with_imports(&imports)
        } else {
            ReferenceResolver::new(&ctx)
        };
        let done = resolver.resolve_all(&first);
        let made = resolver.create_edges(&done.resolved);
        for e in &made {
            if matches!(e.kind, EdgeKind::Extends | EdgeKind::Implements) {
                ctx.record_supertype(&e.source, &e.target);
            }
        }
        for r in &done.unresolved {
            if matches!(
                r.reference_kind,
                ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements)
            ) {
                ctx.record_unresolved_supertype(&r.from_node_id, &r.reference_name);
            }
        }
        edges.extend(made);
        let mut failed = done.unresolved;
        let done = resolver.resolve_all(&rest);
        edges.extend(resolver.create_edges(&done.resolved));
        edges.extend(resolver.unresolved_type_member_edges(&done.unresolved));
        edges.extend(resolver.type_qualified_call_edges(&done.resolved));
        failed.extend(done.unresolved);
        Graph {
            nodes,
            edges,
            failed,
        }
    }

    /// Every edge the extractor and the resolver made, in the order they were made.
    pub fn all_edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Every node the extractor made.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The references nothing resolved.
    pub fn failed(&self) -> &[UnresolvedRef] {
        &self.failed
    }

    fn name_of(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    fn describe(&self, e: &Edge) -> Option<String> {
        let (from, to) = (self.name_of(&e.source)?, self.name_of(&e.target)?);
        let base = to.file_path.rsplit('/').next().unwrap_or(&to.file_path);
        Some(format!(
            "{} {} -> {} ({}:{})",
            e.kind.as_str(),
            from.qualified_name,
            to.qualified_name,
            base,
            to.start_line
        ))
    }

    /// Every edge of the fork's `getCallees` kinds as `kind source -> target (file:line)`, sorted.
    pub fn callees(&self) -> Vec<String> {
        // As `getCallees`: one edge per (source, neighbour), the first in the store's `ORDER BY kind, target, line, col`.
        let mut ordered: Vec<&Edge> = self
            .edges
            .iter()
            .filter(|e| CALLEE_KINDS.contains(&e.kind))
            .collect();
        ordered.sort_by(|a, b| {
            (a.kind.as_str(), &a.target, a.line, a.column).cmp(&(
                b.kind.as_str(),
                &b.target,
                b.line,
                b.column,
            ))
        });
        let mut reported = std::collections::HashSet::new();
        let mut out: Vec<String> = ordered
            .into_iter()
            .filter(|e| reported.insert((e.source.as_str(), e.target.as_str())))
            .filter_map(|e| self.describe(e))
            .collect();
        out.sort();
        out
    }

    /// Every edge of any kind but `contains`, as `callees` writes them, sorted.
    pub fn edges(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .edges
            .iter()
            .filter(|e| e.kind != EdgeKind::Contains)
            .filter_map(|e| self.describe(e))
            .collect();
        out.sort();
        out
    }

    /// What the first method named `caller` (else the first function) reaches over edges of `kinds`, as Swift
    /// `qualified_name:start_line` strings, sorted (the fork tests' `reached` helper).
    pub fn reached(&self, caller: &str, kinds: &[EdgeKind]) -> Vec<String> {
        let named = |kind: NodeKind| {
            self.nodes
                .iter()
                .find(|n| n.name == caller && n.kind == kind)
        };
        let from = named(NodeKind::Method)
            .or_else(|| named(NodeKind::Function))
            .unwrap_or_else(|| panic!("no method or function named {caller}"));
        let mut out: Vec<String> = self
            .edges
            .iter()
            .filter(|e| e.source == from.id && kinds.contains(&e.kind))
            .filter_map(|e| self.name_of(&e.target))
            .filter(|n| n.language == Language::Swift)
            .map(|n| format!("{}:{}", n.qualified_name, n.start_line))
            .collect();
        out.sort();
        out
    }

    /// The one Swift function or method named `caller`.
    fn swift_caller(&self, caller: &str) -> &Node {
        let from: Vec<&Node> = self
            .nodes
            .iter()
            .filter(|n| n.name == caller && n.language == Language::Swift)
            .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method))
            .collect();
        assert_eq!(from.len(), 1, "one Swift function or method named {caller}");
        from[0]
    }

    /// The Swift `calls` edges out of the one Swift function or method named `caller` (the fork's `callsFrom`).
    pub fn calls_from(&self, caller: &str) -> Vec<Call> {
        let from = self.swift_caller(caller);
        self.edges
            .iter()
            .filter(|e| e.source == from.id && e.kind == EdgeKind::Calls)
            .filter_map(|e| Some((e, self.name_of(&e.target)?)))
            .filter(|(_, n)| n.language == Language::Swift)
            .map(|(e, n)| {
                let meta = e.metadata.as_ref();
                Call {
                    target: format!("{}:{}", n.file_path, n.qualified_name),
                    kind: n.kind.as_str().to_string(),
                    confidence: meta.and_then(|m| m.get("confidence")?.as_f64()),
                    resolved_by: meta
                        .and_then(|m| Some(m.get("resolvedBy")?.as_str()?.to_string())),
                }
            })
            .collect()
    }

    /// The one call from `caller`, which must target `target` (`file:qualified_name`); the fork's `onlyCall`.
    pub fn only_call(&self, caller: &str, target: &str) -> Call {
        let calls = self.calls_from(caller);
        let targets: Vec<&str> = calls.iter().map(|c| c.target.as_str()).collect();
        assert_eq!(targets, [target], "{calls:?}");
        calls.into_iter().next().expect("one call")
    }

    /// The `calls` targets from `caller` (`file:qualified_name`) that start with `prefix`.
    pub fn calls_into(&self, caller: &str, prefix: &str) -> Vec<String> {
        self.calls_from(caller)
            .into_iter()
            .map(|c| c.target)
            .filter(|t| t.starts_with(prefix))
            .collect()
    }

    /// Every Swift edge of `kinds` out of the one Swift function or method `caller` to a node named `target`, as
    /// `kind -> file`, sorted (the fork's `edgesOfKinds`).
    pub fn edges_of_kinds(&self, caller: &str, target: &str, kinds: &[EdgeKind]) -> Vec<String> {
        let from = self.swift_caller(caller);
        let mut out: Vec<String> = self
            .edges
            .iter()
            .filter(|e| e.source == from.id && kinds.contains(&e.kind))
            .filter_map(|e| Some((e, self.name_of(&e.target)?)))
            .filter(|(_, n)| n.language == Language::Swift && n.name == target)
            .map(|(e, n)| format!("{} -> {}", e.kind.as_str(), n.file_path))
            .collect();
        out.sort();
        out
    }

    /// The method whose qualified name is `qualified_name`.
    fn method(&self, qualified_name: &str) -> &Node {
        self.nodes
            .iter()
            .find(|n| n.kind == NodeKind::Method && n.qualified_name == qualified_name)
            .unwrap_or_else(|| panic!("no method {qualified_name}"))
    }

    /// Edges of `kinds` (any kind when empty) from the method `qualified_name` to Swift nodes named `target`, as
    /// `kind -> nodeKind qualifiedName`, sorted (the fork's `edgesFromMethod`).
    pub fn edges_from(
        &self,
        qualified_name: &str,
        target: &str,
        kinds: &[EdgeKind],
    ) -> Vec<String> {
        let from = self.method(qualified_name);
        let mut out: Vec<String> = self
            .edges
            .iter()
            .filter(|e| e.source == from.id && (kinds.is_empty() || kinds.contains(&e.kind)))
            .filter_map(|e| Some((e, self.name_of(&e.target)?)))
            .filter(|(_, n)| n.language == Language::Swift && n.name == target)
            .map(|(e, n)| {
                format!(
                    "{} -> {} {}",
                    e.kind.as_str(),
                    n.kind.as_str(),
                    n.qualified_name
                )
            })
            .collect();
        out.sort();
        out
    }

    /// The references from the method `qualified_name` named `name` that resolved to nothing, as `kind failed` (the
    /// fork's `unresolved_refs` rows a run parks as failed).
    pub fn failed_from(&self, qualified_name: &str, name: &str) -> Vec<String> {
        let from = self.method(qualified_name);
        self.failed
            .iter()
            .filter(|r| r.from_node_id == from.id && r.reference_name == name)
            .map(|r| format!("{} failed", r.reference_kind.as_str()))
            .collect()
    }

    /// The qualified names of every `calls` edge's target out of the nodes of `file`, sorted (the fork's per-file
    /// `callsFrom`).
    pub fn calls_out_of(&self, file: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .edges
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls)
            .filter(|e| self.name_of(&e.source).is_some_and(|n| n.file_path == file))
            .filter_map(|e| Some(self.name_of(&e.target)?.qualified_name.clone()))
            .collect();
        out.sort();
        out
    }

    /// The start lines of the targets of the `calls` edges made at line `line` out of the nodes of `file`.
    pub fn call_targets_at(&self, file: &str, line: u32) -> Vec<u32> {
        self.edges
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls && e.line == Some(line))
            .filter(|e| self.name_of(&e.source).is_some_and(|n| n.file_path == file))
            .filter_map(|e| Some(self.name_of(&e.target)?.start_line))
            .collect()
    }

    /// The qualified names of the `calls` targets out of every node of `file` named `caller`, sorted and once each (the
    /// fork's `callTargets`).
    pub fn call_targets(&self, file: &str, caller: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .edges
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls)
            .filter(|e| {
                self.name_of(&e.source)
                    .is_some_and(|n| n.file_path == file && n.name == caller)
            })
            .filter_map(|e| Some(self.name_of(&e.target)?.qualified_name.clone()))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Every node named `name`, as `kind qualifiedName`.
    pub fn named(&self, name: &str) -> Vec<String> {
        self.nodes
            .iter()
            .filter(|n| n.name == name)
            .map(|n| format!("{} {}", n.kind.as_str(), n.qualified_name))
            .collect()
    }
}
