//! Port of resolution.test.ts "Name Matcher" and "Ubiquitous-name ceiling" cases, over `MemoryContext`.

use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_go_memo::GoMemo;
use resolve_driver::match_reference;
use resolve_name_memo::ExactNameMemo;
use resolve_scope_data::RustMemo;
use resolve_type_memo::SwiftMemo;

fn call(name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, line)
}

fn method(
    id: &str,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    node(id, NodeKind::Method, name, qualified, file, language, line)
}

#[test]
fn js_match_receiver_routes_typed_calls_to_instance_methods() {
    use ::resolve_context_memory::MemoryContext;
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.js", "const expansion = new SemanticExpansionController();\nexpansion.intent(c);");
        ctx.add_node(method("intent", "intent", "SemanticExpansionController::intent", "semantic-zoom.mjs", Language::Javascript, 2));
        let r = call("expansion.intent", "use.js", language, 2);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, Some(("intent".into(), ResolvedBy::InstanceMethod, 0.9)), "{language:?}");
    }
}

#[test]
fn js_host_global_called_only_as_receiver_takes_no_project_class() {
    use ::resolve_context_memory::MemoryContext;
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", "let router: Router;\nrouter.back();\nhistory.back();");
    ctx.add_node(method("back", "back", "Router::back", "router.ts", Language::Typescript, 2));
    ctx.add_node(node("history", NodeKind::Class, "history", "history", "nav.ts", Language::Typescript, 1));
    ctx.add_node(method("history-back", "back", "history::back", "nav.ts", Language::Typescript, 2));
    let run = |name, line| match_reference(&call(name, "use.ts", Language::Typescript, line), &ctx,
        &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
    assert_eq!(run("router.back", 2), Some(("back".into(), ResolvedBy::InstanceMethod, 0.9)));
    assert_eq!(run("history.back", 3), None);
}

#[test]
fn js_host_global_name_the_file_declares_is_typed() {
    use ::resolve_context_memory::MemoryContext;
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", "let router: Router;\nhistory: Router;\nhistory.back();");
    ctx.add_node(method("back", "back", "Router::back", "router.ts", Language::Typescript, 2));
    let got = match_reference(&call("history.back", "use.ts", Language::Typescript, 3), &ctx,
        &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
    assert_eq!(got, Some(("back".into(), ResolvedBy::InstanceMethod, 0.9)));
}
