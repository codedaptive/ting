// codechi:test rit
//! `is_cpp_deleted_function`: `= delete` between the name and the declaration's `;` or body.

use super::is_cpp_deleted_function::is_cpp_deleted_function;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const TEXT: &str = "void reset(T* p) = delete;\nvoid reset(int p);\nvoid reset(int p) { x = delete_me; }\nvoid reset(\n  T* p) =\n  delete;";

#[test]
fn zut_is_cpp_deleted_function() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("p.hpp", TEXT);
    let mut failures = Vec::new();
    for (row, file, line, signature, want) in [
        ("= delete before the ;", "p.hpp", 1, None, true),
        ("a plain declaration", "p.hpp", 2, None, false),
        ("= delete... in the body", "p.hpp", 3, None, false),
        ("over three lines", "p.hpp", 4, None, true),
        ("a macro-defined method", "p.hpp", 1, Some("void P::reset(T* p)"), false),
        ("an unreadable file", "none.hpp", 1, None, false),
    ] {
        let mut n = node("m", NodeKind::Method, "reset", "P::reset", file, Language::Cpp, line);
        n.signature = signature.map(str::to_owned);
        let got = is_cpp_deleted_function(&n, "reset", &ctx);
        if got != want {
            failures.push(format!("{row}: got {got}, want {want}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
