//! The Vapor framework resolver (fork `src/resolution/frameworks/swift.ts`, `vaporResolver`), against `vapor-route-handlers.test.ts`,
//! `vapor-closure-routes.test.ts`, `vapor-closure-route-body.test.ts`, the Vapor part of `frameworks.test.ts` (the
//! extraction cases at 1918–2000 and the commented-route case at 2268–2284), and the Vapor-specific source branches
//! (detection, the handler claim, the pattern order). Extraction is read from `extract`; handler binding is read
//! through the driver, over the kernel's Swift nodes.
//!
//! The non-Swift extraction guard is tested directly: the same `use:` route text yields no nodes or references for a
//! non-`.swift` path and yields a route and reference for a `.swift` path.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_framework_api::FrameworkExtractionResult;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_scope_data::RustMemo;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

use crate::frameworks_support::{hand_node, reference, store_run, Project};

const PACKAGE: &str = "// swift-tools-version:5.9\nimport PackageDescription\nlet package = Package(name: \"App\", dependencies: [.package(url: \"https://github.com/vapor/vapor.git\", from: \"4.0.0\")])\n";

fn vapor() -> std::sync::Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default()
        .get("vapor")
        .expect("the vapor resolver")
}

fn extract(content: &str) -> FrameworkExtractionResult {
    vapor().extract("routes.swift", content)
}

fn names(nodes: &[Node]) -> Vec<String> {
    let mut names: Vec<String> = nodes.iter().map(|n| n.name.clone()).collect();
    names.sort();
    names
}

fn reference_names(result: &FrameworkExtractionResult) -> Vec<String> {
    let mut names: Vec<String> = result.references.iter().map(|r| r.reference_name.clone()).collect();
    names.sort();
    names
}

fn controller(name: &str, method: &str) -> String {
    format!(
        "import Vapor\nenum {name} {{\n    static func {method}(req: Request) async throws -> String {{ \"{name}\" }}\n}}\n"
    )
}

fn vapor_answer(name: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    let r = reference("fn:caller", name, ReferenceKind::Edge(EdgeKind::References), Language::Swift, "Sources/App/routes.swift", 1);
    let found = vapor().resolve(&r, ctx, &RustMemo::default())?;
    let node = ctx.get_node_by_id(&found.target_node_id)?;
    Some((format!("{}:{}", node.file_path, node.qualified_name), found.confidence))
}

fn swift(kind: NodeKind, name: &str, file: &str) -> Node {
    hand_node(kind, name, name, file, Language::Swift, 1)
}

/// The calls the closure route named `route` makes, in reference order.
fn closure_calls(found: &FrameworkExtractionResult, route: &str) -> Vec<String> {
    let id = found.nodes.iter().find(|n| n.name == route).expect("the route").id.clone();
    found
        .references
        .iter()
        .filter(|r| r.from_node_id == id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.clone())
        .collect()
}

pub(crate) mod routes;
pub(crate) mod handlers;
pub(crate) mod closures;
