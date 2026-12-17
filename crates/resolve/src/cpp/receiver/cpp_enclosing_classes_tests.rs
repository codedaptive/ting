// codechi:test rit
//! `cpp_enclosing_classes`: the owner, then each enclosing class up to the first namespace, at most eight.

use super::cpp_enclosing_classes::cpp_enclosing_classes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

/// Classes `ns::A`, `ns::A::B`, `ns::A::B::C`; the variable `V` and the C++ function `ns::A::F` are not classes; the
/// nine-deep chain `K::K::...::K` is classes all the way down.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (kind, qualified) in [
        (NodeKind::Class, "ns::A"),
        (NodeKind::Struct, "ns::A::B"),
        (NodeKind::Union, "ns::A::B::C"),
        (NodeKind::Variable, "V"),
        (NodeKind::Function, "ns::A::F"),
    ] {
        ctx.add_node(node(qualified, kind, "x", qualified, "a.hpp", Language::Cpp, 1));
    }
    for depth in 1..=9 {
        let qualified = vec!["K"; depth].join("::");
        ctx.add_node(node(&qualified, NodeKind::Class, "K", &qualified, "k.hpp", Language::Cpp, 1));
    }
    ctx
}

#[test]
fn zut_classes_lookup_passes_through() {
    let ctx = project();
    let mut failures = Vec::new();
    for (row, owner, want) in [
        ("innermost first, up to the namespace", "ns::A::B::C", vec!["ns::A::B::C", "ns::A::B", "ns::A"]),
        ("a top-level class alone", "Top", vec!["Top"]),
        ("a non-class scope stops the walk", "V::Local", vec!["V::Local"]),
        ("a function scope stops the walk", "ns::A::F::Local", vec!["ns::A::F::Local"]),
        (
            "at most eight",
            "K::K::K::K::K::K::K::K::K",
            vec![
                "K::K::K::K::K::K::K::K::K",
                "K::K::K::K::K::K::K::K",
                "K::K::K::K::K::K::K",
                "K::K::K::K::K::K",
                "K::K::K::K::K",
                "K::K::K::K",
                "K::K::K",
                "K::K",
            ],
        ),
    ] {
        let got = cpp_enclosing_classes(owner, &ctx);
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
