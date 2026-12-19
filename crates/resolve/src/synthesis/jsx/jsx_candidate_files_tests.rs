use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

use super::jsx_candidate_files::jsx_candidate_files;

#[test]
fn keeps_files_with_js_family_nodes_in_context_order() {
    let mut ctx = MemoryContext::default();
    for (file, content, function) in [
        ("view.vue", "", Some(("render", Language::Javascript))),
        ("text.rs", "let s = \"<Child/>\";", Some(("text", Language::Rust))),
        ("empty.tsx", "", None),
        ("app.ts", "", Some(("app", Language::Typescript))),
    ] {
        ctx.add_file(file, content);
        if let Some((name, language)) = function {
            ctx.add_node(node(name, NodeKind::Function, name, name, file, language, 1));
        }
    }
    let candidates: Vec<_> = jsx_candidate_files(&ctx).collect();
    assert_eq!(candidates.len(), 2);
    for ((file, nodes), (path, name)) in candidates.iter().zip([("app.ts", "app"), ("view.vue", "render")]) {
        assert_eq!(file, path);
        assert_eq!(nodes.len(), 1, "{path}");
        assert_eq!(nodes[0].name, name, "{path}");
    }
}
