//! C++ overload selection skips deleted declarations and reads a macro's expanded method signature.

use resolve_context_memory::MemoryContext;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_cpp_overloads::cpp_overload_for;
use shared_model::{EdgeKind, Language, NodeKind};

#[test]
fn zut_is_cpp_deleted_function() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("p.hpp", "void reset(T* p) = delete;\nvoid reset(int p);\nvoid reset(int p) { x = delete_me; }\nvoid reset(\n  T* p) =\n  delete;");
    // Without a readable call site the first non-deleted candidate wins, regardless of argument fit.
    let r = uref("caller", "reset", EdgeKind::Calls.into(), "caller.cpp", Language::Cpp, 1);
    let fallback = node("fallback", NodeKind::Method, "reset", "P::reset", "p.hpp", Language::Cpp, 2);
    for (case, file, line, signature, expected) in [
        ("deleted before the semicolon", "p.hpp", 1, None, "fallback"),
        ("plain declaration", "p.hpp", 2, None, "first"),
        ("delete_me in the body", "p.hpp", 3, None, "first"),
        ("over three lines", "p.hpp", 4, None, "fallback"),
        ("macro-defined method", "p.hpp", 1, Some("void P::reset(T* p)"), "first"),
        ("unreadable file", "none.hpp", 1, None, "first"),
    ] {
        let mut first = node("first", NodeKind::Method, "reset", "P::reset", file, Language::Cpp, line);
        first.signature = signature.map(str::to_owned);
        let chosen = cpp_overload_for(vec![first, fallback.clone()], "reset", &r, &ctx).unwrap();
        assert_eq!(chosen.id, expected, "{case}");
    }
}

#[test]
fn zut_cpp_macro_method_head() {
    let head = "inline const FileDescriptor* Descriptor::file() const";
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "d.h",
        "PROTOBUF_DEFINE_ACCESSOR(Descriptor, file, const FileDescriptor*)\nvoid file(int index);\nvoid file();",
    );
    ctx.add_file("caller.cpp", "file();");
    let mut r = uref("caller", "file", EdgeKind::Calls.into(), "caller.cpp", Language::Cpp, 1);
    r.column = 0;
    let fallback = node("fallback", NodeKind::Method, "file", "Descriptor::file", "d.h", Language::Cpp, 3);
    // Only an expanded method head supplies the zero-argument list. Otherwise the next declaration takes an index.
    for (case, kind, signature, expected) in [
        ("expanded macro head", NodeKind::Method, Some(head), "first"),
        ("parameter list only", NodeKind::Method, Some("()"), "fallback"),
        ("no signature", NodeKind::Method, None, "fallback"),
        ("function", NodeKind::Function, Some(head), "fallback"),
    ] {
        let mut first = node("first", kind, "file", "Descriptor::file", "d.h", Language::Cpp, 1);
        first.signature = signature.map(str::to_owned);
        let chosen = cpp_overload_for(vec![first, fallback.clone()], "file", &r, &ctx).unwrap();
        assert_eq!(chosen.id, expected, "{case}");
    }
}
