//! A Swift project for resolution tests (real files through the kernel extractor, supertype edges recorded), and a lookup of
//! its declarations by line.

use ::source_model::detect_language;
use ::extract_base::kernel_parse::extract_file;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;

use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// A `MemoryContext` holding every file and the nodes the kernel extracts from it, with the `extends` / `implements`
/// edges resolved and recorded (and the unresolved ones parked), as a store does before the other references resolve.
pub(crate) fn swift_project(files: &[(&str, &str)]) -> MemoryContext {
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
    for r in refs {
        let targets = ctx.get_nodes_by_name(&r.reference_name);
        if let [target] = targets.as_slice() {
            ctx.record_supertype(&r.from_node_id, &target.id);
        } else {
            ctx.record_unresolved_supertype(&r.from_node_id, &r.reference_name);
        }
    }
    ctx
}

/// The declaration starting at `line` of `file` (file and import nodes skipped), or a panic naming the line.
pub(crate) fn node_at(ctx: &MemoryContext, file: &str, line: u32) -> Node {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.start_line == line && !matches!(n.kind, NodeKind::File | NodeKind::Import))
        .unwrap_or_else(|| panic!("{file}:{line}: {:?}", ctx.get_nodes_in_file(file)))
}
