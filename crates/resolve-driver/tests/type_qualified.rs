use resolve_driver::ReferenceResolver;

use ::shared_model::{EdgeKind, UnresolvedReference};

#[test]
fn resolved_calls_link_the_caller_to_the_qualifying_type() {
    for (ctx, file, call) in [
        (
            project(&[(
                "A.swift",
                "struct Helper {\n    static func help() {}\n}\nfunc run() { Helper.help() }\n",
            )]),
            "A.swift",
            "Helper.help",
        ),
        (
            project(&[(
                "src/lib.rs",
                "struct Limits;\nimpl Limits {\n    fn new() -> Self { Self } }\nfn run() { Limits::new(); }\n",
            )]),
            "src/lib.rs",
            "Limits::new",
        ),
    ] {
        let resolver = ReferenceResolver::new(&ctx);
        let caller = node_at(&ctx, file, 4);
        let result = resolver.resolve_all(&[UnresolvedReference {
            from_node_id: caller.id.clone(),
            reference_name: call.into(),
            reference_kind: EdgeKind::Calls.into(),
            line: 4,
            column: 0,
            file_path: None,
            language: None,
            candidates: None,
            row_id: None,
        }]);
        let edges = resolver.type_qualified_call_edges(&result.resolved);
        assert_eq!(edges.len(), 1, "{call}");
        assert_eq!(edges[0].kind, EdgeKind::References, "{call}");
        assert_eq!(edges[0].source, caller.id, "{call}");
        assert_eq!(edges[0].target, node_at(&ctx, file, 1).id, "{call}");
    }
}

use ::source_model::detect_language;
use ::extract_base::kernel_parse::extract_file;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;


use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// A `MemoryContext` holding every file and the nodes the kernel extracts from it, with the `extends` / `implements`
/// edges resolved and recorded (and the unresolved ones parked), as a store does before the other references resolve.
fn project(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    let mut refs = Vec::new();
    for (path, content) in files {
        let language = detect_language(path, Some(content), None);
        let found = extract_file(path, content, language)
            .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        ctx.add_file(path, content);
        for n in found.nodes {
            ctx.add_node(n);
        }
        refs.extend(found.unresolved_references.into_iter().filter(|r| {
            matches!(
                r.reference_kind,
                ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements)
            )
        }));
    }
    let resolver = ReferenceResolver::new(&ctx);
    let done = resolver.resolve_all(&refs);
    let made = resolver.create_edges(&done.resolved);
    for e in &made {
        ctx.record_supertype(&e.source, &e.target);
    }
    for r in &done.unresolved {
        ctx.record_unresolved_supertype(&r.from_node_id, &r.reference_name);
    }
    ctx
}

/// The declaration starting at `line` of `file` (file and import nodes skipped), or a panic naming the line.
fn node_at(ctx: &MemoryContext, file: &str, line: u32) -> Node {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.start_line == line && !matches!(n.kind, NodeKind::File | NodeKind::Import))
        .unwrap_or_else(|| panic!("{file}:{line}: {:?}", ctx.get_nodes_in_file(file)))
}
