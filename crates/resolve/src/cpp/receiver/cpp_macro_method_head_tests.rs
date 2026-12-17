// codechi:test rit
//! `cpp_macro_method_head`: a method's signature when it writes `Class::name(`.

use super::cpp_macro_method_head::cpp_macro_method_head;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_cpp_macro_method_head() {
    let head = "inline const FileDescriptor* Descriptor::file() const";
    let mut failures = Vec::new();
    for (row, kind, signature, want) in [
        ("an expanded macro head", NodeKind::Method, Some(head), Some(head)),
        ("a parameter list only", NodeKind::Method, Some("()"), None),
        ("no signature", NodeKind::Method, None, None),
        ("a function", NodeKind::Function, Some(head), None),
    ] {
        let mut n = node("m", kind, "file", "Descriptor::file", "d.h", Language::Cpp, 1);
        n.signature = signature.map(str::to_owned);
        let got = cpp_macro_method_head(&n);
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
