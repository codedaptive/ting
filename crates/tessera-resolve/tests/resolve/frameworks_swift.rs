//! The SwiftUI and UIKit framework resolvers (fork `src/resolution/frameworks/swift.ts`, the `swiftui` and `uikit`
//! resolvers' detection, suffix, kind and folder branches; and `swiftui-viewer-noise.test.ts`, the part that is
//! resolution: a view is indexed once). Convention answers are read directly from each resolver, using hand-made or
//! kernel-extracted nodes; the driver composition separately checks that view and app structs are indexed once.
//!
//! Not ported: the viewer's entry-point and ui-server assertions, which are not resolution. SwiftUI and UIKit use the
//! trait's empty extraction result; their kernel nodes need no framework duplicates.

use ::extract_base::kernel_parse::extract_file;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::Visibility;

use crate::frameworks_support::{hand_node, reference, Project};

fn swift_node(kind: NodeKind, name: &str, file: &str) -> Node {
    hand_node(kind, name, name, file, Language::Swift, 1)
}

fn ctx(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

fn framework(name: &str) -> std::sync::Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default()
        .get(name)
        .unwrap_or_else(|| panic!("the {name} resolver"))
}

/// The answer `framework` gives a reference to `name` written in `language` from `file`: `file:qualified name` and the
/// confidence, or nothing.
fn answer(framework_name: &str, name: &str, file: &str, language: Language, ctx: &MemoryContext) -> Option<(String, f64)> {
    let r = reference(
        "fn:caller",
        name,
        ReferenceKind::Edge(EdgeKind::References),
        language,
        file,
        1,
    );
    let found = framework(framework_name).resolve(&r, ctx, &RustMemo::default())?;
    let node = ctx.get_node_by_id(&found.target_node_id)?;
    Some((format!("{}:{}", node.file_path, node.qualified_name), found.confidence))
}

fn swiftui_answer(name: &str, from: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    answer("swiftui", name, from, Language::Swift, ctx)
}

fn uikit_answer(name: &str, from: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    answer("uikit", name, from, Language::Swift, ctx)
}

/// The kernel's nodes for each Swift file, in one context, with their source ranges, visibility and qualified names.
/// Nodes are inserted in `files` order; the context's indexed-file listing is separately sorted.
fn indexed(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        let found = extract_file(path, content, Language::Swift)
            .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        ctx.add_file(path, content);
        for n in found.nodes {
            ctx.add_node(n);
        }
    }
    ctx
}

/// A struct declared inside `build`'s body, on line 2; the body spans lines 1 to 4.
const LOCAL_VIEW: &str = "func build() {\n    struct HomeView {}\n    _ = HomeView()\n}\n";

/// A private struct in the Models folder, and the same struct without the modifier.
const PRIVATE_MODEL: &str = "private struct Account {}\n";
const OPEN_MODEL: &str = "struct Account {}\n";

pub(crate) mod detection;
pub(crate) mod suffixes;
pub(crate) mod visibility;
pub(crate) mod access;
