// codechi:test rit
//! `cpp_member_owner`: a class's own name, a member's class, a written `Cls::fn(` head; None outside a class.

use super::cpp_member_owner::cpp_member_owner;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn at(kind: NodeKind, qualified: &str, line: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node(qualified, kind, name, qualified, "impl.cpp", Language::Cpp, line)
}

/// `ns::Api` is a class with a nested class `ns::Api::Inner`; `ns::Api::_Internal` is only named, declared in `Api`.
/// `impl.cpp` writes the function heads the function-kind rows read.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "impl.cpp",
        "void Api::Swap(Api* other) {\n}\nvoid helper() {\n}\ntemplate <>\nvoid Api<int>\n::Clear() {\n}\nApi::~Api() {}",
    );
    ctx.add_node(at(NodeKind::Class, "ns::Api", 20));
    ctx.add_node(at(NodeKind::Class, "ns::Api::Inner", 30));
    ctx
}

#[test]
fn zut_owner_of_each_caller() {
    let ctx = project();
    let mut failures = Vec::new();
    for (row, caller, want) in [
        ("a class is its own", at(NodeKind::Class, "ns::Api", 20), Some("ns::Api")),
        ("a method of a class", at(NodeKind::Method, "ns::Api::Swap", 40), Some("ns::Api")),
        ("a method of a nested class", at(NodeKind::Method, "ns::Api::Inner::get", 41), Some("ns::Api::Inner")),
        ("a class known only by its outer class", at(NodeKind::Method, "ns::Api::_Internal::f", 42), Some("ns::Api::_Internal")),
        ("a namespace's method", at(NodeKind::Method, "ns::helper", 43), None),
        ("a free function", at(NodeKind::Function, "helper", 3), None),
        ("a function written Cls::fn(", at(NodeKind::Function, "ns::Api::Swap", 1), Some("ns::Api")),
        ("a function head over three lines with template arguments", at(NodeKind::Function, "ns::Api::Clear", 5), Some("ns::Api")),
        ("a destructor head", at(NodeKind::Function, "ns::Api::Api", 9), Some("ns::Api")),
        ("a function not written Cls::fn(", at(NodeKind::Function, "ns::Api::helper", 3), None),
        ("a file", at(NodeKind::File, "ns::Api::impl", 1), None),
    ] {
        let got = cpp_member_owner(&caller, &ctx);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
