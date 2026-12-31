// codechi:test rit
//! `cpp_overload_parameters`: an overload's own list, or its class declaration's when that gives the defaults.

use super::cpp_overload_parameters::cpp_overload_parameters;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

const TEXT: &str = "struct P {
  void emit(int a, int b = 0);
  void emit(const char* s);
};
void P::emit(int a, int b) {}
void P::emit(const char* s) {}
void P::emit(long a, long b) {}
void emit(int x) {}";

fn at(id: &str, kind: NodeKind, qualified: &str, line: u32) -> Node {
    let mut n = node(id, kind, "emit", qualified, "p.hpp", Language::Cpp, line);
    n.end_line = line;
    n
}

#[test]
fn zut_cpp_overload_parameters() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("p.hpp", TEXT);
    let mut class = node("p", NodeKind::Struct, "P", "P", "p.hpp", Language::Cpp, 1);
    class.end_line = 4;
    ctx.add_node(class);
    let mut macro_made = at("macro", NodeKind::Method, "P::emit", 8);
    macro_made.signature = Some("inline void P::emit(short z) const".to_owned());
    let mut failures = Vec::new();
    for (row, n, want) in [
        ("in its class: its own", at("in", NodeKind::Method, "P::emit", 2), Some("int a, int b = 0")),
        ("out of line: the declaration with the defaults", at("out", NodeKind::Method, "P::emit", 5), Some("int a, int b = 0")),
        ("out of line, its declaration has no default", at("plain", NodeKind::Method, "P::emit", 6), Some("const char* s")),
        ("out of line, no declaration has its types", at("other", NodeKind::Method, "P::emit", 7), Some("long a, long b")),
        ("a function: its own", at("free", NodeKind::Function, "emit", 8), Some("int x")),
        ("a macro-defined method: its expanded head", macro_made, Some("short z")),
        ("an unreadable file", node("none", NodeKind::Method, "emit", "P::emit", "none.hpp", Language::Cpp, 1), None),
    ] {
        let got = cpp_overload_parameters(&n, "emit", &ctx);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
