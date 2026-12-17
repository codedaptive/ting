//! Exact-name matching: the C/C++ macro-call, JS/Go receiver-less, PHP, Lua and Python bare call filters.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_filters::exact_name_filter;
use resolve_base_model::context::ResolutionContext;
use resolve_name_memo::ExactNameMemo;

fn candidate(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str, lang: Language) -> Node {
    node(id, kind, name, qualified, file, lang, 2)
}

fn target(lang: Language, name: &str, source: Option<&str>, column: u32, nodes: Vec<Node>) -> Option<String> {
    let mut ctx = context_of(nodes);
    if let Some(source) = source {
        ctx.add_file("caller", source);
    }
    let mut r = uref("caller-id", name, EdgeKind::Calls.into(), "caller", lang, 1);
    r.column = column;
    let candidates = ctx.shared_nodes_by_name(&r.reference_name);
    let memo = ExactNameMemo::default();
    let admits = exact_name_filter(&r, &ctx, &candidates, &memo);
    let mut kept = candidates.iter().filter(|node| admits(node));
    let first = kept.next().map(|node| node.id.clone());
    assert!(kept.next().is_none(), "a namesake escaped the scope filter");
    first
}

fn define(lang: Language) -> Node {
    let mut n = candidate("macro", NodeKind::Constant, "PREFIX", "PREFIX", "macros.h", lang);
    n.signature = Some("  # define PREFIX(x) x".into());
    n
}

#[test]
fn c_macro_call_excludes_struct() {
    let structure = candidate("struct", NodeKind::Struct, "PREFIX", "PREFIX", "caller", Language::C);
    assert_eq!(target(Language::C, "PREFIX", Some("PREFIX(x)"), 0, vec![define(Language::C), structure]), None);
}

#[test]
fn js_bare_it_prefers_function_over_property() {
    let property = candidate("property", NodeKind::Property, "it", "Spec::it", "caller", Language::Javascript);
    let function = candidate("function", NodeKind::Function, "it", "it", "other.js", Language::Javascript);
    assert_eq!(target(Language::Javascript, "it", Some("it('x', fn)"), 0, vec![property, function]).as_deref(), Some("function"));
}

#[test]
fn go_bare_relogin_rejects_method() {
    let method = candidate("method", NodeKind::Method, "relogin", "Client::relogin", "other.go", Language::Go);
    assert_eq!(target(Language::Go, "relogin", Some("relogin(ctx)"), 0, vec![method]), None);
}

#[test]
fn php_bare_redirect_prefers_function() {
    let method = candidate("method", NodeKind::Method, "redirect", "ApiDocsController::redirect", "caller", Language::Php);
    let function = candidate("function", NodeKind::Function, "redirect", "redirect", "other.php", Language::Php);
    assert_eq!(target(Language::Php, "redirect", Some("return redirect($url);"), 7, vec![method, function]).as_deref(), Some("function"));
}

#[test]
fn lua_bare_tostring_rejects_lone_method() {
    let method = candidate("method", NodeKind::Method, "tostring", "Buffer::tostring", "other.lua", Language::Lua);
    assert_eq!(target(Language::Lua, "tostring", None, 0, vec![method]), None);
}
