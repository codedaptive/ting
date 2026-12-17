// codechi:test rit
//! Exact-name matching: the C/C++ macro-call, JS/Go receiver-less, PHP, Lua and Python bare call filters.

use crate::name_match::ExactNameMemo;
use super::match_by_exact_name;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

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
    match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default()).map(|m| m.target_node_id)
}

fn define(lang: Language) -> Node {
    let mut n = candidate("macro", NodeKind::Constant, "PREFIX", "PREFIX", "macros.h", lang);
    n.signature = Some("  # define PREFIX(x) x".into());
    n
}

/// Fork name-matcher.ts:14539-14545,14608: a macro namesake excludes a struct.
#[test]
fn c_macro_call_excludes_struct() {
    let structure = candidate("struct", NodeKind::Struct, "PREFIX", "PREFIX", "caller", Language::C);
    assert_eq!(target(Language::C, "PREFIX", Some("PREFIX(x)"), 0, vec![define(Language::C), structure]), None);
}

/// Fork name-matcher.ts:14539-14545,14608: functions survive C++ macro filtering.
#[test]
fn cpp_macro_call_keeps_function() {
    let structure = candidate("struct", NodeKind::Struct, "PREFIX", "PREFIX", "caller", Language::Cpp);
    let function = candidate("function", NodeKind::Function, "PREFIX", "PREFIX", "other.cpp", Language::Cpp);
    assert_eq!(target(Language::Cpp, "PREFIX", Some("PREFIX(x)"), 0, vec![define(Language::Cpp), structure, function]).as_deref(), Some("function"));
}

/// Fork name-matcher.ts:14544-14545,14608: without a define, a struct remains eligible.
#[test]
fn c_call_without_define_keeps_struct() {
    let structure = candidate("struct", NodeKind::Struct, "PREFIX", "PREFIX", "caller", Language::C);
    assert_eq!(target(Language::C, "PREFIX", Some("PREFIX(x)"), 0, vec![structure]).as_deref(), Some("struct"));
}

/// Fork name-matcher.ts:4447-4449,4539-4564,14621-14625: bare `it` excludes the interface property.
#[test]
fn js_bare_it_prefers_function_over_property() {
    let property = candidate("property", NodeKind::Property, "it", "Spec::it", "caller", Language::Javascript);
    let function = candidate("function", NodeKind::Function, "it", "it", "other.js", Language::Javascript);
    assert_eq!(target(Language::Javascript, "it", Some("it('x', fn)"), 0, vec![property, function]).as_deref(), Some("function"));
}

/// Fork name-matcher.ts:4447-4449,4539-4564,14621-14625: a property alone cannot answer bare `it`.
#[test]
fn js_bare_it_rejects_lone_property() {
    let property = candidate("property", NodeKind::Property, "it", "Spec::it", "other.js", Language::Javascript);
    assert_eq!(target(Language::Javascript, "it", Some("it('x', fn)"), 0, vec![property]), None);
}

/// Fork name-matcher.ts:4539-4564,14621-14625: `return` permits a receiver-less call.
#[test]
fn js_return_describe_rejects_member() {
    let member = candidate("property", NodeKind::Property, "describe", "Spec::describe", "other.js", Language::Javascript);
    assert_eq!(target(Language::Javascript, "describe", Some("return describe('x')"), 7, vec![member]), None);
}

/// Fork name-matcher.ts:4557-4560,14621-14625: a closing statement header permits a bare call.
#[test]
fn js_after_if_header_rejects_member() {
    let member = candidate("method", NodeKind::Method, "setOpen", "Dialog::setOpen", "other.js", Language::Javascript);
    assert_eq!(target(Language::Javascript, "setOpen", Some("if (open) setOpen()"), 10, vec![member]), None);
}

/// Fork name-matcher.ts:4460-4462,4539-4564,14621-14625: a Go bare call cannot target a method.
#[test]
fn go_bare_relogin_rejects_method() {
    let method = candidate("method", NodeKind::Method, "relogin", "Client::relogin", "other.go", Language::Go);
    assert_eq!(target(Language::Go, "relogin", Some("relogin(ctx)"), 0, vec![method]), None);
}

/// Fork name-matcher.ts:4460-4462,4545-4547: a call at its receiver is not bare.
#[test]
fn go_receiver_call_keeps_method() {
    let method = candidate("method", NodeKind::Method, "relogin", "Client::relogin", "other.go", Language::Go);
    assert_eq!(target(Language::Go, "relogin", Some("l.relogin(ctx)"), 0, vec![method]).as_deref(), Some("method"));
}

/// Fork name-matcher.ts:4542-4544,14625: a missing line does not establish a bare call.
#[test]
fn js_missing_source_line_keeps_property() {
    let property = candidate("property", NodeKind::Property, "it", "Spec::it", "other.js", Language::Javascript);
    assert_eq!(target(Language::Javascript, "it", Some(""), 0, vec![property]).as_deref(), Some("property"));
}

/// Fork name-matcher.ts:4522-4537,14626-14627: PHP bare calls retain functions, not methods.
#[test]
fn php_bare_redirect_prefers_function() {
    let method = candidate("method", NodeKind::Method, "redirect", "ApiDocsController::redirect", "caller", Language::Php);
    let function = candidate("function", NodeKind::Function, "redirect", "redirect", "other.php", Language::Php);
    assert_eq!(target(Language::Php, "redirect", Some("return redirect($url);"), 7, vec![method, function]).as_deref(), Some("function"));
}

/// Fork name-matcher.ts:4522-4537,14626-14627: a PHP method alone cannot answer a bare call.
#[test]
fn php_bare_redirect_rejects_lone_method() {
    let method = candidate("method", NodeKind::Method, "redirect", "ApiDocsController::redirect", "other.php", Language::Php);
    assert_eq!(target(Language::Php, "redirect", Some("return redirect($url);"), 7, vec![method]), None);
}

/// Fork name-matcher.ts:14505,14628-14629: Lua bare calls reject methods without reading source.
#[test]
fn lua_bare_tostring_rejects_lone_method() {
    let method = candidate("method", NodeKind::Method, "tostring", "Buffer::tostring", "other.lua", Language::Lua);
    assert_eq!(target(Language::Lua, "tostring", None, 0, vec![method]), None);
}

/// Fork name-matcher.ts:14505,14628-14629: Lua bare calls retain a same-named function.
#[test]
fn lua_bare_tostring_prefers_function() {
    let method = candidate("method", NodeKind::Method, "tostring", "Buffer::tostring", "caller", Language::Lua);
    let function = candidate("function", NodeKind::Function, "tostring", "tostring", "other.lua", Language::Lua);
    assert_eq!(target(Language::Lua, "tostring", Some("tostring(x)"), 0, vec![method, function]).as_deref(), Some("function"));
}

/// Fork name-matcher.ts:14505,14628-14629: Luau applies the same bare method exclusion.
#[test]
fn luau_bare_tostring_rejects_method() {
    let method = candidate("method", NodeKind::Method, "tostring", "Buffer::tostring", "other.luau", Language::Luau);
    assert_eq!(target(Language::Luau, "tostring", Some("tostring(x)"), 0, vec![method]), None);
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4663: a Python bare call rejects a lone method.
    #[test]
    fn zit_python_bare_call_rejects_lone_method() {
        let method = candidate("method", NodeKind::Method, "tostring", "Buffer::tostring", "other.py", Language::Python);
        assert_eq!(target(Language::Python, "tostring", Some("tostring(x)"), 0, vec![method]), None);
    }
}
