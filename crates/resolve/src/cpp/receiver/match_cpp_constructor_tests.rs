// codechi:test rit
//! `match_cpp_constructor`: the one admitting overload's definition, else no edge; None for other references.

use super::match_cpp_constructor::match_cpp_constructor;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// doctest's `String` (a declaration and a definition each of `()` and `(const char* in)`), `Opt` (one defaulted
/// parameter, declared and defined) and `List` (an `initializer_list` overload beside `()`), all in `doctest`; the
/// caller is `doctest::parseIntOption`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (id, qualified) in [("string", "doctest::String"), ("opt", "doctest::Opt"), ("list", "doctest::List")] {
        let name = qualified.rsplit("::").next().unwrap_or_default();
        ctx.add_node(node(id, NodeKind::Class, name, qualified, "doctest.hpp", Language::Cpp, 2));
    }
    for (id, qualified, line, signature) in [
        ("string_decl", "doctest::String::String", 4, "();"),
        ("string_decl_char", "doctest::String::String", 5, "(const char* in);"),
        ("string_def", "doctest::String::String", 7, "()"),
        ("string_def_char", "doctest::String::String", 8, "(const char* in)"),
        ("opt_decl", "doctest::Opt::Opt", 12, "(int level = 0);"),
        ("opt_def", "doctest::Opt::Opt", 14, "(int level)"),
        ("list_empty", "doctest::List::List", 18, "()"),
        ("list_init", "doctest::List::List", 19, "(std::initializer_list<int> xs)"),
    ] {
        let name = qualified.rsplit("::").next().unwrap_or_default();
        let mut n = node(id, NodeKind::Method, name, qualified, "doctest.hpp", Language::Cpp, line);
        n.signature = Some(signature.to_owned());
        ctx.add_node(n);
    }
    ctx.add_node(node("parse_int", NodeKind::Function, "parseIntOption", "doctest::parseIntOption", "doctest.hpp", Language::Cpp, 30));
    ctx
}

#[test]
fn zut_match_cpp_constructor() {
    let ctx = project();
    let mut failures = Vec::new();
    for (row, name, want) in [
        ("no arguments: the () definition", "String::String/0", Some(Some("string_def"))),
        ("one argument: the char* definition", "String::String/1", Some(Some("string_def_char"))),
        ("an arity no overload admits", "String::String/2", Some(None)),
        ("a defaulted parameter admits zero arguments", "Opt::Opt/0", Some(Some("opt_def"))),
        ("a defaulted parameter admits one", "Opt::Opt/1", Some(Some("opt_def"))),
        ("an initializer_list overload declines", "List::List/0", Some(None)),
        ("not a constructor reference", "foo", None),
    ] {
        let r = uref("parse_int", name, EdgeKind::Calls.into(), "doctest.hpp", Language::Cpp, 31);
        let got = match_cpp_constructor(&r, &ctx)
            .map(|answer| answer.map(|e| (e.target_node_id, e.confidence, e.resolved_by)));
        let want = want.map(|answer| answer.map(|id: &str| (id.to_owned(), 0.9, ResolvedBy::QualifiedName)));
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
